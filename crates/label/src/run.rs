//! Runs a labeling job: gets LM Studio ready, then asks about each text and
//! saves each answer as it arrives.
//!
//! A program calls `ready_client` once, then `label` with the job and the texts
//! to work on. Both report what happens through `on_event`, so the caller can
//! print it or show it in a window. `label` can run on its own thread, and
//! asks about no more texts once its `stop` flag is set.

use std::collections::HashSet;
use std::env;
use std::fs::OpenOptions;
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use rusticpie::Client;

use crate::job::{self, Job};
use crate::output::{self, Line};
use crate::progress::Progress;
use crate::{answer, text};

/// Any error that stops a run. It is `Send` and `Sync`, so a run on its own
/// thread can hand it back to the thread that started it.
pub type RunError = Box<dyn std::error::Error + Send + Sync>;

/// Something that happened during a run, for the caller to show.
// `Saved` is much larger than the others. That's fine: an event is made once
// per line and handed over, not stored in bulk, and a plain `Line` is easier to
// use than a boxed one.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone)]
pub enum Event {
    /// Getting LM Studio ready, such as "Starting LM Studio's server on localhost:1234".
    Status(String),
    /// These texts are being asked about now, all at the same time. Sent each
    /// time `label` starts asking about another text.
    Asking(Vec<String>),
    /// A line was saved. `progress` has the totals so far.
    Saved { line: Line, progress: Progress },
}

/// Makes a client for `model` on `host`, starting the server and loading the
/// model with room for `batch` answers at a time, if needed. Uses job::MAX_TOKENS,
/// job::TIMEOUT and the LM_API_TOKEN environment variable.
pub fn ready_client(
    host: &str,
    model: &str,
    batch: usize,
    on_event: &mut impl FnMut(Event),
) -> Result<Client, RunError> {
    let mut client = Client::new(host, model);
    client.token = env::var("LM_API_TOKEN").ok();
    client.max_tokens = job::MAX_TOKENS;
    client.timeout = job::TIMEOUT;

    if !client.server_is_up() {
        on_event(Event::Status(format!(
            "Starting LM Studio's server on {host}"
        )));
        start_server(&client)?;
    }
    if !client.model_is_loaded()? {
        on_event(Event::Status(format!("Loading {model}")));
        let started = Instant::now();
        // Give the model room to write a whole batch of answers at the same time.
        client.load_model(batch)?;
        let seconds = started.elapsed().as_secs_f64();
        on_event(Event::Status(format!("Loaded {model} in {seconds:.1}s")));
    }
    Ok(client)
}

/// Asks `job`'s questions about each text of `texts` that has no answer in the
/// file at `output` yet, `batch` at a time, appending each line as it arrives.
/// As soon as one answer arrives, the next text is asked about, so `batch`
/// texts are always being asked about until the last ones.
/// Texts that failed before are asked again. Repeated texts are asked once.
/// Asks about no more texts once `stop` is set, and returns when the answers on
/// their way are saved. Returns the totals at the end.
///
/// Each text is cleaned with `text::clean` first. The cleaned text is what the
/// model reads, what the quotes are checked against, and what the line saves.
pub fn label(
    client: &Client,
    job: &Job,
    texts: &[String],
    output: &Path,
    batch: usize,
    stop: &AtomicBool,
    on_event: &mut impl FnMut(Event),
) -> Result<Progress, RunError> {
    let saved = saved_lines(job, output)?;
    let to_ask = texts_to_ask(texts, &saved);
    let mut progress = starting_progress(texts, &to_ask, &saved);
    if to_ask.is_empty() {
        return Ok(progress);
    }

    let schema = answer::schema(job.fields);
    let mut file = OpenOptions::new().create(true).append(true).open(output)?;

    // The clock counts the time spent labeling this file, over every run.
    let spent_before = progress.spent_seconds();
    let started = Instant::now();

    // A batch size of 0 asks one at a time.
    let batch = batch.max(1);
    let mut waiting = to_ask.iter();
    let mut asking: Vec<String> = Vec::new();
    // An error that stops the run. The answers already on their way are still
    // saved, then the run returns it.
    let mut stopped_by = None;

    thread::scope(|scope| -> Result<(), RunError> {
        let (sender, replies) = mpsc::channel();
        loop {
            // Relaxed is enough: the flag is the only thing shared, and a text
            // started a moment before the stop is fine.
            let stopping = stopped_by.is_some() || stop.load(Ordering::Relaxed);
            let mut started_one = false;
            while asking.len() < batch && !stopping {
                let Some(text) = waiting.next() else {
                    break;
                };
                let (sender, schema) = (sender.clone(), &schema);
                scope.spawn(move || {
                    let prompt = answer::prompt(job.task, job.fields, text);
                    // A send fails only once the run has stopped on an error,
                    // and then nobody is waiting for the answer.
                    let _ = sender.send((text, structured::ask_json_full(client, &prompt, schema)));
                });
                asking.push(text.clone());
                started_one = true;
            }
            if started_one {
                on_event(Event::Asking(asking.clone()));
            }
            if asking.is_empty() {
                return Ok(());
            }

            let (text, reply) = replies.recv().expect("a request thread is still running");
            asking.retain(|other| other != text);
            let spent_seconds = spent_before + started.elapsed().as_secs_f64();
            let line = match reply {
                Ok(reply) => Line::answered(text, reply, spent_seconds),
                // A problem with this one answer: save why, and go on with the others.
                Err(error) if is_about_one_answer(&error) => {
                    Line::failed(text, &error.to_string(), spent_seconds)
                }
                Err(error) => {
                    stopped_by.get_or_insert(error);
                    continue;
                }
            };
            line.append_to(&mut file)?;
            progress.add(&line);
            on_event(Event::Saved {
                line,
                progress: progress.clone(),
            });
        }
    })?;
    match stopped_by {
        Some(error) => Err(error.into()),
        None => Ok(progress),
    }
}

/// The totals a run of `job` on `texts` would start from, read from the file at
/// `output`, without asking the model anything. Checks the saved answers against
/// `job`'s fields, as `label` does.
pub fn progress_so_far(job: &Job, texts: &[String], output: &Path) -> Result<Progress, RunError> {
    let saved = saved_lines(job, output)?;
    let to_ask = texts_to_ask(texts, &saved);
    Ok(starting_progress(texts, &to_ask, &saved))
}

/// The texts a run asks about: each text of `texts` cleaned with `text::clean`,
/// once, in input order, unless it has an answer in `saved`. A text whose saved
/// lines all failed is asked again.
pub fn texts_to_ask(texts: &[String], saved: &[Line]) -> Vec<String> {
    // A failed line never replaces an answer (see output::latest_by_text), so a
    // text has an answer if any of its lines has one.
    let answered: HashSet<&str> = saved
        .iter()
        .filter(|line| line.error.is_none())
        .map(|line| line.text.as_str())
        .collect();
    distinct_clean_texts(texts)
        .into_iter()
        .filter(|text| !answered.contains(text.as_str()))
        .collect()
}

/// Each text of `texts` cleaned with `text::clean`, once, in input order. Two
/// texts that are the same once cleaned count as one.
fn distinct_clean_texts(texts: &[String]) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut distinct = Vec::new();
    for text in texts {
        let cleaned = text::clean(text);
        // `insert` returns false for a text seen before.
        if seen.insert(cleaned.clone()) {
            distinct.push(cleaned);
        }
    }
    distinct
}

/// The totals at the start of a run on `texts`, which will ask about `to_ask`.
fn starting_progress(texts: &[String], to_ask: &[String], saved: &[Line]) -> Progress {
    let total = distinct_clean_texts(texts).len();
    Progress::new(total, total - to_ask.len(), saved)
}

/// Reads the lines saved in the file at `output`, and checks that every answer
/// has the fields of `job`. That way answers from another job, or from before a
/// change to the job's fields, can't be mixed with new ones.
fn saved_lines(job: &Job, output: &Path) -> Result<Vec<Line>, RunError> {
    let lines = output::read(output)?;
    let wanted: Vec<&str> = job.fields.iter().map(|field| field.name).collect();
    for (i, line) in lines.iter().enumerate() {
        // A failed line has no answer to check.
        if line.error.is_some() {
            continue;
        }
        let fields = answer::fields(&line.answer);
        if fields != wanted {
            return Err(format!(
                "line {} of {} has the fields {}, but the {} job asks for {}. \
                 Check that the file is for this job, or start over to redo it: \
                 delete it, or use --start-over.",
                i + 1,
                output.display(),
                fields.join(", "),
                job.name,
                wanted.join(", ")
            )
            .into());
        }
    }
    Ok(lines)
}

/// Whether `error` is about one answer, so the run can save it and go on: the
/// answer ran past MAX_TOKENS, or isn't JSON. Other errors, such as a server
/// that is down or stuck, would happen to every text, so they stop the run.
fn is_about_one_answer(error: &structured::Error) -> bool {
    matches!(
        error,
        structured::Error::Request(rusticpie::Error::CutOff { .. }) | structured::Error::Answer(_)
    )
}

/// Starts LM Studio's server with its `lms` command, and waits until it listens.
fn start_server(client: &Client) -> Result<(), RunError> {
    let port = client
        .host
        .rsplit_once(':')
        .map_or("1234", |(_, port)| port);
    let status = Command::new("lms")
        .args(["server", "start", "--port", port])
        .status();
    if !status.is_ok_and(|status| status.success()) {
        return Err(
            "couldn't run `lms server start`. Start the server from LM Studio's Developer tab."
                .into(),
        );
    }

    // Wait up to 10 seconds for the server to start listening.
    for _ in 0..20 {
        if client.server_is_up() {
            return Ok(());
        }
        thread::sleep(Duration::from_millis(500));
    }
    Err("the server didn't start within 10 seconds".into())
}

#[cfg(test)]
mod tests {
    use std::fs::{self, File};

    use rusticpie::Json;
    use rusticpie::json::obj;

    use super::*;

    /// The texts as owned strings, as a program reads them.
    fn strings(texts: &[&str]) -> Vec<String> {
        texts.iter().map(|text| text.to_string()).collect()
    }

    /// A saved answer about `text`. Only its text and its lack of an error matter here.
    fn answered(text: &str) -> Line {
        Line {
            text: text.to_string(),
            answer: Json::Null,
            error: None,
            quotes_not_found: Vec::new(),
            reasoning: None,
            stats: None,
            spent_seconds: 0.0,
        }
    }

    #[test]
    fn asks_about_each_new_text_once_in_input_order() {
        let texts = strings(&["C", "A", "B", "A", "C", "D"]);
        assert_eq!(texts_to_ask(&texts, &[]), ["C", "A", "B", "D"]);
    }

    #[test]
    fn skips_answered_texts_and_asks_failed_ones_again() {
        let texts = strings(&["A", "B", "C", "D"]);
        let saved = [
            answered("A"),
            Line::failed("B", "cut off", 1.0),
            Line::failed("C", "cut off", 2.0),
            answered("C"),
            answered("not in this run"),
        ];
        assert_eq!(texts_to_ask(&texts, &saved), ["B", "D"]);
    }

    #[test]
    fn compares_texts_once_cleaned() {
        // A file from before cleaning saved the raw text, so that text is asked again.
        let texts = strings(&["  I&#039;ve been well. ", "I've been well.", "AT&amp;T"]);
        let saved = [answered("AT&T"), answered("I&#039;ve been well.")];
        assert_eq!(texts_to_ask(&texts, &saved), ["I've been well."]);
    }

    #[test]
    fn counts_each_text_once_at_the_start() {
        let texts = strings(&["A", "B", "A", "C"]);
        let saved = [answered("A"), Line::failed("B", "cut off", 1.0)];
        let to_ask = texts_to_ask(&texts, &saved);
        let progress = starting_progress(&texts, &to_ask, &saved);
        assert_eq!(progress.total(), 3);
        assert_eq!(progress.done(), 1);
        assert_eq!(progress.failed(), 0);
        assert_eq!(progress.left(), 2);
    }

    /// An answer that fills in every field of `job`, each with its first choice.
    fn answer_for(job: &Job) -> Json {
        let mut keys = Vec::new();
        for field in job.fields {
            keys.push((format!("{}_evidence", field.name), Json::Array(Vec::new())));
            keys.push((format!("{}_reason", field.name), Json::from("")));
            keys.push((field.name.to_string(), Json::from(field.choices[0])));
        }
        obj(keys)
    }

    #[test]
    fn rejects_a_file_saved_for_another_job() {
        // The process id keeps this file apart from other test runs.
        let path = env::temp_dir().join(format!("label-run-test-{}.jsonl", std::process::id()));
        let line = Line {
            answer: answer_for(&job::HOTEL_REVIEWS),
            ..answered("A")
        };
        let mut file = File::create(&path).unwrap();
        line.append_to(&mut file).unwrap();

        let texts = strings(&["A", "B"]);
        let same_job = progress_so_far(&job::HOTEL_REVIEWS, &texts, &path);
        let other_job = progress_so_far(&job::JOB_POSTINGS, &texts, &path);
        fs::remove_file(&path).unwrap();

        assert_eq!(same_job.unwrap().done(), 1);
        let error = other_job.unwrap_err().to_string();
        assert!(
            error.contains("but the job-postings job asks for seniority, years_required"),
            "{error}"
        );
    }
}

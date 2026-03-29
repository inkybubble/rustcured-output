//! Labels each line of a text file with a local model and saves each answer as it arrives.
//!
//!     cargo run -p label -- --job job-postings posts.txt labels.jsonl                # continues the last run
//!     cargo run -p label -- --job job-postings posts.txt labels.jsonl --batch 8      # asks about 8 texts at a time
//!     cargo run -p label -- --job job-postings posts.txt labels.jsonl --only 3,10-12 # only texts 3, 10, 11 and 12
//!     cargo run -p label -- --job job-postings posts.txt labels.jsonl --start-over   # deletes old results first
//!
//! `--job` picks the questions, from the jobs in the library's `job` module.
//! The work happens in the library's `run` module. This file reads the command
//! line and prints what happens.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

use label::answer;
use label::job;
use label::output::Line;
use label::progress::{self, Progress};
use label::run::{self, Event, RunError};

const USAGE: &str =
    "usage: label --job NAME <texts.txt> <labels.jsonl> [--batch N] [--only LIST] [--start-over]";

/// Runs the program, and prints the error if there is one.
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Reads the command line and the texts, then labels the texts and prints the progress.
fn run() -> Result<(), RunError> {
    let args = Args::from_command_line()?;
    let mut texts = read_texts(&args.input)?;
    if let Some(list) = &args.only {
        let numbers = parse_only(list, texts.len())?;
        // Text 1 is at index 0.
        texts = numbers
            .iter()
            .map(|&number| texts[number - 1].clone())
            .collect();
    }
    if args.start_over && fs::exists(&args.output)? {
        fs::remove_file(&args.output)?;
    }

    // Count what earlier runs saved before getting LM Studio ready, so a file
    // that is finished needs no server.
    let before = run::progress_so_far(args.job, &texts, &args.output)?;
    if before.left() == 0 {
        println!(
            "All texts are labeled: {} of {}.",
            before.done(),
            before.total()
        );
        return Ok(());
    }
    println!("{}", start_sentence(&before, args.job.name, args.batch));

    let client = run::ready_client(job::HOST, job::MODEL, args.batch, &mut show)?;
    // Nothing sets this flag: Ctrl+C ends the program, and the next run continues.
    let stop = AtomicBool::new(false);
    let started = Instant::now();
    let progress = run::label(
        &client,
        args.job,
        &texts,
        &args.output,
        args.batch,
        &stop,
        &mut show,
    )?;
    let seconds = started.elapsed().as_secs_f64();
    println!("{}", end_sentence(&progress, seconds));
    Ok(())
}

/// Prints something that happened during the run.
fn show(event: Event) {
    match event {
        Event::Status(status) => println!("{status}"),
        // The line printed after each answer says enough.
        Event::Asking(_) => {}
        Event::Saved { line, progress } => println!("{}", progress_line(&line, &progress)),
    }
}

/// What the run is about to do, such as "Labeling 54 of 100 texts for the
/// job-postings job with nvidia/nemotron-3-nano-4b, 4 at a time. 46 are done already."
fn start_sentence(progress: &Progress, job_name: &str, batch: usize) -> String {
    let texts = if progress.total() == 1 {
        "text"
    } else {
        "texts"
    };
    let mut sentence = format!(
        "Labeling {} of {} {texts} for the {job_name} job with {}, {batch} at a time.",
        progress.left(),
        progress.total(),
        job::MODEL
    );
    match progress.done() {
        0 => {}
        1 => sentence.push_str(" 1 is done already."),
        done => sentence.push_str(&format!(" {done} are done already.")),
    }
    sentence
}

/// The line printed after each saved line. The progress comes first, then the
/// time and the speeds, then the answers:
///
/// ```text
/// [█████████░░░░░░░░░░░]  47/100  47%  about 2m08s left | took 10.2s · 2.4s per answer ·
///     spent 1m51s · prefill 517 tok/s · decode 44 tok/s | senior · 5 or more · fluent | 7 of 9 quotes found
/// ```
fn progress_line(line: &Line, progress: &Progress) -> String {
    let total = progress.total();
    let finished = total - progress.left();
    let width = total.to_string().len();
    let failed = match progress.failed() {
        0 => String::new(),
        failed => format!("  {failed} failed"),
    };
    let left = match progress.left() {
        0 => "none left".to_string(),
        _ => format!("about {} left", progress::duration(progress.seconds_left())),
    };
    // A failed line has no stats, so there is no time to show for it.
    let took = match &line.stats {
        Some(stats) => format!("took {:.1}s · ", stats.seconds),
        None => String::new(),
    };
    format!(
        "{bar}  {finished:>width$}/{total} {percent:>3}%{failed}  {left} | \
         {took}{per_answer:.1}s per answer · spent {spent} · \
         prefill {prefill:.0} tok/s · decode {decode:.0} tok/s | {about}",
        bar = bar(finished, total),
        percent = percent(finished, total),
        per_answer = progress.seconds_per_answer(),
        spent = progress::duration(progress.spent_seconds()),
        prefill = progress.prefill_per_second(),
        decode = progress.decode_per_second(),
        about = about(line),
    )
}

/// The answer to each field, then how many of the answer's quotes are in the
/// text, such as "senior · 5 or more · fluent | 7 of 9 quotes found". For a
/// failed line, why it failed.
fn about(line: &Line) -> String {
    if let Some(error) = &line.error {
        return format!("failed: {error}");
    }
    let fields = answer::fields(&line.answer);
    let quotes: usize = fields
        .iter()
        .map(|field| answer::quotes(&line.answer, field).len())
        .sum();
    let found = quotes - line.quotes_not_found.len();
    let values: Vec<&str> = fields
        .iter()
        .map(|field| answer::value(&line.answer, field).unwrap_or("?"))
        .collect();
    format!("{} | {found} of {quotes} quotes found", values.join(" · "))
}

/// How the run ended, such as
/// "Done in 3m22s: 98 answered, 2 failed. Run again to retry the failed ones."
fn end_sentence(progress: &Progress, seconds: f64) -> String {
    let took = progress::duration(seconds);
    let answered = progress.done();
    let failed = progress.failed();
    if progress.left() > 0 {
        let left = progress.left();
        return format!(
            "Stopped after {took}: {answered} answered, {failed} failed, {left} left. \
             Run again to continue."
        );
    }
    if failed > 0 {
        return format!(
            "Done in {took}: {answered} answered, {failed} failed. \
             Run again to retry the failed ones."
        );
    }
    format!("Done in {took}: {answered} answered.")
}

/// A bar of 20 blocks, filled in for `part` of `whole`, such as "[█████░░░░░░░░░░░░░░░]".
/// Full when `whole` is 0.
fn bar(part: usize, whole: usize) -> String {
    const WIDTH: usize = 20;
    // checked_div gives None when dividing by 0.
    let filled = (part * WIDTH).checked_div(whole).unwrap_or(WIDTH);
    format!("[{}{}]", "█".repeat(filled), "░".repeat(WIDTH - filled))
}

/// `part` of `whole` in percent, rounded down. 100 when `whole` is 0.
fn percent(part: usize, whole: usize) -> usize {
    (100 * part).checked_div(whole).unwrap_or(100)
}

/// What the command line asks for.
struct Args {
    /// The job whose questions to ask, picked with `--job`.
    job: &'static job::Job,
    /// The text file, one text per line.
    input: PathBuf,
    /// The output file, which gets one line per answer.
    output: PathBuf,
    /// How many texts to ask about at the same time.
    batch: usize,
    /// The texts to label, such as "3,7,10-12", or `None` for all of them.
    only: Option<String>,
    /// Whether to delete the output file first.
    start_over: bool,
}

impl Args {
    /// Reads the program's arguments. The error explains what is wrong and shows the usage.
    fn from_command_line() -> Result<Self, String> {
        // The first argument is the program's own name.
        Args::parse(env::args().skip(1))
    }

    /// Reads `args`, the arguments after the program's name. Kept apart from
    /// `from_command_line` so the tests can pass their own arguments.
    fn parse(args: impl IntoIterator<Item = String>) -> Result<Self, String> {
        let mut job_name = None;
        let mut paths = Vec::new();
        let mut batch = job::BATCH;
        let mut only = None;
        let mut start_over = false;

        let mut args = args.into_iter();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--start-over" => start_over = true,
                "--job" => {
                    let name = args
                        .next()
                        .ok_or_else(|| format!("--job needs the name of a job\n{}", usage()))?;
                    job_name = Some(name);
                }
                "--batch" => {
                    batch = args
                        .next()
                        .and_then(|n| n.parse().ok())
                        .filter(|&n| n > 0)
                        .ok_or_else(|| format!("--batch needs a number above 0\n{}", usage()))?;
                }
                "--only" => {
                    let list = args.next().ok_or_else(|| {
                        format!(
                            "--only needs a list of texts, such as 3,7,10-12\n{}",
                            usage()
                        )
                    })?;
                    only = Some(list);
                }
                flag if flag.starts_with('-') => {
                    return Err(format!("unknown option {flag}\n{}", usage()));
                }
                _ => paths.push(PathBuf::from(arg)),
            }
        }

        let Some(job_name) = job_name else {
            return Err(format!("--job is missing\n{}", usage()));
        };
        let job = job::find(&job_name)
            .ok_or_else(|| format!("there is no job called \"{job_name}\"\n{}", usage()))?;
        let [input, output] = <[PathBuf; 2]>::try_from(paths).map_err(|_| usage())?;
        Ok(Args {
            job,
            input,
            output,
            batch,
            only,
            start_over,
        })
    }
}

/// The usage line, then the names of the jobs `--job` can pick.
fn usage() -> String {
    let names: Vec<&str> = job::JOBS.iter().map(|job| job.name).collect();
    format!("{USAGE}\njobs: {}", names.join(", "))
}

/// The text numbers in an `--only` list such as "3,7,10-12", in order and
/// each once. Texts are numbered from 1, and there are `count` of them.
fn parse_only(list: &str, count: usize) -> Result<Vec<usize>, String> {
    let mut numbers = Vec::new();
    for item in list.split(',') {
        let item = item.trim();
        let (first, last) = match item.split_once('-') {
            Some((first, last)) => (text_number(first, item)?, text_number(last, item)?),
            None => {
                let number = text_number(item, item)?;
                (number, number)
            }
        };
        if first > last {
            return Err(format!(
                "--only has {item}, which goes backwards. Write {last}-{first}."
            ));
        }
        if last > count {
            return Err(format!(
                "--only has {last}, but the last text is number {count}"
            ));
        }
        numbers.extend(first..=last);
    }
    numbers.sort();
    numbers.dedup();
    Ok(numbers)
}

/// One number of an `--only` list. `item` is the part of the list it is in,
/// such as "10-12", for the error message.
fn text_number(number: &str, item: &str) -> Result<usize, String> {
    let number = number.trim();
    let junk = || format!("--only needs numbers and ranges, such as 3,7,10-12, not \"{item}\"");
    // parse would also accept a leading `+`.
    if number.is_empty() || !number.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(junk());
    }
    let number: usize = number.parse().map_err(|_| junk())?;
    if number == 0 {
        return Err("--only has 0, but texts are numbered from 1".to_string());
    }
    Ok(number)
}

/// One text per line. Spaces at both ends are removed, and blank lines are skipped.
fn read_texts(path: &Path) -> std::io::Result<Vec<String>> {
    let text = fs::read_to_string(path)?;
    let lines = text.lines().map(str::trim).filter(|line| !line.is_empty());
    Ok(lines.map(String::from).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The arguments as owned strings, as the command line gives them.
    fn strings(args: &[&str]) -> Vec<String> {
        args.iter().map(|arg| arg.to_string()).collect()
    }

    /// The error `Args::parse` gives for `args`. Fails the test if it accepts them.
    fn rejection(args: &[&str]) -> String {
        match Args::parse(strings(args)) {
            Ok(_) => panic!("{args:?} was accepted"),
            Err(error) => error,
        }
    }

    #[test]
    fn reads_the_job_and_the_files() {
        let args = Args::parse(strings(&[
            "--job",
            "job-postings",
            "posts.txt",
            "labels.jsonl",
            "--batch",
            "8",
        ]));
        let Ok(args) = args else {
            panic!("the arguments were rejected");
        };
        assert_eq!(args.job.name, "job-postings");
        assert_eq!(args.input, PathBuf::from("posts.txt"));
        assert_eq!(args.output, PathBuf::from("labels.jsonl"));
        assert_eq!(args.batch, 8);
        assert_eq!(args.only, None);
        assert!(!args.start_over);
    }

    #[test]
    fn rejects_a_missing_job() {
        for args in [
            &["posts.txt", "labels.jsonl"][..],
            &["posts.txt", "labels.jsonl", "--job"][..],
        ] {
            let error = rejection(args);
            assert!(error.contains("--job"), "{error}");
            assert!(error.contains(USAGE), "{error}");
            assert!(
                error.contains("hotel-reviews, job-postings, recipes, wine-reviews"),
                "{error}"
            );
        }
    }

    #[test]
    fn rejects_an_unknown_job() {
        let error = rejection(&["--job", "no-such-job", "posts.txt", "labels.jsonl"]);
        assert!(error.contains(r#"no job called "no-such-job""#), "{error}");
        assert!(error.contains(USAGE), "{error}");
        assert!(
            error.contains("hotel-reviews, job-postings, recipes, wine-reviews"),
            "{error}"
        );
    }

    #[test]
    fn usage_lists_every_job() {
        let usage = usage();
        for job in job::JOBS {
            assert!(usage.contains(job.name), "{usage}");
        }
    }

    #[test]
    fn reads_an_only_list() {
        assert_eq!(parse_only("3,7,10-12", 20), Ok(vec![3, 7, 10, 11, 12]));
        // Spaces are fine, and the numbers come out in order, each once.
        assert_eq!(parse_only(" 5 , 1-2,2 ", 5), Ok(vec![1, 2, 5]));
        assert_eq!(parse_only("4-4", 4), Ok(vec![4]));
    }

    #[test]
    fn rejects_a_bad_only_list() {
        let cases = [
            ("0", "numbered from 1"),
            ("0-3", "numbered from 1"),
            ("12-10", "goes backwards. Write 10-12."),
            ("21", "the last text is number 20"),
            ("5-21", "the last text is number 20"),
            ("abc", r#"not "abc""#),
            ("3,", r#"not """#),
            ("-3", r#"not "-3""#),
            ("1-2-3", r#"not "1-2-3""#),
            ("+3", r#"not "+3""#),
        ];
        for (list, problem) in cases {
            let error = parse_only(list, 20).unwrap_err();
            assert!(error.contains(problem), "{list}: {error}");
        }
    }

    #[test]
    fn the_bar_fills_in_as_texts_finish() {
        assert_eq!(bar(0, 101), "[░░░░░░░░░░░░░░░░░░░░]");
        assert_eq!(bar(47, 101), "[█████████░░░░░░░░░░░]");
        assert_eq!(bar(101, 101), "[████████████████████]");
        assert_eq!(percent(47, 101), 46);
    }
}

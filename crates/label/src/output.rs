//! The output file: one JSON line each time the model is asked about a text.
//!
//! ```text
//! {"text":"...",
//!  "answer":{"cleanliness_evidence":[...],"cleanliness_reason":"...","cleanliness":"positive", ...},
//!  "error":null,"quotes_not_found":[],"reasoning":"...","stats":{...},"spent_seconds":12.5}
//! ```
//!
//! Each line says which text it is about, so the lines can come in any order.
//! A text can have more than one line, for example when it failed once and was
//! asked again. `latest_by_text` picks the line that counts for each text.

use std::collections::HashMap;
use std::error::Error;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;

use rusticpie::Stats;
use rusticpie::json::{self, Json, obj};
use structured::{FullAnswer, field};

use crate::answer;

/// One line of the output file.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    /// The text the model was asked about, after `text::clean`.
    pub text: String,
    /// The model's answer, or `Json::Null` if it couldn't give one.
    pub answer: Json,
    /// Why the model couldn't answer this text, such as an answer cut off at
    /// the token limit. `None` when it answered.
    pub error: Option<String>,
    /// The quotes in the answer's evidence that aren't in `text` word for word.
    /// Empty when every quote is there.
    pub quotes_not_found: Vec<String>,
    /// What the model thought before it answered, if it reasons. `None` on a
    /// failed line.
    pub reasoning: Option<String>,
    /// The model's numbers for this answer. `None` on a failed line.
    pub stats: Option<Stats>,
    /// Seconds spent labeling this file, over every run, when the line was saved.
    pub spent_seconds: f64,
}

impl Line {
    /// A line for the model's answer about `text`, with the quotes of the answer
    /// that aren't in `text`.
    pub fn answered(text: &str, reply: FullAnswer, spent_seconds: f64) -> Self {
        Line {
            text: text.to_string(),
            quotes_not_found: answer::quotes_not_found(text, &reply.json),
            answer: reply.json,
            error: None,
            reasoning: reply.reasoning,
            stats: Some(reply.stats),
            spent_seconds,
        }
    }

    /// A line for a text the model couldn't answer, saying why.
    pub fn failed(text: &str, error: &str, spent_seconds: f64) -> Self {
        Line {
            text: text.to_string(),
            answer: Json::Null,
            error: Some(error.to_string()),
            quotes_not_found: Vec::new(),
            reasoning: None,
            stats: None,
            spent_seconds,
        }
    }

    /// Adds the line to the end of `file` in one write, so a crash can't leave half a line.
    pub fn append_to(&self, file: &mut File) -> io::Result<()> {
        file.write_all(format!("{}\n", self.to_json()).as_bytes())
    }

    /// The line as JSON, as it is saved in the file.
    pub fn to_json(&self) -> Json {
        let stats = match &self.stats {
            Some(stats) => obj([
                ("seconds", rounded(stats.seconds)),
                ("prompt_tokens", stats.prompt_tokens.into()),
                ("prefill_seconds", rounded(stats.prefill_seconds)),
                ("answer_tokens", stats.answer_tokens.into()),
                ("decode_seconds", rounded(stats.decode_seconds)),
            ]),
            None => Json::Null,
        };
        let error = match &self.error {
            Some(error) => error.as_str().into(),
            None => Json::Null,
        };
        let reasoning = match &self.reasoning {
            Some(reasoning) => reasoning.as_str().into(),
            None => Json::Null,
        };
        let quotes: Vec<Json> = self
            .quotes_not_found
            .iter()
            .map(|quote| Json::from(quote.as_str()))
            .collect();
        obj([
            ("text", self.text.as_str().into()),
            ("answer", self.answer.clone()),
            ("error", error),
            ("quotes_not_found", quotes.into()),
            ("reasoning", reasoning),
            ("stats", stats),
            ("spent_seconds", rounded(self.spent_seconds)),
        ])
    }

    /// Reads a line saved by `to_json`. `None` if it isn't one.
    fn from_json(line: &Json) -> Option<Self> {
        // Files saved before failed lines existed have no "error" key.
        let error = match line.get("error") {
            None | Some(Json::Null) => None,
            Some(error) => Some(error.as_str()?.to_string()),
        };
        let reasoning = match line.get("reasoning")? {
            Json::Null => None,
            reasoning => Some(reasoning.as_str()?.to_string()),
        };
        let stats = match line.get("stats")? {
            Json::Null => None,
            stats => Some(Stats {
                seconds: field(stats, "seconds")?,
                prompt_tokens: field(stats, "prompt_tokens")?,
                prefill_seconds: field(stats, "prefill_seconds")?,
                answer_tokens: field(stats, "answer_tokens")?,
                decode_seconds: field(stats, "decode_seconds")?,
            }),
        };
        Some(Line {
            text: field(line, "text")?,
            answer: line.get("answer")?.clone(),
            error,
            quotes_not_found: field(line, "quotes_not_found")?,
            reasoning,
            stats,
            spent_seconds: field(line, "spent_seconds")?,
        })
    }
}

/// Reads every line of the output file at `path`, in file order. A missing
/// file has no lines.
///
/// The error is `Send` and `Sync`, so it can be passed from the thread that
/// reads the file to another one, such as a window's.
pub fn read(path: &Path) -> Result<Vec<Line>, Box<dyn Error + Send + Sync>> {
    if !fs::exists(path)? {
        return Ok(Vec::new());
    }
    let mut lines = Vec::new();
    for (i, text) in fs::read_to_string(path)?.lines().enumerate() {
        let line = json::parse(text)
            .ok()
            .and_then(|value| Line::from_json(&value))
            .ok_or_else(|| format!("line {} of {} isn't a saved answer", i + 1, path.display()))?;
        lines.push(line);
    }
    Ok(lines)
}

/// The line that counts for each text in `lines`, which are in file order.
///
/// A text's answer is its last line without an error. If every line about a
/// text failed, its last failed line counts, and the text counts as failed.
pub fn latest_by_text(lines: Vec<Line>) -> HashMap<String, Line> {
    let mut latest: HashMap<String, Line> = HashMap::new();
    for line in lines {
        // A failed line never replaces an answer. Every other later line
        // replaces the one before it.
        let would_hide_an_answer = line.error.is_some()
            && latest
                .get(&line.text)
                .is_some_and(|saved| saved.error.is_none());
        if !would_hide_an_answer {
            latest.insert(line.text.clone(), line);
        }
    }
    latest
}

/// Seconds rounded to milliseconds, which keeps the file short.
fn rounded(seconds: f64) -> Json {
    ((seconds * 1000.0).round() / 1000.0).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An answer about `text`, saved when `spent_seconds` had passed.
    fn answer_about(text: &str, spent_seconds: f64) -> Line {
        let reply = FullAnswer {
            json: json::parse(
                r#"{"sentiment_evidence":["mostly"],"sentiment_reason":"Both.","sentiment":"mixed"}"#,
            )
            .unwrap(),
            reasoning: Some("Mixed feelings.".to_string()),
            stats: Stats {
                seconds: 1.5,
                prompt_tokens: 200,
                prefill_seconds: 0.25,
                answer_tokens: 80,
                decode_seconds: 1.125,
            },
        };
        Line::answered(text, reply, spent_seconds)
    }

    #[test]
    fn a_line_reads_back_as_it_was_written() {
        let line = answer_about("It \"worked\", kind of.", 12.5);
        let without_reasoning = Line {
            reasoning: None,
            ..line.clone()
        };
        let failed = Line::failed(&line.text, "the answer was cut off at 4096 tokens", 13.0);

        for line in [line, without_reasoning, failed] {
            let read = Line::from_json(&json::parse(&line.to_json().to_string()).unwrap());
            assert_eq!(read, Some(line));
        }
    }

    #[test]
    fn an_answer_lists_the_quotes_not_in_its_text() {
        assert!(
            answer_about("It worked, mostly.", 1.0)
                .quotes_not_found
                .is_empty()
        );
        assert_eq!(answer_about("It worked.", 1.0).quotes_not_found, ["mostly"]);
    }

    #[test]
    fn the_last_answer_for_each_text_counts() {
        let lines = vec![
            answer_about("A", 1.0),
            Line::failed("B", "cut off", 2.0),
            answer_about("A", 3.0),
            Line::failed("C", "cut off", 4.0),
            answer_about("C", 5.0),
        ];
        let latest = latest_by_text(lines);
        assert_eq!(latest.len(), 3);
        // A later answer replaces an earlier one.
        assert_eq!(latest["A"], answer_about("A", 3.0));
        // A text whose lines all failed counts as failed.
        assert_eq!(latest["B"], Line::failed("B", "cut off", 2.0));
        // An answer after a failure replaces it.
        assert_eq!(latest["C"], answer_about("C", 5.0));
    }

    #[test]
    fn a_failed_line_never_replaces_an_answer() {
        let lines = vec![
            answer_about("A", 1.0),
            Line::failed("A", "cut off", 2.0),
            Line::failed("B", "not JSON", 3.0),
            Line::failed("B", "cut off", 4.0),
        ];
        let latest = latest_by_text(lines);
        assert_eq!(latest["A"], answer_about("A", 1.0));
        // A later failed line replaces an earlier failed one.
        assert_eq!(latest["B"], Line::failed("B", "cut off", 4.0));
    }
}

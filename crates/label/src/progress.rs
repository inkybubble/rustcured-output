//! The totals of a run: how many texts are done, how long it took, and how fast it goes.

use crate::output::Line;

/// The totals of a run on some texts, counting what earlier runs on the same
/// output file saved.
///
/// The counts are about the texts of the run, each counted once. The time and
/// the speeds are about every line of the output file, over every run, because
/// the clock in the file counts all of them.
#[derive(Debug, Clone, Default)]
pub struct Progress {
    /// The texts of the run.
    total: usize,
    /// Of those, the texts with an answer, from this run or an earlier one.
    done: usize,
    /// Of those, the texts the model was asked about in this run and couldn't answer.
    failed: usize,
    /// Lines in the output file, over every run.
    lines: usize,
    /// Seconds spent labeling the file when its last line was saved.
    spent_seconds: f64,
    // The model's numbers, added up over the lines that have them.
    prompt_tokens: i64,
    prefill_seconds: f64,
    answer_tokens: i64,
    decode_seconds: f64,
}

impl Progress {
    /// The totals at the start of a run on `total` texts, `done` of which have
    /// an answer already. `saved` is every line of the output file so far.
    pub fn new(total: usize, done: usize, saved: &[Line]) -> Self {
        let mut progress = Progress {
            total,
            done,
            ..Progress::default()
        };
        for line in saved {
            progress.count_line(line);
        }
        progress
    }

    /// Counts a line just saved for one of the texts of the run.
    pub fn add(&mut self, line: &Line) {
        if line.error.is_some() {
            self.failed += 1;
        } else {
            self.done += 1;
        }
        self.count_line(line);
    }

    /// The texts of the run.
    pub fn total(&self) -> usize {
        self.total
    }

    /// The texts with an answer, from this run or an earlier one.
    pub fn done(&self) -> usize {
        self.done
    }

    /// The texts the model was asked about in this run and couldn't answer.
    /// A text that failed in an earlier run is asked again, so it counts as left.
    pub fn failed(&self) -> usize {
        self.failed
    }

    /// The texts still to ask about in this run.
    pub fn left(&self) -> usize {
        self.total - self.done - self.failed
    }

    /// Seconds spent labeling the output file, over every run. It doesn't count
    /// the time between runs, or the time spent starting the server or loading the model.
    pub fn spent_seconds(&self) -> f64 {
        self.spent_seconds
    }

    /// The time spent divided by the lines saved, over every run: the overall speed.
    /// 0 before the first line.
    pub fn seconds_per_answer(&self) -> f64 {
        if self.lines == 0 {
            return 0.0;
        }
        self.spent_seconds / self.lines as f64
    }

    /// About how long the texts left will take, at the speed so far.
    /// 0 before the first line, when there is no speed yet.
    pub fn seconds_left(&self) -> f64 {
        self.seconds_per_answer() * self.left() as f64
    }

    /// Prompt tokens read per second, per request. 0 before the first answer.
    pub fn prefill_per_second(&self) -> f64 {
        per_second(self.prompt_tokens, self.prefill_seconds)
    }

    /// Answer tokens written per second, per request. 0 before the first answer.
    pub fn decode_per_second(&self) -> f64 {
        per_second(self.answer_tokens, self.decode_seconds)
    }

    /// Adds one line of the output file to the time and the model's numbers.
    fn count_line(&mut self, line: &Line) {
        self.lines += 1;
        // Each line holds the time spent so far, so the last one has the total.
        self.spent_seconds = line.spent_seconds;
        if let Some(stats) = &line.stats {
            self.prompt_tokens += stats.prompt_tokens;
            self.prefill_seconds += stats.prefill_seconds;
            self.answer_tokens += stats.answer_tokens;
            self.decode_seconds += stats.decode_seconds;
        }
    }
}

/// Seconds as "45s", "3m05s" or "2h07m".
pub fn duration(seconds: f64) -> String {
    let seconds = seconds.round() as u64;
    match seconds {
        0..60 => format!("{seconds}s"),
        60..3600 => format!("{}m{:02}s", seconds / 60, seconds % 60),
        _ => format!("{}h{:02}m", seconds / 3600, seconds % 3600 / 60),
    }
}

/// Tokens per second, or 0 before the model has answered anything.
fn per_second(tokens: i64, seconds: f64) -> f64 {
    if seconds > 0.0 {
        tokens as f64 / seconds
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusticpie::{Json, Stats};
    use structured::FullAnswer;

    /// An answer that took the model 2 seconds, saved when `spent_seconds` had passed.
    fn answer_about(text: &str, spent_seconds: f64) -> Line {
        let reply = FullAnswer {
            json: Json::Null,
            reasoning: None,
            stats: Stats {
                seconds: 2.0,
                prompt_tokens: 300,
                prefill_seconds: 0.5,
                answer_tokens: 100,
                decode_seconds: 1.5,
            },
        };
        Line::answered(text, reply, spent_seconds)
    }

    #[test]
    fn counts_earlier_runs_and_this_one() {
        // An earlier run answered A and B. This run is on A, B, C and D.
        let saved = [answer_about("A", 2.0), answer_about("B", 4.0)];
        let mut progress = Progress::new(4, 2, &saved);
        assert_eq!(progress.left(), 2);
        assert_eq!(progress.seconds_per_answer(), 2.0);
        assert_eq!(progress.seconds_left(), 4.0);

        progress.add(&answer_about("C", 8.0));
        progress.add(&Line::failed("D", "cut off", 9.0));
        assert_eq!(progress.total(), 4);
        assert_eq!(progress.done(), 3);
        assert_eq!(progress.failed(), 1);
        assert_eq!(progress.left(), 0);
        assert_eq!(progress.spent_seconds(), 9.0);
        assert_eq!(progress.seconds_per_answer(), 9.0 / 4.0);
        assert_eq!(progress.prefill_per_second(), 600.0);
        assert_eq!(progress.decode_per_second(), 100.0 / 1.5);
    }

    #[test]
    fn formats_durations() {
        assert_eq!(duration(44.6), "45s");
        assert_eq!(duration(185.0), "3m05s");
        assert_eq!(duration(7620.0), "2h07m");
    }
}

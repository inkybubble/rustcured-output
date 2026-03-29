//! The label tool's library, so other programs can label texts and read the
//! results the same way the `label` program does.
//!
//! The modules in reading order. Each one uses only the ones above it.
//!
//! - [`text`]: cleans a text before the model reads it
//! - [`answer`]: the answer format, and the check of its quotes
//! - [`output`]: the output file format
//! - [`job`]: the settings, and the jobs: the questions for each kind of text
//! - [`progress`]: the totals of a run
//! - [`run`]: gets LM Studio ready, then labels texts and saves each answer

pub mod answer;
pub mod job;
pub mod output;
pub mod progress;
pub mod run;
pub mod text;

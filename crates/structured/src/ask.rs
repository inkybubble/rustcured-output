//! Asks the model for an answer that follows a JSON Schema, and reads it.

use rusticpie::json::{self, Json, obj};
use rusticpie::{Client, Stats};

use crate::{Error, Structured, schema};

/// An answer from `ask_json_full`: the JSON, the model's reasoning and the stats.
#[derive(Debug, Clone, PartialEq)]
pub struct FullAnswer {
    /// The answer, which follows the schema.
    pub json: Json,
    /// What the model thought before answering, for models that reason.
    pub reasoning: Option<String>,
    pub stats: Stats,
}

/// Asks the model and returns the answer as a `T`.
pub fn ask<T: Structured>(client: &Client, prompt: &str) -> Result<T, Error> {
    let answer = ask_json(client, prompt, &T::schema())?;
    T::from_json(&answer)
        .ok_or_else(|| Error::Answer(format!("the answer does not fit the type: {answer}")))
}

/// Asks the model for JSON that follows `schema`, and returns it as a `Json` value.
pub fn ask_json(client: &Client, prompt: &str, schema: &Json) -> Result<Json, Error> {
    let text = client.chat(prompt, Some(&format(schema)?))?;
    parse_answer(&text)
}

/// Like `ask_json`, and also returns the model's reasoning, how long the
/// answer took and how many tokens it used. Needs LM Studio.
pub fn ask_json_full(client: &Client, prompt: &str, schema: &Json) -> Result<FullAnswer, Error> {
    let reply = client.chat_full(prompt, Some(&format(schema)?))?;
    Ok(FullAnswer {
        json: parse_answer(&reply.text)?,
        reasoning: reply.reasoning,
        stats: reply.stats,
    })
}

/// The request's `response_format` for `schema`, once `schema` passes the check.
/// It tells the server to limit the model's output to JSON that matches `schema`.
fn format(schema: &Json) -> Result<Json, Error> {
    schema::check(schema)?;
    Ok(obj([
        ("type", "json_schema".into()),
        (
            "json_schema",
            obj([("name", "answer".into()), ("schema", schema.clone())]),
        ),
    ]))
}

/// The model's answer: JSON written as text.
fn parse_answer(text: &str) -> Result<Json, Error> {
    json::parse(text).map_err(|error| Error::Answer(format!("the answer isn't JSON: {error}")))
}

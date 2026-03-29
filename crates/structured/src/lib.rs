//! Typed answers from a local LLM. Describe the answer as a JSON Schema, and
//! get it back as your own Rust type. `rusticpie` sends the requests.
//!
//! The modules in reading order. Each one uses only the ones above it.
//!
//! - [`error`]: the error type
//! - [`schema`]: functions that build JSON Schemas, and a checker
//! - this file: the [`Structured`] trait, which links a Rust type to a schema,
//!   and [`field`]
//! - `ask.rs`: [`ask`], [`ask_json`] and [`ask_json_full`], which ask the model
//!   for an answer that follows a schema
//!
//! `examples/recipe.rs` shows them working together.

mod ask;
pub mod error;
pub mod schema;

pub use ask::{FullAnswer, ask, ask_json, ask_json_full};
pub use error::Error;

use rusticpie::Json;

/// A Rust type the model can fill in.
pub trait Structured: Sized {
    /// The JSON Schema the model's answer must follow.
    fn schema() -> Json;

    /// Builds the type from the model's answer. Returns `None` if the answer does not fit.
    fn from_json(value: &Json) -> Option<Self>;
}

/// Reads the value under `key` as a `T`: `let age: i64 = field(value, "age")?;`
pub fn field<T: Structured>(value: &Json, key: &str) -> Option<T> {
    T::from_json(value.get(key)?)
}

// The types a struct field can have. Each knows its schema and how to read itself.

impl Structured for String {
    fn schema() -> Json {
        schema::string()
    }

    fn from_json(value: &Json) -> Option<Self> {
        value.as_str().map(String::from)
    }
}

impl Structured for f64 {
    fn schema() -> Json {
        schema::number()
    }

    fn from_json(value: &Json) -> Option<Self> {
        value.as_f64()
    }
}

impl Structured for i64 {
    fn schema() -> Json {
        schema::integer()
    }

    fn from_json(value: &Json) -> Option<Self> {
        value.as_i64()
    }
}

impl Structured for bool {
    fn schema() -> Json {
        schema::boolean()
    }

    fn from_json(value: &Json) -> Option<Self> {
        value.as_bool()
    }
}

impl<T: Structured> Structured for Vec<T> {
    fn schema() -> Json {
        schema::array(T::schema())
    }

    fn from_json(value: &Json) -> Option<Self> {
        // Collecting into an Option gives None as soon as one item does not fit.
        value.as_array()?.iter().map(T::from_json).collect()
    }
}

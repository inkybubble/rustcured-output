//! Functions that build JSON Schemas, and `check` to find mistakes in one.
//!
//! ```
//! use structured::schema::*;
//!
//! let person = object([
//!     ("name", string()),
//!     ("age", integer()),
//!     ("mood", one_of(&["happy", "sad"])),
//!     ("hobbies", array(string())),
//! ]);
//! assert!(check(&person).is_ok());
//! ```

use rusticpie::json::{Json, obj};

use crate::Error;

pub fn string() -> Json {
    of_type("string")
}

pub fn number() -> Json {
    of_type("number")
}

pub fn integer() -> Json {
    of_type("integer")
}

pub fn boolean() -> Json {
    of_type("boolean")
}

/// A list whose items all follow `items`.
pub fn array(items: Json) -> Json {
    obj([("type", "array".into()), ("items", items)])
}

/// A string that must be one of `choices`, such as a label or a category.
pub fn one_of(choices: &[&str]) -> Json {
    let choices = choices.iter().map(|&choice| Json::from(choice)).collect();
    obj([("type", "string".into()), ("enum", Json::Array(choices))])
}

/// An object with exactly these fields, all required. The names can be `&str` or `String`.
pub fn object<K: Into<String>>(fields: impl IntoIterator<Item = (K, Json)>) -> Json {
    let fields: Vec<(String, Json)> = fields
        .into_iter()
        .map(|(name, schema)| (name.into(), schema))
        .collect();
    let required = fields
        .iter()
        .map(|(name, _)| Json::from(name.as_str()))
        .collect();
    obj([
        ("type", "object".into()),
        ("properties", obj(fields)),
        ("required", Json::Array(required)),
        ("additionalProperties", false.into()),
    ])
}

fn of_type(name: &str) -> Json {
    obj([("type", name.into())])
}

/// Finds the first mistake in `schema` and says where it is, for example
/// `schema.properties.tags.items: unknown type "strng"`.
///
/// It checks the keywords this crate uses: `type`, `enum`, `items`,
/// `properties`, `required` and `anyOf`.
pub fn check(schema: &Json) -> Result<(), Error> {
    check_at(schema, "schema")
}

fn check_at(schema: &Json, path: &str) -> Result<(), Error> {
    if !matches!(schema, Json::Object(_)) {
        return fail(path, "a schema must be an object");
    }

    // anyOf means "one of these schemas", so check each of them.
    if let Some(choices) = schema.get("anyOf") {
        let Some(choices) = non_empty_list(choices) else {
            return fail(path, "anyOf must be a non-empty list");
        };
        for (i, choice) in choices.iter().enumerate() {
            check_at(choice, &format!("{path}.anyOf[{i}]"))?;
        }
        return Ok(());
    }

    let values = schema.get("enum");
    if values.is_some_and(|values| non_empty_list(values).is_none()) {
        return fail(path, "enum must be a non-empty list");
    }

    match schema.get("type") {
        Some(Json::String(kind)) => match kind.as_str() {
            "string" | "number" | "integer" | "boolean" | "null" => Ok(()),
            "array" => match schema.get("items") {
                Some(items) => check_at(items, &format!("{path}.items")),
                None => fail(path, "an array needs \"items\""),
            },
            "object" => check_object(schema, path),
            other => fail(path, &format!("unknown type \"{other}\"")),
        },
        Some(_) => fail(path, "type must be a string (use anyOf for several types)"),
        None if values.is_some() => Ok(()),
        None => fail(path, "missing \"type\""),
    }
}

fn check_object(schema: &Json, path: &str) -> Result<(), Error> {
    let Some(Json::Object(properties)) = schema.get("properties") else {
        return fail(path, "an object needs \"properties\"");
    };
    for (name, property) in properties {
        check_at(property, &format!("{path}.properties.{name}"))?;
    }

    let Some(required) = schema.get("required") else {
        return Ok(());
    };
    let Some(required) = required.as_array() else {
        return fail(path, "required must be a list");
    };
    for name in required {
        let known = name
            .as_str()
            .is_some_and(|name| properties.iter().any(|(key, _)| key == name));
        if !known {
            return fail(
                path,
                &format!("{name} is required and missing from properties"),
            );
        }
    }
    Ok(())
}

fn non_empty_list(value: &Json) -> Option<&[Json]> {
    value.as_array().filter(|items| !items.is_empty())
}

fn fail(path: &str, message: &str) -> Result<(), Error> {
    Err(Error::Schema(format!("{path}: {message}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusticpie::json::parse;

    #[test]
    fn helpers_make_valid_schemas() {
        let schema = object([
            ("name", string()),
            ("age", integer()),
            ("tags", array(one_of(&["a", "b"]))),
            ("pet", object([("kind", string())])),
        ]);
        assert!(check(&schema).is_ok());
    }

    #[test]
    fn finds_mistakes_and_says_where() {
        let error = |text: &str| check(&parse(text).unwrap()).unwrap_err().to_string();

        assert_eq!(
            error(
                r#"{"type":"object","properties":{"tags":{"type":"array","items":{"type":"strng"}}}}"#
            ),
            r#"schema.properties.tags.items: unknown type "strng""#
        );
        assert_eq!(
            error(r#"{"type":"array"}"#),
            r#"schema: an array needs "items""#
        );
        assert_eq!(
            error(r#"{"type":"object","properties":{},"required":["name"]}"#),
            r#"schema: "name" is required and missing from properties"#
        );
        assert_eq!(error(r#"{"properties":{}}"#), r#"schema: missing "type""#);
        assert_eq!(
            error(r#"{"enum":[]}"#),
            "schema: enum must be a non-empty list"
        );
        assert_eq!(
            error(r#"{"anyOf":[{"type":"string"},{}]}"#),
            r#"schema.anyOf[1]: missing "type""#
        );
        assert_eq!(error(r#""string""#), "schema: a schema must be an object");
    }
}

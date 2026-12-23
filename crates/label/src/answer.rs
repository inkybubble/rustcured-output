//! The answer the model gives for each text.
//!
//! An answer fills in one or more fields. A field called `cleanliness` has three
//! keys, in the order the model writes them:
//!
//! - `cleanliness_evidence`: phrases copied from the text, word for word
//! - `cleanliness_reason`: one sentence on why
//! - `cleanliness`: the answer, one of the field's choices
//!
//! The model writes the quotes and the reason before the answer, so the answer
//! can build on them.

use rusticpie::Json;
use structured::schema;

/// One thing to find out about each text.
pub struct Field {
    pub name: &'static str,
    /// The question the model answers for this field.
    pub question: &'static str,
    /// The answers it can pick from.
    pub choices: &'static [&'static str],
}

/// The schema of an answer that fills in `fields`.
pub fn schema(fields: &[Field]) -> Json {
    let mut properties = Vec::new();
    for field in fields {
        properties.push((evidence_key(field.name), schema::array(schema::string())));
        properties.push((reason_key(field.name), schema::string()));
        properties.push((field.name.to_string(), schema::one_of(field.choices)));
    }
    schema::object(properties)
}

/// The message the model gets for one text: `task`, how to answer, the questions
/// with their choices, then the text.
pub fn prompt(task: &str, fields: &[Field], text: &str) -> String {
    let questions: String = fields
        .iter()
        .map(|field| {
            // The schema limits the answer to the choices, but the model doesn't
            // see the schema. Without this list it has to guess what they are.
            let choices = field.choices.join(", ");
            format!("- {}: {} Choices: {choices}.\n", field.name, field.question)
        })
        .collect();
    format!(
        "{task}\n\n\
         For each question, first copy into <name>_evidence the phrases from the text \
         that support your answer, word for word. Leave the list empty if the text says \
         nothing about it. Then explain the answer in one sentence in <name>_reason, and \
         give the answer in <name>.\n\n\
         {questions}\n\
         Text: {text}"
    )
}

/// The fields an answer fills in: each key `f` that has an `f_evidence` key too.
pub fn fields(answer: &Json) -> Vec<&str> {
    let Json::Object(keys) = answer else {
        return Vec::new();
    };
    keys.iter()
        .map(|(key, _)| key.as_str())
        .filter(|key| answer.get(&evidence_key(key)).is_some())
        .collect()
}

/// The answer for `field`, such as `"negative"`.
pub fn value<'a>(answer: &'a Json, field: &str) -> Option<&'a str> {
    answer.get(field)?.as_str()
}

/// The reason the model gave for its answer to `field`.
pub fn reason<'a>(answer: &'a Json, field: &str) -> Option<&'a str> {
    answer.get(&reason_key(field))?.as_str()
}

/// The quotes the model gave as evidence for its answer to `field`.
pub fn quotes<'a>(answer: &'a Json, field: &str) -> Vec<&'a str> {
    let quotes = answer
        .get(&evidence_key(field))
        .and_then(Json::as_array)
        .unwrap_or_default();
    quotes.iter().filter_map(Json::as_str).collect()
}

/// Whether `quote` appears in `text` word for word. An empty quote doesn't.
pub fn is_in_text(text: &str, quote: &str) -> bool {
    !quote.is_empty() && text.contains(quote)
}

/// The quotes, over every field of the answer, that don't appear in `text` word for word.
pub fn quotes_not_found(text: &str, answer: &Json) -> Vec<String> {
    fields(answer)
        .into_iter()
        .flat_map(|field| quotes(answer, field))
        .filter(|quote| !is_in_text(text, quote))
        .map(String::from)
        .collect()
}

fn evidence_key(field: &str) -> String {
    format!("{field}_evidence")
}

fn reason_key(field: &str) -> String {
    format!("{field}_reason")
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusticpie::json::parse;

    const FIELDS: &[Field] = &[
        Field {
            name: "sleep_quality",
            question: "How well did the writer sleep?",
            choices: &["well", "badly"],
        },
        Field {
            name: "would_return",
            question: "Would the writer stay again?",
            choices: &["yes", "no"],
        },
    ];

    #[test]
    fn the_schema_asks_for_evidence_then_reason_then_answer() {
        let schema = schema(FIELDS);
        assert!(schema::check(&schema).is_ok());
        let Some(Json::Object(properties)) = schema.get("properties") else {
            panic!("the schema has no properties");
        };
        let names: Vec<&str> = properties.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(
            names,
            [
                "sleep_quality_evidence",
                "sleep_quality_reason",
                "sleep_quality",
                "would_return_evidence",
                "would_return_reason",
                "would_return",
            ]
        );
    }

    #[test]
    fn the_prompt_lists_each_question_with_its_choices() {
        let prompt = prompt("Read this review.", FIELDS, "Lovely stay.");
        assert!(prompt.starts_with("Read this review.\n\n"));
        assert!(prompt.contains(
            "- sleep_quality: How well did the writer sleep? Choices: well, badly.\n\
             - would_return: Would the writer stay again? Choices: yes, no.\n"
        ));
        assert!(prompt.ends_with("Text: Lovely stay."));
    }

    #[test]
    fn reads_each_field_and_checks_its_quotes() {
        let text =
            "The room was spotless, but I couldn't sleep for the noise, so I won't stay again.";
        let answer = parse(
            r#"{"sleep_quality_evidence":["I couldn't sleep for the noise","could not sleep"],
                "sleep_quality_reason":"The noise kept them up.","sleep_quality":"badly",
                "would_return_evidence":["so I won't stay again",""],
                "would_return_reason":"They won't stay again.","would_return":"no"}"#,
        )
        .unwrap();
        assert_eq!(fields(&answer), ["sleep_quality", "would_return"]);
        assert_eq!(value(&answer, "would_return"), Some("no"));
        assert_eq!(
            reason(&answer, "sleep_quality"),
            Some("The noise kept them up.")
        );
        assert_eq!(
            quotes(&answer, "would_return"),
            ["so I won't stay again", ""]
        );
        assert_eq!(quotes_not_found(text, &answer), ["could not sleep", ""]);
    }

    #[test]
    fn an_answer_without_evidence_has_no_fields() {
        let answer = parse(r#"{"label":"neutral"}"#).unwrap();
        assert!(fields(&answer).is_empty());
        assert!(quotes_not_found("any text", &answer).is_empty());
    }
}

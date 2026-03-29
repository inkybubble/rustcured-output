//! Asks a fake LM Studio, so the tests need no model and no server.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

use rusticpie::json::obj;
use rusticpie::{Client, Json};
use structured::{Error, Structured, field, schema};

#[derive(Debug)]
struct Person {
    name: String,
    age: i64,
}

impl Structured for Person {
    fn schema() -> Json {
        schema::object([("name", schema::string()), ("age", schema::integer())])
    }

    fn from_json(value: &Json) -> Option<Self> {
        Some(Person {
            name: field(value, "name")?,
            age: field(value, "age")?,
        })
    }
}

#[test]
fn asks_for_a_typed_answer() {
    let client = Client::new(&fake_lm_studio(), "test-model");
    let person: Person = structured::ask(&client, "Maria is 41.").unwrap();
    assert_eq!(person.name, "Maria");
    assert_eq!(person.age, 41);
}

#[test]
fn full_answer_has_the_json_reasoning_and_stats() {
    let client = Client::new(&fake_lm_studio(), "test-model");
    let answer = structured::ask_json_full(&client, "Maria is 41.", &Person::schema()).unwrap();
    assert_eq!(answer.json.get("age").and_then(Json::as_i64), Some(41));
    assert_eq!(answer.reasoning.as_deref(), Some("She says she is 41."));
    assert_eq!(answer.stats.answer_tokens, 10);
}

#[test]
fn an_answer_that_is_not_json_is_an_error() {
    let client = Client::new(&fake_lm_studio(), "test-model");
    match structured::ask_json(&client, "Answer in prose.", &Person::schema()) {
        Err(Error::Answer(message)) => assert!(message.starts_with("the answer isn't JSON")),
        other => panic!("expected an answer error, got {other:?}"),
    }
}

#[test]
fn an_answer_that_does_not_fit_the_type_is_an_error() {
    let client = Client::new(&fake_lm_studio(), "test-model");
    match structured::ask::<Person>(&client, "Give the age in words.") {
        Err(Error::Answer(message)) => {
            assert!(message.starts_with("the answer does not fit the type"))
        }
        other => panic!("expected an answer error, got {other:?}"),
    }
}

#[test]
fn bad_schema_stops_the_request_before_sending() {
    // Nothing listens on port 1. A schema that got past the check would fail to connect.
    let client = Client::new("127.0.0.1:1", "test-model");
    let typo = obj([("type", "strng".into())]);
    match structured::ask_json(&client, "Maria is 41.", &typo) {
        Err(Error::Schema(message)) => assert_eq!(message, r#"schema: unknown type "strng""#),
        other => panic!("expected a schema error, got {other:?}"),
    }
}

#[test]
fn errors_from_the_client_come_through() {
    let client = Client::new("127.0.0.1:1", "test-model");
    match structured::ask::<Person>(&client, "Maria is 41.") {
        Err(Error::Request(rusticpie::Error::Network { .. })) => {}
        other => panic!("expected a network error, got {other:?}"),
    }
}

/// Starts a server that answers like LM Studio and returns its address.
fn fake_lm_studio() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let (status, body) = answer(&read_request(&mut stream));
            let reply = format!(
                "HTTP/1.1 {status}\r\nContent-Length: {}\r\n\r\n{body}",
                body.len()
            );
            stream.write_all(reply.as_bytes()).unwrap();
        }
    });
    address
}

/// The status and body LM Studio would send for `request`. The answer is JSON
/// inside a JSON string, hence the \"
fn answer(request: &str) -> (&'static str, &'static str) {
    if !request.contains(r#""response_format":{"type":"json_schema","json_schema":{"name":"answer","schema":{"type":"object""#) {
        ("400 Bad Request", r#"{"error":"no JSON Schema in the request"}"#)
    } else if request.contains("Answer in prose.") {
        (
            "200 OK",
            r#"{"choices":[{"message":{"content":"Maria is 41."}}]}"#,
        )
    } else if request.contains("Give the age in words.") {
        (
            "200 OK",
            r#"{"choices":[{"message":{"content":"{\"name\":\"Maria\",\"age\":\"forty-one\"}"}}]}"#,
        )
    } else if request.starts_with("POST /api/v0/chat/completions ") {
        (
            "200 OK",
            r#"{"choices":[{"message":{"content":"{\"name\":\"Maria\",\"age\":41}",
                                         "reasoning_content":"She says she is 41."}}],
                "usage":{"prompt_tokens":20,"completion_tokens":10},
                "stats":{"time_to_first_token":0.5,"generation_time":0.25}}"#,
        )
    } else {
        (
            "200 OK",
            r#"{"choices":[{"message":{"content":"{\"name\":\"Maria\",\"age\":41}"}}]}"#,
        )
    }
}

/// Reads one request: the headers, then `Content-Length` bytes of body.
fn read_request(stream: &mut TcpStream) -> String {
    let mut data = Vec::new();
    let mut buffer = [0; 4096];
    loop {
        let n = stream.read(&mut buffer).unwrap();
        data.extend_from_slice(&buffer[..n]);
        let text = String::from_utf8_lossy(&data).into_owned();
        let complete = text.split_once("\r\n\r\n").is_some_and(|(head, body)| {
            let length = head
                .lines()
                .find_map(|line| line.strip_prefix("Content-Length: "))
                .and_then(|value| value.parse().ok())
                .unwrap_or(0);
            body.len() >= length
        });
        if complete || n == 0 {
            return text;
        }
    }
}

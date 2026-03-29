# Schemas

A schema describes the JSON you want back. The functions in
`structured::schema` build one, as a `Json` value:

| Function              | Schema it builds                         | Rust type   |
|-----------------------|------------------------------------------|-------------|
| `string()`            | `{"type":"string"}`                      | `String`    |
| `number()`            | `{"type":"number"}`                      | `f64`       |
| `integer()`           | `{"type":"integer"}`                     | `i64`       |
| `boolean()`           | `{"type":"boolean"}`                     | `bool`      |
| `one_of(&["a", "b"])` | a string that must be one of the choices | `String`    |
| `array(item)`         | a list of `item`                         | `Vec<T>`    |
| `object([...])`       | an object with exactly these fields      | your struct |

`object` makes every field required and allows no others. The model fills in
the fields in the order you list them, so a `reason` field placed before the
answer lets the answer build on it. Before each request, `ask` checks the
schema and stops at the first mistake, such as
`schema.properties.tags.items: unknown type "strng"`.

## For your own type

Implement `Structured`: `schema` gives the shape, and `from_json` builds your
type from the answer. Use the same field names in both. A type that implements
`Structured` can be a field of another.

```rust
use rusticpie::{Client, Json};
use structured::{Structured, field, schema};

struct Contact { name: String, role: String, skills: Vec<String> }

impl Structured for Contact {
    fn schema() -> Json {
        schema::object([
            ("name", schema::string()),
            ("role", schema::one_of(&["dev", "design", "sales"])),
            ("skills", schema::array(schema::string())),
        ])
    }
    fn from_json(value: &Json) -> Option<Self> {
        Some(Contact {
            name: field(value, "name")?,
            role: field(value, "role")?,
            skills: field(value, "skills")?,
        })
    }
}

let client = Client::new("localhost:1234", "nvidia/nemotron-3-nano-4b");
let contact: Contact = structured::ask(&client, "Extract the contact: ...")?;
```

## For raw JSON

`ask_json` takes any schema, even one built with `rusticpie::json::obj`, and
returns `Json`:

```rust
let spam = schema::object([("label", schema::one_of(&["spam", "ham"]))]);
let answer = structured::ask_json(&client, "Is this spam? ...", &spam)?;
let label = answer.get("label").and_then(Json::as_str);
```

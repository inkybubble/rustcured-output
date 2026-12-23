# structured-output

Typed answers from a local LLM, in Rust, with no dependencies from crates.io.

You describe the answer as a JSON Schema. LM Studio limits the model's output to
JSON that matches it, and the `structured` crate turns that JSON into your type:

```rust
let recipe: Recipe = structured::ask(&client, "Give me a quick weeknight pasta recipe.")?;
```

The repo has two crates:

- `crates/structured`: the library. The requests go through `rusticpie`, a
  client for LM Studio in `../rusticpie`. `ask` and `ask_json` work with any
  server that offers the OpenAI `/v1/chat/completions` API. `ask_json_full`
  needs LM Studio.
- `crates/label`: a tool that asks a job's questions about each line of a text
  file and saves the answers. It is also a library, used by the explorer in
  `../rustcured-frontend`.

## Requirements

- Rust 1.94 or newer. `rust-toolchain.toml` pins 1.94.0 for rustup.
- `../rusticpie`, the client that sends the requests.
- [LM Studio](https://lmstudio.ai) 0.4 or newer, with a model downloaded.
- LM Studio's `lms` command, so `label` can start the server itself.

## Run

Start LM Studio's server (Developer tab, or `lms server start`). It listens on
`localhost:1234`. The example asks `qwen4-35b-a3b`. [Models](docs/models.md) says
how to get it. For another model, change the name in
`crates/structured/examples/recipe.rs`. Then:

```
cargo run -p structured --example recipe
```

Label a file of texts, one per line, with one of the [jobs](docs/label.md#jobs):

```
cargo run --release -p label -- --job hotel-reviews texts.txt labels.jsonl
```

## Results

`nvidia/nemotron-3-nano-4b`, the default before `qwen4-35b-a3b`, in LM Studio, 8 texts
at a time, on an Apple M5 Max, from before the prompt listed the choices. Each
[example](docs/examples.md) is 100 rows.
[Models](docs/models.md) compares the two models on job postings, and has the
times of `qwen4-35b-a3b` on an M5 Max: 5 to 9 minutes for 100 postings with the
8-bit MLX build.

| Example | Time | Quotes found word for word |
|---|---|---|
| Job postings | 10 min | 77% |
| Hotel reviews | 14 min | 73% |
| Recipes | 13 min | 77% |
| Wine reviews | 12 min | 92% |

Agreement with each dataset's own columns, on rows where the model gave an answer.
Hotel ratings of 4 and 5 count as positive, 3 as mixed, 1 and 2 as negative.
Wine points of 95 and up count as outstanding, 90 to 94 as very good, 85 to 89
as good, and lower as ordinary.

| Field | Compared with | Agrees |
|---|---|---|
| hotel `value` | value rating | 84% |
| hotel `location` | location rating | 70% |
| hotel `sleep_quality` | sleep rating | 67% |
| hotel `rooms` | rooms rating | 60% |
| job `years_required` | `Exp Years` | 58% |
| hotel `cleanliness` | cleanliness rating | 49% |
| job `english_level` | `English Level` | 45% |
| recipe `total_time` | `TotalTime` | 37% |
| wine `quality` | points band | 30% |

### A hotel review

> The location is downtown within walking distance of the Riverwalk, Hemisphere
> Tower, and Alamo Dome. The decor was updated and clean. (…) I was charged twice
> for 1 night's stay (…) I would stay again...

| Field | Answer | Quote | Reviewer's rating |
|---|---|---|---|
| location | positive | "The location is downtown within walking distance of the Riverwalk…" | 5 |
| rooms | positive | "Special attention has been paid to the details of the room…" | 5 |
| cleanliness | positive | "The decor was updated and clean." | 4 |
| value | not mentioned | "I was charged twice for 1 night's stay…" | 3 |
| sleep_quality | badly | "even with all of the lights on the room it was still very dark" | 5 |
| would_return | yes | "I would stay again..." | |
| main_complaint | noise | "I was charged twice for 1 night's stay…" | |

The quotes show the mistakes: a double charge filed as noise, and a dark room
read as poor sleep.

### A job posting

A posting for a Middle/Senior Automation QA Engineer (Java), about 2,000 characters.

| Field | Answer | Quote | Dataset says |
|---|---|---|---|
| seniority | middle | "Middle/Senior Automation QA Engineer" | |
| years_required | 3 to 4 | "3+ year of experience as Automation QA Engineer (Java);" | 3 years |
| english_level | basic | "Good spoken and written English." | pre-intermediate |
| work_mode | hybrid | "Hybrid work model (office and remote)" | |
| role | testing | "Middle/Senior Automation QA Engineer" | QA Automation |
| domain | health | "eHealth domain" | |
| salary_in_text | yes | "Competitive salary rates" | |

Every quote is in the posting word for word. `salary_in_text` is wrong: the
posting gives no figure.

## Docs

- [Reading order](docs/reading-order.md): the code, file by file.
- [Schemas](docs/schemas.md): describe the answer you want.
- [The label tool](docs/label.md): options, jobs, output format, settings.
- [How it works](docs/how-it-works.md): the request, the answer, errors.
- [Examples](docs/examples.md): four public datasets to try `label` on.
- [Models](docs/models.md): the default model, how to load it, how it compares
  with a smaller one, and its speed and quality on an Apple M5 Max.

## Tests

`cargo test` needs no model or server. `structured`'s tests use a fake LM Studio.

## Limits

- Every field of an `object` schema is required.
- The requests have rusticpie's limits: plain HTTP, no streaming, and a token
  cap and a timeout on each answer.

## License

MIT, copyright 2026 inkybubble. See [LICENSE](LICENSE).

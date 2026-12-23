# structured-output: everything in reading order

## README.md

````markdown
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
````

## docs/reading-order.md

````markdown
# Reading order

Read the files in this order. Apart from the `lib.rs` files, which list the
modules, each uses only the standard library, the files before it and
`rusticpie`, the client in `../rusticpie` that sends the requests.
In "Uses", `structured` means the library, steps 3 to 6.

| Step | File                                   | Lines | Uses                                |
|-----:|----------------------------------------|------:|-------------------------------------|
|    1 | `Cargo.toml`                           |     9 |                                     |
|    2 | `crates/structured/Cargo.toml`         |     9 | 1, `rusticpie`                      |
|    3 | `crates/structured/src/error.rs`       |    32 | `rusticpie`                         |
|    4 | `crates/structured/src/schema.rs`      |   195 | `rusticpie`, 3                      |
|    5 | `crates/structured/src/lib.rs`         |    89 | `rusticpie`, 3, 4                   |
|    6 | `crates/structured/src/ask.rs`         |    58 | `rusticpie`, 3 to 5                 |
|    7 | `crates/structured/examples/recipe.rs` |    49 | `rusticpie`, `structured`           |
|    8 | `crates/structured/tests/ask.rs`       |   156 | `rusticpie`, `structured`           |
|    9 | `crates/label/Cargo.toml`              |    10 | 1                                   |
|   10 | `crates/label/src/lib.rs`              |    18 |                                     |
|   11 | `crates/label/src/text.rs`             |   116 |                                     |
|   12 | `crates/label/src/answer.rs`           |   192 | `rusticpie`, `structured`           |
|   13 | `crates/label/src/output.rs`           |   274 | `rusticpie`, `structured`, 12       |
|   14 | `crates/label/src/job.rs`              |   405 | `structured`, 12                    |
|   15 | `crates/label/src/progress.rs`         |   189 | `rusticpie`, `structured`, 13       |
|   16 | `crates/label/src/run.rs`              |   386 | `rusticpie`, `structured`, 11 to 15 |
|   17 | `crates/label/src/main.rs`             |   461 | 12 to 16                            |

About 2,650 lines, about 740 of them tests. For a quick tour, read `recipe.rs`
(step 7), then `ask_json` in `ask.rs` (step 6), then the `Structured` trait in
`lib.rs` (step 5).

Many files end with their tests. Run one file's tests with
`cargo test -p <crate> <file>`, such as `cargo test -p label output`.

## The library

1. `Cargo.toml` makes a workspace of every folder in `crates/`. The members
   share the version, edition and minimum Rust version.
2. `crates/structured/Cargo.toml` names the library and its one dependency,
   `rusticpie`, by its path.
3. `error.rs`: the `Error` enum: a failed request, a schema mistake or an
   answer that doesn't fit.
4. `schema.rs`: functions that build schemas, then `check`, which walks a
   schema and returns the first mistake with its path.
5. `lib.rs`: the `Structured` trait (`schema` and `from_json`), `field`, and the
   trait's impls for `String`, `f64`, `i64`, `bool` and `Vec<T>`.
6. `ask.rs`: `ask` calls `ask_json`, which adds the schema to the request as
   `response_format` and parses the answer. Then `ask_json_full`.
7. `examples/recipe.rs`: a complete program. Copy it to start your own type.
8. `tests/ask.rs`: the library's tests, then the fake LM Studio they run
   against.

## The label tool

`crates/label` is a library (`lib.rs`) and a small program (`main.rs`) that
uses it.

9. `crates/label/Cargo.toml` uses `rusticpie` and `structured` by their paths.
10. `lib.rs` lists the modules in reading order.
11. `text.rs`: `clean` decodes HTML entities and trims a text.
12. `answer.rs`: `Field`, the answer's `schema` and `prompt`, readers for one
    answer, and the quote check.
13. `output.rs`: `Line`, one line of the output file. `read` reads a file, and
    `latest_by_text` picks the line that counts for each text.
14. `job.rs`: the settings and the four jobs. Add a job or a field here.
15. `progress.rs`: `Progress`, a run's counts, time and speeds.
16. `run.rs`: `ready_client` gets LM Studio ready. `label` keeps a batch of
    texts asked about at a time, one thread per text, and saves each line as
    it arrives.
17. `main.rs`: reads the command line, including `--only` lists, and prints
    the progress.
````

## docs/schemas.md

````markdown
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

let client = Client::new("localhost:1234", "qwen4-35b-a3b");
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
````

## docs/label.md

````markdown
# The label tool

`label` asks a job's questions about each line of a text file. It trims each
line, skips blank ones, and decodes HTML entities such as `&#039;`. Each time
it asks about a text, it adds one JSON line to the output file.

```
cargo run --release -p label -- --job NAME <texts.txt> <labels.jsonl> [--batch N] [--only LIST] [--start-over]
```

| Option         | Meaning                                                                 | Default    |
|----------------|-------------------------------------------------------------------------|------------|
| `--job NAME`   | the job whose questions to ask                                          | required   |
| `--batch N`    | how many texts to ask about at the same time                            | 4          |
| `--only LIST`  | label only these texts, such as `3,7,10-12`. Blank lines aren't counted | every text |
| `--start-over` | delete the output file first                                            | off        |

## Jobs

A job is a name, a task such as "Read this hotel review, then answer each
question about it.", and fields: questions with fixed choices. The model gets
each question with its choices. The jobs are in `crates/label/src/job.rs`.
[Examples](examples.md) has a dataset for each.

### hotel-reviews

| Field            | Question                                                                        | Choices                                                                  |
|------------------|---------------------------------------------------------------------------------|--------------------------------------------------------------------------|
| `cleanliness`    | How does the review describe the cleanliness of the room and the hotel?         | positive, mixed, negative, not mentioned                                 |
| `rooms`          | How does the review describe the room itself: its size, comfort and furnishing? | positive, mixed, negative, not mentioned                                 |
| `location`       | How does the review describe the hotel's location?                              | positive, mixed, negative, not mentioned                                 |
| `value`          | Does the writer think the stay was worth its price?                             | good value, fair, poor value, not mentioned                              |
| `sleep_quality`  | How well did the writer sleep, counting noise and the bed?                      | well, mixed, badly, not mentioned                                        |
| `service`        | How does the review describe the staff and the service?                         | positive, mixed, negative, not mentioned                                 |
| `trip_type`      | What kind of trip was it?                                                       | business, family, couple, friends, solo, unclear                         |
| `would_return`   | Would the writer stay here again or recommend the hotel?                        | yes, no, unclear                                                         |
| `main_complaint` | What is the writer's main complaint, if any?                                    | none, noise, cleanliness, staff, price, room, location, amenities, other |

### job-postings

| Field            | Question                                               | Choices                                                                                                     |
|------------------|--------------------------------------------------------|-------------------------------------------------------------------------------------------------------------|
| `seniority`      | What level is the role?                                | intern or junior, middle, senior, lead or principal, not stated                                             |
| `years_required` | How many years of experience does the posting ask for? | none, 1 to 2, 3 to 4, 5 or more, not stated                                                                 |
| `english_level`  | What level of English does the posting ask for?        | basic, intermediate, upper-intermediate, fluent, not stated                                                 |
| `work_mode`      | Where is the work done?                                | remote, hybrid, office, not stated                                                                          |
| `employment`     | What kind of employment is it?                         | full-time, part-time, contract or freelance, not stated                                                     |
| `role`           | What is the main kind of work?                         | frontend, backend, full-stack, mobile, data or machine learning, devops, testing, design, management, other |
| `salary_in_text` | Does the posting state a salary or pay range?          | yes, no                                                                                                     |
| `domain`         | What business area is the company in?                  | finance or crypto, e-commerce, games, health, education, outsourcing, other, not stated                     |
| `relocation`     | Does the posting offer help with relocation?           | offered, not offered, not mentioned                                                                         |

### recipes

| Field               | Question                                                        | Choices                                                                           |
|---------------------|-----------------------------------------------------------------|-----------------------------------------------------------------------------------|
| `course`            | What kind of dish is it?                                        | breakfast, main, side, dessert, snack, drink, sauce or condiment, bread or baking |
| `diet`              | Is the dish vegan, vegetarian, or does it contain meat or fish? | vegan, vegetarian, meat or fish                                                   |
| `cooking_method`    | What is the main way it is cooked?                              | bake, stovetop, grill, slow cook, fry, no cooking, other                          |
| `total_time`        | About how long does it take in all?                             | under 30 minutes, 30 to 60 minutes, over an hour                                  |
| `difficulty`        | How hard is it for a home cook?                                 | easy, medium, hard                                                                |
| `special_equipment` | Does it need equipment beyond basic pots, pans and an oven?     | yes, no                                                                           |
| `contains_nuts`     | Does it contain nuts?                                           | yes, no                                                                           |
| `contains_dairy`    | Does it contain dairy?                                          | yes, no                                                                           |
| `contains_gluten`   | Does it contain gluten?                                         | yes, no, unclear                                                                  |
| `make_ahead`        | Does the recipe say it can be made ahead or stored?             | yes, no                                                                           |

### wine-reviews

| Field          | Question                                      | Choices                                                                             |
|----------------|-----------------------------------------------|-------------------------------------------------------------------------------------|
| `color`        | What kind of wine is it?                      | red, white, rosé, sparkling, dessert or fortified                                   |
| `quality`      | How highly does the reviewer rate it?         | outstanding, very good, good, ordinary                                              |
| `body`         | How full-bodied is it?                        | light, medium, full, not mentioned                                                  |
| `sweetness`    | How sweet is it?                              | dry, off-dry, sweet, not mentioned                                                  |
| `acidity`      | How is its acidity described?                 | low, moderate, high, not mentioned                                                  |
| `tannins`      | How are its tannins described?                | soft, firm, not mentioned                                                           |
| `oak`          | How much oak does the reviewer notice?        | prominent, subtle, not mentioned                                                    |
| `fruit`        | What fruit flavors lead?                      | red fruit, black fruit, citrus, stone or tropical fruit, dried fruit, not mentioned |
| `drink_window` | When should it be drunk?                      | now, now or later, later, not mentioned                                             |
| `value`        | Does the reviewer comment on value for money? | good value, fair, poor value, not mentioned                                         |

To ask more, add a `Field` to a job and run with `--start-over`. To label a new
kind of text, add a `Job` and list it in `JOBS`. Name it after its table file,
such as `hotel-reviews` for `hotel-reviews.csv`: the explorer picks jobs that way.

## The output file

```
{"text":"...","answer":{"cleanliness_evidence":["..."],"cleanliness_reason":"...","cleanliness":"mixed",...},"error":null,"quotes_not_found":[],"reasoning":"...","stats":{...},"spent_seconds":12.5}
```

| Key                | What it holds                                                                                                                        |
|--------------------|--------------------------------------------------------------------------------------------------------------------------------------|
| `text`             | the text, cleaned                                                                                                                    |
| `answer`           | for each field `f`, in order: `f_evidence` (quotes), `f_reason` (one sentence) and `f` (one of the choices). `null` on a failed line |
| `error`            | why the answer failed, or `null`. A text's answer is its last line without an error                                                  |
| `quotes_not_found` | the quotes that aren't in the text word for word                                                                                     |
| `reasoning`        | what the model thought before answering, or `null`                                                                                   |
| `stats`            | the answer's token counts and timings (rusticpie's `Stats`), or `null` on a failed line                                              |
| `spent_seconds`    | time spent labeling this file, over every run, when the line was saved                                                               |

## A run

1. If nothing listens on `HOST` (`localhost:1234`), `label` runs
   `lms server start` and waits up to 10 seconds.
2. If `MODEL` (`qwen4-35b-a3b`) isn't loaded, `label` loads it with its full
   context, room for a whole batch of answers at the same time, and its MTP
   draft head if it has one. [Models](models.md) says more.
3. `label` asks about each text once, skipping those already answered in the
   output file. It asks about a batch of texts at the same time, and as soon as
   one answer arrives, it saves it and asks about the next text.

An answer cut off at `MAX_TOKENS` (4,096 tokens, counting reasoning), or that
isn't JSON, is saved as a failed line. The next run asks about it again. Other
errors, such as no reply within `TIMEOUT` (10 minutes), stop the run: `label`
asks about no more texts, saves the answers already on their way, and stops.
To continue after a stop, run the same command again.
`label` refuses an output file whose answers have other fields than the job's.

`HOST`, `MODEL`, `BATCH`, `MAX_TOKENS` and `TIMEOUT` are constants in `job.rs`.
Set `LM_API_TOKEN` if LM Studio requires authentication. Other programs can
run a job with `label::run::ready_client` and `label::run::label`.
````

## docs/how-it-works.md

````markdown
# How it works

## The request

`ask_json` checks the schema, then sends it as `response_format` with
rusticpie's `Client::chat`, to `/v1/chat/completions`. LM Studio limits the
model's output to JSON that matches it:

```json
{"model": "qwen4-35b-a3b", "messages": [{"role": "user", "content": "..."}],
 "response_format": {"type": "json_schema", "json_schema": {"name": "answer", "schema": {}}},
 "max_tokens": 4096}
```

## The answer

The model writes the answer as JSON text. `ask_json` parses it into a `Json`
value, and `ask` passes that to your type's `from_json`.

`ask_json_full` sends the same request with `Client::chat_full`, to LM Studio's
own `/api/v0/chat/completions`. It returns a `FullAnswer`: the `json`, the
model's `reasoning`, if any, and rusticpie's `Stats`, the token counts and
timings. The client's settings, such as `max_tokens` and `timeout`, are in
rusticpie's README.

## Errors

| `Error` variant | Meaning                                                                                          |
|-----------------|--------------------------------------------------------------------------------------------------|
| `Request`       | rusticpie's error: the server is down, stuck or replied with an error, or the answer was cut off |
| `Schema`        | `schema::check` found a mistake in the schema                                                    |
| `Answer`        | the answer isn't JSON, or doesn't fit the type                                                   |
````

## docs/examples.md

````markdown
# Examples

Four public datasets from Hugging Face, one per job, to try `label` on. Each has
a long free-text column for the model to read, and columns that people filled
in, to compare its answers with.

| Job             | Dataset                                                                                                                                        | License                                                                                         | On Hugging Face since |
|-----------------|------------------------------------------------------------------------------------------------------------------------------------------------|-------------------------------------------------------------------------------------------------|-----------------------|
| `hotel-reviews` | [`jniimi/tripadvisor-review-rating`](https://huggingface.co/datasets/jniimi/tripadvisor-review-rating)                                         | Apache-2.0                                                                                      | 2024-04-24            |
| `job-postings`  | [`lang-uk/recruitment-dataset-job-descriptions-english`](https://huggingface.co/datasets/lang-uk/recruitment-dataset-job-descriptions-english) | MIT                                                                                             | 2024-03-30            |
| `recipes`       | [`AkashPS11/recipes_data_food.com`](https://huggingface.co/datasets/AkashPS11/recipes_data_food.com)                                           | MIT                                                                                             | 2024-03-29            |
| `wine-reviews`  | [`spawn99/wine-reviews`](https://huggingface.co/datasets/spawn99/wine-reviews)                                                                 | none given. It copies Kaggle data under CC BY-NC-SA 4.0, so use it for non-commercial work only | 2025-02-12            |

The example tables, and the labels `label` saves for them, stay on your machine
and are never committed, to this repo or any other. Some of the datasets hold
user IDs or the names of authors and critics.

## What to compare

The model reads one column. Comparing its answers with the columns people
filled in shows where it goes wrong, with no labeling by hand.

- **hotel-reviews**: guests' reviews from Tripadvisor. The model reads `text`,
  the review body. Compare the 1-to-5 ratings `cleanliness`, `value`,
  `location`, `rooms` and `sleep_quality` with the fields of the same name, and
  `overall` with `would_return`.
- **job-postings**: postings from Djinni, a Ukrainian job board for tech jobs.
  The model reads `Long Description`. Compare `Exp Years` with
  `years_required`, `English Level` with `english_level`, and
  `Primary Keyword` with `role`.
- **recipes**: recipes from Food.com. The model reads `recipe_text`, which
  `make_table.py` builds from the name, description, ingredients and steps.
  Compare `RecipeCategory` and `Keywords` with `course` and `diet`, and
  `TotalTime` with `total_time`.
- **wine-reviews**: critics' tasting notes from Wine Enthusiast magazine. The
  model reads `description`. Compare `points` with `quality`, `points` and
  `price` with `value`, and `variety` with `color`.

A column and a field rarely ask exactly the same question, so agreement is a
rough check.

## Where the tables live

In `../data/rustcured-data`, next to this repo, on your machine. For each
example, `make_table.py` builds a table of 100 rows from the downloaded
dataset, and a texts file with one text per line for `label`:

```
cargo run --release -p label -- --job hotel-reviews hotel-reviews.texts.txt hotel-reviews.labels.jsonl
```
````

## docs/models.md

````markdown
# Models

`label` and the recipe example ask `qwen4-35b-a3b` by default: Qwen4-35B-A3B,
a mixture of experts that uses about 3B of its weights for each token. Before
it, the default was `nvidia/nemotron-3-nano-4b`. This page compares the two on
the job-postings [example](examples.md), then the default with its MLX builds on
an Apple M5 Max.

## Loading the default

Download `unsloth/Qwen4-35B-A3B-GGUF` in LM Studio, quantization `UD-Q4_K_S`
(34 GB). The file has the model's MTP draft head: it guesses the next tokens
and the model checks them, so answers come faster and are just as good.

If the model isn't loaded, `label` loads it with MTP, its full context of
1,048,576 tokens, and room for a batch of answers at a time. That takes about
69 GB of memory. A model without a draft head, such as
`nvidia/nemotron-3-nano-4b`, is loaded without MTP.

`label` uses a model that is already loaded as it is. To load it ahead of time
the way `label` does:

```
lms load qwen4-35b-a3b --speculative-draft-mtp -c 1048576 --parallel 4
```

`--parallel` should match `label`'s `--batch`.

## Speed and quality

100 English postings from the job-postings example, on an ASUS Ascent GX10
(NVIDIA GB10, 128 GB), 4 texts at a time, with the same questions. In the
first three runs, each model was loaded by hand with its full context, the one
with MTP drafting 2 tokens at a time, and `label` waited for all 4 answers
before asking about the next 4. In the last, `label` loaded the model itself,
with its full context and LM Studio's default of 3 draft tokens, and asked
about the next text as soon as an answer arrived.

|                                                | `nemotron-3-nano-4b` | `qwen4-35b-a3b` | `qwen4-35b-a3b`, MTP | MTP, loaded by `label` |
|------------------------------------------------|----------------------|-----------------|----------------------|------------------------|
| Time                                           | 11.2 min             | 17.2 min        | 13.3 min             | 12.3 min               |
| Time per answer                                | 23 s                 | 36 s            | 28 s                 | 29 s                   |
| Tokens per answer, median                      | 992                  | 1,115           | 1,107                | 1,108                  |
| Tokens per second, each answer                 | 45                   | 32              | 41                   | 40                     |
| Failed answers                                 | 0                    | 0               | 0                    | 0                      |
| Quotes not in the posting word for word        | 17%                  | 0.3%            | 0.1%                 | 0.1%                   |
| `years_required` agrees with `Exp Years`       | 61%                  | 64%             | 68%                  | 66%                    |
| `english_level` agrees with `English Level`    | 55%                  | 54%             | 58%                  | 55%                    |

Asking about the next text as soon as an answer arrives saved about 5%: the
same run with the wait for all 4 took 12.9 min. Not more, because each answer
is written a little slower when 4 are always being written. The run with the
wait also had LM Studio's default context of 8,192 tokens. The context changes
the memory, 35 GB instead of 69 GB, but not the speed.

Asked about one text at a time, Qwen4 writes 54 tokens a second, and about 80
with MTP. Writing is limited by how fast the machine reads the weights from
memory: 273 GB/s on the GB10, 614 GB/s on an Apple M5 Max with the 40-core GPU.

## On an Apple M5 Max

The same model in MLX format, on a MacBook with an M5 Max and 128 GB, against
the last run above. All five runs read the same 100 postings, 4 at a time, with
the full context and the same questions.

LM Studio has two engines that run these builds: oMLX (Apple M5+) 0.12.0, and
Splash 1.9.3. Splash also uses a small draft model,
`RadixArk/Qwen4-35B-A3B-Dflash2`, which does the job of the MTP draft head. The
MLX builds have no MTP draft head, so oMLX writes without one.

|                                             | GB10, GGUF with MTP | oMLX, 4-bit | oMLX, 8-bit | Splash, 4-bit | Splash, 8-bit |
|---------------------------------------------|---------------------|-------------|-------------|---------------|---------------|
| Time                                        | 12.3 min            | 7.4 min     | 9.4 min     | 3.6 min       | 5.0 min       |
| Time per answer                             | 29 s                | 18 s        | 22 s        | 9 s           | 12 s          |
| Tokens per answer, median                   | 1,108               | 1,054       | 1,020       | 1,154         | 1,154         |
| Tokens per second, each answer              | 40                  | 63          | 47          | 137           | 104           |
| Failed answers                              | 0                   | 0           | 0           | 0             | 0             |
| Quotes not in the posting word for word     | 0.1%                | 2.5%        | 1.5%        | 1.7%          | 1.3%          |
| `years_required` agrees with `Exp Years`    | 66%                 | 54%         | 62%         | 65%           | 57%           |
| `english_level` agrees with `English Level` | 55%                 | 47%         | 56%         | 54%           | 59%           |
| Right, of 64 disputed answers               | 38                  | 27          | 39          | 31            | 38            |

- oMLX takes 40% less time than the GB10 with the 4-bit build, and 23% less
  with the 8-bit one. Splash takes about half as long as oMLX.
- The 8-bit build answers as well as the GB10 run. The 4-bit build seems to
  answer a little worse.
- Most of the quotes that don't match differ only in case, spaces or
  punctuation.

The disputed answers are up to 8 per field where the five runs didn't all give
the same answer. The right answer was decided from the posting alone, without
seeing what any run had answered. They are the hard cases, so the scores say
which run did better, not how often a run is right.

The example's 100 postings can differ between machines. These runs read the
GB10's. The Mac's own copy of the example has 100 other postings, which are the
ones behind the [README](../README.md)'s results. On those, the four Mac runs
took 7.1, 9.4, 3.5 and 5.0 minutes, in the order of the table.

### Loading the MLX builds

Download `qwen/qwen4-35b-a3b` in LM Studio, with its draft model, and set `MODEL`
in `crates/label/src/job.rs` to `"qwen/qwen4-35b-a3b"`. `label` then loads it by
itself. To load it ahead of time:

```
lms load qwen/qwen4-35b-a3b -c 1048576 --parallel 4
```

- LM Studio runs it on Splash, even when oMLX is the engine selected for MLX
  models. It loads the build selected in LM Studio, 4-bit or 8-bit.
- `label` can't use oMLX yet. oMLX runs the build when LM Studio's Python SDK
  loads it by its folder, `lmstudio-community/Qwen4-35B-A3B-MLX-8bit`, but then
  LM Studio's model list doesn't show it as loaded, and `label` stops. The runs
  above used a copy of `label` without that check.

## Listing the choices in the prompt

The prompt lists the choices after each question. The runs above are from before
it did. The choices were only in the schema, which limits what the model can
write, so the model couldn't know them before it answered. It showed most in
`role`: for a manual QA job, the reason said the work is testing, and the answer
was "other".

The same 100 postings on the M5 Max, without the choices in the prompt and with
them:

|                                                          | oMLX, 4-bit | with choices | Splash, 4-bit | with choices | Splash, 8-bit | with choices |
|----------------------------------------------------------|-------------|--------------|---------------|--------------|---------------|--------------|
| Right, of the disputed answers                           | 27 of 64    | 54 of 64     | 31 of 64      | 52 of 63     | 38 of 64      | 55 of 62     |
| `role` fits `Primary Keyword`, where one choice is clear | 46 of 77    | 71 of 77     | 43 of 77      | 70 of 76     | 53 of 77      | 71 of 76     |
| `years_required` agrees with `Exp Years`                 | 54%         | 73%          | 65%           | 71%          | 57%           | 70%          |
| `english_level` agrees with `English Level`              | 47%         | 50%          | 54%           | 48%          | 59%           | 50%          |
| Failed answers                                           | 0           | 0            | 0             | 1            | 0             | 1            |
| Time                                                     | 7.4 min     | 9.1 min      | 3.6 min       | 4.5 min      | 5.0 min       | 5.3 min      |

- It helps more than a larger build or another engine does.
- It takes longer, by about a quarter with the 4-bit build and 6% with the 8-bit
  one, because the model reasons more. The two failed answers were cut off at
  `MAX_TOKENS`. The next run asks about them again.
- `seniority` doesn't improve. The 4-bit build still works out a level from the
  years asked for.
- The disputed answers were picked where the runs without the choices disagreed,
  which favors the runs with them. The other rows don't have that problem.

The last run is `label` as it is now, loading the model by itself.

## Which answers are right

Nemotron and Qwen4, both on the GB10, often disagree. For each field, 5 postings
where they disagree were checked against the posting, without knowing which
model gave which answer. Of those 45, Qwen4 (without MTP) was right in 27,
Nemotron in 11, both in 3 and neither in 4.

| Field                      | Models agree | Right more often | Why                                                                                     |
|----------------------------|--------------|------------------|-----------------------------------------------------------------------------------------|
| `relocation`               | 11 of 100    | Qwen4            | Nemotron answers "not offered" when the posting says nothing. Right on 12, Qwen4 on 99 |
| `salary_in_text`           | 77           | Qwen4            | Nemotron counts "competitive salary" as a salary                                        |
| `employment`, `work_mode`  | 64, 73       | Qwen4            | Nemotron guesses when the posting says nothing                                          |
| `english_level`            | 80           | Qwen4            |                                                                                         |
| `role`, `domain`           | 42, 32       | Qwen4            | Nemotron picks unlikely choices                                                         |
| `seniority`                | 60           | Nemotron         | Qwen4 works out "middle" from the years asked for                                       |
| `years_required`           | 80           | Nemotron         | Qwen4 reads "2+ years" as 3 to 4                                                        |

## Two runs, different answers

The model samples its answers, so two runs differ on some postings. Qwen4 with
and without MTP gave different answers for `domain` on 21 of 100 postings,
`seniority` 15, `role` 15, `years_required` 13, `work_mode` 11,
`english_level` 8, `employment` 7, `salary_in_text` 1 and `relocation` 0. The
fields that change most are the least certain. It shows in the agreement with
the dataset too: over three runs with MTP, `years_required` agrees with
`Exp Years` on 57% to 68%.
````

## Cargo.toml

````toml
[workspace]
resolver = "3"
members = ["crates/*"]

[workspace.package]
version = "0.1.0"
edition = "2024"
rust-version = "1.94"
license = "MIT"
````

## crates/structured/Cargo.toml

````toml
[package]
name = "structured"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
license.workspace = true

[dependencies]
rusticpie = { path = "../../../rusticpie" }
````

## crates/structured/src/error.rs

````rust
//! The error type for everything in this crate.

use std::fmt;

#[derive(Debug)]
pub enum Error {
    /// Asking failed: the server is down, stuck or replied with an error, or
    /// the answer was cut off. The `rusticpie::Error` says which.
    Request(rusticpie::Error),
    /// The schema has a mistake. The message says where.
    Schema(String),
    /// The answer isn't JSON, or doesn't fit the type.
    Answer(String),
}

/// Lets `?` turn the client's errors into this one.
impl From<rusticpie::Error> for Error {
    fn from(error: rusticpie::Error) -> Self {
        Error::Request(error)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Error::Request(error) => write!(f, "{error}"),
            Error::Schema(message) | Error::Answer(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for Error {}
````

## crates/structured/src/schema.rs

````rust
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
````

## crates/structured/src/lib.rs

````rust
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
````

## crates/structured/src/ask.rs

````rust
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
````

## crates/structured/examples/recipe.rs

````rust
//! Asks a local model for a recipe and reads the answer into a Rust struct.
//!
//!     cargo run -p structured --example recipe

use rusticpie::{Client, Json};
use structured::{Error, Structured, field, schema};

struct Recipe {
    name: String,
    minutes: i64,
    vegetarian: bool,
    ingredients: Vec<String>,
}

impl Structured for Recipe {
    fn schema() -> Json {
        schema::object([
            ("name", schema::string()),
            ("minutes", schema::integer()),
            ("vegetarian", schema::boolean()),
            ("ingredients", schema::array(schema::string())),
        ])
    }

    fn from_json(value: &Json) -> Option<Self> {
        Some(Recipe {
            name: field(value, "name")?,
            minutes: field(value, "minutes")?,
            vegetarian: field(value, "vegetarian")?,
            ingredients: field(value, "ingredients")?,
        })
    }
}

fn main() -> Result<(), Error> {
    let client = Client::new("localhost:1234", "qwen4-35b-a3b");
    let recipe: Recipe = structured::ask(&client, "Give me a quick weeknight pasta recipe.")?;

    let vegetarian = if recipe.vegetarian {
        ", vegetarian"
    } else {
        ""
    };
    println!("{} ({} min{vegetarian})", recipe.name, recipe.minutes);
    for ingredient in &recipe.ingredients {
        println!("- {ingredient}");
    }
    Ok(())
}
````

## crates/structured/tests/ask.rs

````rust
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
````

## crates/label/Cargo.toml

````toml
[package]
name = "label"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
license.workspace = true

[dependencies]
rusticpie = { path = "../../../rusticpie" }
structured = { path = "../structured" }
````

## crates/label/src/lib.rs

````rust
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
````

## crates/label/src/text.rs

````rust
//! Cleans a text before the model reads it.
//!
//! Texts copied from web pages often hold HTML entities, such as `&#039;` for
//! an apostrophe in "I&#039;ve been". The model and the person reading the
//! answers both read them badly, so `clean` turns them back into characters.

/// The text with its HTML entities decoded and the spaces at both ends removed.
///
/// Decodes numeric entities, such as `&#39;` and `&#x27;`, and the named ones
/// `&amp;`, `&quot;`, `&apos;`, `&lt;`, `&gt;` and `&nbsp;`. Anything else
/// that starts with `&`, such as a lone `&` or `&unknown;`, stays as it is.
/// Each entity is decoded once, so `&amp;lt;` becomes `&lt;`, not `<`.
pub fn clean(text: &str) -> String {
    let mut cleaned = String::new();
    let mut rest = text;
    while let Some(start) = rest.find('&') {
        cleaned.push_str(&rest[..start]);
        let from_ampersand = &rest[start..];
        match entity(from_ampersand) {
            Some((character, length)) => {
                cleaned.push(character);
                rest = &from_ampersand[length..];
            }
            None => {
                // Not an entity: keep the `&` and look for the next one after it.
                cleaned.push('&');
                rest = &from_ampersand[1..];
            }
        }
    }
    cleaned.push_str(rest);
    // Trimming last also removes a `&nbsp;` at either end.
    cleaned.trim().to_string()
}

/// The character that the entity at the start of `text` stands for, and the
/// entity's length in bytes. `None` if `text` doesn't start with an entity.
/// `text` starts with `&`.
fn entity(text: &str) -> Option<(char, usize)> {
    let end = text.find(';')?;
    let name = &text[1..end];
    let character = match name {
        "amp" => '&',
        "quot" => '"',
        "apos" => '\'',
        "lt" => '<',
        "gt" => '>',
        "nbsp" => '\u{a0}',
        _ => numeric(name)?,
    };
    Some((character, end + 1))
}

/// The character of a numeric entity, from its name without the `&` and `;`:
/// `#39` in decimal or `#x27` in hex. `None` if the number isn't a character.
fn numeric(name: &str) -> Option<char> {
    let number = name.strip_prefix('#')?;
    let (digits, radix) = match number.strip_prefix(['x', 'X']) {
        Some(hex) => (hex, 16),
        None => (number, 10),
    };
    // from_str_radix would also accept a leading `+`, which an entity can't have.
    if digits.is_empty() || !digits.chars().all(|c| c.is_digit(radix)) {
        return None;
    }
    let code = u32::from_str_radix(digits, radix).ok()?;
    char::from_u32(code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_numeric_entities() {
        assert_eq!(clean("I&#039;ve been"), "I've been");
        assert_eq!(clean("I&#39;ve been"), "I've been");
        assert_eq!(clean("I&#x27;ve been"), "I've been");
        assert_eq!(clean("I&#X27;ve been"), "I've been");
        assert_eq!(clean("caf&#233; &#x2192; done"), "café → done");
    }

    #[test]
    fn decodes_named_entities() {
        assert_eq!(
            clean("&quot;A&quot; &amp; &apos;B&apos; &lt;3 &gt;"),
            "\"A\" & 'B' <3 >"
        );
        assert_eq!(clean("5&nbsp;stars"), "5\u{a0}stars");
    }

    #[test]
    fn keeps_what_isnt_an_entity() {
        assert_eq!(clean("AT&T"), "AT&T");
        assert_eq!(clean("salt & pepper; mostly"), "salt & pepper; mostly");
        assert_eq!(clean("&unknown; and &;"), "&unknown; and &;");
        assert_eq!(clean("a lone & at the end &"), "a lone & at the end &");
        // A number that isn't a character, an empty number and a signed one.
        assert_eq!(
            clean("&#55296; &#x110000; &#; &#x; &#+39;"),
            "&#55296; &#x110000; &#; &#x; &#+39;"
        );
    }

    #[test]
    fn decodes_each_entity_once() {
        assert_eq!(clean("&amp;lt;"), "&lt;");
        assert_eq!(clean("&&amp;"), "&&");
    }

    #[test]
    fn trims_both_ends() {
        assert_eq!(clean("  It worked.  "), "It worked.");
        assert_eq!(clean("&nbsp;It worked.&nbsp;"), "It worked.");
    }
}
````

## crates/label/src/answer.rs

````rust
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
````

## crates/label/src/output.rs

````rust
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
````

## crates/label/src/job.rs

````rust
//! The labeling jobs, and the settings they share.
//!
//! The settings say which server and model to use, and the limits on each
//! answer. A job says what the model reads and the questions it answers about
//! each text. To label your own kind of text, add a `Job` to `JOBS`.

use std::time::Duration;

use crate::answer::Field;

/// Where LM Studio listens.
pub const HOST: &str = "localhost:1234";

/// The model to use, by its name in LM Studio.
pub const MODEL: &str = "qwen4-35b-a3b";

/// How many texts to ask about at the same time, unless the caller picks another number.
pub const BATCH: usize = 4;

/// The most tokens one answer may use, counting the model's hidden reasoning.
/// Answers about job postings take about 1,300 at the median. About 1 in 100
/// runs past the limit and is cut off.
pub const MAX_TOKENS: usize = 4096;

/// How long to wait for one answer before deciding the server is stuck.
pub const TIMEOUT: Duration = Duration::from_secs(600);

/// One labeling job: what the model reads and the questions it answers.
pub struct Job {
    /// The job's name, such as "hotel-reviews". The explorer picks the job
    /// whose name matches the table's file name.
    pub name: &'static str,
    /// The instruction placed before the questions.
    pub task: &'static str,
    /// The questions to ask about each text, one field each.
    pub fields: &'static [Field],
}

/// Every job, so a program can pick one by name.
pub const JOBS: &[Job] = &[HOTEL_REVIEWS, JOB_POSTINGS, RECIPES, WINE_REVIEWS];

/// The job called `name`.
pub fn find(name: &str) -> Option<&'static Job> {
    JOBS.iter().find(|job| job.name == name)
}

/// Guests' reviews of hotels, such as the reviews on Tripadvisor.
pub const HOTEL_REVIEWS: Job = Job {
    name: "hotel-reviews",
    task: "Read this hotel review, then answer each question about it.",
    fields: &[
        Field {
            name: "cleanliness",
            question: "How does the review describe the cleanliness of the room and the hotel?",
            choices: &["positive", "mixed", "negative", "not mentioned"],
        },
        Field {
            name: "rooms",
            question: "How does the review describe the room itself: its size, comfort and furnishing?",
            choices: &["positive", "mixed", "negative", "not mentioned"],
        },
        Field {
            name: "location",
            question: "How does the review describe the hotel's location?",
            choices: &["positive", "mixed", "negative", "not mentioned"],
        },
        Field {
            name: "value",
            question: "Does the writer think the stay was worth its price?",
            choices: &["good value", "fair", "poor value", "not mentioned"],
        },
        Field {
            name: "sleep_quality",
            question: "How well did the writer sleep, counting noise and the bed?",
            choices: &["well", "mixed", "badly", "not mentioned"],
        },
        Field {
            name: "service",
            question: "How does the review describe the staff and the service?",
            choices: &["positive", "mixed", "negative", "not mentioned"],
        },
        Field {
            name: "trip_type",
            question: "What kind of trip was it?",
            choices: &["business", "family", "couple", "friends", "solo", "unclear"],
        },
        Field {
            name: "would_return",
            question: "Would the writer stay here again or recommend the hotel?",
            choices: &["yes", "no", "unclear"],
        },
        Field {
            name: "main_complaint",
            question: "What is the writer's main complaint, if any?",
            choices: &[
                "none",
                "noise",
                "cleanliness",
                "staff",
                "price",
                "room",
                "location",
                "amenities",
                "other",
            ],
        },
    ],
};

/// Job postings for tech jobs, such as the ones on a job board.
pub const JOB_POSTINGS: Job = Job {
    name: "job-postings",
    task: "Read this job posting, then answer each question about it.",
    fields: &[
        Field {
            name: "seniority",
            question: "What level is the role?",
            choices: &[
                "intern or junior",
                "middle",
                "senior",
                "lead or principal",
                "not stated",
            ],
        },
        Field {
            name: "years_required",
            question: "How many years of experience does the posting ask for?",
            choices: &["none", "1 to 2", "3 to 4", "5 or more", "not stated"],
        },
        Field {
            name: "english_level",
            question: "What level of English does the posting ask for?",
            choices: &[
                "basic",
                "intermediate",
                "upper-intermediate",
                "fluent",
                "not stated",
            ],
        },
        Field {
            name: "work_mode",
            question: "Where is the work done?",
            choices: &["remote", "hybrid", "office", "not stated"],
        },
        Field {
            name: "employment",
            question: "What kind of employment is it?",
            choices: &[
                "full-time",
                "part-time",
                "contract or freelance",
                "not stated",
            ],
        },
        Field {
            name: "role",
            question: "What is the main kind of work?",
            choices: &[
                "frontend",
                "backend",
                "full-stack",
                "mobile",
                "data or machine learning",
                "devops",
                "testing",
                "design",
                "management",
                "other",
            ],
        },
        Field {
            name: "salary_in_text",
            question: "Does the posting state a salary or pay range?",
            choices: &["yes", "no"],
        },
        Field {
            name: "domain",
            question: "What business area is the company in?",
            choices: &[
                "finance or crypto",
                "e-commerce",
                "games",
                "health",
                "education",
                "outsourcing",
                "other",
                "not stated",
            ],
        },
        Field {
            name: "relocation",
            question: "Does the posting offer help with relocation?",
            choices: &["offered", "not offered", "not mentioned"],
        },
    ],
};

/// Recipes, with their ingredients and steps, such as the ones on a cooking site.
pub const RECIPES: Job = Job {
    name: "recipes",
    task: "Read this recipe, then answer each question about it.",
    fields: &[
        Field {
            name: "course",
            question: "What kind of dish is it?",
            choices: &[
                "breakfast",
                "main",
                "side",
                "dessert",
                "snack",
                "drink",
                "sauce or condiment",
                "bread or baking",
            ],
        },
        Field {
            name: "diet",
            question: "Is the dish vegan, vegetarian, or does it contain meat or fish?",
            choices: &["vegan", "vegetarian", "meat or fish"],
        },
        Field {
            name: "cooking_method",
            question: "What is the main way it is cooked?",
            choices: &[
                "bake",
                "stovetop",
                "grill",
                "slow cook",
                "fry",
                "no cooking",
                "other",
            ],
        },
        Field {
            name: "total_time",
            question: "About how long does it take in all?",
            choices: &["under 30 minutes", "30 to 60 minutes", "over an hour"],
        },
        Field {
            name: "difficulty",
            question: "How hard is it for a home cook?",
            choices: &["easy", "medium", "hard"],
        },
        Field {
            name: "special_equipment",
            question: "Does it need equipment beyond basic pots, pans and an oven?",
            choices: &["yes", "no"],
        },
        Field {
            name: "contains_nuts",
            question: "Does it contain nuts?",
            choices: &["yes", "no"],
        },
        Field {
            name: "contains_dairy",
            question: "Does it contain dairy?",
            choices: &["yes", "no"],
        },
        Field {
            name: "contains_gluten",
            question: "Does it contain gluten?",
            choices: &["yes", "no", "unclear"],
        },
        Field {
            name: "make_ahead",
            question: "Does the recipe say it can be made ahead or stored?",
            choices: &["yes", "no"],
        },
    ],
};

/// Critics' tasting notes on wines, such as the ones in a wine magazine.
pub const WINE_REVIEWS: Job = Job {
    name: "wine-reviews",
    task: "Read this wine review, then answer each question about it.",
    fields: &[
        Field {
            name: "color",
            question: "What kind of wine is it?",
            choices: &["red", "white", "rosé", "sparkling", "dessert or fortified"],
        },
        Field {
            name: "quality",
            question: "How highly does the reviewer rate it?",
            choices: &["outstanding", "very good", "good", "ordinary"],
        },
        Field {
            name: "body",
            question: "How full-bodied is it?",
            choices: &["light", "medium", "full", "not mentioned"],
        },
        Field {
            name: "sweetness",
            question: "How sweet is it?",
            choices: &["dry", "off-dry", "sweet", "not mentioned"],
        },
        Field {
            name: "acidity",
            question: "How is its acidity described?",
            choices: &["low", "moderate", "high", "not mentioned"],
        },
        Field {
            name: "tannins",
            question: "How are its tannins described?",
            choices: &["soft", "firm", "not mentioned"],
        },
        Field {
            name: "oak",
            question: "How much oak does the reviewer notice?",
            choices: &["prominent", "subtle", "not mentioned"],
        },
        Field {
            name: "fruit",
            question: "What fruit flavors lead?",
            choices: &[
                "red fruit",
                "black fruit",
                "citrus",
                "stone or tropical fruit",
                "dried fruit",
                "not mentioned",
            ],
        },
        Field {
            name: "drink_window",
            question: "When should it be drunk?",
            choices: &["now", "now or later", "later", "not mentioned"],
        },
        Field {
            name: "value",
            question: "Does the reviewer comment on value for money?",
            choices: &["good value", "fair", "poor value", "not mentioned"],
        },
    ],
};

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use structured::schema;

    use super::*;
    use crate::answer;

    #[test]
    fn finds_a_job_by_its_name() {
        for job in JOBS {
            assert_eq!(find(job.name).map(|found| found.name), Some(job.name));
        }
        assert_eq!(
            find("job-postings").map(|job| job.task),
            Some(JOB_POSTINGS.task)
        );
        assert!(find("no-such-job").is_none());
        // The name must match exactly.
        assert!(find("Job-Postings").is_none());
        assert!(find("").is_none());
    }

    #[test]
    fn job_names_are_unique() {
        let mut seen = HashSet::new();
        for job in JOBS {
            assert!(seen.insert(job.name), "two jobs are called {}", job.name);
        }
    }

    #[test]
    fn every_job_makes_a_valid_schema() {
        for job in JOBS {
            let schema = answer::schema(job.fields);
            if let Err(error) = schema::check(&schema) {
                panic!("the {} job's schema has a mistake: {error}", job.name);
            }
        }
    }

    #[test]
    fn every_job_has_fields_with_unique_names_and_choices() {
        for job in JOBS {
            assert!(!job.fields.is_empty(), "{} has no fields", job.name);
            let mut names = HashSet::new();
            for field in job.fields {
                assert!(
                    names.insert(field.name),
                    "{} has two fields called {}",
                    job.name,
                    field.name
                );
                let choices: HashSet<&str> = field.choices.iter().copied().collect();
                assert_eq!(
                    choices.len(),
                    field.choices.len(),
                    "{}.{} lists a choice twice",
                    job.name,
                    field.name
                );
            }
        }
    }
}
````

## crates/label/src/progress.rs

````rust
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
````

## crates/label/src/run.rs

````rust
//! Runs a labeling job: gets LM Studio ready, then asks about each text and
//! saves each answer as it arrives.
//!
//! A program calls `ready_client` once, then `label` with the job and the texts
//! to work on. Both report what happens through `on_event`, so the caller can
//! print it or show it in a window. `label` can run on its own thread, and
//! asks about no more texts once its `stop` flag is set.

use std::collections::HashSet;
use std::env;
use std::fs::OpenOptions;
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use rusticpie::Client;

use crate::job::{self, Job};
use crate::output::{self, Line};
use crate::progress::Progress;
use crate::{answer, text};

/// Any error that stops a run. It is `Send` and `Sync`, so a run on its own
/// thread can hand it back to the thread that started it.
pub type RunError = Box<dyn std::error::Error + Send + Sync>;

/// Something that happened during a run, for the caller to show.
// `Saved` is much larger than the others. That's fine: an event is made once
// per line and handed over, not stored in bulk, and a plain `Line` is easier to
// use than a boxed one.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone)]
pub enum Event {
    /// Getting LM Studio ready, such as "Starting LM Studio's server on localhost:1234".
    Status(String),
    /// These texts are being asked about now, all at the same time. Sent each
    /// time `label` starts asking about another text.
    Asking(Vec<String>),
    /// A line was saved. `progress` has the totals so far.
    Saved { line: Line, progress: Progress },
}

/// Makes a client for `model` on `host`, starting the server and loading the
/// model with room for `batch` answers at a time, if needed. Uses job::MAX_TOKENS,
/// job::TIMEOUT and the LM_API_TOKEN environment variable.
pub fn ready_client(
    host: &str,
    model: &str,
    batch: usize,
    on_event: &mut impl FnMut(Event),
) -> Result<Client, RunError> {
    let mut client = Client::new(host, model);
    client.token = env::var("LM_API_TOKEN").ok();
    client.max_tokens = job::MAX_TOKENS;
    client.timeout = job::TIMEOUT;

    if !client.server_is_up() {
        on_event(Event::Status(format!(
            "Starting LM Studio's server on {host}"
        )));
        start_server(&client)?;
    }
    if !client.model_is_loaded()? {
        on_event(Event::Status(format!("Loading {model}")));
        let started = Instant::now();
        // Give the model room to write a whole batch of answers at the same time.
        client.load_model(batch)?;
        let seconds = started.elapsed().as_secs_f64();
        on_event(Event::Status(format!("Loaded {model} in {seconds:.1}s")));
    }
    Ok(client)
}

/// Asks `job`'s questions about each text of `texts` that has no answer in the
/// file at `output` yet, `batch` at a time, appending each line as it arrives.
/// As soon as one answer arrives, the next text is asked about, so `batch`
/// texts are always being asked about until the last ones.
/// Texts that failed before are asked again. Repeated texts are asked once.
/// Asks about no more texts once `stop` is set, and returns when the answers on
/// their way are saved. Returns the totals at the end.
///
/// Each text is cleaned with `text::clean` first. The cleaned text is what the
/// model reads, what the quotes are checked against, and what the line saves.
pub fn label(
    client: &Client,
    job: &Job,
    texts: &[String],
    output: &Path,
    batch: usize,
    stop: &AtomicBool,
    on_event: &mut impl FnMut(Event),
) -> Result<Progress, RunError> {
    let saved = saved_lines(job, output)?;
    let to_ask = texts_to_ask(texts, &saved);
    let mut progress = starting_progress(texts, &to_ask, &saved);
    if to_ask.is_empty() {
        return Ok(progress);
    }

    let schema = answer::schema(job.fields);
    let mut file = OpenOptions::new().create(true).append(true).open(output)?;

    // The clock counts the time spent labeling this file, over every run.
    let spent_before = progress.spent_seconds();
    let started = Instant::now();

    // A batch size of 0 asks one at a time.
    let batch = batch.max(1);
    let mut waiting = to_ask.iter();
    let mut asking: Vec<String> = Vec::new();
    // An error that stops the run. The answers already on their way are still
    // saved, then the run returns it.
    let mut stopped_by = None;

    thread::scope(|scope| -> Result<(), RunError> {
        let (sender, replies) = mpsc::channel();
        loop {
            // Relaxed is enough: the flag is the only thing shared, and a text
            // started a moment before the stop is fine.
            let stopping = stopped_by.is_some() || stop.load(Ordering::Relaxed);
            let mut started_one = false;
            while asking.len() < batch && !stopping {
                let Some(text) = waiting.next() else {
                    break;
                };
                let (sender, schema) = (sender.clone(), &schema);
                scope.spawn(move || {
                    let prompt = answer::prompt(job.task, job.fields, text);
                    // A send fails only once the run has stopped on an error,
                    // and then nobody is waiting for the answer.
                    let _ = sender.send((text, structured::ask_json_full(client, &prompt, schema)));
                });
                asking.push(text.clone());
                started_one = true;
            }
            if started_one {
                on_event(Event::Asking(asking.clone()));
            }
            if asking.is_empty() {
                return Ok(());
            }

            let (text, reply) = replies.recv().expect("a request thread is still running");
            asking.retain(|other| other != text);
            let spent_seconds = spent_before + started.elapsed().as_secs_f64();
            let line = match reply {
                Ok(reply) => Line::answered(text, reply, spent_seconds),
                // A problem with this one answer: save why, and go on with the others.
                Err(error) if is_about_one_answer(&error) => {
                    Line::failed(text, &error.to_string(), spent_seconds)
                }
                Err(error) => {
                    stopped_by.get_or_insert(error);
                    continue;
                }
            };
            line.append_to(&mut file)?;
            progress.add(&line);
            on_event(Event::Saved {
                line,
                progress: progress.clone(),
            });
        }
    })?;
    match stopped_by {
        Some(error) => Err(error.into()),
        None => Ok(progress),
    }
}

/// The totals a run of `job` on `texts` would start from, read from the file at
/// `output`, without asking the model anything. Checks the saved answers against
/// `job`'s fields, as `label` does.
pub fn progress_so_far(job: &Job, texts: &[String], output: &Path) -> Result<Progress, RunError> {
    let saved = saved_lines(job, output)?;
    let to_ask = texts_to_ask(texts, &saved);
    Ok(starting_progress(texts, &to_ask, &saved))
}

/// The texts a run asks about: each text of `texts` cleaned with `text::clean`,
/// once, in input order, unless it has an answer in `saved`. A text whose saved
/// lines all failed is asked again.
pub fn texts_to_ask(texts: &[String], saved: &[Line]) -> Vec<String> {
    // A failed line never replaces an answer (see output::latest_by_text), so a
    // text has an answer if any of its lines has one.
    let answered: HashSet<&str> = saved
        .iter()
        .filter(|line| line.error.is_none())
        .map(|line| line.text.as_str())
        .collect();
    distinct_clean_texts(texts)
        .into_iter()
        .filter(|text| !answered.contains(text.as_str()))
        .collect()
}

/// Each text of `texts` cleaned with `text::clean`, once, in input order. Two
/// texts that are the same once cleaned count as one.
fn distinct_clean_texts(texts: &[String]) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut distinct = Vec::new();
    for text in texts {
        let cleaned = text::clean(text);
        // `insert` returns false for a text seen before.
        if seen.insert(cleaned.clone()) {
            distinct.push(cleaned);
        }
    }
    distinct
}

/// The totals at the start of a run on `texts`, which will ask about `to_ask`.
fn starting_progress(texts: &[String], to_ask: &[String], saved: &[Line]) -> Progress {
    let total = distinct_clean_texts(texts).len();
    Progress::new(total, total - to_ask.len(), saved)
}

/// Reads the lines saved in the file at `output`, and checks that every answer
/// has the fields of `job`. That way answers from another job, or from before a
/// change to the job's fields, can't be mixed with new ones.
fn saved_lines(job: &Job, output: &Path) -> Result<Vec<Line>, RunError> {
    let lines = output::read(output)?;
    let wanted: Vec<&str> = job.fields.iter().map(|field| field.name).collect();
    for (i, line) in lines.iter().enumerate() {
        // A failed line has no answer to check.
        if line.error.is_some() {
            continue;
        }
        let fields = answer::fields(&line.answer);
        if fields != wanted {
            return Err(format!(
                "line {} of {} has the fields {}, but the {} job asks for {}. \
                 Check that the file is for this job, or start over to redo it: \
                 delete it, or use --start-over.",
                i + 1,
                output.display(),
                fields.join(", "),
                job.name,
                wanted.join(", ")
            )
            .into());
        }
    }
    Ok(lines)
}

/// Whether `error` is about one answer, so the run can save it and go on: the
/// answer ran past MAX_TOKENS, or isn't JSON. Other errors, such as a server
/// that is down or stuck, would happen to every text, so they stop the run.
fn is_about_one_answer(error: &structured::Error) -> bool {
    matches!(
        error,
        structured::Error::Request(rusticpie::Error::CutOff { .. }) | structured::Error::Answer(_)
    )
}

/// Starts LM Studio's server with its `lms` command, and waits until it listens.
fn start_server(client: &Client) -> Result<(), RunError> {
    let port = client
        .host
        .rsplit_once(':')
        .map_or("1234", |(_, port)| port);
    let status = Command::new("lms")
        .args(["server", "start", "--port", port])
        .status();
    if !status.is_ok_and(|status| status.success()) {
        return Err(
            "couldn't run `lms server start`. Start the server from LM Studio's Developer tab."
                .into(),
        );
    }

    // Wait up to 10 seconds for the server to start listening.
    for _ in 0..20 {
        if client.server_is_up() {
            return Ok(());
        }
        thread::sleep(Duration::from_millis(500));
    }
    Err("the server didn't start within 10 seconds".into())
}

#[cfg(test)]
mod tests {
    use std::fs::{self, File};

    use rusticpie::Json;
    use rusticpie::json::obj;

    use super::*;

    /// The texts as owned strings, as a program reads them.
    fn strings(texts: &[&str]) -> Vec<String> {
        texts.iter().map(|text| text.to_string()).collect()
    }

    /// A saved answer about `text`. Only its text and its lack of an error matter here.
    fn answered(text: &str) -> Line {
        Line {
            text: text.to_string(),
            answer: Json::Null,
            error: None,
            quotes_not_found: Vec::new(),
            reasoning: None,
            stats: None,
            spent_seconds: 0.0,
        }
    }

    #[test]
    fn asks_about_each_new_text_once_in_input_order() {
        let texts = strings(&["C", "A", "B", "A", "C", "D"]);
        assert_eq!(texts_to_ask(&texts, &[]), ["C", "A", "B", "D"]);
    }

    #[test]
    fn skips_answered_texts_and_asks_failed_ones_again() {
        let texts = strings(&["A", "B", "C", "D"]);
        let saved = [
            answered("A"),
            Line::failed("B", "cut off", 1.0),
            Line::failed("C", "cut off", 2.0),
            answered("C"),
            answered("not in this run"),
        ];
        assert_eq!(texts_to_ask(&texts, &saved), ["B", "D"]);
    }

    #[test]
    fn compares_texts_once_cleaned() {
        // A file from before cleaning saved the raw text, so that text is asked again.
        let texts = strings(&["  I&#039;ve been well. ", "I've been well.", "AT&amp;T"]);
        let saved = [answered("AT&T"), answered("I&#039;ve been well.")];
        assert_eq!(texts_to_ask(&texts, &saved), ["I've been well."]);
    }

    #[test]
    fn counts_each_text_once_at_the_start() {
        let texts = strings(&["A", "B", "A", "C"]);
        let saved = [answered("A"), Line::failed("B", "cut off", 1.0)];
        let to_ask = texts_to_ask(&texts, &saved);
        let progress = starting_progress(&texts, &to_ask, &saved);
        assert_eq!(progress.total(), 3);
        assert_eq!(progress.done(), 1);
        assert_eq!(progress.failed(), 0);
        assert_eq!(progress.left(), 2);
    }

    /// An answer that fills in every field of `job`, each with its first choice.
    fn answer_for(job: &Job) -> Json {
        let mut keys = Vec::new();
        for field in job.fields {
            keys.push((format!("{}_evidence", field.name), Json::Array(Vec::new())));
            keys.push((format!("{}_reason", field.name), Json::from("")));
            keys.push((field.name.to_string(), Json::from(field.choices[0])));
        }
        obj(keys)
    }

    #[test]
    fn rejects_a_file_saved_for_another_job() {
        // The process id keeps this file apart from other test runs.
        let path = env::temp_dir().join(format!("label-run-test-{}.jsonl", std::process::id()));
        let line = Line {
            answer: answer_for(&job::HOTEL_REVIEWS),
            ..answered("A")
        };
        let mut file = File::create(&path).unwrap();
        line.append_to(&mut file).unwrap();

        let texts = strings(&["A", "B"]);
        let same_job = progress_so_far(&job::HOTEL_REVIEWS, &texts, &path);
        let other_job = progress_so_far(&job::JOB_POSTINGS, &texts, &path);
        fs::remove_file(&path).unwrap();

        assert_eq!(same_job.unwrap().done(), 1);
        let error = other_job.unwrap_err().to_string();
        assert!(
            error.contains("but the job-postings job asks for seniority, years_required"),
            "{error}"
        );
    }
}
````

## crates/label/src/main.rs

````rust
//! Labels each line of a text file with a local model and saves each answer as it arrives.
//!
//!     cargo run -p label -- --job job-postings posts.txt labels.jsonl                # continues the last run
//!     cargo run -p label -- --job job-postings posts.txt labels.jsonl --batch 8      # asks about 8 texts at a time
//!     cargo run -p label -- --job job-postings posts.txt labels.jsonl --only 3,10-12 # only texts 3, 10, 11 and 12
//!     cargo run -p label -- --job job-postings posts.txt labels.jsonl --start-over   # deletes old results first
//!
//! `--job` picks the questions, from the jobs in the library's `job` module.
//! The work happens in the library's `run` module. This file reads the command
//! line and prints what happens.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

use label::answer;
use label::job;
use label::output::Line;
use label::progress::{self, Progress};
use label::run::{self, Event, RunError};

const USAGE: &str =
    "usage: label --job NAME <texts.txt> <labels.jsonl> [--batch N] [--only LIST] [--start-over]";

/// Runs the program, and prints the error if there is one.
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Reads the command line and the texts, then labels the texts and prints the progress.
fn run() -> Result<(), RunError> {
    let args = Args::from_command_line()?;
    let mut texts = read_texts(&args.input)?;
    if let Some(list) = &args.only {
        let numbers = parse_only(list, texts.len())?;
        // Text 1 is at index 0.
        texts = numbers
            .iter()
            .map(|&number| texts[number - 1].clone())
            .collect();
    }
    if args.start_over && fs::exists(&args.output)? {
        fs::remove_file(&args.output)?;
    }

    // Count what earlier runs saved before getting LM Studio ready, so a file
    // that is finished needs no server.
    let before = run::progress_so_far(args.job, &texts, &args.output)?;
    if before.left() == 0 {
        println!(
            "All texts are labeled: {} of {}.",
            before.done(),
            before.total()
        );
        return Ok(());
    }
    println!("{}", start_sentence(&before, args.job.name, args.batch));

    let client = run::ready_client(job::HOST, job::MODEL, args.batch, &mut show)?;
    // Nothing sets this flag: Ctrl+C ends the program, and the next run continues.
    let stop = AtomicBool::new(false);
    let started = Instant::now();
    let progress = run::label(
        &client,
        args.job,
        &texts,
        &args.output,
        args.batch,
        &stop,
        &mut show,
    )?;
    let seconds = started.elapsed().as_secs_f64();
    println!("{}", end_sentence(&progress, seconds));
    Ok(())
}

/// Prints something that happened during the run.
fn show(event: Event) {
    match event {
        Event::Status(status) => println!("{status}"),
        // The line printed after each answer says enough.
        Event::Asking(_) => {}
        Event::Saved { line, progress } => println!("{}", progress_line(&line, &progress)),
    }
}

/// What the run is about to do, such as "Labeling 54 of 100 texts for the
/// job-postings job with qwen4-35b-a3b, 4 at a time. 46 are done already."
fn start_sentence(progress: &Progress, job_name: &str, batch: usize) -> String {
    let texts = if progress.total() == 1 {
        "text"
    } else {
        "texts"
    };
    let mut sentence = format!(
        "Labeling {} of {} {texts} for the {job_name} job with {}, {batch} at a time.",
        progress.left(),
        progress.total(),
        job::MODEL
    );
    match progress.done() {
        0 => {}
        1 => sentence.push_str(" 1 is done already."),
        done => sentence.push_str(&format!(" {done} are done already.")),
    }
    sentence
}

/// The line printed after each saved line. The progress comes first, then the
/// time and the speeds, then the answers:
///
/// ```text
/// [█████████░░░░░░░░░░░]  47/100  47%  about 2m08s left | took 10.2s · 2.4s per answer ·
///     spent 1m51s · prefill 517 tok/s · decode 44 tok/s | senior · 5 or more · fluent | 7 of 9 quotes found
/// ```
fn progress_line(line: &Line, progress: &Progress) -> String {
    let total = progress.total();
    let finished = total - progress.left();
    let width = total.to_string().len();
    let failed = match progress.failed() {
        0 => String::new(),
        failed => format!("  {failed} failed"),
    };
    let left = match progress.left() {
        0 => "none left".to_string(),
        _ => format!("about {} left", progress::duration(progress.seconds_left())),
    };
    // A failed line has no stats, so there is no time to show for it.
    let took = match &line.stats {
        Some(stats) => format!("took {:.1}s · ", stats.seconds),
        None => String::new(),
    };
    format!(
        "{bar}  {finished:>width$}/{total} {percent:>3}%{failed}  {left} | \
         {took}{per_answer:.1}s per answer · spent {spent} · \
         prefill {prefill:.0} tok/s · decode {decode:.0} tok/s | {about}",
        bar = bar(finished, total),
        percent = percent(finished, total),
        per_answer = progress.seconds_per_answer(),
        spent = progress::duration(progress.spent_seconds()),
        prefill = progress.prefill_per_second(),
        decode = progress.decode_per_second(),
        about = about(line),
    )
}

/// The answer to each field, then how many of the answer's quotes are in the
/// text, such as "senior · 5 or more · fluent | 7 of 9 quotes found". For a
/// failed line, why it failed.
fn about(line: &Line) -> String {
    if let Some(error) = &line.error {
        return format!("failed: {error}");
    }
    let fields = answer::fields(&line.answer);
    let quotes: usize = fields
        .iter()
        .map(|field| answer::quotes(&line.answer, field).len())
        .sum();
    let found = quotes - line.quotes_not_found.len();
    let values: Vec<&str> = fields
        .iter()
        .map(|field| answer::value(&line.answer, field).unwrap_or("?"))
        .collect();
    format!("{} | {found} of {quotes} quotes found", values.join(" · "))
}

/// How the run ended, such as
/// "Done in 3m22s: 98 answered, 2 failed. Run again to retry the failed ones."
fn end_sentence(progress: &Progress, seconds: f64) -> String {
    let took = progress::duration(seconds);
    let answered = progress.done();
    let failed = progress.failed();
    if progress.left() > 0 {
        let left = progress.left();
        return format!(
            "Stopped after {took}: {answered} answered, {failed} failed, {left} left. \
             Run again to continue."
        );
    }
    if failed > 0 {
        return format!(
            "Done in {took}: {answered} answered, {failed} failed. \
             Run again to retry the failed ones."
        );
    }
    format!("Done in {took}: {answered} answered.")
}

/// A bar of 20 blocks, filled in for `part` of `whole`, such as "[█████░░░░░░░░░░░░░░░]".
/// Full when `whole` is 0.
fn bar(part: usize, whole: usize) -> String {
    const WIDTH: usize = 20;
    // checked_div gives None when dividing by 0.
    let filled = (part * WIDTH).checked_div(whole).unwrap_or(WIDTH);
    format!("[{}{}]", "█".repeat(filled), "░".repeat(WIDTH - filled))
}

/// `part` of `whole` in percent, rounded down. 100 when `whole` is 0.
fn percent(part: usize, whole: usize) -> usize {
    (100 * part).checked_div(whole).unwrap_or(100)
}

/// What the command line asks for.
struct Args {
    /// The job whose questions to ask, picked with `--job`.
    job: &'static job::Job,
    /// The text file, one text per line.
    input: PathBuf,
    /// The output file, which gets one line per answer.
    output: PathBuf,
    /// How many texts to ask about at the same time.
    batch: usize,
    /// The texts to label, such as "3,7,10-12", or `None` for all of them.
    only: Option<String>,
    /// Whether to delete the output file first.
    start_over: bool,
}

impl Args {
    /// Reads the program's arguments. The error explains what is wrong and shows the usage.
    fn from_command_line() -> Result<Self, String> {
        // The first argument is the program's own name.
        Args::parse(env::args().skip(1))
    }

    /// Reads `args`, the arguments after the program's name. Kept apart from
    /// `from_command_line` so the tests can pass their own arguments.
    fn parse(args: impl IntoIterator<Item = String>) -> Result<Self, String> {
        let mut job_name = None;
        let mut paths = Vec::new();
        let mut batch = job::BATCH;
        let mut only = None;
        let mut start_over = false;

        let mut args = args.into_iter();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--start-over" => start_over = true,
                "--job" => {
                    let name = args
                        .next()
                        .ok_or_else(|| format!("--job needs the name of a job\n{}", usage()))?;
                    job_name = Some(name);
                }
                "--batch" => {
                    batch = args
                        .next()
                        .and_then(|n| n.parse().ok())
                        .filter(|&n| n > 0)
                        .ok_or_else(|| format!("--batch needs a number above 0\n{}", usage()))?;
                }
                "--only" => {
                    let list = args.next().ok_or_else(|| {
                        format!(
                            "--only needs a list of texts, such as 3,7,10-12\n{}",
                            usage()
                        )
                    })?;
                    only = Some(list);
                }
                flag if flag.starts_with('-') => {
                    return Err(format!("unknown option {flag}\n{}", usage()));
                }
                _ => paths.push(PathBuf::from(arg)),
            }
        }

        let Some(job_name) = job_name else {
            return Err(format!("--job is missing\n{}", usage()));
        };
        let job = job::find(&job_name)
            .ok_or_else(|| format!("there is no job called \"{job_name}\"\n{}", usage()))?;
        let [input, output] = <[PathBuf; 2]>::try_from(paths).map_err(|_| usage())?;
        Ok(Args {
            job,
            input,
            output,
            batch,
            only,
            start_over,
        })
    }
}

/// The usage line, then the names of the jobs `--job` can pick.
fn usage() -> String {
    let names: Vec<&str> = job::JOBS.iter().map(|job| job.name).collect();
    format!("{USAGE}\njobs: {}", names.join(", "))
}

/// The text numbers in an `--only` list such as "3,7,10-12", in order and
/// each once. Texts are numbered from 1, and there are `count` of them.
fn parse_only(list: &str, count: usize) -> Result<Vec<usize>, String> {
    let mut numbers = Vec::new();
    for item in list.split(',') {
        let item = item.trim();
        let (first, last) = match item.split_once('-') {
            Some((first, last)) => (text_number(first, item)?, text_number(last, item)?),
            None => {
                let number = text_number(item, item)?;
                (number, number)
            }
        };
        if first > last {
            return Err(format!(
                "--only has {item}, which goes backwards. Write {last}-{first}."
            ));
        }
        if last > count {
            return Err(format!(
                "--only has {last}, but the last text is number {count}"
            ));
        }
        numbers.extend(first..=last);
    }
    numbers.sort();
    numbers.dedup();
    Ok(numbers)
}

/// One number of an `--only` list. `item` is the part of the list it is in,
/// such as "10-12", for the error message.
fn text_number(number: &str, item: &str) -> Result<usize, String> {
    let number = number.trim();
    let junk = || format!("--only needs numbers and ranges, such as 3,7,10-12, not \"{item}\"");
    // parse would also accept a leading `+`.
    if number.is_empty() || !number.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(junk());
    }
    let number: usize = number.parse().map_err(|_| junk())?;
    if number == 0 {
        return Err("--only has 0, but texts are numbered from 1".to_string());
    }
    Ok(number)
}

/// One text per line. Spaces at both ends are removed, and blank lines are skipped.
fn read_texts(path: &Path) -> std::io::Result<Vec<String>> {
    let text = fs::read_to_string(path)?;
    let lines = text.lines().map(str::trim).filter(|line| !line.is_empty());
    Ok(lines.map(String::from).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The arguments as owned strings, as the command line gives them.
    fn strings(args: &[&str]) -> Vec<String> {
        args.iter().map(|arg| arg.to_string()).collect()
    }

    /// The error `Args::parse` gives for `args`. Fails the test if it accepts them.
    fn rejection(args: &[&str]) -> String {
        match Args::parse(strings(args)) {
            Ok(_) => panic!("{args:?} was accepted"),
            Err(error) => error,
        }
    }

    #[test]
    fn reads_the_job_and_the_files() {
        let args = Args::parse(strings(&[
            "--job",
            "job-postings",
            "posts.txt",
            "labels.jsonl",
            "--batch",
            "8",
        ]));
        let Ok(args) = args else {
            panic!("the arguments were rejected");
        };
        assert_eq!(args.job.name, "job-postings");
        assert_eq!(args.input, PathBuf::from("posts.txt"));
        assert_eq!(args.output, PathBuf::from("labels.jsonl"));
        assert_eq!(args.batch, 8);
        assert_eq!(args.only, None);
        assert!(!args.start_over);
    }

    #[test]
    fn rejects_a_missing_job() {
        for args in [
            &["posts.txt", "labels.jsonl"][..],
            &["posts.txt", "labels.jsonl", "--job"][..],
        ] {
            let error = rejection(args);
            assert!(error.contains("--job"), "{error}");
            assert!(error.contains(USAGE), "{error}");
            assert!(
                error.contains("hotel-reviews, job-postings, recipes, wine-reviews"),
                "{error}"
            );
        }
    }

    #[test]
    fn rejects_an_unknown_job() {
        let error = rejection(&["--job", "no-such-job", "posts.txt", "labels.jsonl"]);
        assert!(error.contains(r#"no job called "no-such-job""#), "{error}");
        assert!(error.contains(USAGE), "{error}");
        assert!(
            error.contains("hotel-reviews, job-postings, recipes, wine-reviews"),
            "{error}"
        );
    }

    #[test]
    fn usage_lists_every_job() {
        let usage = usage();
        for job in job::JOBS {
            assert!(usage.contains(job.name), "{usage}");
        }
    }

    #[test]
    fn reads_an_only_list() {
        assert_eq!(parse_only("3,7,10-12", 20), Ok(vec![3, 7, 10, 11, 12]));
        // Spaces are fine, and the numbers come out in order, each once.
        assert_eq!(parse_only(" 5 , 1-2,2 ", 5), Ok(vec![1, 2, 5]));
        assert_eq!(parse_only("4-4", 4), Ok(vec![4]));
    }

    #[test]
    fn rejects_a_bad_only_list() {
        let cases = [
            ("0", "numbered from 1"),
            ("0-3", "numbered from 1"),
            ("12-10", "goes backwards. Write 10-12."),
            ("21", "the last text is number 20"),
            ("5-21", "the last text is number 20"),
            ("abc", r#"not "abc""#),
            ("3,", r#"not """#),
            ("-3", r#"not "-3""#),
            ("1-2-3", r#"not "1-2-3""#),
            ("+3", r#"not "+3""#),
        ];
        for (list, problem) in cases {
            let error = parse_only(list, 20).unwrap_err();
            assert!(error.contains(problem), "{list}: {error}");
        }
    }

    #[test]
    fn the_bar_fills_in_as_texts_finish() {
        assert_eq!(bar(0, 101), "[░░░░░░░░░░░░░░░░░░░░]");
        assert_eq!(bar(47, 101), "[█████████░░░░░░░░░░░]");
        assert_eq!(bar(101, 101), "[████████████████████]");
        assert_eq!(percent(47, 101), 46);
    }
}
````


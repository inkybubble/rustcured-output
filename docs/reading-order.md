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

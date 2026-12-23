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

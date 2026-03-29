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

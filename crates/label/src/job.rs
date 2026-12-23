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

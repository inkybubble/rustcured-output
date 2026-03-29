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
    let client = Client::new("localhost:1234", "nvidia/nemotron-3-nano-4b");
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

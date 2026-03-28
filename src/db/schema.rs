// our rust implementation of the scheme we declared in migrations/

use sqlx::{types::JsonValue, Type, FromRow};

// map a database to Rust type
#[derive(Type, Debug, poise::ChoiceParameter)]
#[sqlx(type_name = "category", rename_all = "lowercase")]
pub enum Category {
    #[name="ci"]
    #[name="comprehensible input"]
    Ci,
    #[name="output"]
    Output,
    #[name="textbook"]
    Textbook,
    #[name="anki"]
    Anki,
    #[name="milestone"]
    Milestone
}

#[derive(Type, Debug, poise::ChoiceParameter)]
#[sqlx(type_name = "subcategory", rename_all = "lowercase")]
pub enum Subcategory {
    #[name="r"]
    Reading,
    #[name="l"]
    Listening,
    #[name="w"]
    Writing,
    #[name="s"]
    Speaking,
    #[name="v"]
    Vocab,
    #[name="rtk"]
    Rtk,
    #[name="other"]
    Other
}

#[derive(FromRow, Debug)]
pub struct SessionLog {
    pub id: i32,
    pub language_code: String,
    pub category: Category,
    pub subcategory: Subcategory,
    pub duration_minutes: Option<i32>,
    pub content: Option<String>,
    pub metadata: Option<JsonValue>,
    pub created_at: time::OffsetDateTime
}
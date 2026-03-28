// our rust implementation of the scheme we declared in migrations/

use sqlx::{types::JsonValue, Type, FromRow};

// map a database to Rust type
#[derive(Type, Debug)]
#[sqlx(type_name = "category", rename_all = "lowercase")]
pub enum Category {
    Ci,
    Output,
    Textbook,
    Anki,
    Milestone
}

#[derive(Type, Debug)]
#[sqlx(type_name = "subcategory", rename_all = "lowercase")]
pub enum Subcategory {
    Reading,
    Listening,
    Writing,
    Speaking,
    Vocab,
    Rtk,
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
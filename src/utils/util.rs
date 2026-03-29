use std::str::FromStr;

use poise::serenity_prelude as serenity;

use crate::db;

pub async fn llm_grader(
    client: &gemini_rust::Gemini,
    language_code: &str,
    content: &str
) -> anyhow::Result<(sqlx::types::JsonValue)> {
    let response = client.generate_content()
        .with_system_prompt(format!("You are a language tutor specializing in language {}, and you are grading a student's output.\
                                Provide strictly a decimal grade from 1-10, with 10 being the best.\
                                On the second line, provide a native speaker's version of the student's output.\
                                On the third line, provide a brief explanation of the grade.",
                            language_code)
                            )
        .with_user_message(content)
        .execute()
        .await?;

    let content = response.text();
    let mut lines = content.lines();
    let grade = lines.next().and_then(|s| s.trim().parse::<f64>().ok()).unwrap_or(0.0);
    let native_vers = lines.next().unwrap_or("").trim();
    let explanation = lines.collect::<Vec<_>>().join("\n").trim().to_string();

    Ok(serde_json::json!({
        "grade": grade,
        "native_version": native_vers,
        "explanation": explanation
    }))
}

pub fn create_embed(desc: &str, is_error: bool) -> serenity::CreateEmbed {
    serenity::CreateEmbed::default()
        .colour(if is_error { 0xF082A6 } else { 0x7CB2EF})
        .description(desc)
}

#[derive(serde::Deserialize)]
pub struct GradeResponse {
    pub grade: f64,
    pub native_version: String,
    pub explanation: String
}

impl FromStr for db::schema::Category {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "ci" => Ok(Self::Ci),
            "output" => Ok(Self::Output),
            "textbook" | "txtbk" | "textbk" | "book" => Ok(Self::Textbook),
            "anki" => Ok(Self::Anki),
            "milestone" => Ok(Self::Milestone),
            _ => Err(format!("{} is an invalid category", s))
        }
    }
}

impl FromStr for db::schema::Subcategory {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "r" | "reading" | "read" => Ok(Self::Reading),
            "l" | "listening" | "listen" => Ok(Self::Listening),
            "w" | "writing" | "write" => Ok(Self::Writing),
            "s" | "speaking" | "speak" => Ok(Self::Speaking),
            "v" | "vocab" | "vocabulary" => Ok(Self::Vocab),
            "rtk" | "remembering the kanji" => Ok(Self::Rtk),
            _ => Ok(Self::Other),
            // do we really have a case where we don't need any of them.
            // in our db, we assume we ALWAYS have a subcategory. so our default is basically Other
            // _ => Err(format!("{} is an invalid subcategory", s))
        }
    }
}
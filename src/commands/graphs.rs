use time::macros::format_description;

use crate::{Context, Data, Error};
use crate::utils::util;
use crate::db::query;

pub fn commands() -> Vec<poise::Command<Data, Error>> {
    vec![latest()]
}

#[poise::command(slash_command, prefix_command)]
pub async fn latest(ctx: Context<'_>,
    #[description="language"] language_code: Option<String>) -> Result<(), Error> {
    
    // we want to get the last <= 5 sessions for a specified language
    // if no language is specified, get 5 last sessions in total across all languages
    let sessions = match &language_code {
        Some(language) => query::get_sessions_by_language(&ctx.data().pool, &language, Some(5)).await?,
        None => query::get_sessions(&ctx.data().pool, Some(5)).await?
    };

    // now i want to format this nicely into a table. i think something like 
    // | date | language | category - subcategory | duration | content |
    // | --- | --- | --- | --- | --- |
    // | 2024-01-01 | kr | ci - r | 30

    // let mut table = String::from("| Date | Language | Category - Subcategory | Duration (min) | Content |\n| --- | --- | --- | --- | --- |\n");
    let mut table = String::from(
        "Date       | Lang | Category - Subcategory | Time (m) | Content\n\
        -----------|------|------------------------|---------|---------\n"
    );
    
    for session in sessions {
        let date = session.created_at.format(format_description!("[year]-[month]-[day]"))?;
        let language = session.language_code;
        let category = format!("{:?} - {:?}", session.category, session.subcategory);
        let duration = session.duration_minutes.map_or("N/A".to_string(), |d|
            d.to_string()
        );
        let content = session.content.unwrap_or_else(|| "N/A".to_string());
        table.push_str(&format!("{:<10} | {:<4} | {:<22} | {:<8} | {}\n", 
            date, language, category, duration, content
        ));
    }

    ctx.reply(&format!("\n```\n{}\n```", table)).await?;
    Ok(())
}
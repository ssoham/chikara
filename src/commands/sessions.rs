use std::sync::OnceLock;
use std::time::Instant;
use tokio::sync::Mutex;

use crate::utils::util;
use crate::{Data, Error, Context};
use crate::db;
use crate::db::schema::{Category, Subcategory};

// struct Data {}
// type Error = Box<dyn std::error::Error + Send + Sync>;
// type Context<'a> = poise::Context<'a, Data, Error>;

// need to define a global variable
// mutex to ensure only one session at a time 
// OnceLock to allow compile-time initialization
static STOPWATCH: OnceLock<Mutex<Option<(String, Category, Subcategory, Instant)>>> = OnceLock::new();

// &'static - data is valid until end of program. 
// ' is just used to mark lifetime of the reference
fn get_stopwatch() -> &'static Mutex<Option<(String, Category, Subcategory, Instant)>> {
    STOPWATCH.get_or_init(|| Mutex::new(None))
}

pub fn commands() -> Vec<poise::Command<Data, Error>> {
    vec![
        start(),
        stop(),
        cancel(),
        status(),
        log(),
        write()
    ]
}

// can look into poise::ChoiceParameter for autocomplete
#[poise::command(slash_command, prefix_command)]
async fn start(
    ctx: Context<'_>,
    #[description="language"] language_code: String,
    #[description="category (ci, output, txtbk, anki)"] category: String,
    #[description="subcategory (r, l, w, s, v, rtk, other)"] subcategory: Option<String>
) -> Result<(), Error> {
    
    // need to double check whether our passed parameters are valid by comparing against our enum impl from utils/util.rs
    let category_enum: db::schema::Category = match category.parse() {
        Ok(c) => c,
        Err(_) => {
            ctx.send(poise::CreateReply::default().embed(
                util::create_embed(&format!("{} is an invalid category. Valid categories are ci, output, textbook, anki, milestone.", category), true)
            ).reply(true).ephemeral(true)).await?;
            return Ok(());
        }
    };

    let subcategory_enum: Subcategory = match &subcategory {
        Some(s) => match s.parse() {
            Ok(sc) => sc,
            Err(_) => {
                ctx.send(poise::CreateReply::default().embed(
                    util::create_embed(&format!("{} is an invalid subcategory. Valid subcategories are r, l, w, s, v, rtk, other.", s), true)
                ).reply(true).ephemeral(true)).await?;
                return Ok(());
            }
        }
        None => Subcategory::Other
    };

    // doesn't handle poisoning where the thread that's holding the lock panics
    let mut timer = get_stopwatch().lock().await;

    if timer.is_some() {
        ctx.say("A session is already running. End or cancel it before beginning a new one.").await?;
    } else {
        // have to create a string otherwise we get a value of borrowed data error.
        let message = format!("Starting new session for {} in {} - {:?}",
                            // some partial borrowing thing going on with the match enum
                            language_code, category, subcategory.as_deref().unwrap_or("none"));

        *timer = Some((language_code, category_enum, subcategory_enum, Instant::now()));
        ctx.send(poise::CreateReply::default().embed(
            util::create_embed(&message, false)
        ).reply(true)).await?;
    }

    Ok(())
}

#[poise::command(slash_command, prefix_command)]
async fn stop(ctx: Context<'_>) -> Result<(), Error> {
    let mut timer = get_stopwatch().lock().await;
    if timer.is_none() {
        // ctx.say("No current session").await?;
        ctx.send(poise::CreateReply::default().embed(
            util::create_embed("No current session", false)
        ).reply(true).ephemeral(true)).await?;
    } else {
        let (language_code, category, subcategory, start) = timer.take().unwrap();
        *timer = None;
        // ctx.say(format!("Session stopped. Duration: {} minutes", start.elapsed().as_secs() / 60)).await?;
        ctx.send(poise::CreateReply::default().embed(
            util::create_embed(&format!("Session stopped. Duration: {} minutes", start.elapsed().as_secs() / 60), false)
        ).reply(true)).await?;
        db::query::add_session(&ctx.data().pool, &language_code, category, subcategory, Some((start.elapsed().as_secs() / 60) as i32), None, None).await?
    }

    Ok(())
}

#[poise::command(slash_command, prefix_command)]
async fn cancel(ctx: Context<'_>) -> Result<(), Error> {
    let mut timer = get_stopwatch().lock().await;
    *timer = None;
    ctx.send(poise::CreateReply::default().embed(
        util::create_embed("Session cancelled.", false)
    ).reply(true)).await?;
    // ctx.say("Session cancelled.").await?;
    Ok(())
}

#[poise::command(slash_command, prefix_command)]
async fn status(ctx: Context<'_>) -> Result<(), Error> {
    let timer = get_stopwatch().lock().await;

    // * dereference to remove mutex guard and get Option
    // & without this, we would be borrowing and moving the stuff out of the Option
    if let Some((_, _, _, start)) = &*timer {
        ctx.send(poise::CreateReply::default().embed(
            util::create_embed(&format!("Current session duration of {} minutes",
                                    start.elapsed().as_secs() / 60), false)
        ).reply(true)).await?;
        // ctx.say(format!("Current session duration of {} minutes",
        //                 start.elapsed().as_secs() / 60)).await?;
    } else {
        ctx.send(poise::CreateReply::default().embed(
            util::create_embed("No current session", true)
        ).reply(true).ephemeral(true)).await?;
    }

    Ok(())
}

#[poise::command(slash_command)]
async fn log(ctx: Context<'_>,
    #[description="language"] language_code: String,
    #[description="category"] category: Category,
    #[description="subcategory"] subcategory: Subcategory,
    #[description="duration"] duration_minutes: Option<i32>,
    #[description="content"] content: Option<String>,
    #[description="date in YYMMDD"] date: Option<String>
) -> Result<(), Error> {
    
    let created_at = match date {
        Some(d) => {
            let formated_date = format!("20{}-{}-{}", &d[..2], &d[2..4], &d[4..6]);
            match time::Date::parse(&formated_date, &time::format_description::parse("[year]-[month]-[day]")?) {
                Ok(dt) => Some(dt.with_hms(20, 0, 0).unwrap().assume_utc()),
                Err(_) => {
                        ctx.send(poise::CreateReply::default().embed(
                            util::create_embed("Invalid date format. Please use YYMMDD.", true)
                        ).reply(true).ephemeral(true)).await?;
                    // ctx.say("Invalid date format. Please use YYMMDD.").await?;
                    return Ok(());
                }
            }
        },
        // if nothing thten we just use the default value in our query which is basically now.
        None => None
    };

    db::query::add_session(&ctx.data().pool, &language_code, category, subcategory, duration_minutes, content.as_deref(), created_at).await?;
    ctx.send(poise::CreateReply::default().embed(
        util::create_embed("Session added.", false)
    ).reply(true)).await?;

    Ok(())
}

#[poise::command(slash_command, prefix_command)]
async fn write(ctx: Context<'_>,
    #[description="language"] language_code: String,
    #[description="content"] content: String) -> Result<(), Error> {
        // first we need to query the llm
        ctx.defer().await?;
        let response = util::llm_grader(&ctx.data().gemini, &language_code, &content).await?;
        let data: util::GradeResponse = serde_json::from_value(response.clone())?;
        let embed = util::create_embed("Daily Log Graded", false)
            .field("Grade", format!("**{}**/10", data.grade), false)
            .field("Native Version", data.native_version, false)
            .field("Explanation", data.explanation, false);
        ctx.send(poise::CreateReply::default().embed(embed)).await?;

        db::query::add_log_grade(&ctx.data().pool, &language_code, &content, Some(response)).await?;
        
        Ok(())
    }
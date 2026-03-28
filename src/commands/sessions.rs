use std::sync::OnceLock;
use std::time::Instant;
use tokio::sync::Mutex;

use crate::db;

// use poise::serenity_prelude as serenity;

struct Data {}
type Error = Box<dyn std::error::Error + Send + Sync>;
type Context<'a> = poise::Context<'a, Data, Error>;

// need to define a global variable
// mutex to ensure only one session at a time 
// OnceLock to allow compile-time initialization
static STOPWATCH: OnceLock<Mutex<Option<(String, String, Option<String>, Instant)>>> = OnceLock::new();

// &'static - data is valid until end of program. 
// ' is just used to mark lifetime of the reference
fn get_stopwatch() -> &'static Mutex<Option<(String, String, Option<String>, Instant)>> {
    STOPWATCH.get_or_init(|| Mutex::new(None))
}

#[poise::command(slash_command, prefix_command)]
async fn start(
    ctx: Context<'_>,
    #[description="language"] language_code: String,
    #[description="category (ci, output, txtbk, anki)"] category: String,
    #[description="subcategory (r, l, w, s, v, rtk, other)"] subcategory: Option<String>
) -> Result<(), Error> {
    // need to check whether we've already had a session running

    // odesn't handle poisoning where the thread that's holding the lock panics
    let mut timer = get_stopwatch().lock().await;

    if timer.is_some() {
        ctx.say("A session is already running. End or cancel it before beginning a new one.").await?;
    } else {
        // have to create a string otherwise we get a value of borrowed data error.
        let message = format!("Starting new session for {} in {} - {:?}",
                            language_code, category, subcategory.clone().unwrap_or_else(|| "none".to_string()));
        *timer = Some((language_code, category, subcategory, Instant::now()));
        ctx.say(message).await?;
    }

    Ok(())
}

#[poise::command(slash_command, prefix_command)]
async fn stop(ctx: Context<'_>) -> Result<(), Error> {
    let mut timer = get_stopwatch().lock().await;
    if timer.is_none() {
        ctx.say("No current session").await?;
    } else {
        let (language_code, category, subcategory, start) = timer.unwrap();
        *timer = None;
        ctx.say(format!("Session stopped. Duration: {} minutes", start.elapsed().as_secs() / 60)).await?;

        db::query::add_session(pool, &language_code, , &subcategory, Some((start.elapsed().as_secs() / 60) as i32), None, None).await?
    }

    Ok(())
}

#[poise::command(slash_command, prefix_command)]
async fn cancel(ctx: Context<'_>) -> Result<(), Error> {
    let mut timer = get_stopwatch().lock().await;
    *timer = None;
    ctx.say("Session cancelled.").await?;
    Ok(())
}
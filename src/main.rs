mod commands;
mod db;
mod utils;

use poise::serenity_prelude as serenity;
use sqlx::postgres::PgPoolOptions;

// User data, which is stored and accessible in all command invocations
struct Data {
    pub pool: sqlx::PgPool,
    pub gemini: gemini_rust::Gemini
} 
type Error = Box<dyn std::error::Error + Send + Sync>;
type Context<'a> = poise::Context<'a, Data, Error>;

#[tokio::main]
// anyhow: idiomatic error handling. 
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    let token = std::env::var("DISCORD_TOKEN").expect("missing DISCORD_TOKEN");
    let intents = serenity::GatewayIntents::non_privileged();
    let database_url = std::env::var("DATABASE_URL").expect("missing DATABASE_URL");

    let gemini_token = std::env::var("GEMINI_API_TOKEN").expect("missing GEMINI_API_TOKEN");
    let gemini = gemini_rust::Gemini::new(gemini_token)?;
    
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await?;
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await?;
    println!("Database successfully connected & migrated.");

    let framework = poise::Framework::<Data, Error>::builder()
        .options(poise::FrameworkOptions {
            commands: [commands::sessions::commands(), commands::graphs::commands()].into_iter().flatten().collect(),
            ..Default::default()
        })
        .setup(|ctx, _ready, framework| {
            Box::pin(async move {
                // let guild_id = serenity::GuildId::new(638534279353204756); 
        
                // poise::builtins::register_in_guild(ctx, &framework.options().commands, guild_id).await?;
                poise::builtins::register_globally(ctx, &framework.options().commands).await?;
                Ok(Data { pool, gemini })
            })
        })
        .build();
    
    let client = serenity::ClientBuilder::new(token, intents)
        .framework(framework)
        .await;

    client.unwrap().start().await.unwrap();
    println!("chikara is now online.");

    Ok(())
}
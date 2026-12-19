use anyhow::{Ok, Result};
use dotenv::dotenv;

mod api_client;
mod song_download;
mod web;

#[tokio::main]
async fn main() -> Result<()> {
    dotenv().ok();

    web::start_webserver(8080).await?;
    Ok(())
}

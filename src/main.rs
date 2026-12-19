use anyhow::{Ok, Result};
use dotenv::dotenv;
use reqwest::multipart;
use serde::{Deserialize, Serialize};
use std::env;
use std::{collections::HashMap, error::Error, time::SystemTime};
enum StatusValues {
    submitted,
    processing,
    completed,
    error,
    not_found,
}

mod api_client;
mod song_download;
mod web;

// #[derive(Serialize, Deserialize)]

#[tokio::main]
async fn main() -> Result<()> {
    dotenv().ok();

    web::start_webserver(8080).await;
    Ok(())

    //     let mut apikey: String = String::from("");
    //     let mut apiurl: String = String::from("");
    //     match env::var("AUDIO_SEPARATOR_API_KEY") {
    //         Ok(val) => {
    //             apikey = val;
    //         }
    //         Err(err) => {
    //             println!("Loading API key failed: {}", err);
    //         }
    //     }
    //     match env::var("AUDIO_SEPARATOR_API_URL") {
    //         Ok(val) => {
    //             apiurl = val;
    //         }
    //         Err(err) => {
    //             println!("Loading API URL failed: {}", err);
    //         }
    //     }
    //     // let body = reqwest::get(apiurl).await?.text().await?;
    //     let client = reqwest::Client::new();
    //     let response = client
    //         .get(&apiurl)
    //         .header("X-API-Key", &apikey)
    //         .send()
    //         .await
    //         .unwrap();
    //     println!("{}", response.text().await.unwrap());
    //
    //     let form = multipart::Form::new()
    //         .text("models", "[\"model_bs_roformer_ep_317_sdr_12.9755.ckpt\"]")
    //         .text("output_format", "wav")
    //         .text(
    //             "custom_output_names",
    //             "{\"Vocals\":\"lead_vocals\",\"Instrumental\":\"backing_track\"}",
    //         )
    //         .file("file", "Queen - Don't Stop Me Now - ...Revisited.mp3");
    //     // let separate_response = client
    //     //     .post(format!("{}/separate", &apiurl))
    //     //     .header("X-API-Key", &apikey)
    //     //     .multipart(form.await.unwrap())
    //     //     .send();
    //     // println!("{}", separate_response.await.unwrap().text().await.unwrap());
    //     Ok(())
}

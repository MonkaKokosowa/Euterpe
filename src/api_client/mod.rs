use anyhow::{Context, Result};
use reqwest::{Client, multipart};
use serde::Deserialize;
use std::{collections::HashMap, path::Path};
use tokio::{fs::File, io::AsyncWriteExt};

const MODEL: &str = "model_bs_roformer_ep_317_sdr_12.9755.ckpt";

#[derive(Deserialize, Debug)]
#[serde(rename_all = "snake_case")]
pub enum StatusType {
    Submitted,
    Processing,
    Completed,
    Error,
    NotFound,
}

#[derive(Deserialize)]
struct StatusReponse {
    pub task_id: String,
    pub status: StatusType,
    pub progress: u32,
    pub original_filename: String,
    // file_hash -> output filename
    pub files: HashMap<String, String>,
}
#[derive(Deserialize)]
struct SeparateResponse {
    pub task_id: String,
    pub status: String,
    pub message: String,
}
struct Credentials {
    apikey: String,
    apiurl: String,
}

pub struct SeparatorAPI {
    client: Client,
    credentials: Credentials,
}

#[cfg(test)]

mod test {
    use std::path::Path;

    use anyhow::Result;
    use dotenv::dotenv;
    use reqwest::Client;

    use crate::{api_client::Credentials, api_client::SeparatorAPI};

    #[tokio::test]
    #[ignore]
    async fn separated_download_test() -> Result<()> {
        dotenv().ok();

        let api = SeparatorAPI {
            client: Client::new(),
            credentials: Credentials {
                apikey: std::env::var("AUDIO_SEPARATOR_API_KEY").unwrap(),
                apiurl: std::env::var("AUDIO_SEPARATOR_API_URL").unwrap(),
            },
        };
        let path = api
            .download_file(
                "31e11e4f-9c56-421d-8e63-8e7d3c0feaab".to_string(),
                // "3f891c5f4c16a25e".to_string(),
                "de0885ad3fed9cca".to_string(),
                Path::new("instrumental.mp3"),
            )
            .await
            .unwrap();
        println!("{:?}", path);
        Ok(())
    }
    #[tokio::test]
    #[ignore]
    async fn status_test() -> Result<()> {
        dotenv().ok();

        let api = SeparatorAPI {
            client: Client::new(),
            credentials: Credentials {
                apikey: std::env::var("AUDIO_SEPARATOR_API_KEY").unwrap(),
                apiurl: std::env::var("AUDIO_SEPARATOR_API_URL").unwrap(),
            },
        };

        let status = api
            .get_status("24cea2b0-bf8e-4e7c-aff6-86fa81005cba".to_string()) // error
            .await
            .unwrap();
        let success = api
            .get_status("31e11e4f-9c56-421d-8e63-8e7d3c0feaab".to_string())
            .await
            .unwrap();

        println!("{:?}, {:?}", status, success);

        Ok(())
    }
    #[tokio::test]
    #[ignore]
    async fn separate_test() -> Result<()> {
        dotenv().ok();

        let api = SeparatorAPI {
            client: Client::new(),
            credentials: Credentials {
                apikey: std::env::var("AUDIO_SEPARATOR_API_KEY").unwrap(),
                apiurl: std::env::var("AUDIO_SEPARATOR_API_URL").unwrap(),
            },
        };
        let task_id = api
            .separate(Path::new("downloads/Queen - Don't Stop Me Now.mp3"))
            .await
            .unwrap();
        println!("Task ID: {task_id}");
        Ok(())
    }
}

impl SeparatorAPI {
    pub async fn separate(&self, file: &Path) -> Result<String> {
        let output_names = serde_json::json!({
            "Vocals": "vocals",
            "Instrumental": "instrumental",
        });

        let form = multipart::Form::new()
            .text("model", MODEL)
            .text("output_format", "mp3")
            .text("custom_output_names", output_names.to_string())
            .text("use_autocast", "true")
            .text("use_soundfile", "true")
            .file("file", file)
            .await
            .with_context(|| format!("Failed to open {} file for upload!", file.display()))?;

        let separate_response: SeparateResponse = self
            .client
            .post(format!("{}/separate", self.credentials.apiurl))
            .header("X-API-Key", &self.credentials.apikey)
            .multipart(form)
            .send()
            .await
            .context("Failed to send separation request!")?
            .error_for_status()
            .context("Separation request rejected!")?
            .json()
            .await
            .context("Failed to parse separation request response!")?;

        return Ok(separate_response.task_id);
    }
    pub async fn get_status(&self, task_id: String) -> Result<StatusType> {
        let status: StatusReponse = self
            .client
            .get(format!("{}/status/{task_id}", &self.credentials.apiurl))
            .header("X-API-Key", &self.credentials.apikey)
            .send()
            .await
            .context("Failed to request separation job status!")?
            .json()
            .await
            .context("Failed to deserialize request status response!")?;

        return Ok(status.status);
    }
    pub async fn download_file(
        &self,
        task_id: String,
        hash: String,
        file_path: &Path,
    ) -> Result<()> {
        let request = self
            .client
            .get(format!(
                "{}/download/{task_id}/{hash}",
                &self.credentials.apiurl
            ))
            .header("X-API-Key", &self.credentials.apikey)
            .send()
            .await
            .context("Failed to download separated file!")?;
        let body = request.bytes().await.context("Failed to get body text")?;
        let mut out = File::create(file_path)
            .await
            .context("Failed to create file")?;
        out.write_all(&body.to_vec())
            .await
            .context("Failed to write file!")?;

        Ok(())
    }
}

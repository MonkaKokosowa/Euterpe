use anyhow::{Context, Result};
use reqwest::Client;
use serde::Deserialize;

use crate::song_download::model::{SearchResponse, Song};

const ACCOUNTS_API_URL: &str = "https://accounts.spotify.com/api/token";
const SEARCH_API_URL: &str = "https://api.spotify.com/v1/search";

#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
    expires_in: u32,
    #[serde(default)]
    error: String,
}
struct SearchAPI {
    client_secret: String,
    client_id: String,
    client: Client,
}

#[cfg(test)]
mod tests {
    use anyhow::Ok;
    use dotenv::dotenv;

    use super::*;

    #[tokio::test]
    #[ignore]
    async fn gets_token() -> Result<()> {
        dotenv().ok();
        let api = SearchAPI {
            client: Client::new(),
            client_id: std::env::var("SPOTIFY_CLIENT_ID")?,
            client_secret: std::env::var("SPOTIFY_CLIENT_SECRET")?,
        };

        let token = api.get_token().await?;
        println!("Token: {}", token);
        assert!(!token.is_empty());
        Ok(())
    }

    #[tokio::test]
    #[ignore]
    async fn search_test() -> Result<()> {
        dotenv().ok();
        let api = SearchAPI {
            client: Client::new(),
            client_id: std::env::var("SPOTIFY_CLIENT_ID")?,
            client_secret: std::env::var("SPOTIFY_CLIENT_SECRET")?,
        };

        let token = api.get_token().await?;
        println!("Token: {}", token);
        assert!(!token.is_empty());
        let search_results = api.search_song(String::from("dont stop me now")).await?;
        println!("Search results: {:?}", search_results);

        Ok(())
    }
}

impl SearchAPI {
    async fn get_token(&self) -> Result<String> {
        let token_response: TokenResponse = self
            .client
            .post(ACCOUNTS_API_URL)
            .basic_auth(&self.client_id, Some(&self.client_secret))
            .form(&[("grant_type", "client_credentials")])
            .send()
            .await
            .context("Failed to request Spotify token!")?
            .error_for_status()
            .context("Status error!")?
            .json()
            .await
            .context("Failed to deserialize Spotify token!")?;

        Ok(token_response.access_token)
    }
    async fn search_song(&self, query: String) -> Result<Vec<Song>> {
        let token = self
            .get_token()
            .await
            .context("Failed to retrieve token!")?;
        let search: SearchResponse = self
            .client
            .get(SEARCH_API_URL)
            .bearer_auth(token)
            .query(&[("q", query), ("type", "track".to_string())])
            .send()
            .await
            .context("Failed to search songs!")?
            .error_for_status()
            .context("Status error")?
            .json()
            .await
            .context("Failed to deserialize search response")?;

        Ok(search.tracks.items)
    }
}

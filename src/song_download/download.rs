use anyhow::Result;
use rustifydl::{DownloadOptions, download_spotify};

struct DownloadAPI {
    client_secret: String,
    client_id: String,
}

#[cfg(test)]
mod tests {
    use anyhow::Result;
    use dotenv::dotenv;

    use crate::song_download::download::DownloadAPI;

    #[tokio::test]
    #[ignore]
    async fn test_download() -> Result<()> {
        dotenv().ok();
        let api = DownloadAPI {
            client_id: std::env::var("SPOTIFY_CLIENT_ID")?,
            client_secret: std::env::var("SPOTIFY_CLIENT_SECRET")?,
        };
        api.download("https://open.spotify.com/track/1NHWG8zxSEypSRF3UufrnO".to_string())
            .await
            .unwrap();
        Ok(())
    }
}

impl DownloadAPI {
    async fn download(&self, track_url: String) -> Result<()> {
        let options = DownloadOptions {
            url: track_url,
            client_id: String::from(&self.client_id),
            client_secret: String::from(&self.client_secret),
            output_dir: "downloads".into(),
            bitrate: "192k".into(),
            format: "mp3".into(),
            verbosity: "info".into(),
            no_tag: false,
            no_dupes: true,
            concurrent_downloads: 6,
        };
        download_spotify(options, "./yt-dlp".to_string())
            .await
            .unwrap();

        Ok(())
    }
}

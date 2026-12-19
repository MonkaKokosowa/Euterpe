use serde::Deserialize;

#[derive(Deserialize, Debug)]
pub(super) struct ExternalUrl {
    pub(super) spotify: String,
}
#[derive(Deserialize, Debug)]
pub(super) struct SearchResponse {
    pub(super) tracks: Tracks,
}
#[derive(Deserialize, Debug)]
pub(super) struct Tracks {
    pub(super) items: Vec<Song>,
}
#[derive(Deserialize, Debug)]
pub(super) struct Song {
    pub(super) external_urls: ExternalUrl,
    pub(super) album: Album,
    pub(super) artists: Vec<Artist>,
    pub(super) name: String,
}
#[derive(Deserialize, Debug)]
pub(super) struct Artist {
    pub(super) name: String,
}
#[derive(Deserialize, Debug)]
pub(super) struct Album {
    pub(super) images: Vec<Image>,
    pub(super) name: String,
}
#[derive(Deserialize, Debug)]
pub(super) struct Image {
    pub(super) height: u32,
    pub(super) width: u32,
    pub(super) url: String,
}

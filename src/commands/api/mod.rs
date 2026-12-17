mod asciinema;

pub struct StreamInfo {
    pub id: String,
    pub url: String,
    pub ws_producer_url: String,
}

pub trait ApiService {
    fn auth(&self);
    fn upload(&self, filepath: &str) -> Option<String>;
    /// Create a new live stream on the server (`POST /api/v1/streams`). Returns `StreamInfo`
    /// with the public viewer URL and the WebSocket producer URL to push events to.
    fn create_stream(&self) -> Option<StreamInfo>;
    /// Start a new live run on an *existing* stream (`PATCH /api/v1/streams/:id`).
    /// `stream_id` may be the numeric ID or the stream's URL token.
    fn resume_stream(&self, stream_id: &str) -> Option<StreamInfo>;
    /// Return the `Authorization` header value to authenticate WebSocket connections.
    fn get_auth_header(&self) -> String;
}

pub use asciinema::Asciinema;

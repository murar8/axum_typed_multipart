use axum::Router;
use axum::routing::post;
use axum_typed_multipart::{
    MultipartField, TryFromField, TryFromMultipart, TypedMultipart, TypedMultipartError,
    async_trait,
};

/// The size of an upload in bytes, measured without buffering it in memory.
#[derive(Debug)]
pub struct Size(pub usize);

#[async_trait]
impl TryFromField for Size {
    async fn try_from_field(mut field: MultipartField<'_>) -> Result<Self, TypedMultipartError> {
        let mut size = 0usize;
        // Fails once the field exceeds its size limit.
        while let Some(chunk) = field.chunk().await? {
            size = size.saturating_add(chunk.len());
        }
        Ok(Self(size))
    }
}

#[derive(Debug, TryFromMultipart)]
pub struct MultipartData {
    #[form_data(limit = "1KiB")]
    pub file: Size,
}

async fn test_multipart(multipart: TypedMultipart<MultipartData>) -> String {
    multipart.file.0.to_string()
}

pub fn app() -> Router {
    Router::new().route("/", post(test_multipart))
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let port = std::env::var("PORT").unwrap_or("0".into());
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{port}")).await?;
    let addr = listener.local_addr()?;
    println!("Listening on http://{addr}");
    axum::serve(listener, app()).await
}

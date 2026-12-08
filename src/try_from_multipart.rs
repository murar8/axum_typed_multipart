use crate::TypedMultipartError;
use async_trait::async_trait;
use axum::extract::Multipart;

/// Types that can be created from multipart form data.
///
/// Structs that implement this trait can be used with the [`TypedMultipart`](crate::TypedMultipart)
/// extractor to parse multipart requests into strongly-typed data structures.
///
/// ## Example
///
/// ```rust
/// use axum_typed_multipart::TryFromMultipart;
///
/// #[derive(TryFromMultipart)]
/// struct Data {
///     name: String,
/// }
/// ```
#[async_trait]
pub trait TryFromMultipart: Sized {
    /// Parses an instance from the multipart request body.
    async fn try_from_multipart(multipart: &mut Multipart) -> Result<Self, TypedMultipartError>;
}

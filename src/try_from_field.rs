use crate::TypedMultipartError;
use crate::multipart_field::MultipartField;
use async_trait::async_trait;

/// Types that can be created from a multipart field.
///
/// Required for all fields in structs deriving [`TryFromMultipart`](crate::TryFromMultipart).
/// See the [crate documentation](crate#getting-started) for the types supported out of the box.
#[async_trait]
pub trait TryFromField: Sized {
    /// Creates an instance from a multipart field.
    async fn try_from_field(field: MultipartField<'_>) -> Result<Self, TypedMultipartError>;
}

#![expect(deprecated, reason = "TryFromChunks is deprecated")]

use crate::try_from_bytes::TryFromBytes;
use crate::{FieldMetadata, MultipartField, TryFromField, TypedMultipartError};
use async_trait::async_trait;
use axum::body::Bytes;
use bytes::BytesMut;
use futures_core::stream::Stream;
use futures_util::stream::StreamExt as _;
use std::any::type_name;

/// Types that can be created from a [`Stream`] of [`Bytes`].
///
/// See the [crate documentation](crate#getting-started) for the types supported out of the box.
#[deprecated(
    since = "0.18.0",
    note = "implement `TryFromField` instead, `MultipartField` enforces size limits"
)]
#[async_trait]
pub trait TryFromChunks: Sized {
    /// Consume the input [`Stream`] of [`Bytes`] to create the supplied type.
    ///
    /// The `metadata` parameter contains information about the field.
    async fn try_from_chunks(
        chunks: impl Stream<Item = Result<Bytes, TypedMultipartError>> + Send + Sync + Unpin,
        metadata: FieldMetadata,
    ) -> Result<Self, TypedMultipartError>;
}

#[diagnostic::do_not_recommend]
#[async_trait]
impl<T> TryFromChunks for T
where
    T: TryFromBytes,
{
    async fn try_from_chunks(
        chunks: impl Stream<Item = Result<Bytes, TypedMultipartError>> + Send + Sync + Unpin,
        metadata: FieldMetadata,
    ) -> Result<Self, TypedMultipartError> {
        let field_name = metadata.name.clone().unwrap_or_default();
        let bytes = Bytes::try_from_chunks(chunks, metadata).await?;
        T::try_from_bytes(bytes).map_err(|source| TypedMultipartError::WrongFieldType {
            field_name,
            wanted_type: type_name::<T>().to_owned(),
            source,
        })
    }
}

// When removing `TryFromChunks`, port the impls in this file to `TryFromField`.
#[diagnostic::do_not_recommend]
#[async_trait]
impl<T> TryFromField for T
where
    T: TryFromChunks + Send + Sync,
{
    async fn try_from_field(field: MultipartField<'_>) -> Result<Self, TypedMultipartError> {
        let metadata = FieldMetadata::from(&field);
        T::try_from_chunks(field, metadata).await
    }
}

#[async_trait]
impl TryFromChunks for Bytes {
    async fn try_from_chunks(
        mut chunks: impl Stream<Item = Result<Bytes, TypedMultipartError>> + Send + Sync + Unpin,
        _: FieldMetadata,
    ) -> Result<Self, TypedMultipartError> {
        let mut bytes = BytesMut::new();

        while let Some(chunk) = chunks.next().await {
            let chunk = chunk?;
            bytes.extend_from_slice(&chunk);
        }

        Ok(bytes.freeze())
    }
}

#[cfg(feature = "tempfile_3")]
#[async_trait]
impl TryFromChunks for tempfile_3::NamedTempFile {
    async fn try_from_chunks(
        mut chunks: impl Stream<Item = Result<Bytes, TypedMultipartError>> + Send + Sync + Unpin,
        _: FieldMetadata,
    ) -> Result<Self, TypedMultipartError> {
        use tokio::io::AsyncWriteExt as _;
        let temp_file = tempfile_3::NamedTempFile::new().map_err(anyhow::Error::new)?;
        let std_file = temp_file.reopen().map_err(anyhow::Error::new)?;
        let mut async_file = tokio::fs::File::from_std(std_file);

        while let Some(chunk) = chunks.next().await {
            let chunk = chunk?;
            async_file.write_all(&chunk).await.map_err(anyhow::Error::new)?;
        }

        async_file.flush().await.map_err(anyhow::Error::new)?;

        Ok(temp_file)
    }
}

#[cfg(test)]
#[cfg_attr(all(coverage_nightly, test), coverage(off))]
mod tests {
    use super::*;
    use axum::extract::Multipart;
    use axum::http::StatusCode;
    use axum_test_helper::{Form, TestClient};
    use futures_util::stream;
    use std::fmt::Debug;
    #[cfg(feature = "tempfile_3")]
    use std::io::Read as _;

    fn create_chunks(
        value: impl Into<Bytes>,
    ) -> impl Stream<Item = Result<Bytes, TypedMultipartError>> + Send + Sync + Unpin {
        let mut chunks = Vec::<Result<Bytes, TypedMultipartError>>::new();

        for chunk in value.into().chunks(3) {
            chunks.push(Ok(Bytes::from(Vec::from(chunk))));
        }

        stream::iter(chunks)
    }

    async fn test_try_from_chunks_valid<T>(input: impl Into<Bytes>, expected: impl Into<T>)
    where
        T: TryFromChunks + PartialEq + Debug + Send + Sync + Unpin,
    {
        let chunks = create_chunks(input);
        let metadata = FieldMetadata { name: Some("test".into()), ..Default::default() };
        let res = T::try_from_chunks(chunks, metadata).await.unwrap();
        assert_eq!(res, expected.into());
    }

    async fn test_try_from_chunks_invalid<T>(input: impl Into<Bytes>)
    where
        T: TryFromChunks + PartialEq + Debug + Send + Sync + Unpin,
    {
        let chunks = create_chunks(input);
        let metadata = FieldMetadata { name: Some("test".into()), ..Default::default() };
        let res = T::try_from_chunks(chunks, metadata).await;
        assert!(
            matches!(res, Err(TypedMultipartError::WrongFieldType { ref field_name, .. }) if field_name == "test"),
            "{res:?}"
        );
    }

    #[tokio::test]
    async fn try_from_field() {
        let handler = async |mut multipart: Multipart| {
            let field = multipart.next_field().await.unwrap().unwrap();
            let res = String::try_from_field(MultipartField::new(field, None)).await;
            assert_eq!(res.unwrap(), "Hello, world!");
        };

        let form = Form::new().text("data", "Hello, world!");
        let res = TestClient::from_handler(handler).post("/").multipart(form).await;

        assert_eq!(res.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn try_from_chunks_bytes() {
        test_try_from_chunks_valid::<Bytes>("Hello, world!", "Hello, world!").await;
    }

    #[tokio::test]
    async fn try_from_chunks_string() {
        test_try_from_chunks_valid::<String>("asd", "asd").await;
        test_try_from_chunks_invalid::<String>(Bytes::from(vec![0x80])).await;
    }

    #[tokio::test]
    async fn try_from_chunks_i32() {
        test_try_from_chunks_invalid::<i32>("invalid").await;
    }

    #[cfg(feature = "tempfile_3")]
    #[tokio::test]
    async fn try_from_chunks_named_temp_file() {
        let chunks = create_chunks("Hello, dear world!");
        let metadata = FieldMetadata { name: Some("test".into()), ..Default::default() };
        let file = tempfile_3::NamedTempFile::try_from_chunks(chunks, metadata).await.unwrap();

        let mut buffer = String::new();
        file.reopen().unwrap().read_to_string(&mut buffer).unwrap();

        assert_eq!(buffer, "Hello, dear world!");
    }
}

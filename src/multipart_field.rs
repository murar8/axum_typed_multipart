use crate::{FieldMetadata, TypedMultipartError};
use axum::extract::multipart::Field;
use axum::http::HeaderMap;
use bytes::Bytes;
use futures_core::Stream;
use futures_util::StreamExt as _;
use std::pin::Pin;
use std::task::{Context, Poll, ready};

/// A multipart field that enforces an optional size limit while streaming its chunks.
#[derive(Debug)]
pub struct MultipartField<'a> {
    field: Field<'a>,
    limit_bytes: Option<usize>,
    size_bytes: Option<usize>, // `None` once the count overflows.
}

impl<'a> MultipartField<'a> {
    /// Wraps `field`, failing the stream once more than `limit_bytes` bytes are streamed.
    #[must_use]
    pub fn new(field: Field<'a>, limit_bytes: Option<usize>) -> Self {
        Self { field, limit_bytes, size_bytes: Some(0) }
    }

    /// See [`Field::name`].
    #[must_use]
    pub fn name(&self) -> Option<&str> {
        self.field.name()
    }

    /// See [`Field::file_name`].
    #[must_use]
    pub fn file_name(&self) -> Option<&str> {
        self.field.file_name()
    }

    /// See [`Field::content_type`].
    #[must_use]
    pub fn content_type(&self) -> Option<&str> {
        self.field.content_type()
    }

    /// See [`Field::headers`].
    #[must_use]
    pub fn headers(&self) -> &HeaderMap {
        self.field.headers()
    }

    /// The size limit this field enforces, or `None` if it is unlimited.
    #[must_use]
    pub fn limit_bytes(&self) -> Option<usize> {
        self.limit_bytes
    }

    /// See [`Field::chunk`].
    ///
    /// # Errors
    ///
    /// Fails if the body is malformed or the field exceeds its size limit.
    pub async fn chunk(&mut self) -> Result<Option<Bytes>, TypedMultipartError> {
        self.next().await.transpose() // Not `self.field.chunk()`, which skips the limit.
    }

    fn exceeded_limit(&self) -> Option<usize> {
        self.limit_bytes.filter(|&l| self.size_bytes.is_none_or(|s| s > l))
    }
}

impl From<&MultipartField<'_>> for FieldMetadata {
    fn from(field: &MultipartField<'_>) -> Self {
        Self::from(&field.field)
    }
}

impl Stream for MultipartField<'_> {
    type Item = Result<Bytes, TypedMultipartError>;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let item = ready!(self.field.poll_next_unpin(cx));
        Poll::Ready(item.map(|chunk| {
            let chunk = chunk?;
            self.size_bytes = self.size_bytes.and_then(|s| s.checked_add(chunk.len()));
            match self.exceeded_limit() {
                None => Ok(chunk),
                Some(limit_bytes) => {
                    let field_name = self.field.name().unwrap_or_default().to_owned();
                    Err(TypedMultipartError::FieldTooLarge { field_name, limit_bytes })
                },
            }
        }))
    }
}

#[cfg(test)]
#[cfg_attr(all(coverage_nightly, test), coverage(off))]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::extract::{FromRequest as _, Multipart};
    use axum::http::{Request, header};
    use futures_util::{FutureExt as _, TryStreamExt as _, stream};
    use std::convert::Infallible;

    /// Starts with a part named `a` (file `f.txt`, `text/plain`) containing `data`, followed by `rest`.
    async fn multipart(rest: impl Stream<Item = &'static str> + Send + 'static) -> Multipart {
        let disposition = r#"Content-Disposition: form-data; name="a"; filename="f.txt""#;
        let content_type = "Content-Type: text/plain";
        let part = ["--B", disposition, content_type, "", "data"].join("\r\n");
        let chunks = stream::iter([part]).chain(rest.map(String::from));
        let req = Request::builder()
            .header(header::CONTENT_TYPE, "multipart/form-data; boundary=B")
            .body(Body::from_stream(chunks.map(Ok::<_, Infallible>)))
            .unwrap();
        Multipart::from_request(req, &()).await.unwrap()
    }

    #[tokio::test]
    async fn stream_error() {
        let mut multipart = multipart(stream::empty()).await;
        let field = multipart.next_field().await.unwrap().unwrap();
        let mut field = MultipartField::new(field, None);
        let res = field.next().await.unwrap();

        assert!(matches!(res, Err(TypedMultipartError::InvalidRequestBody { .. })));
    }

    #[tokio::test]
    async fn continues_after_limit_error() {
        let mut multipart = multipart(stream::pending()).await;
        let field = multipart.next_field().await.unwrap().unwrap();
        let mut field = MultipartField::new(field, Some(1));
        let res = field.next().await.unwrap();

        assert!(matches!(res, Err(TypedMultipartError::FieldTooLarge { .. })));
        assert!(field.next().now_or_never().is_none()); // Still waiting on multer, not ended.
    }

    #[tokio::test]
    async fn metadata() {
        let mut multipart = multipart(stream::empty()).await;
        let field = multipart.next_field().await.unwrap().unwrap();
        let field = MultipartField::new(field, Some(4));

        assert_eq!(field.limit_bytes(), Some(4));
        assert_eq!(field.name(), Some("a"));
        assert_eq!(field.file_name(), Some("f.txt"));
        assert_eq!(field.content_type(), Some("text/plain"));
        assert_eq!(field.headers()[header::CONTENT_TYPE], "text/plain");
    }

    #[tokio::test]
    async fn chunk() {
        let mut multipart = multipart(stream::iter(["\r\n--B--\r\n"])).await;
        let field = multipart.next_field().await.unwrap().unwrap();
        let mut field = MultipartField::new(field, None);

        assert_eq!(field.chunk().await.unwrap().unwrap(), "data");
        assert!(field.chunk().await.unwrap().is_none());
    }

    #[tokio::test]
    async fn limit_boundary() {
        let read = async |limit_bytes| {
            let mut multipart = multipart(stream::iter(["\r\n--B--\r\n"])).await;
            let field = multipart.next_field().await.unwrap().unwrap();
            MultipartField::new(field, Some(limit_bytes)).try_collect::<Vec<_>>().await
        };

        assert_eq!(read(4).await.unwrap().concat(), b"data");
        assert!(matches!(
            read(3).await,
            Err(TypedMultipartError::FieldTooLarge { limit_bytes: 3, .. })
        ));
    }

    #[tokio::test]
    async fn size_overflow_exceeds_limit() {
        let mut multipart = multipart(stream::iter(["\r\n--B--\r\n"])).await;
        let field = multipart.next_field().await.unwrap().unwrap();
        let mut field = MultipartField::new(field, Some(usize::MAX));
        field.size_bytes = Some(usize::MAX - 1); // Streaming "data" overflows the counter.
        let res = field.next().await.unwrap();

        assert!(matches!(
            res,
            Err(TypedMultipartError::FieldTooLarge { limit_bytes: usize::MAX, .. })
        ));
    }
}

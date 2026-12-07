use crate::multipart_field::MultipartField;
use crate::{TryFromFieldWithState, TypedMultipartError};
use async_trait::async_trait;
use axum::extract::multipart::Field;
use axum::http::HeaderMap;

/// Additional information about the file supplied by the client in the request.
#[derive(Debug, Clone, Default)]
pub struct FieldMetadata {
    /// Name of the HTML field in the form.
    ///
    /// If the [`TryFromMultipart`](crate::TryFromMultipart) implementation for
    /// the struct where this field is used was generated using the derive macro
    /// it will make it safe to unwrap this value since the field name must
    /// always be present to allow for mapping it to a struct field.
    ///
    /// Extracted from the
    /// [`Content-Disposition`](https://developer.mozilla.org/en-US/docs/Web/HTTP/Headers/Content-Disposition)
    /// header.
    pub name: Option<String>,

    /// Original name of the file transmitted.
    ///
    /// The filename is always optional and must not be used blindly by the
    /// application: path information should be stripped, and conversion to the
    /// server file system rules should be done.
    ///
    /// Extracted from the
    /// [`Content-Disposition`](https://developer.mozilla.org/en-US/docs/Web/HTTP/Headers/Content-Disposition)
    /// header.
    pub file_name: Option<String>,

    /// MIME type of the field.
    ///
    /// Extracted from the
    /// [`Content-Type`](https://developer.mozilla.org/en-US/docs/Web/HTTP/Headers/Content-Type)
    /// header.
    pub content_type: Option<String>,

    /// HTTP headers sent with the field.
    pub headers: HeaderMap,
}

impl From<&Field<'_>> for FieldMetadata {
    fn from(field: &Field<'_>) -> Self {
        Self {
            name: field.name().map(String::from),
            file_name: field.file_name().map(String::from),
            content_type: field.content_type().map(String::from),
            headers: field.headers().clone(),
        }
    }
}

/// Wrapper that provides access to both field contents and metadata.
///
/// Useful for file uploads or any field where metadata (filename, content-type, headers)
/// is needed alongside the actual content.
///
/// Automatically implements [`TryFromField`](crate::TryFromField) when `T` implements it.
///
/// ## Example
///
/// ```rust
/// use axum_typed_multipart::{FieldData, TryFromMultipart};
///
/// #[derive(TryFromMultipart)]
/// struct Data {
///     data: FieldData<String>,
/// }
/// ```
#[derive(Debug)]
pub struct FieldData<T> {
    /// Headers and disposition information supplied with the field.
    pub metadata: FieldMetadata,
    /// The parsed field contents.
    pub contents: T,
}

#[async_trait]
impl<S, T> TryFromFieldWithState<S> for FieldData<T>
where
    S: Sync,
    T: TryFromFieldWithState<S>,
{
    async fn try_from_field_with_state(
        field: MultipartField<'_>,
        state: &S,
    ) -> Result<Self, TypedMultipartError> {
        let metadata = FieldMetadata::from(&field);
        let contents = T::try_from_field_with_state(field, state).await?;
        Ok(Self { metadata, contents })
    }
}

#[cfg(test)]
#[cfg_attr(all(coverage_nightly, test), coverage(off))]
mod tests {
    use super::*;
    use axum::Router;
    use axum::extract::Multipart;
    use axum::http::StatusCode;
    use axum::routing::post;
    use axum_test_helper::TestClient;
    use reqwest::multipart::{Form, Part};

    #[tokio::test]
    async fn field_data() {
        let handler = async |mut multipart: Multipart| {
            let field = multipart.next_field().await.unwrap().unwrap();
            let field = MultipartField::new(field, None);
            let field_data: FieldData<String> =
                FieldData::try_from_field_with_state(field, &()).await.unwrap();

            assert_eq!(field_data.metadata.name.unwrap(), "input_file");
            assert_eq!(field_data.metadata.file_name.unwrap(), "test.txt");
            assert_eq!(field_data.metadata.content_type.unwrap(), "text/plain");
            assert_eq!(field_data.metadata.headers["content-type"], "text/plain");
            assert_eq!(field_data.contents, "test");
        };

        let part = Part::text("test").file_name("test.txt").mime_str("text/plain").unwrap();

        let res = TestClient::new(Router::new().route("/", post(handler)))
            .post("/")
            .multipart(Form::new().part("input_file", part))
            .send()
            .await
            .unwrap();

        assert_eq!(res.status(), StatusCode::OK);
    }
}

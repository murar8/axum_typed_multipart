use crate::{TryFromMultipart, TypedMultipartError};
use async_trait::async_trait;
use axum::extract::Multipart;

/// Stateful variant of [`TryFromMultipart`] that provides access to application state during parsing.
///
/// This enables validation or transformation based on application-specific context.
///
/// ## Example
///
/// ```rust,no_run
#[cfg_attr(doc, doc = include_str!("../examples/state.rs"))]
/// ```
#[async_trait]
pub trait TryFromMultipartWithState<S>: Sized {
    /// Creates an instance from multipart data with access to application state.
    async fn try_from_multipart_with_state(
        multipart: &mut Multipart,
        state: &S,
    ) -> Result<Self, TypedMultipartError>;
}

#[async_trait]
impl<T, S> TryFromMultipartWithState<S> for T
where
    T: TryFromMultipart,
{
    async fn try_from_multipart_with_state(
        multipart: &mut Multipart,
        _state: &S,
    ) -> Result<Self, TypedMultipartError> {
        T::try_from_multipart(multipart).await
    }
}

#[cfg(test)]
#[cfg_attr(all(coverage_nightly, test), coverage(off))]
mod tests {
    use super::*;
    use axum::Router;
    use axum::routing::post;
    use axum_test::TestServer;
    use axum_test::multipart::MultipartForm;

    struct Data {
        name: String,
    }

    #[async_trait]
    impl TryFromMultipart for Data {
        async fn try_from_multipart(
            multipart: &mut Multipart,
        ) -> Result<Self, TypedMultipartError> {
            let field = multipart.next_field().await.unwrap().unwrap();
            Ok(Data { name: field.text().await.unwrap() })
        }
    }

    #[tokio::test]
    async fn try_from_multipart_with_state() {
        let handler = async |mut multipart: Multipart| {
            let res = Data::try_from_multipart_with_state(&mut multipart, &()).await;
            assert_eq!(res.unwrap().name, "Hello, world!");
        };
        TestServer::new(Router::new().route("/", post(handler)))
            .post("/")
            .multipart(MultipartForm::new().add_text("name", "Hello, world!"))
            .await
            .assert_status_ok();
    }
}

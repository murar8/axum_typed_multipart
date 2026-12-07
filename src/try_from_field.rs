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

/// Stateful variant of [`TryFromField`] that provides access to application state during parsing.
///
/// ## Example
///
/// ```rust,no_run
#[cfg_attr(doc, doc = include_str!("../examples/state.rs"))]
/// ```
#[async_trait]
pub trait TryFromFieldWithState<S>: Sized {
    /// Creates an instance from a field with access to application state.
    async fn try_from_field_with_state(
        field: MultipartField<'_>,
        state: &S,
    ) -> Result<Self, TypedMultipartError>;
}

#[async_trait]
impl<T, S> TryFromFieldWithState<S> for T
where
    T: TryFromField,
{
    async fn try_from_field_with_state(
        field: MultipartField<'_>,
        _state: &S,
    ) -> Result<Self, TypedMultipartError> {
        T::try_from_field(field).await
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
    use reqwest::multipart::Form;

    #[derive(Clone)]
    struct State(String);

    struct DataWithState(String);

    #[async_trait]
    impl TryFromFieldWithState<State> for DataWithState {
        async fn try_from_field_with_state(
            field: MultipartField<'_>,
            state: &State,
        ) -> Result<Self, TypedMultipartError> {
            let data = String::try_from_field(field).await?;
            Ok(Self(format!("{}, {}", state.0, data)))
        }
    }

    #[tokio::test]
    async fn try_from_field_with_state() {
        let handler = async |mut multipart: Multipart| {
            let field = multipart.next_field().await.unwrap().unwrap();
            let state = State("Hello".to_owned());
            let field = MultipartField::new(field, None);
            let res = DataWithState::try_from_field_with_state(field, &state).await;
            assert_eq!(res.unwrap().0, "Hello, world!");
        };

        let res = TestClient::new(Router::new().route("/", post(handler)))
            .post("/")
            .multipart(Form::new().text("data", "world!"))
            .send()
            .await
            .unwrap();

        assert_eq!(res.status(), StatusCode::OK);
    }
}

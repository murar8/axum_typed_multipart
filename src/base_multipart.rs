use crate::{TryFromMultipartWithState, TypedMultipartError};
use axum::extract::{FromRequest, Multipart, Request};
use axum::response::IntoResponse;
use std::marker::PhantomData;
use std::ops::{Deref, DerefMut};

/// Base extractor for multipart form data with custom error handling.
///
/// Implements [`FromRequest`] when `T` implements [`TryFromMultipart`](crate::TryFromMultipart)
/// and `R` implements [`IntoResponse`] and `From<TypedMultipartError>`.
///
/// ## Example
///
/// ```rust
/// use axum::http::StatusCode;
/// use axum_typed_multipart::{BaseMultipart, TryFromMultipart, TypedMultipartError};
///
/// #[derive(TryFromMultipart)]
/// struct Data {
///     name: String,
///     email: Option<String>,
///     url: Option<String>,
/// }
///
/// type CustomMultipart<T> = BaseMultipart<T, TypedMultipartError>;
///
/// async fn handle_data(data: CustomMultipart<Data>) -> StatusCode {
///     println!("name: {}", data.name);
///     println!("email: {}", data.email.as_deref().unwrap_or_default());
///     println!("url: {}", data.url.as_deref().unwrap_or_default());
///     StatusCode::OK
/// }
/// ```
pub struct BaseMultipart<T, R> {
    /// The parsed multipart form data.
    pub data: T,
    rejection: PhantomData<R>,
}

impl<T: std::fmt::Debug, R> std::fmt::Debug for BaseMultipart<T, R> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BaseMultipart")
            .field("data", &self.data)
            .field("rejection", &self.rejection)
            .finish()
    }
}

impl<T, R> Deref for BaseMultipart<T, R> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.data
    }
}

impl<T, R> DerefMut for BaseMultipart<T, R> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.data
    }
}

impl<S, T, R> FromRequest<S> for BaseMultipart<T, R>
where
    S: Send + Sync,
    T: TryFromMultipartWithState<S>,
    R: IntoResponse + From<TypedMultipartError>,
{
    type Rejection = R;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        let multipart = &mut Multipart::from_request(req, state).await.map_err(Into::into)?;
        let data = T::try_from_multipart_with_state(multipart, state).await?;
        Ok(Self { data, rejection: PhantomData })
    }
}

#[cfg(test)]
#[cfg_attr(all(coverage_nightly, test), coverage(off))]
mod tests {
    use super::*;
    use crate::TryFromMultipart;
    use async_trait::async_trait;
    use axum::Router;
    use axum::http::StatusCode;
    use axum::routing::post;
    use axum_test_helper::TestClient;
    use reqwest::multipart::Form;

    struct Data(String);

    #[async_trait]
    impl TryFromMultipart for Data {
        async fn try_from_multipart(
            multipart: &mut Multipart,
        ) -> Result<Self, TypedMultipartError> {
            match multipart.next_field().await? {
                Some(_) => Ok(Self(String::from("data"))),
                None => Err(TypedMultipartError::MissingField { field_name: "data".into() }),
            }
        }
    }

    async fn rejected(_: BaseMultipart<Data, TypedMultipartError>) {
        panic!("should never be called")
    }

    #[tokio::test]
    async fn typed_multipart() {
        async fn handler(BaseMultipart { data, .. }: BaseMultipart<Data, TypedMultipartError>) {
            assert_eq!(data.0, "data");
        }

        TestClient::new(Router::new().route("/", post(handler)))
            .post("/")
            .multipart(Form::new().text("data", "data"))
            .send()
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn invalid_request() {
        let res = TestClient::new(Router::new().route("/", post(rejected)))
            .post("/")
            .send()
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn missing_field() {
        let res = TestClient::new(Router::new().route("/", post(rejected)))
            .post("/")
            .multipart(Form::new())
            .send()
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    }

    #[test]
    fn debug() {
        let tm = BaseMultipart { data: 1, rejection: PhantomData::<()> };
        assert_eq!(format!("{tm:?}"), "BaseMultipart { data: 1, rejection: PhantomData<()> }");
    }

    #[test]
    fn deref() {
        #[derive(Debug, Clone, Eq, PartialEq)]
        struct Data {
            v0: String,
            v1: i32,
        }

        impl Data {
            fn modify(&mut self) {
                self.v0.push_str("modified");
                self.v1 += 1;
            }
        }

        let mut data = Data { v0: "DATA".into(), v1: 12 };
        let mut tm = BaseMultipart { data: data.clone(), rejection: PhantomData::<()> };
        assert_eq!(&*tm, &data);

        data.modify();
        tm.modify();
        assert_eq!(&*tm, &data);
    }
}

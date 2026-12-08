#![cfg_attr(coverage_nightly, feature(coverage_attribute))]
#![cfg_attr(coverage_nightly, coverage(off))]

//! In-process test client: requests are built with reqwest and dispatched to the router via
//! `oneshot`, without binding a port.

use axum::Router;
use axum::body::{Body, Bytes, to_bytes};
use axum::handler::Handler;
use axum::http::{self, HeaderName, Method, StatusCode};
use axum::routing::post;
pub use reqwest::multipart::{Form, Part};
use std::pin::Pin;
use tower::ServiceExt as _;

#[derive(Debug)]
#[must_use]
pub struct TestClient {
    router: Router,
}

impl TestClient {
    pub fn new(router: Router) -> Self {
        TestClient { router }
    }

    pub fn from_handler<H: Handler<T, ()>, T: 'static>(handler: H) -> Self {
        Self::new(Router::new().route("/", post(handler)))
    }

    pub fn get(&self, url: &str) -> RequestBuilder {
        self.request(Method::GET, url)
    }

    pub fn post(&self, url: &str) -> RequestBuilder {
        self.request(Method::POST, url)
    }

    fn request(&self, method: Method, url: &str) -> RequestBuilder {
        let inner = reqwest::Client::new().request(method, format!("http://localhost{url}"));
        RequestBuilder { router: self.router.clone(), inner }
    }
}

#[derive(Debug)]
#[must_use]
pub struct RequestBuilder {
    router: Router,
    inner: reqwest::RequestBuilder,
}

impl RequestBuilder {
    pub fn body<B: Into<reqwest::Body>>(mut self, body: B) -> Self {
        self.inner = self.inner.body(body);
        self
    }

    pub fn header(mut self, key: HeaderName, value: &str) -> Self {
        self.inner = self.inner.header(key, value);
        self
    }

    pub fn multipart(mut self, form: Form) -> Self {
        self.inner = self.inner.multipart(form);
        self
    }
}

impl IntoFuture for RequestBuilder {
    type IntoFuture = Pin<Box<dyn Future<Output = Self::Output>>>;
    type Output = TestResponse;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async {
            let req = self.inner.build().expect("invalid request");
            let req = http::Request::try_from(req).expect("unconvertible request").map(Body::new);
            let Ok(res) = self.router.oneshot(req).await;
            let status = res.status();
            let body =
                to_bytes(res.into_body(), usize::MAX).await.expect("unreadable response body");
            TestResponse { status, body }
        })
    }
}

#[derive(Debug)]
#[must_use]
pub struct TestResponse {
    status: StatusCode,
    body: Bytes,
}

impl TestResponse {
    #[must_use]
    pub const fn status(&self) -> StatusCode {
        self.status
    }

    /// # Panics
    ///
    /// Panics if the body is not valid UTF-8.
    #[must_use]
    pub fn text(&self) -> &str {
        std::str::from_utf8(&self.body).expect("non-utf8 response body")
    }
}

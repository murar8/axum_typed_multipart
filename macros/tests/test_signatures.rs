#![expect(unused_parens, reason = "parenthesized field type is not a path")]

use axum::Router;
use axum::http::StatusCode;
use axum::routing::post;
use axum_test_helper::TestClient;
use axum_typed_multipart::{TryFromMultipart, TypedMultipart};
use reqwest::multipart::Form;

/// The fields are declared this way to make sure the derive macro supports all
/// [`Option`] and [`Vec`] signatures.
///
/// Types passed through a `ty` fragment reach the derive macro wrapped in an
/// invisible group, which must not hide the signatures.
/// Field types that are neither plain paths nor groups are matched as required.
macro_rules! data {
    ($option:ty, $list:ty) => {
        #[derive(TryFromMultipart)]
        struct Data {
            option: Option<String>,
            std_option: std::option::Option<String>,
            core_option: core::option::Option<String>,
            vec: Vec<String>,
            std_vec: std::vec::Vec<String>,
            group_option: $option,
            group_vec: $list,
            paren: (String),
            qself: <String as ToOwned>::Owned,
        }
    };
}

data!(Option<String>, Vec<String>);

#[tokio::test]
async fn signatures() {
    let handler = async |TypedMultipart(data): TypedMultipart<Data>| {
        assert_eq!(data.option, Some(String::from("John")));
        assert_eq!(data.std_option, None);
        assert_eq!(data.core_option, None);
        assert_eq!(data.vec, vec!["Apple", "Orange"]);
        assert_eq!(data.std_vec, Vec::<String>::new());
        assert_eq!(data.group_option, None);
        assert_eq!(data.group_vec, vec!["item"]);
        assert_eq!(data.paren, "paren");
        assert_eq!(data.qself, "qself");
    };

    let form = Form::new()
        .text("option", "John")
        .text("vec", "Apple")
        .text("vec", "Orange")
        .text("group_vec", "item")
        .text("paren", "paren")
        .text("qself", "qself");

    let res = TestClient::new(Router::new().route("/", post(handler)))
        .post("/")
        .multipart(form)
        .send()
        .await
        .unwrap();

    assert_eq!(res.status(), StatusCode::OK);
}

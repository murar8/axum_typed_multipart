use axum::Router;
use axum::http::StatusCode;
use axum::routing::post;
use axum_test_helper::TestClient;
use axum_typed_multipart::{TryFromField, TryFromMultipart, TypedMultipart};
use reqwest::multipart::Form;

#[derive(Debug, PartialEq, TryFromField)]
#[try_from_field(rename_all = "UPPERCASE")]
pub enum Interest {
    #[field(rename = "RUNNING")]
    Jogging,
    Music,
    Programming,
}

#[derive(Debug, TryFromMultipart)]
pub struct Data {
    pub name: String,
    pub interests: Vec<Interest>,
}

#[tokio::test]
async fn enum_fields() {
    let handler = async |TypedMultipart(data): TypedMultipart<Data>| {
        assert_eq!(data.name, "John");
        assert_eq!(data.interests[0], Interest::Jogging);
        assert_eq!(data.interests[1], Interest::Music);
        assert_eq!(data.interests[2], Interest::Programming);
    };

    let form = Form::new()
        .text("name", "John")
        .text("interests", "RUNNING")
        .text("interests", "MUSIC")
        .text("interests", "PROGRAMMING");

    let res = TestClient::new(Router::new().route("/", post(handler)))
        .post("/")
        .multipart(form)
        .send()
        .await
        .unwrap();

    assert_eq!(res.status(), StatusCode::OK);
}

#[tokio::test]
async fn enum_invalid_value() {
    async fn handler(_: TypedMultipart<Data>) {
        panic!("should not be called");
    }

    let form = Form::new().text("name", "John").text("interests", "JOGGING");

    let res = TestClient::new(Router::new().route("/", post(handler)))
        .post("/")
        .multipart(form)
        .send()
        .await
        .unwrap();

    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    assert_eq!(res.text().await.unwrap(), "'JOGGING' is not a valid value for field 'interests'");
}

use axum::http::StatusCode;
use axum_test_helper::{Form, TestClient};
use axum_typed_multipart::{TryFromField, TryFromMultipart, TypedMultipart};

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

    let res = TestClient::from_handler(handler).post("/").multipart(form).await;

    assert_eq!(res.status(), StatusCode::OK);
}

#[tokio::test]
async fn enum_invalid_value() {
    let handler = async |_: TypedMultipart<Data>| unreachable!();

    let form = Form::new().text("name", "John").text("interests", "JOGGING");

    let res = TestClient::from_handler(handler).post("/").multipart(form).await;

    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    assert_eq!(res.text(), "'JOGGING' is not a valid value for field 'interests'");
}

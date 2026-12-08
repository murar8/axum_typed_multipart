use axum::http::StatusCode;
use axum_test_helper::{Form, TestClient};
use axum_typed_multipart::{TryFromMultipart, TypedMultipart};

#[derive(TryFromMultipart)]
#[try_from_multipart(strict)]
struct Data {
    name: String,
    items: Vec<String>,
    #[form_data(default)]
    default_value: String,
}

async fn rejected(_: TypedMultipart<Data>) {
    unreachable!()
}

#[tokio::test]
async fn strict() {
    async fn handler(TypedMultipart(data): TypedMultipart<Data>) {
        assert_eq!(data.name, "data");
        assert_eq!(data.items, vec!["bread", "cheese"]);
        assert_eq!(data.default_value, "default");
    }

    let form = Form::new()
        .text("name", "data")
        .text("items", "bread")
        .text("items", "cheese")
        .text("default_value", "default");
    let res = TestClient::from_handler(handler).post("/").multipart(form).await;

    assert_eq!(res.status(), StatusCode::OK);
}

#[tokio::test]
async fn strict_unknown_field() {
    let form = Form::new().text("unknown_field", "data");
    let res = TestClient::from_handler(rejected).post("/").multipart(form).await;

    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    assert_eq!(res.text(), "field 'unknown_field' is not expected");
}

#[tokio::test]
async fn strict_duplicate_field() {
    let form = Form::new().text("name", "data").text("name", "bar");
    let res = TestClient::from_handler(rejected).post("/").multipart(form).await;

    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    assert_eq!(res.text(), "field 'name' is already present");
}

#[tokio::test]
async fn strict_missing_field_name() {
    // TODO: The multipart/form-data spec allows for having fields without a
    // name, but reqwest does not support adding them to the form. Currently we
    // are only testing fields with empty name but not missing ones. We should
    // find a way to test this.
    let form = Form::new().text("", "data");

    let res = TestClient::from_handler(rejected).post("/").multipart(form).await;

    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    assert_eq!(res.text(), "field name is empty");
}

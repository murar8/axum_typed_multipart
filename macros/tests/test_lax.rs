use axum::http::StatusCode;
use axum_test_helper::{Form, TestClient};
use axum_typed_multipart::{TryFromMultipart, TypedMultipart};

#[derive(TryFromMultipart)]
struct Data {
    field: String,
}

#[tokio::test]
async fn field_order() {
    let handler = async |TypedMultipart(data): TypedMultipart<Data>| {
        assert_eq!(data.field, "baz");
    };

    // TODO: The multipart/form-data spec allows for having fields without a
    // name, but reqwest does not support adding them to the form. Currently we
    // are only testing fields with empty name but not missing ones. We should
    // find a way to test this.
    let form = Form::new()
        .text("field", "data")
        .text("field", "bar")
        .text("field", "baz")
        .text("unknown_field", "data") // should be ignored
        .text("", "data"); // should be ignored

    let res = TestClient::from_handler(handler).post("/").multipart(form).await;

    assert_eq!(res.status(), StatusCode::OK);
}

#[tokio::test]
async fn missing_field() {
    let handler = async |_: TypedMultipart<Data>| unreachable!();

    let form = Form::new().text("unknown_field", "data");
    let res = TestClient::from_handler(handler).post("/").multipart(form).await;

    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    assert_eq!(res.text(), "field 'field' is required");
}

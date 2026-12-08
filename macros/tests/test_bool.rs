use axum::http::StatusCode;
use axum_test_helper::{Form, TestClient};
use axum_typed_multipart::{TryFromMultipart, TypedMultipart};

#[derive(TryFromMultipart)]
struct Data {
    bool_field: bool,
}

#[tokio::test]
async fn bool_true() {
    let handler = async |TypedMultipart(data): TypedMultipart<Data>| assert!(data.bool_field);
    let client = TestClient::from_handler(handler);
    for field in ["true", "True", "TRUE", "1", "y", "Y", "yes", "Yes", "YES", "on", "On", "ON"] {
        let form = Form::new().text("bool_field", field);
        let res = client.post("/").multipart(form).await;
        assert_eq!(res.status(), StatusCode::OK);
    }
}

#[tokio::test]
async fn bool_false() {
    let handler = async |TypedMultipart(data): TypedMultipart<Data>| assert!(!data.bool_field);
    let client = TestClient::from_handler(handler);
    for field in ["false", "False", "FALSE", "0", "n", "N", "no", "No", "NO", "off", "Off", "OFF"] {
        let form = Form::new().text("bool_field", field);
        let res = client.post("/").multipart(form).await;
        assert_eq!(res.status(), StatusCode::OK);
    }
}

#[tokio::test]
async fn bool_invalid() {
    let handler = async |_: TypedMultipart<Data>| {};
    let form = Form::new().text("bool_field", "invalid");
    let res = TestClient::from_handler(handler).post("/").multipart(form).await;
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
}

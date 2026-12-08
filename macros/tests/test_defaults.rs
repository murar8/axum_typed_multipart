use axum::http::StatusCode;
use axum_test_helper::{Form, TestClient};
use axum_typed_multipart::{TryFromMultipart, TypedMultipart};

#[derive(TryFromMultipart)]
struct Data {
    #[form_data(default)]
    field: String,

    #[form_data(default)]
    optional_field: Option<String>,

    #[form_data(default)]
    list_field: Vec<String>,
}

#[tokio::test]
async fn defaults() {
    let handler = async |TypedMultipart(data): TypedMultipart<Data>| {
        assert_eq!(data.field, "");
        assert_eq!(data.optional_field, Option::default());
        assert_eq!(data.list_field, Vec::<String>::default());
    };

    let form = Form::new().text("data", "bar");
    let res = TestClient::from_handler(handler).post("/").multipart(form).await;

    assert_eq!(res.status(), StatusCode::OK);
}

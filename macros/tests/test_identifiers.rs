use axum::http::StatusCode;
use axum_test_helper::{Form, TestClient};
use axum_typed_multipart::{TryFromMultipart, TypedMultipart};

#[derive(TryFromMultipart)]
struct Data {
    standard: String,

    r#raw: String,

    #[form_data(field_name = "source")]
    renamed: String,
}

#[tokio::test]
async fn identifiers() {
    let handler = async |TypedMultipart(data): TypedMultipart<Data>| {
        assert_eq!(data.standard, "data");
        assert_eq!(data.r#raw, "bar");
        assert_eq!(data.renamed, "baz");
    };

    let form = Form::new().text("standard", "data").text("raw", "bar").text("source", "baz");

    let res = TestClient::from_handler(handler).post("/").multipart(form).await;

    assert_eq!(res.status(), StatusCode::OK);
}

#[derive(TryFromMultipart)]
#[try_from_multipart(rename_all = "camelCase")]
struct CamelCaseData {
    my_field: String,
}

#[tokio::test]
async fn rename_all() {
    let handler = async |TypedMultipart(data): TypedMultipart<CamelCaseData>| {
        assert_eq!(data.my_field, "value");
    };

    let form = Form::new().text("myField", "value");
    let res = TestClient::from_handler(handler).post("/").multipart(form).await;

    assert_eq!(res.status(), StatusCode::OK);
}

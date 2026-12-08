use axum::Router;
use axum::routing::post;
use axum_test::TestServer;
use axum_test::multipart::MultipartForm;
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

    let form = MultipartForm::new()
        .add_text("standard", "data")
        .add_text("raw", "bar")
        .add_text("source", "baz");

    TestServer::new(Router::new().route("/", post(handler)))
        .post("/")
        .multipart(form)
        .await
        .assert_status_ok();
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

    TestServer::new(Router::new().route("/", post(handler)))
        .post("/")
        .multipart(MultipartForm::new().add_text("myField", "value"))
        .await
        .assert_status_ok();
}

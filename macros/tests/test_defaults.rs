use axum::Router;
use axum::routing::post;
use axum_test::TestServer;
use axum_test::multipart::MultipartForm;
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

    TestServer::new(Router::new().route("/", post(handler)))
        .post("/")
        .multipart(MultipartForm::new().add_text("data", "bar"))
        .await
        .assert_status_ok();
}

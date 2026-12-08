use axum::Router;
use axum::routing::post;
use axum_test::TestServer;
use axum_test::multipart::MultipartForm;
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

    let form = MultipartForm::new()
        .add_text("field", "data")
        .add_text("field", "bar")
        .add_text("field", "baz")
        .add_text("unknown_field", "data") // should be ignored
        .add_text("", "data"); // should be ignored

    TestServer::new(Router::new().route("/", post(handler)))
        .post("/")
        .multipart(form)
        .await
        .assert_status_ok();
}

#[tokio::test]
async fn nameless_field() {
    let handler = async |TypedMultipart(data): TypedMultipart<Data>| {
        assert_eq!(data.field, "data");
    };

    let nameless = "--B\r\nContent-Disposition: form-data\r\n\r\nignored\r\n";
    let named = "--B\r\nContent-Disposition: form-data; name=\"field\"\r\n\r\ndata\r\n--B--\r\n";

    TestServer::new(Router::new().route("/", post(handler)))
        .post("/")
        .content_type("multipart/form-data; boundary=B")
        .bytes(format!("{nameless}{named}").into())
        .await
        .assert_status_ok();
}

#[tokio::test]
async fn missing_field() {
    async fn handler(_: TypedMultipart<Data>) {
        panic!("should not be called");
    }

    TestServer::new(Router::new().route("/", post(handler)))
        .post("/")
        .multipart(MultipartForm::new().add_text("unknown_field", "data"))
        .await
        .assert_status_bad_request()
        .assert_text("field 'field' is required");
}

use axum::Router;
use axum::routing::post;
use axum_test::TestServer;
use axum_test::multipart::MultipartForm;
use axum_typed_multipart::{TryFromMultipart, TypedMultipart};

#[derive(TryFromMultipart)]
#[try_from_multipart(strict)]
struct Data {
    name: String,
    items: Vec<String>,
    #[form_data(default)]
    default_value: String,
}

#[tokio::test]
async fn strict() {
    async fn handler(TypedMultipart(data): TypedMultipart<Data>) {
        assert_eq!(data.name, "data");
        assert_eq!(data.items, vec!["bread", "cheese"]);
        assert_eq!(data.default_value, "default");
    }

    let form = MultipartForm::new()
        .add_text("name", "data")
        .add_text("items", "bread")
        .add_text("items", "cheese")
        .add_text("default_value", "default");
    TestServer::new(Router::new().route("/", post(handler)))
        .post("/")
        .multipart(form)
        .await
        .assert_status_ok();
}

#[tokio::test]
async fn strict_unknown_field() {
    async fn handler(_: TypedMultipart<Data>) {
        panic!("should not be called");
    }

    TestServer::new(Router::new().route("/", post(handler)))
        .post("/")
        .multipart(MultipartForm::new().add_text("unknown_field", "data"))
        .await
        .assert_status_bad_request()
        .assert_text("field 'unknown_field' is not expected");
}

#[tokio::test]
async fn strict_duplicate_field() {
    async fn handler(_: TypedMultipart<Data>) {
        panic!("should not be called");
    }

    TestServer::new(Router::new().route("/", post(handler)))
        .post("/")
        .multipart(MultipartForm::new().add_text("name", "data").add_text("name", "bar"))
        .await
        .assert_status_bad_request()
        .assert_text("field 'name' is already present");
}

#[tokio::test]
async fn strict_missing_field_name() {
    async fn handler(_: TypedMultipart<Data>) {
        panic!("should not be called");
    }

    let server = TestServer::new(Router::new().route("/", post(handler)));
    let empty = server.post("/").multipart(MultipartForm::new().add_text("", "data"));
    let nameless = server
        .post("/")
        .content_type("multipart/form-data; boundary=B")
        .bytes("--B\r\nContent-Disposition: form-data\r\n\r\ndata\r\n--B--\r\n".into());
    for request in [empty, nameless] {
        request.await.assert_status_bad_request().assert_text("field name is empty");
    }
}

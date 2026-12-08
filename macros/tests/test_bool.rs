use axum::Router;
use axum::routing::post;
use axum_test::TestServer;
use axum_test::multipart::MultipartForm;
use axum_typed_multipart::{TryFromMultipart, TypedMultipart};

#[derive(TryFromMultipart)]
struct Data {
    bool_field: bool,
}

#[tokio::test]
async fn bool_valid() {
    let handler = async |TypedMultipart(data): TypedMultipart<Data>| data.bool_field.to_string();
    let server = TestServer::new(Router::new().route("/", post(handler)));
    for (expected, fields) in [
        (true, ["true", "True", "TRUE", "1", "y", "Y", "yes", "Yes", "YES", "on", "On", "ON"]),
        (false, ["false", "False", "FALSE", "0", "n", "N", "no", "No", "NO", "off", "Off", "OFF"]),
    ] {
        for field in fields {
            server
                .post("/")
                .multipart(MultipartForm::new().add_text("bool_field", field))
                .await
                .assert_text(expected.to_string());
        }
    }
}

#[tokio::test]
async fn bool_invalid() {
    TestServer::new(Router::new().route("/", post(async |_: TypedMultipart<Data>| {})))
        .post("/")
        .multipart(MultipartForm::new().add_text("bool_field", "invalid"))
        .await
        .assert_status_bad_request();
}

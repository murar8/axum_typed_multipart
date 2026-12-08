use axum::Router;
use axum::body::Bytes;
use axum::http::StatusCode;
use axum::routing::post;
use axum_test::TestServer;
use axum_test::multipart::MultipartForm;
use axum_typed_multipart::{TryFromMultipart, TypedMultipart};

#[expect(dead_code, reason = "fields never read")]
#[derive(TryFromMultipart)]
struct Data {
    default_unlimited: Option<Bytes>,

    #[form_data(limit = "16KiB")]
    limited: Option<Bytes>,

    #[form_data(limit = "unlimited")]
    unlimited: Option<Bytes>,
}

#[tokio::test]
async fn limit() {
    struct Test {
        field: &'static str,
        size: usize,
        status: StatusCode,
        error: Option<&'static str>,
    }

    let tests = [
        Test {
            field: "default_unlimited",
            size: 1000 * 1000 * 2, // 2MB (must be lower than the axum request limit)
            status: StatusCode::OK,
            error: None,
        },
        Test {
            field: "limited",
            size: 1024 * 16, // 16KiB
            status: StatusCode::OK,
            error: None,
        },
        Test {
            field: "limited",
            size: 1024 * 16 + 1, // 16.001KiB
            status: StatusCode::PAYLOAD_TOO_LARGE,
            error: Some("field 'limited' is larger than 16384 bytes"),
        },
        Test {
            field: "unlimited",
            size: 1000 * 1000 * 2, // 2MB (must be lower than the axum request limit)
            status: StatusCode::OK,
            error: None,
        },
    ];

    let server =
        TestServer::new(Router::new().route("/", post(async |_: TypedMultipart<Data>| {})));
    for Test { field, size, status, error } in tests {
        server
            .post("/")
            .multipart(MultipartForm::new().add_text(field, "x".repeat(size)))
            .await
            .assert_status(status)
            .assert_text(error.unwrap_or(""));
    }
}

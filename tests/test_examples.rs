use axum::http::StatusCode;
use axum_test::TestServer;
use axum_test::multipart::{MultipartForm, Part};

#[path = "../examples/basic.rs"]
#[expect(dead_code, reason = "used by example main")]
mod basic;

#[path = "../examples/custom_error.rs"]
#[expect(dead_code, reason = "used by example main")]
mod custom_error;

#[path = "../examples/custom_type.rs"]
#[expect(dead_code, reason = "used by example main")]
mod custom_type;

#[path = "../examples/state.rs"]
#[expect(dead_code, reason = "used by example main")]
mod state;

#[path = "../examples/type_safe_enums.rs"]
#[expect(dead_code, reason = "used by example main")]
mod type_safe_enums;

#[path = "../examples/upload.rs"]
#[expect(dead_code, reason = "used by example main")]
mod upload;

#[path = "../examples/utoipa.rs"]
#[expect(dead_code, reason = "used by example main")]
mod utoipa_example;

// basic.rs tests

#[tokio::test]
async fn basic_create_user_success() {
    TestServer::new(basic::app())
        .post("/users/create")
        .multipart(MultipartForm::new().add_text("first_name", "John").add_text("last_name", "Doe"))
        .await
        .assert_status(StatusCode::CREATED);
}

#[tokio::test]
async fn basic_create_user_missing_field() {
    TestServer::new(basic::app())
        .post("/users/create")
        .multipart(MultipartForm::new().add_text("first_name", "John"))
        .await
        .assert_status_bad_request();
}

// custom_error.rs tests

#[tokio::test]
async fn custom_error_success() {
    TestServer::new(custom_error::app())
        .post("/position/update")
        .multipart(MultipartForm::new().add_text("name", "item1").add_text("position", "42"))
        .await
        .assert_status_ok();
}

#[tokio::test]
async fn custom_error_missing_field() {
    TestServer::new(custom_error::app())
        .post("/position/update")
        .multipart(MultipartForm::new().add_text("name", "item1"))
        .await
        .assert_status_bad_request();
}

// custom_type.rs tests

#[tokio::test]
async fn custom_type_valid() {
    TestServer::new(custom_type::app())
        .post("/")
        .multipart(MultipartForm::new().add_text("file", "a\nb\n"))
        .await
        .assert_text("4");
}

#[tokio::test]
async fn custom_type_too_large() {
    TestServer::new(custom_type::app())
        .post("/")
        .multipart(MultipartForm::new().add_text("file", "\n".repeat(1025)))
        .await
        .assert_status_payload_too_large();
}

// state.rs tests

#[tokio::test]
async fn state_valid_role() {
    TestServer::new(state::app())
        .post("/user/update")
        .multipart(MultipartForm::new().add_text("role", "admin"))
        .await
        .assert_status_ok();
}

#[tokio::test]
async fn state_invalid_role() {
    TestServer::new(state::app())
        .post("/user/update")
        .multipart(MultipartForm::new().add_text("role", "superuser"))
        .await
        .assert_status_internal_server_error();
}

#[tokio::test]
async fn state_too_large() {
    TestServer::new(state::app())
        .post("/user/update")
        .multipart(MultipartForm::new().add_text("role", "a".repeat(101)))
        .await
        .assert_status_payload_too_large();
}

// type_safe_enums.rs tests

#[tokio::test]
async fn enum_valid() {
    TestServer::new(type_safe_enums::app())
        .post("/")
        .multipart(MultipartForm::new().add_text("name", "John").add_text("sex", "Male"))
        .await
        .assert_status_ok();
}

#[tokio::test]
async fn enum_invalid() {
    TestServer::new(type_safe_enums::app())
        .post("/")
        .multipart(MultipartForm::new().add_text("name", "Alex").add_text("sex", "Invalid"))
        .await
        .assert_status_bad_request();
}

// upload.rs tests

#[tokio::test]
async fn upload_success() {
    let image = Part::text("test content").file_name("test.txt");
    TestServer::new(upload::app())
        .post("/")
        .multipart(MultipartForm::new().add_part("image", image).add_text("author", "testuser"))
        .await
        .assert_status(StatusCode::CREATED);
}

#[tokio::test]
async fn upload_missing_file() {
    TestServer::new(upload::app())
        .post("/")
        .multipart(MultipartForm::new().add_text("author", "testuser"))
        .await
        .assert_status_bad_request();
}

// utoipa.rs tests

#[tokio::test]
async fn utoipa_upload() {
    let file = Part::text("hello").file_name("test.txt");
    TestServer::new(utoipa_example::app())
        .post("/upload")
        .multipart(MultipartForm::new().add_text("name", "John").add_part("file", file))
        .await
        .assert_status_ok();
}

#[tokio::test]
async fn utoipa_openapi_schema() {
    TestServer::new(utoipa_example::app()).get("/api-docs/openapi2.json").await.assert_status_ok();
}

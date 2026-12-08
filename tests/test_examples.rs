use axum::http::StatusCode;
use axum_test_helper::{Form, Part, TestClient};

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

#[cfg(feature = "tempfile_3")]
#[path = "../examples/upload.rs"]
#[expect(dead_code, reason = "used by example main")]
mod upload;

#[path = "../examples/utoipa.rs"]
#[expect(dead_code, reason = "used by example main")]
mod utoipa_example;

// basic.rs tests

#[tokio::test]
async fn basic_create_user_success() {
    let form = Form::new().text("first_name", "John").text("last_name", "Doe");
    let res = TestClient::new(basic::app()).post("/users/create").multipart(form).await;
    assert_eq!(res.status(), StatusCode::CREATED);
}

#[tokio::test]
async fn basic_create_user_missing_field() {
    let form = Form::new().text("first_name", "John");
    let res = TestClient::new(basic::app()).post("/users/create").multipart(form).await;
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
}

// custom_error.rs tests

#[tokio::test]
async fn custom_error_success() {
    let form = Form::new().text("name", "item1").text("position", "42");
    let res = TestClient::new(custom_error::app()).post("/position/update").multipart(form).await;
    assert_eq!(res.status(), StatusCode::OK);
}

#[tokio::test]
async fn custom_error_missing_field() {
    let form = Form::new().text("name", "item1");
    let res = TestClient::new(custom_error::app()).post("/position/update").multipart(form).await;
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
}

// custom_type.rs tests

#[tokio::test]
async fn custom_type_valid() {
    let form = Form::new().text("file", "a\nb\n");
    let res = TestClient::new(custom_type::app()).post("/").multipart(form).await;
    assert_eq!(res.text(), "4");
}

#[tokio::test]
async fn custom_type_too_large() {
    let form = Form::new().text("file", "\n".repeat(1025));
    let res = TestClient::new(custom_type::app()).post("/").multipart(form).await;
    assert_eq!(res.status(), StatusCode::PAYLOAD_TOO_LARGE);
}

// state.rs tests

#[tokio::test]
async fn state_valid_role() {
    let form = Form::new().text("role", "admin");
    let res = TestClient::new(state::app()).post("/user/update").multipart(form).await;
    assert_eq!(res.status(), StatusCode::OK);
}

#[tokio::test]
async fn state_invalid_role() {
    let form = Form::new().text("role", "superuser");
    let res = TestClient::new(state::app()).post("/user/update").multipart(form).await;
    assert_eq!(res.status(), StatusCode::INTERNAL_SERVER_ERROR);
}

#[tokio::test]
async fn state_too_large() {
    let form = Form::new().text("role", "a".repeat(101));
    let res = TestClient::new(state::app()).post("/user/update").multipart(form).await;
    assert_eq!(res.status(), StatusCode::PAYLOAD_TOO_LARGE);
}

// type_safe_enums.rs tests

#[tokio::test]
async fn enum_valid() {
    let form = Form::new().text("name", "John").text("sex", "Male");
    let res = TestClient::new(type_safe_enums::app()).post("/").multipart(form).await;
    assert_eq!(res.status(), StatusCode::OK);
}

#[tokio::test]
async fn enum_invalid() {
    let form = Form::new().text("name", "Alex").text("sex", "Invalid");
    let res = TestClient::new(type_safe_enums::app()).post("/").multipart(form).await;
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
}

// upload.rs tests

#[cfg(feature = "tempfile_3")]
#[tokio::test]
async fn upload_success() {
    let file_part = Part::bytes(b"test content".to_vec()).file_name("test.txt");
    let form = Form::new().part("image", file_part).text("author", "testuser");
    let res = TestClient::new(upload::app()).post("/").multipart(form).await;
    assert_eq!(res.status(), StatusCode::CREATED);
}

#[cfg(feature = "tempfile_3")]
#[tokio::test]
async fn upload_missing_file() {
    let form = Form::new().text("author", "testuser");
    let res = TestClient::new(upload::app()).post("/").multipart(form).await;
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
}

// utoipa.rs tests

#[tokio::test]
async fn utoipa_upload() {
    let file = Part::bytes(b"hello".to_vec()).file_name("test.txt");
    let form = Form::new().text("name", "John").part("file", file);
    let res = TestClient::new(utoipa_example::app()).post("/upload").multipart(form).await;
    assert_eq!(res.status(), StatusCode::OK);
}

#[tokio::test]
async fn utoipa_openapi_schema() {
    let res = TestClient::new(utoipa_example::app()).get("/api-docs/openapi2.json").await;
    assert_eq!(res.status(), StatusCode::OK);
}

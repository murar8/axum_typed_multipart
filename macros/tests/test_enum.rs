use axum::Router;
use axum::routing::post;
use axum_test::TestServer;
use axum_test::multipart::MultipartForm;
use axum_typed_multipart::{TryFromField, TryFromMultipart, TypedMultipart};

#[derive(Debug, PartialEq, TryFromField)]
#[try_from_field(rename_all = "UPPERCASE")]
pub enum Interest {
    #[field(rename = "RUNNING")]
    Jogging,
    Music,
    Programming,
}

#[derive(Debug, TryFromMultipart)]
pub struct Data {
    pub name: String,
    pub interests: Vec<Interest>,
}

#[tokio::test]
async fn enum_fields() {
    let handler = async |TypedMultipart(data): TypedMultipart<Data>| {
        assert_eq!(data.name, "John");
        assert_eq!(data.interests[0], Interest::Jogging);
        assert_eq!(data.interests[1], Interest::Music);
        assert_eq!(data.interests[2], Interest::Programming);
    };

    let form = MultipartForm::new()
        .add_text("name", "John")
        .add_text("interests", "RUNNING")
        .add_text("interests", "MUSIC")
        .add_text("interests", "PROGRAMMING");

    TestServer::new(Router::new().route("/", post(handler)))
        .post("/")
        .multipart(form)
        .await
        .assert_status_ok();
}

#[tokio::test]
async fn enum_invalid_value() {
    async fn handler(_: TypedMultipart<Data>) {
        panic!("should not be called");
    }

    let form = MultipartForm::new().add_text("name", "John").add_text("interests", "JOGGING");

    TestServer::new(Router::new().route("/", post(handler)))
        .post("/")
        .multipart(form)
        .await
        .assert_status_bad_request()
        .assert_text("'JOGGING' is not a valid value for field 'interests'");
}

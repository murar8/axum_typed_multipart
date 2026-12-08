use axum::Router;
use axum::routing::post;
use axum_test::TestServer;
use axum_test::multipart::MultipartForm;
use axum_typed_multipart::{
    FieldData, MultipartField, TryFromField as _, TryFromFieldWithState, TryFromMultipart,
    TypedMultipart, TypedMultipartError, anyhow, async_trait,
};

#[derive(Clone)]
struct AppState<T> {
    state_data: T,
}

struct Position(u32);

#[async_trait]
impl<T> TryFromFieldWithState<AppState<T>> for Position
where
    T: Into<u32> + Sync + Copy,
{
    async fn try_from_field_with_state(
        field: MultipartField<'_>,
        state: &AppState<T>,
    ) -> Result<Self, TypedMultipartError> {
        let position = u32::try_from_field(field).await?;
        if position >= state.state_data.into() {
            Ok(Position(position))
        } else {
            Err(TypedMultipartError::Other {
                source: anyhow::anyhow!(
                    "position must be greater than or equal to {}",
                    state.state_data.into()
                ),
            })
        }
    }
}

#[derive(TryFromMultipart)]
#[try_from_multipart(strict, state = AppState::<u32>)]
struct Data {
    name: FieldData<String>,
    items: Vec<String>,
    #[form_data(default)]
    default_value: String,
    position: FieldData<Position>,
}

#[tokio::test]
async fn state_valid() {
    async fn handler(TypedMultipart(data): TypedMultipart<Data>) {
        assert_eq!(data.name.contents, "data");
        assert_eq!(data.items, vec!["bread", "cheese"]);
        assert_eq!(data.default_value, "default");
        assert_eq!(data.position.contents.0, 20);
    }
    let form = MultipartForm::new()
        .add_text("name", "data")
        .add_text("items", "bread")
        .add_text("items", "cheese")
        .add_text("default_value", "default")
        .add_text("position", "20");
    TestServer::new(Router::new().route("/", post(handler)).with_state(AppState { state_data: 0 }))
        .post("/")
        .multipart(form)
        .await
        .assert_status_ok();
}

#[tokio::test]
async fn state_invalid() {
    async fn handler(_: TypedMultipart<Data>) {
        panic!("should not be called");
    }
    let form = MultipartForm::new()
        .add_text("name", "data")
        .add_text("items", "bread")
        .add_text("items", "cheese")
        .add_text("default_value", "default")
        .add_text("position", "5");
    let app = Router::new().route("/", post(handler)).with_state(AppState { state_data: 10 });
    TestServer::new(app)
        .post("/")
        .multipart(form)
        .await
        .assert_status_internal_server_error()
        .assert_text("position must be greater than or equal to 10");
}

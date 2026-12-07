use axum::Router;
use axum::http::StatusCode;
use axum::routing::post;
use axum_typed_multipart::{
    MultipartField, TryFromField as _, TryFromFieldWithState, TryFromMultipart, TypedMultipart,
    TypedMultipartError,
};

/// A field that validates its value against application state.
#[derive(Debug)]
struct ValidatedField(String);

/// Application state containing validation rules.
#[derive(Clone)]
struct State {
    allowed_values: Vec<String>,
}

#[async_trait::async_trait]
impl TryFromFieldWithState<State> for ValidatedField {
    async fn try_from_field_with_state(
        field: MultipartField<'_>,
        state: &State,
    ) -> Result<Self, TypedMultipartError> {
        let value = String::try_from_field(field).await?;

        if state.allowed_values.contains(&value) {
            Ok(ValidatedField(value))
        } else {
            let source = anyhow::anyhow!("Value '{value}' is not allowed");
            Err(TypedMultipartError::Other { source })
        }
    }
}

#[derive(TryFromMultipart)]
#[try_from_multipart(state = State)]
struct UpdateUserRequest {
    #[form_data(limit = "100B")]
    role: ValidatedField,
}

async fn update_user(TypedMultipart(data): TypedMultipart<UpdateUserRequest>) -> StatusCode {
    println!("User role updated to: '{}'", data.role.0);
    StatusCode::OK
}

pub fn app() -> Router {
    let allowed_roles = ["admin", "editor", "viewer", "guest"];
    let state = State { allowed_values: allowed_roles.into_iter().map(str::to_owned).collect() };
    Router::new().route("/user/update", post(update_user)).with_state(state)
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let port = std::env::var("PORT").unwrap_or("0".into());
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{port}")).await?;
    let addr = listener.local_addr()?;
    println!("Listening on http://{addr}");
    axum::serve(listener, app()).await
}

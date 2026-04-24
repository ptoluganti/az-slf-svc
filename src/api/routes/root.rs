#[utoipa::path(
    get,
    path = "/",
    tag = "health",
    responses(
        (status = 200, description = "Service status", body = String)
    )
)]
pub async fn root() -> &'static str {
    "User Service API"
}

pub mod routes;

use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(
    paths(
        routes::root::root,
        routes::users::create_user,
        routes::users::list_users,
        routes::users::get_user,
        routes::users::update_user,
        routes::users::delete_user,
    ),
    components(
        schemas(routes::users::UserPayload, routes::users::User)
    ),
    tags(
        (name = "health", description = "Health endpoints"),
        (name = "users", description = "User CRUD endpoints")
    )
)]
pub struct ApiDoc;

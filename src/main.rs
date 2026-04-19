use axum::{
    extract::State,
    http::StatusCode, 
    routing::{get, post},
    Json,
};
use serde::{Deserialize, Serialize};
use std::env;
use sqlx::{postgres::PgPoolOptions, PgPool, FromRow};

#[derive(Deserialize)]
struct UserPayload {
    name: String,
    email: String,
}

#[derive(Serialize, FromRow)]
struct User {
    id: i32,
    name: String,
    email: String,
}



#[tokio::main]
async fn main() {

    dotenvy::dotenv().ok();
    let db_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let pool = match PgPoolOptions::new()
        // .max_connections(5)
        .connect(&db_url)
        .await
    {
        Ok(pool) => pool,
        Err(primary_err) => {
            if db_url.contains("@postgres:") {
                let fallback_db_url = db_url.replacen("@postgres:", "@localhost:", 1);
                eprintln!(
                    "DATABASE_URL host 'postgres' is not resolvable from host machine; retrying with localhost"
                );
                PgPoolOptions::new()
                    .connect(&fallback_db_url)
                    .await
                    .unwrap_or_else(|fallback_err| {
                        panic!(
                            "Failed to create pool with original DATABASE_URL ({primary_err}) and localhost fallback ({fallback_err})"
                        )
                    })
            } else {
                panic!("Failed to create pool: {primary_err}")
            }
        }
    };

    sqlx::migrate!("./migrations").run(&pool).await.expect("Failed to run migrations");

    let app = axum::Router::new()
        .route("/", get(root))
        .route("/users", post(create_user).get(list_users))
        .route("/users/{id}", get(get_user).put(update_user).delete(delete_user))
        .with_state(pool);

    // run our app with hyper, listening globally on port 8000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8000").await.unwrap();
    println!("🚀 Server running on http://0.0.0.0:8000");
    axum::serve(listener, app).await.unwrap();
}

// Handler for the root endpoint
async fn root() -> &'static str {
    "User Service API"
}

async fn create_user(
    State(pool): State<PgPool>,
    Json(payload): Json<UserPayload>,
) -> Result<Json<User>, (StatusCode, String)> {
    let user = sqlx::query_as::<_, User>("INSERT INTO users (name, email) VALUES ($1, $2) RETURNING id, name, email")
        .bind(payload.name)
        .bind(payload.email)
        .fetch_one(&pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(user))
}


// list users
async fn list_users(State(pool): State<PgPool>) -> Result<Json<Vec<User>>, (StatusCode, String)> {
    sqlx::query_as::<_, User>("SELECT id, name, email FROM users")
        .fetch_all(&pool)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))
}

// get user by id
async fn get_user(
    State(pool): State<PgPool>,
    axum::extract::Path(id): axum::extract::Path<i32>,
) -> Result<Json<User>, (StatusCode, String)> {
    sqlx::query_as::<_, User>("SELECT id, name, email FROM users WHERE id = $1")
        .bind(id)
        .fetch_one(&pool)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::NOT_FOUND, e.to_string()))
}

// update user by id
async fn update_user(
    State(pool): State<PgPool>,
    axum::extract::Path(id): axum::extract::Path<i32>,
    Json(payload): Json<UserPayload>,
) -> Result<Json<User>, (StatusCode, String)> {
    sqlx::query_as::<_, User>("UPDATE users SET name = $1, email = $2 WHERE id = $3 RETURNING id, name, email")
        .bind(payload.name)
        .bind(payload.email)
        .bind(id)
        .fetch_one(&pool)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))
}

// delete user by id
async fn delete_user(
    State(pool): State<PgPool>,
    axum::extract::Path(id): axum::extract::Path<i32>,
) -> Result<StatusCode, (StatusCode, String)> {
    sqlx::query("DELETE FROM users WHERE id = $1")
        .bind(id)
        .execute(&pool)
        .await
        .map(|_| StatusCode::NO_CONTENT)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))
}

// --- IGNORE ---

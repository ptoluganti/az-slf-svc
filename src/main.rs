use std::env;
use sqlx::postgres::PgPoolOptions;

mod api;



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

    let app = api::routes::create_router(pool);

    // run our app with hyper, listening globally on port 8000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8000").await.unwrap();
    println!("🚀 Server running on http://0.0.0.0:8000");
    axum::serve(listener, app).await.unwrap();
}

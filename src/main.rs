use axum::Router;
use http::{Method, header::AUTHORIZATION, header::CONTENT_TYPE};
use sqlx::postgres::PgPoolOptions;
use tokio;
use tokio::net::TcpListener;
use tower_http::cors::{Any, CorsLayer};
mod config;
mod dtos;
mod models;
use tracing_subscriber::{EnvFilter, layer::SubscriberExt, util::SubscriberInitExt};

use crate::router::auth::users_router;
mod router;

#[derive(Clone)]
pub struct AppState {
    pub pool: sqlx::Pool<sqlx::Postgres>,
}

#[tokio::main]
async fn main() {
    dotenv::dotenv().ok();
    tracing_subscriber::registry()
        .with(
            EnvFilter::from_default_env()
                .add_directive("axum=info".parse().unwrap())
                .add_directive("sqlx::query=warn".parse().unwrap()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = config::config::Config::init();
    let pool = match PgPoolOptions::new()
        .max_connections(5)
        .connect(&config.database_url)
        .await
    {
        Ok(pool) => pool,
        Err(e) => {
            eprintln!("Failed to connect to the database: {}", e);
            std::process::exit(1);
        }
    };

    let state = AppState { pool };

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
        .allow_headers([AUTHORIZATION, CONTENT_TYPE]);
    //.allow_credentials(true);

    let app: Router = Router::new()
        .layer(cors)
        .with_state(state)
        .nest("/users", users_router());
    
    let addr = format!("0.0.0.0:{}", config.port);
    let listener: TcpListener = TcpListener::bind(&addr).await.unwrap();
    println!("listening on http://{addr}");

    axum::serve(listener, app).await.unwrap();
}

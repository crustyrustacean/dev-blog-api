// src/lib/service.rs

// dependencies
use crate::config::AppConfig;
use crate::routes::{
    health_check,
    home::get_home,
    login::get_login_form,
    openapi,
    storage::{storage_check, storage_list},
};
use crate::state::AppState;
use crate::telemetry::MakeRequestUuid;
use axum::{Router, http::HeaderName, routing::get};
use tokio::net::TcpListener;
use tower::ServiceBuilder;
use tower_http::{
    cors::{Any, CorsLayer},
    request_id::{PropagateRequestIdLayer, SetRequestIdLayer},
    services::ServeDir,
    trace::{DefaultMakeSpan, DefaultOnResponse, TraceLayer},
};
use tracing::Level;

// struct type to represent the application
pub struct App {
    pub config: AppConfig,
    pub router: Router,
}

// methods for the DevBlogApiService  type
impl App {
    // create a new application instance
    pub fn new(config: AppConfig, state: AppState) -> Self {
        let router = Self::build_router(state);
        Self { config, router }
    }

    pub fn build_router(state: AppState) -> Router {
        // define the tracing layer
        let trace_layer = TraceLayer::new_for_http()
            .make_span_with(
                DefaultMakeSpan::new()
                    .include_headers(true)
                    .level(Level::INFO),
            )
            .on_response(DefaultOnResponse::new().include_headers(true));

        // define a layer to handle CORS (Cross Origin Resource Sharing)
        let cors = CorsLayer::new().allow_methods(Any).allow_origin(Any);

        // build the router and wrap it with CORS and the telemetry layers
        let x_request_id = HeaderName::from_static("x-request-id");
        Router::new()
            .route("/home", get(get_home))
            .route("/login", get(get_login_form))
            .route("/health_check", get(health_check))
            .route("/storage_check", get(storage_check))
            .route("/storage_list", get(storage_list))
            .route("/docs/openapi.json", get(openapi))
            .fallback_service(ServeDir::new("static"))
            .with_state(state)
            .layer(cors)
            .layer(
                ServiceBuilder::new()
                    .layer(SetRequestIdLayer::new(
                        x_request_id.clone(),
                        MakeRequestUuid,
                    ))
                    .layer(trace_layer)
                    .layer(PropagateRequestIdLayer::new(x_request_id)),
            )
    }

    // run the application until stopped (utility function to faciliate local integration testing)
    pub async fn run_until_stopped(self, listener: TcpListener) -> Result<(), anyhow::Error> {
        axum::serve(listener, self.router).await?;
        Ok(())
    }
}

// tests/api/helpers.rs

// types and functions used across all integration tests

// dependencies
use dev_blog_api_lib::config::AppConfig;
use dev_blog_api_lib::startup::App;
use dev_blog_api_lib::state::AppState;
use dev_blog_api_lib::telemetry::{get_subscriber, init_subscriber};
use reqwest::Client;
use std::env::var;
use std::io::{sink, stdout};
use std::sync::LazyLock;
use tokio::net::TcpListener;

// static constant which creates one instance of tracing
static TRACING: LazyLock<()> = LazyLock::new(|| {
    let default_filter_level = "info".to_string();
    let subscriber_name = "test".to_string();
    if var("TEST_LOG").is_ok() {
        let subscriber = get_subscriber(subscriber_name, default_filter_level, stdout);
        init_subscriber(subscriber);
    } else {
        let subscriber = get_subscriber(subscriber_name, default_filter_level, sink);
        init_subscriber(subscriber);
    }
});

// struct type which models a test application
#[allow(dead_code)]
pub struct TestApp {
    pub address: String,
    pub port: u16,
    pub client: Client,
}

// helper function which builds and returns a test application
pub async fn spawn_app() -> TestApp {
    // ensure that the tracing is only initialized once
    LazyLock::force(&TRACING);

    // set up the configuration
    let app_config =
        AppConfig::try_from(secrets).expect("Unable to build the configuration from secrets.");

    // set up the app state
    let app_state = AppState::new();

    // create the test application
    let application = App::new(app_config, app_state);

    // create a listener
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("Failed to bind port.");

    // get the address and port from the listener
    let addr = listener
        .local_addr()
        .expect("Unable to obtain the address of the listener.");
    let port = addr.port();

    // spawn the application
    tokio::spawn(application.run_until_stopped(listener));

    // build a client to make requests
    let client = Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .unwrap();

    TestApp {
        address: format!("http://127.0.0.1:{}", port),
        port,
        client,
    }
}

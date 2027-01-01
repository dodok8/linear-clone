use std::sync::Arc;

use axum::{
    Router,
    extract::State,
    http::{HeaderMap, HeaderValue, Method, header::{ACCEPT, AUTHORIZATION, CONTENT_TYPE, COOKIE}},
    routing::get,
};
use necrassrs::{Schema, Valid};
use necrassrs_axum::{GraphQLRequest, GraphQLResponse, graphiql_html, negotiate_response};
use tower_http::cors::CorsLayer;

mod generated;
mod options;
mod resolvers;

#[derive(Debug, Clone, Default)]
pub struct AppContext {
    pub cookie: Option<String>,
    pub authorization: Option<String>,
}

struct AppState {
    schema: Valid<Schema>,
    dispatcher: generated::dispatch::SchemaDispatcher<resolvers::Query>,
    execution_options: necrassrs::ExecutionOptions,
}

async fn graphql(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    GraphQLRequest(request): GraphQLRequest,
) -> GraphQLResponse {
    let context = AppContext {
        cookie: headers
            .get(COOKIE)
            .and_then(|v| v.to_str().ok())
            .map(ToOwned::to_owned),
        authorization: headers
            .get(AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .map(ToOwned::to_owned),
    };
    GraphQLResponse(
        necrassrs::execute_with_options(
            &state.schema,
            &request,
            &state.dispatcher,
            &context,
            state.execution_options,
        )
        .await,
    )
}

fn app() -> Router {
    let schema = Schema::parse_and_validate(generated::SDL, "embedded.graphql").unwrap();
    let state = Arc::new(AppState {
        schema,
        dispatcher: generated::dispatch::SchemaDispatcher::new(resolvers::Query),
        execution_options: options::execution_options(),
    });
    let cors = CorsLayer::new()
        .allow_origin([
            HeaderValue::from_static("http://127.0.0.1:3000"),
            HeaderValue::from_static("http://localhost:3000"),
        ])
        .allow_credentials(true)
        .allow_methods([Method::GET, Method::POST, Method::OPTIONS])
        .allow_headers([ACCEPT, AUTHORIZATION, CONTENT_TYPE]);
    Router::new()
        .route(
            "/graphql",
            get(graphql)
                .post(graphql)
                .route_layer(axum::middleware::from_fn(negotiate_response)),
        )
        .route("/graphiql", get(|| async { graphiql_html("/graphql") }))
        .layer(cors)
        .with_state(state)
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:5100").await?;
    axum::serve(listener, app()).await
}

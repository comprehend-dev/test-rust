use lambda_runtime::{run, service_fn, Error, LambdaEvent};
use serde::{Deserialize, Serialize};
use tracing::info;

#[derive(Deserialize)]
struct Request {
    name: Option<String>,
    operation: Option<String>,
}

#[derive(Serialize)]
struct Response {
    req_id: String,
    msg: String,
    result: Option<serde_json::Value>,
}

async fn function_handler(event: LambdaEvent<Request>) -> Result<Response, Error> {
    let name = event.payload.name.as_deref().unwrap_or("World");
    let operation = event.payload.operation.as_deref().unwrap_or("greet");
    
    info!("Processing request for: {} with operation: {}", name, operation);
    
    let result = match operation {
        "greet" => Some(serde_json::json!({
            "greeting": format!("Hello, {}!", name)
        })),
        "count" => Some(serde_json::json!({
            "count": name.len()
        })),
        _ => None,
    };

    let resp = Response {
        req_id: event.context.request_id,
        msg: format!("Processed operation '{}' for '{}'", operation, name),
        result,
    };

    Ok(resp)
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .with_target(false)
        .without_time()
        .init();

    run(service_fn(function_handler)).await
}
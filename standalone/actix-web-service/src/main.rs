use actix_web::{web, App, HttpResponse, HttpServer, Result};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct ApiResponse {
    message: String,
    data: Option<serde_json::Value>,
}

#[derive(Serialize, Deserialize)]
struct CreateItemRequest {
    name: String,
    description: String,
}

async fn health() -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json(ApiResponse {
        message: "Service is healthy".to_string(),
        data: None,
    }))
}

async fn get_items() -> Result<HttpResponse> {
    let items = vec![
        serde_json::json!({"id": 1, "name": "Item 1"}),
        serde_json::json!({"id": 2, "name": "Item 2"}),
    ];
    
    Ok(HttpResponse::Ok().json(ApiResponse {
        message: "Items retrieved successfully".to_string(),
        data: Some(serde_json::json!(items)),
    }))
}

async fn create_item(item: web::Json<CreateItemRequest>) -> Result<HttpResponse> {
    Ok(HttpResponse::Created().json(ApiResponse {
        message: "Item created successfully".to_string(),
        data: Some(serde_json::json!({
            "id": 123,
            "name": item.name,
            "description": item.description
        })),
    }))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    env_logger::init();

    println!("Starting Actix Web service on port 8080");

    HttpServer::new(|| {
        App::new()
            .route("/health", web::get().to(health))
            .route("/items", web::get().to(get_items))
            .route("/items", web::post().to(create_item))
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}
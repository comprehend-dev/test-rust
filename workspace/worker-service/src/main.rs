use tokio::time::{sleep, Duration};
use shared_models::User;
use utils::helpers::generate_id;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    println!("Starting background worker service...");

    loop {
        process_background_job().await?;
        sleep(Duration::from_secs(30)).await;
    }
}

async fn process_background_job() -> anyhow::Result<()> {
    println!("Processing background job...");
    
    let user = User {
        id: generate_id(),
        name: "Background User".to_string(),
        email: "bg@example.com".to_string(),
    };
    
    println!("Processed user: {}", user.name);
    Ok(())
}
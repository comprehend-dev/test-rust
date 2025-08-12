use clap::{Parser, Subcommand};
use shared_models::User;
use utils::helpers::generate_id;

#[derive(Parser)]
#[command(name = "cli-tool")]
#[command(about = "A CLI tool for user management")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    CreateUser {
        #[arg(short, long)]
        name: String,
        #[arg(short, long)]
        email: String,
    },
    ListUsers,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::CreateUser { name, email } => {
            let user = User {
                id: generate_id(),
                name,
                email,
            };
            println!("Created user: {} ({})", user.name, user.id);
        }
        Commands::ListUsers => {
            println!("Listing all users...");
        }
    }

    Ok(())
}
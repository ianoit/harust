use clap::{Parser, Subcommand};
use std::process::Command;

#[derive(Parser)]
#[command(name = "artisan")]
#[command(about = "Harust Application CLI", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Start the development server (cargo run --bin harust)
    Serve,
    
    /// Run database migrations
    Migrate,
    
    /// Seed the database
    DbSeed,
    
    /// Create a new controller
    #[command(name = "make:controller")]
    MakeController {
        name: String,
    },
    
    /// Create a new model
    #[command(name = "make:model")]
    MakeModel {
        name: String,
    },
}

fn main() {
    let cli = Cli::parse();

    match &cli.command {
        Commands::Serve => {
            println!("Starting server...");
            Command::new("cargo")
                .arg("run")
                .arg("--bin")
                .arg("harust")
                .status()
                .expect("Failed to start server");
        },
        Commands::Migrate => {
            // In a real implementation this would run `sea-orm-cli` or a generic migration logic
            println!("Running migrations...");
            // Command::new("sea-orm-cli").arg("migrate").arg("up")...
        },
        Commands::DbSeed => {
            println!("Seeding database...");
        },
        Commands::MakeController { name } => {
            println!("Creating controller: {}", name);
            // Logic to create controller file...
        },
        Commands::MakeModel { name } => {
            println!("Creating model: {}", name);
            // Logic to create model file...
        },
    }
}

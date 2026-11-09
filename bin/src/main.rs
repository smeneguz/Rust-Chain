use clap::{Parser, Subcommand};
use commands::{create_config, generate_keypair, run};

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    GenerateKeypair(generate_keypair::Args),
    CreateConfig(create_config::Args),
    Run(run::Args),
}

pub mod commands;
pub mod config;

fn main() {
    env_logger::init();

    let cli = Cli::parse();

    match &cli.command {
        Commands::GenerateKeypair(args) => {
            generate_keypair::exec(args);
        }
        Commands::CreateConfig(args) => {
            create_config::exec(args);
        }
        Commands::Run(args) => {
            run::exec(args);
        }
    }
}

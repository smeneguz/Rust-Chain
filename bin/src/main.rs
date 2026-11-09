use clap::{Parser, Subcommand};
use commands::generate_keypair;

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    GenerateKeypair(generate_keypair::Args),
}

pub mod commands;

fn main() {
    env_logger::init();

    let cli = Cli::parse();

    match &cli.command {
        Commands::GenerateKeypair(args) => {
            generate_keypair::exec(args);
        }
    }
}

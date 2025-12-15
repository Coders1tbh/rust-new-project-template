// A command-line interface for the Marco-Polo Game

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    version = "1.0",
    author = "coders1tbh",
    about = "A Marco-Polo Game CLI"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    Play {
        #[arg(short, long)]
        name: String,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Some(Commands::Play { name }) => {
            let result = hello_marco::marco_response(&name);
            println!("{result}");
        }
        None => {
            println!("No command provided. Try: hello-marco play --name Marco");
        }
    }
}

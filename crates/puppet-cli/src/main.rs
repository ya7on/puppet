use std::path::PathBuf;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "puppet",
    version,
    about = "Build 3D models from Puppet source files"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Compile a .puppet file into a .glb model (not implemented yet).
    Bake {
        /// Path to the .puppet source file.
        #[arg(env = "PUPPET_INPUT")]
        input: PathBuf,
    },
}

fn main() {
    match Cli::parse().command {
        Command::Bake { input } => {
            eprintln!("bake is not implemented yet. Input: {}", input.display());
        }
    }
}

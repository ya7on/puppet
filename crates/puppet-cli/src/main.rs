mod bake;

use std::{path::PathBuf, process::ExitCode};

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
    /// Compile a .puppet file into a .glb model.
    Bake {
        /// Path to the .puppet source file.
        #[arg(env = "PUPPET_INPUT")]
        input: PathBuf,

        /// Output path. Defaults to the input path with a .glb extension.
        #[arg(short, long, env = "PUPPET_OUTPUT")]
        output: Option<PathBuf>,
    },
}

fn main() -> ExitCode {
    match Cli::parse().command {
        Command::Bake { input, output } => {
            let output = output.unwrap_or_else(|| input.with_extension("glb"));
            match bake::run(&input, &output) {
                Ok(status) => status,
                Err(error) => {
                    eprintln!("error: {error}");
                    ExitCode::FAILURE
                }
            }
        }
    }
}

mod bake;
mod error;

use std::{
    io::{self, Write},
    path::PathBuf,
    process::ExitCode,
};

use clap::{Parser, Subcommand};
use puppet_parser::DiagnosticCode;

fn error_reference() -> String {
    format!("Look up error codes at {}", DiagnosticCode::CATALOG_URL)
}

#[derive(Parser)]
#[command(
    name = "puppet",
    version,
    about = "Build 3D models from Puppet source files",
    after_help = error_reference()
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Compile a .puppet file into a .glb model.
    #[command(after_help = error_reference())]
    Bake {
        /// Path to the .puppet source file.
        #[arg(env = "PUPPET_INPUT")]
        input: PathBuf,

        /// Output path. Defaults to the input path with a .glb extension.
        #[arg(short, long, env = "PUPPET_OUTPUT")]
        output: Option<PathBuf>,

        /// Open the generated model in the default application.
        #[arg(long)]
        open: bool,
    },
}

fn main() -> ExitCode {
    match Cli::parse().command {
        Command::Bake {
            input,
            output,
            open,
        } => {
            let output = output.unwrap_or_else(|| input.with_extension("glb"));
            match bake::run(&input, &output, open.then_some(open::that_detached)) {
                Ok(status) => status,
                Err(error) => {
                    let _ = writeln!(io::stderr().lock(), "{error}");
                    ExitCode::FAILURE
                }
            }
        }
    }
}

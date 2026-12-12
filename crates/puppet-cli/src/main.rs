mod bake;
mod error;

use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::ExitCode,
};

use clap::{Parser, Subcommand};
use puppet_core::{Scene, analyze};
use puppet_parser::{DiagnosticCode, parse, write_errors};

use error::CliError;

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
    /// Check a .puppet file for errors without writing a model.
    #[command(after_help = error_reference())]
    Check {
        /// Path to the .puppet source file.
        #[arg(env = "PUPPET_INPUT")]
        input: PathBuf,
    },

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
    match run(Cli::parse().command) {
        Ok(()) => ExitCode::SUCCESS,
        Err(status) => status,
    }
}

fn run(command: Command) -> Result<(), ExitCode> {
    match command {
        Command::Check { input } => {
            compile(&input)?;
            let _ = writeln!(io::stdout().lock(), "OK");
            Ok(())
        }
        Command::Bake {
            input,
            output,
            open,
        } => {
            let scene = compile(&input)?;
            let output = output.unwrap_or_else(|| input.with_extension("glb"));
            bake::run(scene, &input, &output, open.then_some(open::that_detached)).map_err(report)
        }
    }
}

fn compile(input: &Path) -> Result<Scene, ExitCode> {
    let source = fs::read_to_string(input).map_err(|error| report(CliError::Read(input, error)))?;
    parse(&source)
        .and_then(|doc| analyze(&doc))
        .map_err(|errors| {
            let _ = write_errors(
                io::stderr().lock(),
                &input.to_string_lossy(),
                &source,
                &errors,
            );
            ExitCode::FAILURE
        })
}

fn report(error: CliError<'_>) -> ExitCode {
    let _ = writeln!(io::stderr().lock(), "{error}");
    ExitCode::FAILURE
}

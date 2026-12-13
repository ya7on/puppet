mod assets;
mod bake;
mod error;
mod output;

use std::{
    fmt::Display,
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::ExitCode,
};

use clap::{Parser, Subcommand};
use puppet_core::check_with_textures;
use puppet_parser::{Diagnostic, DiagnosticCode, Document, parse, write_diagnostics};

use error::CliError;

fn diagnostic_reference() -> String {
    format!(
        "Look up error and warning codes at {}",
        DiagnosticCode::CATALOG_URL
    )
}

#[derive(Parser)]
#[command(
    name = "puppet",
    version,
    about = "Build PNG textures and 3D models from Puppet source files",
    after_help = diagnostic_reference()
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Check a .puppet file for errors and warnings without writing outputs.
    #[command(after_help = diagnostic_reference())]
    Check {
        /// Path to the .puppet source file.
        #[arg(env = "PUPPET_INPUT")]
        input: PathBuf,
    },

    /// Build every texture and model declared in a .puppet file.
    #[command(after_help = diagnostic_reference())]
    Bake {
        /// Path to the .puppet source file.
        #[arg(env = "PUPPET_INPUT")]
        input: PathBuf,

        /// Open the first generated model in the default application.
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
            let checked = with_document(&input, |doc, render| {
                let report = check_with_textures(doc)?;
                render(&report.warnings);
                Ok(report)
            })?;
            let assets = assets::load(
                &input,
                checked.textures.into_iter(),
                checked
                    .generated
                    .iter()
                    .map(|(name, size)| (name.as_str(), *size)),
            )?;
            let paths: Vec<_> = checked
                .outputs
                .iter()
                .map(|name| output::relative_to_source(&input, name))
                .collect();
            output::check(&input, &assets.paths, paths.iter().map(PathBuf::as_path))
                .map_err(report)?;
            print_success("check result", "OK");
            Ok(())
        }
        Command::Bake { input, open } => bake::run(&input, open.then_some(open::that_detached)),
    }
}

fn with_document<T>(
    input: &Path,
    process: impl FnOnce(&Document, &dyn Fn(&[Diagnostic])) -> Result<T, Vec<Diagnostic>>,
) -> Result<T, ExitCode> {
    let source = fs::read_to_string(input).map_err(|error| report(CliError::Read(input, error)))?;
    let render = |diagnostics: &[Diagnostic]| {
        let _ = write_diagnostics(
            io::stderr().lock(),
            &input.to_string_lossy(),
            &source,
            diagnostics,
        );
    };
    let fail = |errors: Vec<Diagnostic>| {
        render(&errors);
        ExitCode::FAILURE
    };

    let document = parse(&source).map_err(fail)?;
    process(&document, &render).map_err(fail)
}

fn print_success(description: &str, value: impl Display) {
    if let Err(error) = writeln!(io::stdout().lock(), "{value}")
        && error.kind() != io::ErrorKind::BrokenPipe
    {
        let _ = writeln!(
            io::stderr().lock(),
            "warning: Could not print the {description}: {error}"
        );
    }
}

fn report(error: CliError<'_>) -> ExitCode {
    let _ = writeln!(io::stderr().lock(), "{error}");
    ExitCode::FAILURE
}

mod bake;
mod error;

use std::{
    collections::HashSet,
    fmt::Display,
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::ExitCode,
};

use clap::{Parser, Subcommand};
use puppet_core::{MaterialTextures, Scene, analyze, check_with_textures};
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
    about = "Build 3D models from Puppet source files",
    after_help = diagnostic_reference()
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Check a .puppet file for errors and warnings without writing a model.
    #[command(after_help = diagnostic_reference())]
    Check {
        /// Path to the .puppet source file.
        #[arg(env = "PUPPET_INPUT")]
        input: PathBuf,
    },

    /// Compile a .puppet file into a .glb model.
    #[command(after_help = diagnostic_reference())]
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
            let inputs = with_document(&input, |doc, render| {
                let report = check_with_textures(doc)?;
                render(&report.warnings);
                Ok(report.textures)
            })?;
            load_assets(&input, inputs)?;
            print_success("check result", "OK");
            Ok(())
        }
        Command::Bake {
            input,
            output,
            open,
        } => {
            let model = compile(&input)?;
            let output = output.unwrap_or_else(|| input.with_extension("glb"));
            bake::run(model, &input, &output, open.then_some(open::that_detached)).map_err(report)
        }
    }
}

#[derive(Default)]
struct Assets {
    textures: puppet_gltf::Textures,
    paths: HashSet<PathBuf>,
}

fn load_assets(input: &Path, inputs: Vec<MaterialTextures>) -> Result<Assets, ExitCode> {
    let mut paths = HashSet::new();
    let directory = input.parent().unwrap_or(Path::new("."));
    let textures = puppet_gltf::Textures::load(inputs.into_iter(), |name| {
        let path = directory.join(name).canonicalize()?;
        if !path.metadata()?.is_file() {
            return Err(io::Error::other("expected a regular image file"));
        }
        let bytes = fs::read(&path)?;
        paths.insert(path);
        Ok(bytes)
    })
    .map_err(|message| report(CliError::Texture(input, message)))?;
    Ok(Assets { textures, paths })
}

fn compile(input: &Path) -> Result<(Scene, Assets), ExitCode> {
    let (scene, inputs) = with_document(input, |doc, render| {
        let analysis = analyze(doc)?;
        render(analysis.warnings());
        let inputs = analysis.material_textures().collect();
        Ok((analysis.into_scene(), inputs))
    })?;
    Ok((scene, load_assets(input, inputs)?))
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

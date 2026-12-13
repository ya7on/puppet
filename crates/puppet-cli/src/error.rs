use std::{error::Error, fmt, io, path::Path};

use puppet_gltf::ExportError;
use puppet_parser::DiagnosticCode;

#[derive(Debug)]
pub enum CliError<'a> {
    Texture(&'a Path, String),
    OverwriteTexture(&'a Path),
    DuplicateOutput(&'a Path, &'a Path),
    OutputAlias(&'a Path),
    Read(&'a Path, io::Error),
    CreateDirectory(&'a Path, io::Error),
    SameFile { input: &'a Path, output: &'a Path },
    Write(&'a Path, io::Error),
    Resolve(&'a Path, io::Error),
    Export(&'a Path, ExportError),
    Png(&'a Path, puppet_texture::EncodingError),
}

impl<'a> CliError<'a> {
    pub fn png(path: &'a Path, error: puppet_texture::EncodingError) -> Self {
        match error {
            puppet_texture::EncodingError::IoError(error) => Self::Write(path, error),
            other => Self::Png(path, other),
        }
    }

    fn code(&self) -> DiagnosticCode {
        match self {
            Self::Png(..)
            | Self::Export(
                _,
                ExportError::Encode(_) | ExportError::Texture(_) | ExportError::SizeLimit,
            ) => DiagnosticCode::ExportError,
            Self::Read(..)
            | Self::Texture(..)
            | Self::OverwriteTexture(_)
            | Self::OutputAlias(_)
            | Self::DuplicateOutput(..)
            | Self::CreateDirectory(..)
            | Self::SameFile { .. }
            | Self::Write(..)
            | Self::Resolve(..)
            | Self::Export(_, ExportError::Write(_)) => DiagnosticCode::FileError,
        }
    }

    fn help(&self) -> &'static str {
        match self {
            Self::Read(_, error) if error.kind() == io::ErrorKind::InvalidData => {
                "Save the input as UTF-8 text."
            }
            Self::Png(..) => "Check image dimensions and available memory.",
            Self::Read(..) => "Check the input path and read permissions.",
            Self::CreateDirectory(..) => {
                "Check that each parent is a directory and allows writing."
            }
            Self::Texture(..) => {
                "Check texture paths relative to the source and use compatible PNG or JPEG images."
            }
            Self::OutputAlias(_) | Self::DuplicateOutput(..) => {
                "Choose a distinct path for each output file."
            }
            Self::SameFile { .. } | Self::OverwriteTexture(_) => {
                "Choose a different 'output' path in the source file."
            }
            Self::Write(..) | Self::Export(_, ExportError::Write(_)) => {
                "Check the output filename, write permissions and free space."
            }
            Self::Resolve(..) => "Check directory access and look for circular symbolic links.",
            Self::Export(_, ExportError::Encode(_) | ExportError::Texture(_)) => {
                "Report the cause with a small model that reproduces the error."
            }
            Self::Export(_, ExportError::SizeLimit) => {
                "Reduce the number of parts or split the model into smaller files."
            }
        }
    }
}

impl Error for CliError<'_> {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Read(_, error)
            | Self::CreateDirectory(_, error)
            | Self::Write(_, error)
            | Self::Resolve(_, error) => Some(error),
            Self::SameFile { .. }
            | Self::Texture(..)
            | Self::OverwriteTexture(_)
            | Self::OutputAlias(_)
            | Self::DuplicateOutput(..) => None,
            Self::Png(_, error) => Some(error),
            Self::Export(_, error) => Some(error),
        }
    }
}

impl fmt::Display for CliError<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let code = self.code();
        write!(f, "error[{code}]: ")?;
        let cause = self.source();
        match self {
            Self::Texture(path, message) => report(f, message, path, cause),
            Self::OutputAlias(path) => report(
                f,
                "Output names refer to the same file on this volume",
                path,
                cause,
            ),
            Self::DuplicateOutput(first, next) => write!(
                f,
                "Outputs resolve to the same file\n  first: {}\n  second: {}",
                first.display(),
                next.display()
            ),
            Self::OverwriteTexture(path) => {
                report(f, "Output would overwrite a texture", path, cause)
            }
            Self::Read(path, _) => report(f, "Cannot read input file", path, cause),
            Self::CreateDirectory(path, _) => {
                report(f, "Cannot create output directory", path, cause)
            }
            Self::Write(path, _) => report(f, "Cannot write output file", path, cause),
            Self::Resolve(path, _) => report(f, "Cannot resolve file path", path, cause),
            Self::SameFile { input, output } => write!(
                f,
                "Output would overwrite the source file\n  input: {}\n  output: {}",
                input.display(),
                output.display()
            ),
            Self::Png(path, _) => report(f, "Cannot encode PNG", path, cause),
            Self::Export(path, error) => report(f, error, path, error.source()),
        }?;
        write!(
            f,
            "\n  help: {}\n        {}",
            self.help(),
            code.documentation_url()
        )
    }
}

fn report(
    f: &mut fmt::Formatter<'_>,
    message: impl fmt::Display,
    path: &Path,
    cause: Option<&dyn Error>,
) -> fmt::Result {
    write!(f, "{message}\n  path: {}", path.display())?;
    if let Some(cause) = cause {
        write!(f, "\n  cause: {cause}")?;
    }
    Ok(())
}

use std::{error::Error, fmt, io, path::Path};

use puppet_gltf::ExportError;

#[derive(Debug)]
pub enum BakeError<'a> {
    Read(&'a Path, io::Error),
    CreateDirectory(&'a Path, io::Error),
    SameFile { input: &'a Path, output: &'a Path },
    Write(&'a Path, io::Error),
    Resolve(&'a Path, io::Error),
    Export(&'a Path, ExportError),
}

impl BakeError<'_> {
    fn code(&self) -> &'static str {
        match self {
            Self::Read(..) => "P0500",
            Self::CreateDirectory(..) => "P0501",
            Self::SameFile { .. } => "P0502",
            Self::Write(..) | Self::Export(_, ExportError::Write(_)) => "P0503",
            Self::Resolve(..) => "P0504",
            Self::Export(_, ExportError::Encode(_)) => "P0600",
            Self::Export(_, ExportError::SizeLimit) => "P0601",
        }
    }
}

impl Error for BakeError<'_> {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Read(_, error)
            | Self::CreateDirectory(_, error)
            | Self::Write(_, error)
            | Self::Resolve(_, error) => Some(error),
            Self::SameFile { .. } => None,
            Self::Export(_, error) => Some(error),
        }
    }
}

impl fmt::Display for BakeError<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "error[{}]: ", self.code())?;
        let cause = self.source();
        match self {
            Self::Read(path, _) => report(f, "Cannot read input file", path, cause),
            Self::CreateDirectory(path, _) => {
                report(f, "Cannot create output directory", path, cause)
            }
            Self::Write(path, _) => report(f, "Cannot write output file", path, cause),
            Self::Resolve(path, _) => report(f, "Cannot resolve file path", path, cause),
            Self::SameFile { input, output } => write!(
                f,
                "Input and output must be different files\n  input: {}\n  output: {}",
                input.display(),
                output.display()
            ),
            Self::Export(path, error) => report(f, error, path, error.source()),
        }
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

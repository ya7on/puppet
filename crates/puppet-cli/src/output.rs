//! Prepare all output files before publishing any of them.
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    fs, io,
    path::{Path, PathBuf},
};

use tempfile::NamedTempFile;

use crate::error::CliError;

pub fn relative_to_source(input: &Path, name: &str) -> PathBuf {
    input.parent().unwrap_or(Path::new("")).join(name)
}

fn directory(output: &Path) -> &Path {
    output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
}

fn resolve(path: &Path) -> Result<PathBuf, CliError<'_>> {
    path.canonicalize()
        .map_err(|error| CliError::Resolve(path, error))
}

// Resolve existing prefixes without creating directories during check.
// A missing component followed by ".." can lead back to an existing input.
fn prospective_directory(path: &Path) -> Result<PathBuf, CliError<'_>> {
    let absolute = std::path::absolute(path).map_err(|e| CliError::Resolve(path, e))?;
    let mut resolved = PathBuf::new();
    for component in absolute.components() {
        if component == std::path::Component::ParentDir {
            resolved.pop();
        } else {
            resolved.push(component);
            if resolved
                .try_exists()
                .map_err(|e| CliError::Resolve(path, e))?
            {
                resolved = resolved
                    .canonicalize()
                    .map_err(|e| CliError::Resolve(path, e))?;
            }
        }
    }
    Ok(resolved)
}

// Publication replaces the directory entry, even if it is a symbolic link.
// Resolve parent aliases and existing volume spellings without following a leaf link.
pub fn publication_path(path: &Path) -> Result<PathBuf, CliError<'_>> {
    resolve_output(path, Leaf::Entry)
}

enum Leaf {
    Entry,
    Target,
}

fn resolve_output(path: &Path, leaf: Leaf) -> Result<PathBuf, CliError<'_>> {
    let invalid = || {
        CliError::Write(
            path,
            io::Error::new(io::ErrorKind::InvalidInput, "expected an output filename"),
        )
    };
    let name = path.file_name().ok_or_else(invalid)?;
    // Path components ignore a trailing slash or "/.", but rename does not.
    if !path
        .as_os_str()
        .as_encoded_bytes()
        .ends_with(name.as_encoded_bytes())
    {
        return Err(invalid());
    }
    let candidate = prospective_directory(directory(path))?.join(name);
    if matches!(leaf, Leaf::Entry) && candidate.is_symlink() {
        return Ok(candidate);
    }
    match fs::metadata(&candidate) {
        Ok(metadata) if metadata.is_file() => candidate
            .canonicalize()
            .map_err(|e| CliError::Resolve(path, e)),
        Ok(_) => Err(invalid()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(candidate),
        Err(error) => Err(CliError::Resolve(path, error)),
    }
}

fn prepare<'a, T>(
    input: &'a Path,
    textures: &HashSet<PathBuf>,
    outputs: &[(&'a Path, T)],
) -> Result<(), CliError<'a>> {
    // Creating a later parent may change an earlier destination into a directory.
    for &(path, _) in outputs {
        let parent = directory(path);
        fs::create_dir_all(parent).map_err(|e| CliError::CreateDirectory(parent, e))?;
    }
    check(input, textures, outputs.iter().map(|&(path, _)| path))?;
    check_volume_names(outputs)
}

pub fn check<'a>(
    input: &'a Path,
    textures: &HashSet<PathBuf>,
    outputs: impl Iterator<Item = &'a Path>,
) -> Result<(), CliError<'a>> {
    let source = resolve(input)?;
    let mut destinations = HashMap::new();
    for output in outputs {
        let path = resolve_output(output, Leaf::Target)?;
        if path == source {
            return Err(CliError::SameFile { input, output });
        }
        if textures.contains(&path) {
            return Err(CliError::OverwriteTexture(output));
        }
        if let Some(first) = destinations.insert(path, output) {
            return Err(CliError::DuplicateOutput(first, output));
        }
    }
    for (path, &output) in &destinations {
        for ancestor in path.ancestors().skip(1) {
            if let Some(&other) = destinations.get(ancestor) {
                return Err(CliError::DuplicateOutput(other, output));
            }
        }
    }
    Ok(())
}

// Missing leaves cannot be canonicalized. Let the destination volume compare
// spellings (including case and Unicode aliases) in an isolated directory.
fn check_volume_names<'a, T>(outputs: &[(&'a Path, T)]) -> Result<(), CliError<'a>> {
    if outputs.len() < 2 {
        return Ok(());
    }
    let mut groups = BTreeMap::<_, Vec<_>>::new();
    for &(path, _) in outputs {
        groups
            .entry(resolve(directory(path))?)
            .or_default()
            .push(path);
    }
    for (parent, paths) in groups {
        if paths.len() < 2 {
            continue;
        }
        let probe = tempfile::tempdir_in(parent).map_err(|e| CliError::Write(paths[0], e))?;
        for path in paths {
            let name = path.file_name().expect("validated output filename");
            fs::File::create_new(probe.path().join(name)).map_err(|error| match error.kind() {
                io::ErrorKind::AlreadyExists => CliError::OutputAlias(path),
                _ => CliError::Write(path, error),
            })?;
        }
    }
    Ok(())
}

/// A failed writer drops all staged files. Each final rename is atomic on its own.
pub fn save<'a, T>(
    input: &'a Path,
    textures: &HashSet<PathBuf>,
    outputs: impl IntoIterator<Item = (&'a Path, T)>,
    mut write: impl FnMut(&'a Path, T, &mut fs::File) -> Result<(), CliError<'a>>,
) -> Result<(), CliError<'a>> {
    let outputs: Vec<_> = outputs.into_iter().collect();
    prepare(input, textures, &outputs)?;
    let mut staged = Vec::with_capacity(outputs.len());
    for (path, payload) in outputs {
        let mut file =
            NamedTempFile::new_in(directory(path)).map_err(|e| CliError::Write(path, e))?;
        write(path, payload, file.as_file_mut())?;
        staged.push((path, file.into_temp_path()));
    }
    for (path, file) in staged {
        file.persist(path)
            .map_err(|e| CliError::Write(path, e.error))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;

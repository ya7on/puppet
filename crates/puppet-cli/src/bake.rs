use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf, absolute},
    process::ExitCode,
};

use puppet_core::{Mesh, Scene, analyze};
use puppet_parser::{parse, write_error};
use tempfile::NamedTempFile;

pub fn run(
    input: &Path,
    output: &Path,
    open: Option<impl FnOnce(PathBuf) -> io::Result<()>>,
) -> io::Result<ExitCode> {
    let source = fs::read_to_string(input)
        .map_err(|error| io::Error::other(format!("Cannot read '{}': {error}", input.display())))?;
    let scene = match parse(&source).and_then(|doc| analyze(&doc)) {
        Ok(scene) => scene,
        Err(errors) => {
            let mut stderr = io::stderr().lock();
            for error in errors {
                write_error(&mut stderr, &input.to_string_lossy(), &source, &error)?;
            }
            return Ok(ExitCode::FAILURE);
        }
    };
    save(&scene.into_meshes(), input, output).map_err(|error| {
        io::Error::other(format!("Cannot write '{}': {error}", output.display()))
    })?;
    // The model is already published. A downstream reader may have exited early.
    if let Err(error) = writeln!(io::stdout().lock(), "{}", output.display())
        && error.kind() != io::ErrorKind::BrokenPipe
    {
        let _ = writeln!(
            io::stderr().lock(),
            "warning: Could not print the output path: {error}"
        );
    }
    if let Some(open) = open
        && let Err(error) = absolute(output).and_then(open)
    {
        eprintln!(
            "warning: Could not open '{}' in the default application: {error}",
            output.display()
        );
    }
    Ok(ExitCode::SUCCESS)
}

fn save(scene: &Scene<Mesh>, input: &Path, output: &Path) -> io::Result<()> {
    let directory = output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs::create_dir_all(directory)?;
    // A path like new/../input.puppet may only resolve once new exists.
    if output.try_exists()? && input.canonicalize()? == output.canonicalize()? {
        return Err(io::Error::other("Input and output must be different files"));
    }
    // Publish a complete model in one rename, even when replacing an existing output.
    let mut file = NamedTempFile::new_in(directory)?;
    puppet_gltf::write_glb(scene, &mut file).map_err(io::Error::other)?;
    file.persist(output)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn opens_the_published_model_even_when_replacing_a_file() {
        let dir = tempdir().unwrap();
        let input = dir.path().join("input.puppet");
        let output = dir.path().join("my model.glb");
        fs::write(&input, "box { size: [1,2,3] }").unwrap();
        fs::write(&output, "old model").unwrap();

        let mut opened = None;
        let status = run(
            &input,
            &output,
            Some(|path: PathBuf| {
                gltf::Gltf::open(&path).unwrap();
                opened = Some(path);
                Ok(())
            }),
        )
        .unwrap();
        assert_eq!(status, ExitCode::SUCCESS);
        assert_eq!(opened, Some(output));
    }

    #[test]
    fn launch_failure_keeps_the_model_and_success_status() {
        let dir = tempdir().unwrap();
        let input = dir.path().join("input.puppet");
        let output = input.with_extension("glb");
        fs::write(&input, "box { size: [1,2,3] }").unwrap();
        let status = run(
            &input,
            &output,
            Some(|_| Err(io::Error::other("no viewer"))),
        )
        .unwrap();
        assert_eq!(status, ExitCode::SUCCESS);
        gltf::Gltf::open(output).unwrap();
    }
}

use std::{fs, io, path::Path, process::ExitCode};

use puppet_core::{Mesh, Scene, analyze};
use puppet_parser::{parse, write_error};
use tempfile::NamedTempFile;

pub fn run(input: &Path, output: &Path) -> io::Result<ExitCode> {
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
    println!("{}", output.display());
    Ok(ExitCode::SUCCESS)
}

fn save(scene: &Scene<Mesh>, input: &Path, output: &Path) -> io::Result<()> {
    if output.try_exists()? && input.canonicalize()? == output.canonicalize()? {
        return Err(io::Error::other("Input and output must be different files"));
    }
    let directory = output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs::create_dir_all(directory)?;
    // Publish a complete model in one rename, even when replacing an existing output.
    let mut file = NamedTempFile::new_in(directory)?;
    puppet_gltf::write_glb(scene, &mut file).map_err(io::Error::other)?;
    file.persist(output)?;
    Ok(())
}

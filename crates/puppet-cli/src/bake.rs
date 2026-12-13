use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf, absolute},
};

use puppet_core::Scene;
use puppet_gltf::ExportError;
use tempfile::NamedTempFile;

use crate::{Assets, error::CliError, print_success};

pub fn run<'a>(
    (scene, assets): (Scene, Assets),
    input: &'a Path,
    output: &'a Path,
    open: Option<impl FnOnce(PathBuf) -> io::Result<()>>,
) -> Result<(), CliError<'a>> {
    let meshes = scene.into_meshes();
    save(input, output, &assets, |file| {
        puppet_gltf::write_glb_with_textures(&meshes, &assets.textures, file)
    })?;
    print_success("output path", output.display());
    if let Some(open) = open
        && let Err(error) = absolute(output).and_then(open)
    {
        let _ = writeln!(
            io::stderr().lock(),
            "warning: Could not open '{}' in the default application: {error}",
            output.display()
        );
    }
    Ok(())
}

fn save<'a>(
    input: &'a Path,
    output: &'a Path,
    assets: &Assets,
    export: impl FnOnce(&mut fs::File) -> Result<(), ExportError>,
) -> Result<(), CliError<'a>> {
    let directory = output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs::create_dir_all(directory).map_err(|error| CliError::CreateDirectory(directory, error))?;
    // A path like new/../input.puppet may only resolve once new exists.
    if output
        .try_exists()
        .map_err(|error| CliError::Resolve(output, error))?
    {
        let destination = resolve(output)?;
        if resolve(input)? == destination {
            return Err(CliError::SameFile { input, output });
        }
        if assets.paths.contains(&destination) {
            return Err(CliError::OverwriteTexture(output));
        }
    }
    // Publish a complete model in one rename, even when replacing an existing output.
    let mut file =
        NamedTempFile::new_in(directory).map_err(|error| CliError::Write(output, error))?;
    export(file.as_file_mut()).map_err(|error| CliError::Export(output, error))?;
    file.persist(output)
        .map_err(|error| CliError::Write(output, error.error))?;
    Ok(())
}

fn resolve(path: &Path) -> Result<PathBuf, CliError<'_>> {
    path.canonicalize()
        .map_err(|error| CliError::Resolve(path, error))
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;
    use tempfile::tempdir;

    #[test]
    fn opens_the_published_model_even_when_replacing_a_file() {
        let dir = tempdir().unwrap();
        let input = dir.path().join("input.puppet");
        let output = dir.path().join("my model.glb");
        fs::write(&input, "Box { width:1 height:2 depth:3 }").unwrap();
        fs::write(&output, "old model").unwrap();

        let mut opened = None;
        run(
            crate::compile(&input, |analysis| analysis.into_scene()).unwrap(),
            &input,
            &output,
            Some(|path: PathBuf| {
                gltf::Gltf::open(&path).unwrap();
                opened = Some(path);
                Ok(())
            }),
        )
        .unwrap();
        assert_eq!(opened, Some(output));
    }

    #[test]
    fn launch_failure_keeps_the_model_and_success_status() {
        let dir = tempdir().unwrap();
        let input = dir.path().join("input.puppet");
        let output = input.with_extension("glb");
        fs::write(&input, "Box { width:1 height:2 depth:3 }").unwrap();
        run(
            crate::compile(&input, |analysis| analysis.into_scene()).unwrap(),
            &input,
            &output,
            Some(|_| Err(io::Error::other("no viewer"))),
        )
        .unwrap();
        gltf::Gltf::open(output).unwrap();
    }

    #[test]
    fn refuses_to_replace_a_file_when_the_input_can_no_longer_be_resolved() {
        let tmp = tempdir().unwrap();
        let input = tmp.path().join("missing.puppet");
        let output = tmp.path().join("model.glb");
        fs::write(&output, b"previous").unwrap();

        let failure = save(&input, &output, &Assets::default(), |_| {
            panic!("unexpected export")
        })
        .unwrap_err();
        let report = failure.to_string();
        assert!(report.starts_with("error[P006]: "), "{report}");
        assert!(report.contains(&format!("path: {}", input.display())));
        let cause = failure
            .source()
            .unwrap()
            .downcast_ref::<io::Error>()
            .unwrap();
        assert_eq!(cause.kind(), io::ErrorKind::NotFound);
        assert_eq!(fs::read(output).unwrap(), b"previous");
    }

    #[test]
    fn failed_exports_keep_the_previous_file_and_report_the_cause() {
        let tmp = tempdir().unwrap();
        let input = tmp.path().join("in.puppet");
        let output = tmp.path().join("model.glb");
        fs::write(&input, "Box {width:1 height:1 depth:1}").unwrap();
        fs::write(&output, b"previous").unwrap();
        let json_error = gltf::json::Root::from_slice(b"{").unwrap_err();
        for (error, code) in [
            (ExportError::from(gltf::Error::from(json_error)), "P007"),
            (ExportError::SizeLimit, "P007"),
            (ExportError::Texture("missing map".into()), "P007"),
            (
                ExportError::Write(io::Error::from(io::ErrorKind::WriteZero)),
                "P006",
            ),
        ] {
            let failure = save(&input, &output, &Assets::default(), |file| {
                file.write_all(b"partial").unwrap();
                Err(error)
            })
            .unwrap_err();
            assert_eq!(fs::read(&output).unwrap(), b"previous");
            assert_eq!(fs::read_dir(tmp.path()).unwrap().count(), 2);
            let report = failure.to_string();
            assert!(report.starts_with(&format!("error[{code}]: ")), "{report}");
            assert!(report.contains(&format!("path: {}", output.display())));
            let source = failure
                .source()
                .unwrap()
                .downcast_ref::<ExportError>()
                .unwrap();
            assert!(report.contains("help: "));
            assert!(report.ends_with(&format!(
                "https://ya7on.github.io/puppet/errors.html#{}",
                code.to_ascii_lowercase()
            )));
            if matches!(source, ExportError::SizeLimit) {
                assert!(report.contains("split the model"));
                assert!(source.source().is_none());
                assert!(!report.contains("cause:"));
            } else if matches!(source, ExportError::Texture(_)) {
                assert!(report.contains("Cannot export texture: missing map"));
            } else {
                let cause = source.source().unwrap();
                assert!(report.contains(&format!("cause: {cause}")));
            }
        }
    }
}

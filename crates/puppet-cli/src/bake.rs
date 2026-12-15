use std::{
    io::{self, Write},
    path::{Path, PathBuf, absolute},
};

use std::process::ExitCode;

use puppet_core::{Resource, analyze};

use crate::{assets, error::CliError, output, print_success, report, with_document};

pub fn run(
    input: &Path,
    open: Option<impl FnOnce(PathBuf) -> io::Result<()>>,
) -> Result<(), ExitCode> {
    let (paths, first_model) = with_document(input, |doc, render| {
        let analysis = analyze(doc)?;
        render(analysis.warnings());
        Ok(export(input, &analysis))
    })??;
    for path in &paths {
        print_success("output path", path.display());
    }
    if let Some(output) = first_model
        && let Some(open) = open
        && let Err(error) = absolute(&output).and_then(open)
    {
        let _ = writeln!(
            io::stderr().lock(),
            "warning: Could not open '{}' in the default application: {error}",
            output.display()
        );
    }
    Ok(())
}

fn export(
    input: &Path,
    analysis: &puppet_core::Analysis,
) -> Result<(Vec<PathBuf>, Option<PathBuf>), ExitCode> {
    let mut assets = assets::load(
        input,
        analysis.material_textures(),
        analysis.generated_textures(),
    )?;
    let paths: Vec<_> = analysis
        .resources()
        .map(|resource| output::relative_to_source(input, resource.output()))
        .collect();
    let mut first_model = None;
    let outputs = paths.iter().map(PathBuf::as_path).zip(analysis.resources());
    output::save(
        input,
        &assets.paths,
        outputs,
        |path, resource, file| match resource {
            Resource::Texture(texture) => {
                let image = texture.render();
                puppet_texture::write_png(&image, file)
                    .map_err(|error| CliError::png(path, error))?;
                assets
                    .maps
                    .supply(texture.output(), image)
                    .map_err(|message| CliError::Texture(path, message))
            }
            Resource::Model(model) => {
                first_model.get_or_insert_with(|| path.to_owned());
                let meshes = model.scene().into_meshes();
                puppet_gltf::write_glb_with_textures(&meshes, &assets.maps.textures, file)
                    .map_err(|e| CliError::Export(path, e))
            }
        },
    )
    .map_err(report)?;
    Ok((paths, first_model))
}

#[cfg(test)]
mod tests {
    use puppet_gltf::ExportError;
    use std::{error::Error, fs};

    use super::*;
    use tempfile::tempdir;

    #[test]
    fn viewer_skips_png_outputs_even_when_there_are_no_models() {
        let tmp = tempdir().unwrap();
        let input = tmp.path().join("scene.puppet");
        let texture = r#"Texture {input:n width:2 height:1 output:"n.png"} WhiteNoise n {}"#;
        fs::write(&input, texture).unwrap();
        run(&input, Some(|_| panic!("unexpected PNG viewer"))).unwrap();

        let model = r#"Sphere part {radius:1} Model {input:part output:"a.glb"} Model {input:part output:"b.glb"}"#;
        fs::write(&input, format!("{model} {texture}")).unwrap();
        let mut viewer = None;
        run(
            &input,
            Some(|path| {
                image::open(tmp.path().join("n.png")).unwrap();
                gltf::Gltf::open(tmp.path().join("b.glb")).unwrap();
                viewer = Some(path);
                Ok(())
            }),
        )
        .unwrap();
        assert_eq!(viewer, Some(tmp.path().join("a.glb")));
    }

    #[test]
    fn png_errors_distinguish_the_encoder_from_the_destination() {
        let path = Path::new("grain.png");
        for (error, code) in [
            (
                puppet_texture::EncodingError::IoError(io::ErrorKind::WriteZero.into()),
                "P006",
            ),
            (puppet_texture::EncodingError::LimitsExceeded, "P007"),
        ] {
            let diagnostic = CliError::png(path, error);
            assert!(diagnostic.source().is_some(), "cause for {code}");
            let message = diagnostic.to_string();
            assert!(message.starts_with(&format!("error[{code}]")), "{message}");
            assert!(message.contains("grain.png"), "path for {code}");
        }
    }

    #[test]
    fn opens_the_published_model_even_when_replacing_a_file() {
        let dir = tempdir().unwrap();
        let input = dir.path().join("input.puppet");
        let output = dir.path().join("my model.glb");
        fs::write(
            &input,
            r#"Box part { width:1 height:2 depth:3 } Model { input:part output:"my model.glb" }"#,
        )
        .unwrap();
        fs::write(&output, "old model").unwrap();

        let mut opened = None;
        run(
            &input,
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
        fs::write(
            &input,
            r#"Box part { width:1 height:2 depth:3 } Model { input:part output:"input.glb" }"#,
        )
        .unwrap();
        run(&input, Some(|_| Err(io::Error::other("no viewer")))).unwrap();
        gltf::Gltf::open(output).unwrap();
    }

    #[test]
    fn refuses_to_replace_a_file_when_the_input_can_no_longer_be_resolved() {
        let tmp = tempdir().unwrap();
        let input = tmp.path().join("missing.puppet");
        let output = tmp.path().join("model.glb");
        fs::write(&output, b"previous").unwrap();

        let failure = output::save(
            &input,
            &Default::default(),
            [(output.as_path(), ())],
            |_, _, _| panic!("unexpected export"),
        )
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
    fn partial_export_preserves_the_previous_file_and_removes_staged_data() {
        let tmp = tempdir().unwrap();
        let input = tmp.path().join("in.puppet");
        let output = tmp.path().join("model.glb");
        fs::write(&input, "Box {width:1 height:1 depth:1}").unwrap();
        fs::write(&output, b"previous").unwrap();

        let failure = output::save(
            &input,
            &Default::default(),
            [(output.as_path(), ())],
            |path, (), file| {
                file.write_all(b"partial").unwrap();
                Err(CliError::Export(path, ExportError::SizeLimit))
            },
        )
        .unwrap_err();

        assert!(
            matches!(failure, CliError::Export(_, ExportError::SizeLimit)),
            "{failure}"
        );
        assert_eq!(fs::read(&output).unwrap(), b"previous", "original model");
        assert_eq!(
            fs::read_dir(tmp.path()).unwrap().count(),
            2,
            "no staged files"
        );
    }

    fn assert_export_report(
        error: ExportError,
        code: &str,
        message: &str,
        cause: Option<String>,
    ) -> String {
        let failure = CliError::Export(Path::new("model.glb"), error);
        let source = failure
            .source()
            .and_then(|source| source.downcast_ref::<ExportError>())
            .expect("CLI error must preserve the export error");
        assert_eq!(
            source.source().map(ToString::to_string),
            cause,
            "underlying cause"
        );

        let report = failure.to_string();
        let detail = cause.map_or_else(String::new, |text| format!("\n  cause: {text}"));
        let prefix = format!("error[{code}]: {message}\n  path: model.glb{detail}\n  help: ");
        assert!(report.starts_with(&prefix), "{report}");
        let anchor = code.to_ascii_lowercase();
        assert!(
            report.ends_with(&format!(
                "https://ya7on.github.io/puppet/errors.html#{anchor}"
            )),
            "{report}"
        );
        report
    }

    #[test]
    fn glb_encoding_failure_reports_the_gltf_cause() {
        let error = gltf::Error::from(gltf::json::Root::from_slice(b"{").unwrap_err());
        let cause = error.to_string();
        assert_export_report(error.into(), "P007", "GLB export failed", Some(cause));
    }

    #[test]
    fn glb_write_failure_reports_the_io_cause_as_a_file_error() {
        let error = io::Error::from(io::ErrorKind::WriteZero);
        let cause = error.to_string();
        assert_export_report(
            gltf::Error::Io(error).into(),
            "P006",
            "Cannot write GLB data",
            Some(cause),
        );
    }

    #[test]
    fn glb_size_limit_suggests_splitting_the_model_without_a_cause() {
        let report = assert_export_report(
            ExportError::SizeLimit,
            "P007",
            "Scene exceeds the GLB size limit",
            None,
        );
        assert!(report.contains("split the model"), "{report}");
    }

    #[test]
    fn glb_texture_failure_includes_the_reason_only_in_the_header() {
        assert_export_report(
            ExportError::Texture("missing map".into()),
            "P007",
            "Cannot export texture: missing map",
            None,
        );
    }
}

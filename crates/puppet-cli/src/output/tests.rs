use super::*;
use std::io::Write;
use tempfile::tempdir;

#[test]
fn writes_multiple_files_after_all_writers_succeed() {
    let tmp = tempdir().unwrap();
    let input = tmp.path().join("scene.puppet");
    fs::write(&input, "source").unwrap();
    let first = relative_to_source(&input, "model.glb");
    let second = relative_to_source(&input, "nested/other.glb");
    fs::write(&first, "old").unwrap();
    save(
        &input,
        &HashSet::new(),
        [(first.as_path(), "one"), (second.as_path(), "two")],
        |_, data, file| {
            assert_eq!(
                fs::read(&first).unwrap(),
                b"old",
                "first output still staged"
            );
            assert!(!second.exists(), "new output still staged");
            file.write_all(data.as_bytes()).unwrap();
            Ok(())
        },
    )
    .unwrap();
    assert_eq!(fs::read(first).unwrap(), b"one", "replacement");
    assert_eq!(fs::read(second).unwrap(), b"two", "new nested file");
}

#[test]
fn a_late_writer_failure_preserves_every_destination_and_removes_temporary_files() {
    let tmp = tempdir().unwrap();
    let input = tmp.path().join("scene.puppet");
    let first = tmp.path().join("first.glb");
    let second = tmp.path().join("second.glb");
    for path in [&input, &first, &second] {
        fs::write(path, "previous").unwrap();
    }
    let error = save(
        &input,
        &HashSet::new(),
        [(first.as_path(), ()), (second.as_path(), ())],
        |path, (), file| {
            file.write_all(b"partial").unwrap();
            if path == second {
                return Err(CliError::Write(path, io::Error::other("out of space")));
            }
            Ok(())
        },
    )
    .unwrap_err();
    assert!(
        error.to_string().contains("second.glb"),
        "report failing path"
    );
    for path in [&first, &second] {
        assert_eq!(fs::read(path).unwrap(), b"previous", "{}", path.display());
    }
    assert_eq!(
        fs::read_dir(tmp.path()).unwrap().count(),
        3,
        "no staged files"
    );
}

fn reject_before_export<'a>(input: &'a Path, paths: &[&'a Path]) -> CliError<'a> {
    save(
        input,
        &HashSet::new(),
        paths.iter().map(|&path| (path, ())),
        |_, (), _| panic!("unexpected export"),
    )
    .unwrap_err()
}

#[test]
fn detects_aliases_of_missing_and_existing_outputs() {
    let tmp = tempdir().unwrap();
    let source = tmp.path().join("source.puppet");
    fs::write(&source, "source").unwrap();
    let path = tmp.path().join("a.glb");
    let alias = tmp.path().join("nested/../a.glb");
    for exists in [false, true] {
        if exists {
            fs::write(&path, "old").unwrap();
        }
        let report = reject_before_export(&source, &[&path, &alias]).to_string();
        assert!(
            report.contains("error[P006]") && report.contains("same file"),
            "{report}"
        );
        for name in [&path, &alias] {
            assert!(report.contains(&name.display().to_string()), "{report}");
        }
    }
}

#[test]
fn rejects_directory_collisions_in_both_orders_and_invalid_leaf_names() {
    let tmp = tempdir().unwrap();
    let source = tmp.path().join("source.puppet");
    fs::write(&source, "source").unwrap();
    for (name, reverse) in [("a", false), ("b", true)] {
        let parent = tmp.path().join(name);
        let file = parent.join("out.glb");
        let mut paths = [parent.as_path(), file.as_path()];
        if reverse {
            paths.reverse();
        }
        let error = reject_before_export(&source, &paths);
        assert!(
            matches!(error, CliError::Write(path, _) if path == parent),
            "{error}"
        );
    }
    for name in ["trailing/", "trailing/."] {
        let path = tmp.path().join(name);
        let error = reject_before_export(&source, &[&path]);
        assert!(matches!(error, CliError::Write(..)), "{error}");
    }
}

#[test]
fn a_destination_that_becomes_a_directory_during_export_reports_the_rename_error() {
    let tmp = tempdir().unwrap();
    let input = tmp.path().join("source.puppet");
    fs::write(&input, "source").unwrap();
    let output = tmp.path().join("out.glb");
    let error = save(
        &input,
        &HashSet::new(),
        [(output.as_path(), ())],
        |path, (), _| {
            fs::create_dir(path).unwrap();
            Ok(())
        },
    )
    .unwrap_err();
    assert!(
        matches!(error, CliError::Write(path, _) if path == output),
        "{error}"
    );
    assert_eq!(
        fs::read_dir(tmp.path()).unwrap().count(),
        2,
        "no staged files"
    );
}

#[test]
fn new_filenames_follow_the_destination_volumes_case_rules() {
    let tmp = tempdir().unwrap();
    let input = tmp.path().join("scene.puppet");
    fs::write(&input, "source").unwrap();
    let lower = tmp.path().join("a.glb");
    let upper = tmp.path().join("A.glb");
    let same = tmp.path().join("SCENE.puppet").exists();
    let result = save(
        &input,
        &HashSet::new(),
        [(lower.as_path(), "a"), (upper.as_path(), "A")],
        |_, data, file| {
            file.write_all(data.as_bytes()).unwrap();
            Ok(())
        },
    );
    if same {
        let error = result.expect_err("case aliases must fail before publication");
        assert!(error.to_string().contains("same file"), "{error}");
        assert!(!lower.exists(), "no output published");
    } else {
        result.unwrap();
        assert_eq!(fs::read(lower).unwrap(), b"a", "lowercase file");
        assert_eq!(fs::read(upper).unwrap(), b"A", "uppercase file");
    }
    let expected = if same { 1 } else { 3 };
    assert_eq!(
        fs::read_dir(tmp.path()).unwrap().count(),
        expected,
        "no temporary files"
    );
}

use std::{
    collections::BTreeSet,
    fmt::Write,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

use gltf::binary::Glb;
use sha2::{Digest, Sha256};
use tempfile::tempdir;

const FIXTURES: &str = "tests/golden";

#[derive(Debug, PartialEq)]
struct Hashes<'a> {
    glb: &'a str,
    json: &'a str,
    bin: &'a str,
}

fn sha256(bytes: &[u8]) -> String {
    let mut hex = String::with_capacity(64);
    for byte in Sha256::digest(bytes) {
        write!(hex, "{byte:02x}").unwrap();
    }
    hex
}

fn check_model(name: &str, expected: Hashes<'_>) {
    let source = Path::new(FIXTURES).join(name);
    let tmp = tempdir().unwrap();
    let destination = tmp.path().join("model.glb");
    let output = Command::new(env!("CARGO_BIN_EXE_puppet"))
        .arg("bake")
        .arg(&source)
        .arg("-o")
        .arg(&destination)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "Failed to bake {}\n{}",
        source.display(),
        String::from_utf8_lossy(&output.stderr)
    );

    let bytes = fs::read(destination).unwrap();
    let glb = Glb::from_slice(&bytes).unwrap();
    let actual = Hashes {
        glb: &sha256(&bytes),
        json: &sha256(&glb.json),
        bin: &sha256(glb.bin.as_deref().expect("missing GLB binary chunk")),
    };
    assert_eq!(actual, expected, "SHA-256 mismatch for {name}");
}

macro_rules! golden_tests {
    ($group:literal; $($name:ident => $expected:expr,)+) => {
        pub(super) const FILES: &[&str] = &[
            $(concat!($group, "/", stringify!($name), ".puppet"),)+
        ];

        $(
            #[test]
            fn $name() {
                super::check_model(concat!($group, "/", stringify!($name), ".puppet"), $expected);
            }
        )+
    };
}

const BOX: Hashes<'static> = Hashes {
    glb: "2152b2ac40b8583defa6672a59abf8ea5d54618672b0207e4f501b1dac71c3be",
    json: "5890bfa4cf73b3a9e27d139a7fa6858516a3bb25a76d3cc8507afe03491738bd",
    bin: "36308ca4fe86064a3d4f8cbb6263ad0785b80c4a5b5a5561e6733a56fe0bbdac",
};

mod animations;
mod cylinders;
mod hierarchy;
mod materials;
mod polygons;
mod round;
mod scenes;
mod solids;
mod tori;
mod transforms;

fn collect_models(dir: &Path, files: &mut BTreeSet<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        if entry.file_type().unwrap().is_dir() {
            collect_models(&path, files);
        } else if path.extension().is_some_and(|ext| ext == "puppet") {
            files.insert(path);
        }
    }
}

#[test]
fn every_fixture_has_a_test() {
    let root = Path::new(FIXTURES);
    let mut files = BTreeSet::new();
    collect_models(root, &mut files);
    let registered: BTreeSet<_> = [
        animations::FILES,
        cylinders::FILES,
        hierarchy::FILES,
        materials::FILES,
        polygons::FILES,
        round::FILES,
        scenes::FILES,
        solids::FILES,
        tori::FILES,
        transforms::FILES,
    ]
    .into_iter()
    .flatten()
    .map(|name| root.join(name))
    .collect();
    assert!(
        files == registered,
        "Unregistered models: {:?}\nMissing models: {:?}",
        files.difference(&registered).collect::<Vec<_>>(),
        registered.difference(&files).collect::<Vec<_>>()
    );
}

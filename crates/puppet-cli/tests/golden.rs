use std::{collections::BTreeMap, fmt::Write, fs, path::Path, process::Command};

use gltf::binary::Glb;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tempfile::tempdir;

fn sha256(bytes: &[u8]) -> String {
    let mut hex = String::with_capacity(64);
    for byte in Sha256::digest(bytes) {
        write!(hex, "{byte:02x}").unwrap();
    }
    hex
}

fn bake_hashes(source: &Path, destination: &Path) -> Value {
    let output = Command::new(env!("CARGO_BIN_EXE_puppet"))
        .arg("bake")
        .arg(source)
        .arg("-o")
        .arg(destination)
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
    json!({
        "glb": sha256(&bytes),
        "json": sha256(&glb.json),
        "bin": sha256(glb.bin.as_deref().expect("missing GLB binary chunk")),
    })
}

#[test]
fn baked_models_match_golden_hashes() {
    let fixtures = Path::new("tests/golden");
    let mut expected: BTreeMap<String, Value> =
        serde_json::from_slice(&fs::read(fixtures.join("hashes.json")).unwrap()).unwrap();
    let mut sources: Vec<_> = fs::read_dir(fixtures)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "puppet"))
        .collect();
    assert!(!sources.is_empty(), "No golden models found");
    sources.sort();

    let tmp = tempdir().unwrap();
    let mut failures = Vec::new();
    for source in sources {
        let name = source.file_name().unwrap().to_str().unwrap();
        let destination = tmp.path().join(name).with_extension("glb");
        let actual = bake_hashes(&source, &destination);
        match expected.remove(name) {
            None => failures.push(format!("{name} has no recorded hashes\n{actual:#}")),
            Some(saved) if saved != actual => failures.push(format!(
                "{name} SHA-256 mismatch\nexpected {saved:#}\nactual {actual:#}"
            )),
            Some(_) => {}
        }
    }
    for name in expected.keys() {
        failures.push(format!("{name} has recorded hashes but no source file"));
    }
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}

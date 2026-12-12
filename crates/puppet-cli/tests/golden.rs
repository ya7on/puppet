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

fn fixture(name: &str) -> PathBuf {
    Path::new(FIXTURES).join(format!("{name}.puppet"))
}

fn check_model(name: &str, expected: Hashes<'_>) {
    let source = fixture(name);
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
    assert_eq!(actual, expected, "SHA-256 mismatch for {name}.puppet");
}

macro_rules! golden_tests {
    ($($name:ident => $expected:expr,)+) => {
        $(
            #[test]
            fn $name() {
                check_model(stringify!($name), $expected);
            }
        )+

        #[test]
        fn every_fixture_has_a_test() {
            let files: BTreeSet<_> = fs::read_dir(FIXTURES)
                .unwrap()
                .map(|entry| entry.unwrap().path())
                .filter(|path| path.extension().is_some_and(|ext| ext == "puppet"))
                .collect();
            let registered = BTreeSet::from([$(fixture(stringify!($name)),)+]);
            assert_eq!(files, registered);
        }
    };
}

// Equivalent inputs share a single expected output.
const BOX: Hashes<'static> = Hashes {
    glb: "2152b2ac40b8583defa6672a59abf8ea5d54618672b0207e4f501b1dac71c3be",
    json: "5890bfa4cf73b3a9e27d139a7fa6858516a3bb25a76d3cc8507afe03491738bd",
    bin: "36308ca4fe86064a3d4f8cbb6263ad0785b80c4a5b5a5561e6733a56fe0bbdac",
};

const SPHERE: Hashes<'static> = Hashes {
    glb: "e68cbcd81928fb807cd61ac832937631dece60f2b8a98f892755091825c0c3d7",
    json: "14af4c9f1d5a6b4947f6cb914b94bf4d0bbc9d8073ed08842caa72593d7bc4bd",
    bin: "a3d7866930148a35dcc83dd0e966f6a8f4053b7ab4a648f46126776772c69b01",
};

golden_tests! {
    box_explicit_defaults => BOX,
    box_implicit_defaults => BOX,
    box_unused_material => BOX,
    capsule => Hashes {
        glb: "b792cacd1b0746eb5d0b89b1032dc768499763b009e8e26d524e93d945dd2e76",
        json: "13a569d545d0249608ddd69aa76d9a60354a8641e575fd8117ad6469d3f9b601",
        bin: "bdff968fc30d8a743678a165699fec0d3f295b5e0a879583f9f3437098fbafd2",
    },
    capsule_at_diameter => SPHERE,
    cone_tips => Hashes {
        glb: "827f9d5c44965ac3b51529ca1ea5d3eb09fcebcf5810e7b388e1567a06af4115",
        json: "41b26c40fad9b80216db7e82753be77ec49a2834d78fa12ef7fad39199d51064",
        bin: "2124c5ae1963ac49b9d5023c2112e8e808e2a9fe403c1e4774c07d78760fadc4",
    },
    cylinder => Hashes {
        glb: "88a55c54ecfb2f6d1b41a8d75ee9882cf74f79c16e6bf143107b6e1e319cb7ca",
        json: "b03f19239f8e42436e49083eb7ce1868ce2df58452f562ecdd24a83bbbccf7d4",
        bin: "a24bc910d3a7336686386d5124def0d47d1a24c6c44b99ea7531a72365368c78",
    },
    cylinder_tapered => Hashes {
        glb: "a8127ccedcfffbef252fc957e07a979ed97c656da984463aa0ba5d9784630396",
        json: "d132e52a447c0c43fdb496932ddd342d45f8c807c5a247df390e73541321f8f1",
        bin: "37e7b59bafc846e850e7ceb2b08d0a59f7dfb6b5b499148e82904d7062f7fc13",
    },
    material_factors => Hashes {
        glb: "021fcf8da3223c3b6ae20d3101d3fa3ebb38db8ce4fd69e586887f7db2fd2a38",
        json: "900630d8605673cc04b7f63c9a0a2ac0767b1af8d7074f67b240a1eed8ddb962",
        bin: "9dde5ee7b5a5b98775c564f6c17bd59ccca94b7433ed0787d7b117daf56fdf4b",
    },
    material_order => Hashes {
        glb: "1b2650b9f42daa70599420da19d3eb807eed541f1ab17573c2059b65a766044c",
        json: "550a9b1b7f5706d5bf3677dbcbf533c5a7fa2af54148cde49974a5aad886a546",
        bin: "38f05fe7a6f902e2bc20848e1f955bcb4551ea4a213252527afc07cb5d4e7abe",
    },
    plane => Hashes {
        glb: "944e94b28657f1be0a7bd0d618ced90f2d4c78c98adc8c5058e789faf769818e",
        json: "d8b2cc78d7a5a69926ecb0908966ebab0a6de5ed87a6b9e567cbf691a769b585",
        bin: "12b88c92d16e3d0d476fbae1d15266cfa835a8e4a6c829ff73b2687a1ebd7d29",
    },
    polygon_concave => Hashes {
        glb: "ecbc8cf6f0db153c9193ec1317847a2c2bd0c55c42d9942361bbc2b2110c656c",
        json: "fa1f5dd5b61eae36c209aea626a6377c3f8d8e8451c9c2d50181c36fee8984a8",
        bin: "b02db2ad5904848fd28d43348d3549dc42c53fb8d14c391f7ec52258cc058ded",
    },
    polygon_triangle => Hashes {
        glb: "c95b6e863a43adce3d09add6902674233d5d51e59949619e48126897b8e9368e",
        json: "a9116bf9f02d464829951e906799c2a76e77a86fa2da14bf80a881dfa52347b9",
        bin: "041d3eab18334193f2ba9fd837d03012367490fe2e7d2f8caf9714348fb80f50",
    },
    prism => Hashes {
        glb: "2ebf57a214e1e876734731f73237c01d3d62082e198b2ef9d7be60bd6a05025d",
        json: "572142d40bf2f2a467c0e61eeb59c5901f12c294f0786ad1ff9379833b02aad4",
        bin: "f3fa858be7214fdec1dc880100fa6c76d4f6eef43ede493baa857e7017302d65",
    },
    prism_ridges => Hashes {
        glb: "8f5ab69e60351e84cfdc16520bd308732328982252ef41e10431a85b22e66fb0",
        json: "7e7d9757c92481732250ed696952527f918f1cc079d95649cec98e8830048ea2",
        bin: "38f892fc8c8dddf08a0e6670cab8420dcbb8c9c59cdfd679b28bc7acb04d1b38",
    },
    rotation_wrap => Hashes {
        glb: "30141a51e821a0e99ec8438919bebd19c1982f3c47786f157d52621fcde5d171",
        json: "e9a8ce8c9b8e8cc0fc484b823045188f578fa34b3f2d841f5faa523e2cdcdffc",
        bin: "57e681795e59062da427fee80342cc1326574e7261086dbcad2da5d6cc9c5e7a",
    },
    scene_lamp => Hashes {
        glb: "1909aa209e22c04daeaecd3e246d54617da535fc3f8f51189ba1541a3440eed2",
        json: "100ac6028e2c3d20b84fc52fb8da9159add13a3335e6d15fcbc5909773b91689",
        bin: "e79723b85109fe9573efcdbe28c56c6a35344090368380d6002716ef7fb9d1ea",
    },
    sphere => SPHERE,
    sphere_max_segments => Hashes {
        glb: "ebd5df312cbd2151c85983be0aa94ca9765d225fd8b95d32957b40e444efac9e",
        json: "76bf23f043a8e3e9e6ff146cb4b156e24f61300fc04172a992291b37a118b83d",
        bin: "bf5310c0094f04d4ca3dd9c6c695c3f27e457f48c7c4aacb2a4c9e6fe34b9f4d",
    },
    sphere_min_segments => Hashes {
        glb: "294bc12990adcd8755c9e7f5bbc1d2feccf6225b59d2a9eb40e9a8c7b7ae8e1d",
        json: "d2b1d8dfd76dedbc45e21c57a1346af6091dea9211a395901c680c9db3f1bbb3",
        bin: "2a61dbd0b5d42ebb96656ed56aadf5952d7ca1998d4da64b07de1c99a8bd6698",
    },
    torus => Hashes {
        glb: "240dd53bcf1b66c7a36f476685c015045f778f1ad2ac3c2011e09a6f1d77a22f",
        json: "15d8e3a62063c59cd9f6e8a3b3b0eeb6ae0cab3ad9dfd3af073883a83229b419",
        bin: "a985a57c5d3a84fc5ee641613a718a5bdb4db5d9962bdbf22dcc70debbf6e7d3",
    },
    torus_thin => Hashes {
        glb: "6d79c61bcb53899e1cb850a1500b5fc3fa57a5cb05d24e86e382cc4fdedc5d4b",
        json: "18e45e77f1495b40face289d6ff1576dcbaff24215fad969fe1a15110e850e62",
        bin: "5c9231074c191fcad185b3b7f4820a2484c86f4565c2a6ea99ddfd67f6bc52f4",
    },
    transforms => Hashes {
        glb: "abca841f228a23d027e4e74f6d3c34b17fc5ff5cd0e550995f66ac06f326ec45",
        json: "638af3a76c9380b1addf52c166620b25599a39030ba35ca60f34e07e99ac3cb3",
        bin: "affee6833615bcf09a67a49605a83112573597ca9d06c15be65ff28e042c82dd",
    },
}

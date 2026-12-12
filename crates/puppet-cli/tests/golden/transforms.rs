use super::{BOX, Hashes};

const ROTATION: Hashes<'static> = Hashes {
    glb: "de0b1a699642e19adb263adc79d4fcc65cf661944c3af5f211d623cdcd4afa77",
    json: "7bc6d2299aeb0684b14bbd0f2281ea14902458b1eadd15a1b14d728e5c756151",
    bin: BOX.bin,
};

golden_tests! {
    "transforms";
    position_large => Hashes {
        glb: "e2c475266dc5f07746d3bd07de55cb0b48c6db7958108c5cc431f8114fded5c3",
        json: "797297cf7fc4598d9143944a8511905cab36cd266d84b11ce2d4d4e3b7cc2f9e",
        bin: BOX.bin,
    },
    position_negative_zero => Hashes {
        glb: "923d08d1f3f44cc5534e0dc1e01d02f7fb010ce1645368010e1d2fa2b49920a8",
        json: "ea87da20786195250f0530d7cc9925d01f076d2cd92fda3b28eeb58108bd957a",
        bin: BOX.bin,
    },
    position_subnormal => Hashes {
        glb: "7e7084f2f73a0c5e0d6eff8b0a956d2ab59eb320705543bd5ab60c4b63f79f16",
        json: "f73fad2363c1fadb1237d19141573b3f88e886c4ab76b112399a08f6d1525872",
        bin: BOX.bin,
    },
    position_x => Hashes {
        glb: "110ce91f119246ca26b51192dea1b9a160620eff23d6fee8a35f8385e561dc6a",
        json: "6ac8b895dd45e77900302f1cec54240f42010ab7d82f8dd23322c45c63c85af5",
        bin: BOX.bin,
    },
    position_y => Hashes {
        glb: "d560917271a80ad8a1825b9b351c4126b212f7c23fd9a62aca6a3b2c32dfe797",
        json: "1d18305bcf9ea2138b518556434a48c035b4b5aec01b366d98fd20a9e7d3f073",
        bin: BOX.bin,
    },
    position_z => Hashes {
        glb: "637ac87a0f2c919629981333ffbeef49e7a6cb457814064ac93ba73ecfff6787",
        json: "f0caf149b99511867a32b54648ee9e3e31f08ceed71e3b1673da81a99b0b17ea",
        bin: BOX.bin,
    },
    rotation_fractional => Hashes {
        glb: "8af682bec6591d11d66b121c4e1825b8d4d6fc68f73bfbb3c8d16785d8e5bf4c",
        json: "861bf18bd6ec7ddd26c96dfe4f68718602af88e78f09955d92538935827813c6",
        bin: BOX.bin,
    },
    rotation_full_turn => BOX,
    rotation_large => Hashes {
        glb: "11fa911141669f0064640e0124e3d69633409853036657cabd1775071ce9af65",
        json: "51036b3f7bc5cfe5dcd809b586d7cd4e36ac106e2c3068081a2e0601e1082538",
        bin: BOX.bin,
    },
    rotation_negative_turn => Hashes {
        glb: "95e24cb6655754981740c75947d5cbe73c83c2e89801a6a3656d5eab55f5a1b4",
        json: "1158e3fb28c458aeecee045927dd1a3abe0be203bc13ae910f3dab6245b1ef26",
        bin: BOX.bin,
    },
    rotation_reordered => ROTATION,
    rotation_tiny => Hashes {
        glb: "8f9f5e1111634ff7460ff0af5c3087c7296228e40fe8127cb8de1a31a142484d",
        json: "83f1ef56a616fd456dee4bcdc4dfba8f4dd129ed50ed61ae608bc7c0302f48b0",
        bin: BOX.bin,
    },
    rotation_wrap => Hashes {
        glb: "30141a51e821a0e99ec8438919bebd19c1982f3c47786f157d52621fcde5d171",
        json: "e9a8ce8c9b8e8cc0fc484b823045188f578fa34b3f2d841f5faa523e2cdcdffc",
        bin: "57e681795e59062da427fee80342cc1326574e7261086dbcad2da5d6cc9c5e7a",
    },
    rotation_x => Hashes {
        glb: "7af5c4a0cffefbda31d9e9f9cf2f5ad31b283874351328abbdbeccadc0301a28",
        json: "904429d0e16e39017aec0723346ed3fc284f1b5e60742f08626fc84954740378",
        bin: BOX.bin,
    },
    rotation_y => Hashes {
        glb: "51483d03b03cb0804f61c446ee26c4db3bf557e32a9c6d5afc0e5f14f1da8a6b",
        json: "f5e2c1dd0c807b3aa2883ba6cc050ea07fae7aab47d8ef51896ef4c414df2295",
        bin: BOX.bin,
    },
    rotation_yxz => ROTATION,
    rotation_z => Hashes {
        glb: "80d5336b1c5c96446e5783f0eb159a92dc2c8ede2cdb658d0de8e5dbe9dd4767",
        json: "a2b742908ee2a426c2397a827fa9661cc2afb9e0d33bec574a39fe1902c349b6",
        bin: BOX.bin,
    },
    scale_nonuniform => Hashes {
        glb: "86759ed1698bc66858488006e4e750249cba40d7e5e81e4f05e45137d8c0c672",
        json: "fbc7e70e60ae90abda6e7c5088fbb0b34e3216cae16f97d4e0074e7b51128c6b",
        bin: BOX.bin,
    },
    scale_uniform => Hashes {
        glb: "3bf36333951b2e66beb066b6c71668f9d510b25b2465c583d9bb666bc013e3b9",
        json: "7113a5253d99b27d116e6e036d1e5db8455688d8bf20d7a61cb13c42905c33d6",
        bin: BOX.bin,
    },
    scale_x => Hashes {
        glb: "2a899ee5522d323dc3944326e4618f0638ab2a9efcb04c41220e771bc49cbfd7",
        json: "000544c2cbc9107caf1ad5ede5793527be1f5c5f8ce0aef4b9a3decf6e625862",
        bin: BOX.bin,
    },
    scale_y => Hashes {
        glb: "08e16b53b5d5b15944004420f894641fe13c1cfb77917a2b1a8a94828d75788f",
        json: "051e0a4ac1d28cf44ddb4b1abe96274f901a8c2579a44af9ad076e0b14f2abb2",
        bin: BOX.bin,
    },
    scale_z => Hashes {
        glb: "7d98af090b45a08fadf9b81ff6ebe3fcd07a935e72a82115cf8f5355d9c5e95d",
        json: "ad5ef300d17009e96f6785477cc9113a36fede3116a8856cb8658e0d545a837a",
        bin: BOX.bin,
    },
    transforms => Hashes {
        glb: "abca841f228a23d027e4e74f6d3c34b17fc5ff5cd0e550995f66ac06f326ec45",
        json: "638af3a76c9380b1addf52c166620b25599a39030ba35ca60f34e07e99ac3cb3",
        bin: "affee6833615bcf09a67a49605a83112573597ca9d06c15be65ff28e042c82dd",
    },
}

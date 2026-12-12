use super::Hashes;

const DEFAULT_PAINT: Hashes<'static> = Hashes {
    glb: "197fd8000c68815be81ebc809764df8db7aa738ef806d782453a7c3a4bc20b3b",
    json: "ce95220acfe805e288e1b395cdaaa9c772fb617fdfbda029a69950dcaf1b8f05",
    bin: "fe3495d7bc7f959aa8650bd0534f7f07ef4864a631308810900d56ca9d95a13b",
};

const SRGB: Hashes<'static> = Hashes {
    glb: "553023c8d74e8701db077a7f43b9ce5ed4d522d9404e94e0ab6af797ebe132fb",
    json: "4ba788adc55309146ee49e15e7a5477f9bfbcc80361b3885b637e810a3f731ec",
    bin: DEFAULT_PAINT.bin,
};

golden_tests! {
    "materials";
    material_black => Hashes {
        glb: "3a728bbb4397d904bf16fd729c8d6a6da1f762f297912a9044cd3066ccf0b2f3",
        json: "0cdec2e7032a5835007cde6432bd095d17bbf91022e675bd2f4146e946d0ac84",
        bin: DEFAULT_PAINT.bin,
    },
    material_blue => Hashes {
        glb: "23498b75039ca03d3f37bb8e0160d072cc83296a68aea5a48077990328e45275",
        json: "b8920dcd29d405c10fce14e5d2fbaaad0953cd0f3ec1fdd5aab09b310d4f9313",
        bin: DEFAULT_PAINT.bin,
    },
    material_default => DEFAULT_PAINT,
    material_explicit_defaults => DEFAULT_PAINT,
    material_factors => Hashes {
        glb: "021fcf8da3223c3b6ae20d3101d3fa3ebb38db8ce4fd69e586887f7db2fd2a38",
        json: "900630d8605673cc04b7f63c9a0a2ac0767b1af8d7074f67b240a1eed8ddb962",
        bin: "9dde5ee7b5a5b98775c564f6c17bd59ccca94b7433ed0787d7b117daf56fdf4b",
    },
    material_forward => DEFAULT_PAINT,
    material_fractional => Hashes {
        glb: "fdbb02dd5a4feffe15b9aaaa7d0e003f80eefd0c294e65e62a63994abb44924f",
        json: "47e354f30d39c985b5d3a005e764c012278bf864cdcf32e20bba9a644d068a75",
        bin: DEFAULT_PAINT.bin,
    },
    material_green => Hashes {
        glb: "5567a79abda7c7e6a815ea839ad145eeb8e923e8a2606bb7ffadd4046bbad4db",
        json: "d3e51e674fd9da271847746019d2ad3c81ce4b4ba0fd401ee283aea29610859d",
        bin: DEFAULT_PAINT.bin,
    },
    material_identical_values => Hashes {
        glb: "cb0ae460657e4cd7b252e0daa7f77aec01508ae338bfe788c4ab76943a87be73",
        json: "f65c00ae2d61c6589b612edc0fc0ce6f38c26a9ed430075ec5711725a3015237",
        bin: "4c620e9d7dbc551c376923f7af282fc4f61e2652f91c9dd73e212d4368643816",
    },
    material_metallic => Hashes {
        glb: "860ae5b9f68e84b88e0a1d14d18f5f0f6033856aa0c112562897dca5e7ead80b",
        json: "93441f2ad89c629a5b97cbbadd7f828d4eb3399d78d8c2bd20e5b0b1a1c12423",
        bin: DEFAULT_PAINT.bin,
    },
    material_order => Hashes {
        glb: "1b2650b9f42daa70599420da19d3eb807eed541f1ab17573c2059b65a766044c",
        json: "550a9b1b7f5706d5bf3677dbcbf533c5a7fa2af54148cde49974a5aad886a546",
        bin: "38f05fe7a6f902e2bc20848e1f955bcb4551ea4a213252527afc07cb5d4e7abe",
    },
    material_red => Hashes {
        glb: "6053b0d298ee49aa65fd85cc6b8927d6c7f2912bb56f131b6bc49a5cc861b437",
        json: "c8567aa30b9b5efb47d7bd22bb8dd56e67a3d641d4d0720797f77e986c69a81a",
        bin: DEFAULT_PAINT.bin,
    },
    material_roughness => Hashes {
        glb: "aac243ecd2b77b294c1fee9cd1569fd3efffaeef5e0c728adecc2eecfcad8142",
        json: "e734a15390a942a4df0084f63b6eec50a2ce1e77d246556bc8d9962409c3f4dd",
        bin: DEFAULT_PAINT.bin,
    },
    material_shared => Hashes {
        glb: "99e4c25628977b54031f11f98783bb234cec324297d6ba101df9ed3c2ad13641",
        json: "4a0594d980ceb190271a347d564f8594ad292942c0d25c67539435d5c011bde0",
        bin: "4c620e9d7dbc551c376923f7af282fc4f61e2652f91c9dd73e212d4368643816",
    },
    material_srgb_boundary => Hashes {
        glb: "718275d68c426b2916b3e8446749637ee8095501a3cca6594250e114a5c76f59",
        json: "6e11bff97066bcdb6c57f7b255ffc9ee9e8dee05a32794933503fe690559c90d",
        bin: DEFAULT_PAINT.bin,
    },
    material_srgb_lowercase => SRGB,
    material_srgb_uppercase => SRGB,
}

use super::Hashes;

const DEFAULT_PAINT: Hashes<'static> = Hashes {
    glb: "710b8e6ffc3d42f48ba87ebe797f83c5c21645fedcd6945e86fd3665f68cf412",
    json: "c6f70459be529751fec09bf7da67b2aa118906a6ee724835ac2246ddf8f7f5a6",
    bin: "fe3495d7bc7f959aa8650bd0534f7f07ef4864a631308810900d56ca9d95a13b",
};

const SRGB: Hashes<'static> = Hashes {
    glb: "65baaefad736a667fe4a48f519eeb8d7c5ad78b5c624d951c26fdde7c952856d",
    json: "20b55dd828f816c475f9dfed53a7a6e8b6120a3ec1ee4431dc58115250d87434",
    bin: DEFAULT_PAINT.bin,
};

golden_tests! {
    "materials";
    material_black => Hashes {
        glb: "bd11b3e5283e540b4d2786168ad865f21992f30f440013b7f520c0b4e7efe6b1",
        json: "760a97e6483a29275b36a3824c59373b1c402bfa31e1717334eb11e22df5d71c",
        bin: DEFAULT_PAINT.bin,
    },
    material_blue => Hashes {
        glb: "e1c6095187a16008ad370fecc8e31effa9e386286f04a95df9d7bc8697b52722",
        json: "cfdf1645664fe67820c866061965a856322971c5eaa5b03b032f70f3e40085ab",
        bin: DEFAULT_PAINT.bin,
    },
    material_default => DEFAULT_PAINT,
    material_explicit_defaults => DEFAULT_PAINT,
    material_factors => Hashes {
        glb: "09500fca17045f017e4e2534d2e641a628ba8106c2dcccbd99e0e1d98b5b0b86",
        json: "08a13e6d0ec353d3453d0903ac1bb0b7743c90719886f4ff05ee453bff3388b2",
        bin: "9dde5ee7b5a5b98775c564f6c17bd59ccca94b7433ed0787d7b117daf56fdf4b",
    },
    material_forward => DEFAULT_PAINT,
    material_fractional => Hashes {
        glb: "c3c33a265e0d0255a6317d703936d9608def75ebd868c716e9646690b4ee1d97",
        json: "0a82f1b3d7ec54cff01f02c607544ff7e9537e36dc5cb5a10684fa3e815739ed",
        bin: DEFAULT_PAINT.bin,
    },
    material_green => Hashes {
        glb: "347516a35b2280cdb30e5f77e9a2a016eadcf988e11be88f472f672dee0da124",
        json: "00389d041b9ed89bf5441c8f32b661077aa70729c000e9f313d3e4146fcafbec",
        bin: DEFAULT_PAINT.bin,
    },
    material_identical_values => Hashes {
        glb: "ba62c8489bfa980950f071bb2d3999bbcff12b140b65e7ca956fd16277b0dd09",
        json: "655882256ccbeb175cd07ffba7d73f7074b16386106001c101faca0b125de6a0",
        bin: "4c620e9d7dbc551c376923f7af282fc4f61e2652f91c9dd73e212d4368643816",
    },
    material_metallic => Hashes {
        glb: "dc09dde16c12624407f8d88aa098ed43e495e973a1185d3c8e627187fdda3c45",
        json: "08991e8e9876a83b09f327707cf9f3e6c8d1558a08c4b6acd0399620d38e82c6",
        bin: DEFAULT_PAINT.bin,
    },
    material_order => Hashes {
        glb: "a62b198c701d0570ee1dee179e3ac581729783366110decc105f09e38350c046",
        json: "b7ef287551970cb1551f207a2ce1bb702471d6b454a1f4e4eefbc1d52b24c1c3",
        bin: "38f05fe7a6f902e2bc20848e1f955bcb4551ea4a213252527afc07cb5d4e7abe",
    },
    material_red => Hashes {
        glb: "2e80ccd7ab0c6f527e9d02a25ef68eea30bda17e2312fcc3c76dbd7e5f0a5faf",
        json: "2662d608149fdbcdbafdde837cefd15e3dbb3d6982b59319d058cf1f3c682604",
        bin: DEFAULT_PAINT.bin,
    },
    material_roughness => Hashes {
        glb: "22f1c6d141fdbb3fd7a700f7d899799c7eb319bd0657539cb4f3d1a6111200ac",
        json: "f633c24412254928261bc14f2e3c4174e4cdabe8be2e324abdcd8c76108efbbb",
        bin: DEFAULT_PAINT.bin,
    },
    material_shared => Hashes {
        glb: "b8fc9492484a9bba671d004757cd83adc14f0061810319448eb2f5feb57c3b34",
        json: "6668b224099a59845054b7b6fe8acbe431d727529d485c2a66ce24a08490d523",
        bin: "4c620e9d7dbc551c376923f7af282fc4f61e2652f91c9dd73e212d4368643816",
    },
    material_srgb_boundary => Hashes {
        glb: "0c67fa5183602f1b5293b3cb61153bd4cc083ded7ee9acc47b46f6fd2f6ff1cc",
        json: "8289bb69e0408c35c06e2227eb1c54be9df1536f7b6ed21167f00bb2c7370007",
        bin: DEFAULT_PAINT.bin,
    },
    material_srgb_lowercase => SRGB,
    material_srgb_uppercase => SRGB,
}

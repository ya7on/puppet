use super::{BOX, Hashes};

golden_tests! {
    "hierarchy";
    empty_groups => Hashes {
        glb: "6513c973e5db55df0931c7fa67f0679ff3329ea8f5ca0724053fc531e9e3a9bf",
        json: "8db13b4f405561053b41f7a64a124f9d448a4343259b0bea33a8fca7c5c4f060",
        bin: BOX.bin,
    },
    forward_nested => Hashes {
        glb: "060fa00b90106a0aa5127e568544df52f50c335d159d89f45c9eb266d68d01ea",
        json: "dfd0beb26eb31164a7c32e475d8fe47f024d23df82101ffc19c8f5173b498731",
        bin: "4c620e9d7dbc551c376923f7af282fc4f61e2652f91c9dd73e212d4368643816",
    },
    interleaved => Hashes {
        glb: "e42b6c6521c09fc3b24ebd7484b1c7ab6160e91a7d5dd924221b93490a0ebacb",
        json: "4e02053ee2aba7b5ece0e4cf632c77917909820efe7e0070338b7d3a9a1d2d1b",
        bin: "fe3495d7bc7f959aa8650bd0534f7f07ef4864a631308810900d56ca9d95a13b",
    },
    material_parent => Hashes {
        glb: "55d1a0b1896bf8dc15cb602788898a56bd99e2801271eb9e18bcae891d369251",
        json: "8c4bf992d84408f254854d0daa198555881f8b7a32a433e2c5c3fedbc8903ae7",
        bin: "21d5d57d77d6b3d471681e8ff113ad451b6051d5bf8c5ea8a4ea02ac87cc7152",
    },
    max_depth => Hashes {
        glb: "f397ca7f62f98413d56bcc63e84477e5c02e8bbf1c515332378633792227cae9",
        json: "836c1b8fbe079deeec7ed232584fb2e5d7d8fbe35a818dcc1f2b212d6e347fae",
        bin: BOX.bin,
    },
    mixed_roots => Hashes {
        glb: "b944a14e56f6593df2661f674015158bf90a740aa546a557d6d6afb21e25e898",
        json: "8df589a3f2a4cdf4a313f4363d743d5af567427d0468e4c0b86803ff2e41c4da",
        bin: "e8430f675903dcc60232f7fed6cdc78985f6aa183234dae17ee0781668a61a57",
    },
    nested_local => Hashes {
        glb: "dfdf7657590ed25748f20ce7cd04a854b3fdd1fc9fa868616629a111c1128cf0",
        json: "3d4d8bd2ddb055ba7b5b48a71d52362baf60b382940195385b5668b7679cfba2",
        bin: "c336b7bd7a5f05806bc45fdbcadfd327962c8781fc8279fe3257149758ddf38d",
    },
    object_only => BOX,
    passthrough => Hashes {
        glb: "34500c1392c60dd90de1ba219e4796327a2b9c4ae2f800e909eba3bd3f0e97d0",
        json: "32ef8c8d9e15a67f47833a9da3424e768db7ced8e564e6c0e39bbc1edec37d81",
        bin: "c277de180043d35dc6854ac8b30cb865f997baccd635e4997d018ffc96f51438",
    },
    shape_parent => Hashes {
        glb: "e3ce345577dec109a565e176d5d86ebef5d6fcde8e2bff2047b65c8cb0ceb385",
        json: "0b2abcbbb64e8ffb963ce3d4d9fcc970a451f344a783cdf27a5435012bf69e8f",
        bin: "bc5c88d27870426068f78532e622c557629aeb215e5e21ee2705858056b65a0f",
    },
    spatial_parent => Hashes {
        glb: "9ad758e63ded3bc4b09d65666dd6415f6fb405be35bc6dc0184cb40cc7fb3baf",
        json: "6a11abeee93b9b59b3eb59a6086cfe9e7caa136f8f64f1457d21bb1235324328",
        bin: BOX.bin,
    },
}

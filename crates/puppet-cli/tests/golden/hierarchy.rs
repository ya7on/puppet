use super::{BOX, Hashes};

golden_tests! {
    "hierarchy";
    empty_groups => Hashes {
        glb: "4432acc27c2f580a839f9c758333e6cf038739ac5c2d442391fe29a6d65e3c33",
        json: "41031330ab420cb308f037c9542663aea1e373e2f3cf790aed5ddac685e12fb5",
        bin: BOX.bin,
    },
    forward_nested => Hashes {
        glb: "9d2cd9d6df1d9cbf4fab9b2f7ab234569f931e3638eae80ad6812e7d745ed343",
        json: "8b9745ab183fbe1edd0f2620aa2227db05a4c44e20638e828f1ca1589751873d",
        bin: "4c620e9d7dbc551c376923f7af282fc4f61e2652f91c9dd73e212d4368643816",
    },
    interleaved => Hashes {
        glb: "e42b6c6521c09fc3b24ebd7484b1c7ab6160e91a7d5dd924221b93490a0ebacb",
        json: "4e02053ee2aba7b5ece0e4cf632c77917909820efe7e0070338b7d3a9a1d2d1b",
        bin: "fe3495d7bc7f959aa8650bd0534f7f07ef4864a631308810900d56ca9d95a13b",
    },
    material_parent => Hashes {
        glb: "89d5f5ce56dd141849ef2eb967a9d734533fa68a01cae248a4257cbff0635d70",
        json: "0d161fba128f3da64898f43ca21f0c43980204f0004c731f2efb23d02d3771aa",
        bin: "21d5d57d77d6b3d471681e8ff113ad451b6051d5bf8c5ea8a4ea02ac87cc7152",
    },
    max_depth => Hashes {
        glb: "4ed2c6a4176e95877b8e1877411991a197c1c0fd1771072256d688a8d8b10474",
        json: "a3c58a7c778908d0ac304d97c86a13831f2f387cdd89c5efe775ec6e811b4300",
        bin: BOX.bin,
    },
    mixed_roots => Hashes {
        glb: "cb97c5576998e9d27928fc5f3e3240da4b86a7441c8fd95d0073d67ab3935aa5",
        json: "45d2fc838160b61d01e653add59397d1adaf765fb5d4752b5126ae7bef0cb26b",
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

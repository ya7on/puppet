use super::Hashes;

golden_tests! {
    "scenes";
    scene_all_shapes => Hashes {
        glb: "f10c8d52a6481f050dcd8b6a26347640716c4744a4c4c3def7196b6105e7f933",
        json: "7d30783bf3d064084a084c31590ac65b06278bbfa8a9767897ecc1fb59be8c80",
        bin: "57004785c841d9773b10b6543a1675398887bb2cf6ffe90feffc362e2f60bdfd",
    },
    scene_case_sensitive => Hashes {
        glb: "cbc1f480478b9034554b53c3a3ed0cdccbb7d5829b56360c01372573d82d1342",
        json: "a87bd647e80b329909e183baacb1475e86020afa1a5873b1c7d1802e9a156430",
        bin: "2676a1eea6a35606c11a99e950835db7d261bcfdbb1272f8b303917ace1ad172",
    },
    scene_lamp => Hashes {
        glb: "1909aa209e22c04daeaecd3e246d54617da535fc3f8f51189ba1541a3440eed2",
        json: "100ac6028e2c3d20b84fc52fb8da9159add13a3335e6d15fcbc5909773b91689",
        bin: "e79723b85109fe9573efcdbe28c56c6a35344090368380d6002716ef7fb9d1ea",
    },
    scene_order_ab => Hashes {
        glb: "fee8f6f0e4f0afc13f0984cd69b51b91ecc55808058d450ebd8a6d5b4763fb91",
        json: "06e7a6264ac5409e60f0f79e29388cb0991691859b212cc53aba1eb5975c3f04",
        bin: "f071b379678e354025286c4b18b58327698a7c35db47aeafee6b2fc2a1aeefd1",
    },
    scene_order_ba => Hashes {
        glb: "1af64259fd1d9b78a4f9fbce1191536e39d0a2d6e09e0a4a8ae2da92b5418e92",
        json: "4a770178dcd2b3882ecedd46226950ca3570834c81027603ca55808ceb3a9118",
        bin: "2676a1eea6a35606c11a99e950835db7d261bcfdbb1272f8b303917ace1ad172",
    },
    scene_padding => Hashes {
        glb: "ce60d02511c03f5bbf1312dc3e3e12b6d1ae5b9e430cbfa00ed6a60b1d1b6e11",
        json: "bc567a6ae38cd8d25400c6ce45532a186966406239538c4a0ae38acd9f72e38b",
        bin: "fccca6a9c00254b4eac55c8eec9c5cc189c2b73a47462186d585a8d4bbefca30",
    },
    scene_repeated => Hashes {
        glb: "235d95b0ddc6eee75b9b8d91e69e39ffe1f5b6c61f19428184f93d8d2984e6e5",
        json: "19cfcf3c23f4e15eac555c1d55167d36673258ce3c2a114659a717262026b825",
        bin: "21d5d57d77d6b3d471681e8ff113ad451b6051d5bf8c5ea8a4ea02ac87cc7152",
    },
}

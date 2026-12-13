use super::Hashes;

golden_tests! {
    "scenes";
    scene_all_shapes => Hashes {
        glb: "7bd0b1ea42d78d4c557bc516a4ad3d04424635b91c9ccea33a50470888672629",
        json: "ec964ac0510df6a4d49ad59807fb1aaae31c5ebd58e2bb61ec9d17774a218eb2",
        bin: "57004785c841d9773b10b6543a1675398887bb2cf6ffe90feffc362e2f60bdfd",
    },
    scene_case_sensitive => Hashes {
        glb: "73be563004dd4204c870e77e2a354993bfc4f036e40669165d6ca3a4cc527024",
        json: "e571bb218cc65187904d6cfc5d7ae34415586ff8d20b24614d9fafe26627d4a0",
        bin: "2676a1eea6a35606c11a99e950835db7d261bcfdbb1272f8b303917ace1ad172",
    },
    scene_lamp => Hashes {
        glb: "b178165690653ae769574e7b3e27bbc8a7c2c37a04da88a76884ea4eb49fb427",
        json: "40bb3556355d06b1bcee0a85964d85f32713db039216da26a3c44c8385cd3430",
        bin: "e79723b85109fe9573efcdbe28c56c6a35344090368380d6002716ef7fb9d1ea",
    },
    scene_order_ab => Hashes {
        glb: "e26317eb9e7169fffe2a354d33a1c610c6efdd89232fc1eb4c3c92840eb92bae",
        json: "a90823f9b54f3ed9faf98175d336b9b433721ba13d9706ce5537033592b747f7",
        bin: "f071b379678e354025286c4b18b58327698a7c35db47aeafee6b2fc2a1aeefd1",
    },
    scene_order_ba => Hashes {
        glb: "2e76361b68d791c8fd1b97bcde7dec3f64444bc251eb92a6e7e5a7c73ec4cf8b",
        json: "7e07b56674841d0ee652a02ad84c0fa4c8fef5a9889602d25ab77390db9e0ab3",
        bin: "2676a1eea6a35606c11a99e950835db7d261bcfdbb1272f8b303917ace1ad172",
    },
    scene_padding => Hashes {
        glb: "104af822c4d92a4398d69bdb86c5c396080dc3d5b94f331c30a77aeb192913bd",
        json: "5926de282b845380572a2d53fc407368e0154e8148b7ca86bb12b563e6baf215",
        bin: "fccca6a9c00254b4eac55c8eec9c5cc189c2b73a47462186d585a8d4bbefca30",
    },
    scene_repeated => Hashes {
        glb: "4cd7adbf463536ce9035b678e2a7c53f2c5b2fa1006251fc6d95beea37f9ed96",
        json: "68ffa8162efd859f091886f4f827739c082a8a0a608ee52c3afad43cc24e67bd",
        bin: "21d5d57d77d6b3d471681e8ff113ad451b6051d5bf8c5ea8a4ea02ac87cc7152",
    },
}

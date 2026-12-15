use super::Hashes;

golden_tests! {
    "scenes";
    scene_all_shapes => Hashes {
        glb: "20bbc747f77c8f09b94d15087d729038442cc3fa1e2286b5d4095c37150c0b08",
        json: "34fca94344e4a07dbcb448d62b9dc614f991f0b20b1cb6df6f19c076656c8c29",
        bin: "b92653c8e0f538ef3313d5e60edf3ad2bf05bee528548120eda982aaaa6835b7",
    },
    scene_case_sensitive => Hashes {
        glb: "73be563004dd4204c870e77e2a354993bfc4f036e40669165d6ca3a4cc527024",
        json: "e571bb218cc65187904d6cfc5d7ae34415586ff8d20b24614d9fafe26627d4a0",
        bin: "2676a1eea6a35606c11a99e950835db7d261bcfdbb1272f8b303917ace1ad172",
    },
    scene_lamp => Hashes {
        glb: "9e08ad7ed35e333469c1128e84b7007701749ea364621d834bcfaaf4dd741685",
        json: "e49c5f65e24a67f5c993033c964b1f14f45fada1bbf5cebfcbfac191f856ae26",
        bin: "c44950ecfcee294c008bb058d31d8f148badaa18ec4b950f9234f5607a54f878",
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

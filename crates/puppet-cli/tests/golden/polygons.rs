use super::Hashes;

const SQUARE: Hashes<'static> = Hashes {
    glb: "e6aeaf0588e72553e3a3ea89eba367cd34a433d47e23312c440dcea509d7dc79",
    json: "571b6dc0b39ce2597e4c03f55e42e10b332eaefa3a83e6c97d09119a5c0f2632",
    bin: "963549e6b4866fc973eead176890056e4cc7cb4ab25b4dcfc5cf88791963938c",
};

golden_tests! {
    "polygons";
    polygon_negative_zero_last => Hashes {
        glb: "de6ae41e5cab7873460a3face2a600d3fe5ec12bc450c9bef80d0ab9d0824303",
        json: "6ac06dee4e918c397659f6fe072881dbd3307460acef01647189ba89b65da10e",
        bin: "b3f5ed811bcd64cf00a077c0a13163dcf6007fa67a68f723e547bfa5827fd895",
    },
    polygon_negative_zero_first => Hashes {
        glb: "acc1b8557047f976db1151659ac8839e9bd89a784329f99141b58f23fd061251",
        json: "c4ff80703aa6c373fbfd1057093106ff0658c9488b511447e7b97ef1c4bc43ca",
        bin: "b6e3d231189e0d412e6167e040853e65a05e8956738cd746115ab9a8f57ac4a4",
    },
    polygon_collinear => Hashes {
        glb: "171ec819856af6ac10ea289447ed648568deddb097e0681e94d6aba93cbfefd7",
        json: "2cc70b11c8a8a2ef031c16dd2d4ea9711c56dc0f3a11778a5d54e1d62bf3b1b9",
        bin: "e162adbbcf8bd2cecb9745652ab9c561230cf475d7c0bc04f68543b507158206",
    },
    polygon_collinear_seam => Hashes {
        glb: "5798799edf3b7073fd2e4bf5b27f51cfb83229d59cc0c0404ff76cd897dae850",
        json: "2cc70b11c8a8a2ef031c16dd2d4ea9711c56dc0f3a11778a5d54e1d62bf3b1b9",
        bin: "b9de16c1448f216328ae377a99648c5be74dc2fd2168feea99f7a126683fc04c",
    },
    polygon_concave => Hashes {
        glb: "5e7f6289ac568e695bd9f0b1c3257babf2ba31f480f7d9c5cfd156d9c0d1926c",
        json: "fa1f5dd5b61eae36c209aea626a6377c3f8d8e8451c9c2d50181c36fee8984a8",
        bin: "d0f77576ecec3d55018ac065e2b9ebc352d680010065a48b1570964b5eb8c22c",
    },
    polygon_convex => Hashes {
        glb: "f6a998f2768078df52ab154360af56cfb6aeb8c737e5f952d6ddabe1c74109c1",
        json: "50227dd6609f7f8d4115eb6584417ce0d023f4cd78d00891df35f2ec75aff4de",
        bin: "2d709e918be74dcfd3de2bfe121d94cebbf583331560c1bc51e7f11a6180d3df",
    },
    polygon_nearly_collinear => Hashes {
        glb: "d3b139e404b243c79c64a8bd5a55ae33c1c6f3c9cdba8af19299977b08b58f88",
        json: "2cc70b11c8a8a2ef031c16dd2d4ea9711c56dc0f3a11778a5d54e1d62bf3b1b9",
        bin: "d0169f2af76b778fb629c769d039c4e52e845e11393143045f25d8c570e03c0a",
    },
    polygon_negative => Hashes {
        glb: "30d1411fb92ad663684b150704f853bbb0f1c08bd0f538cfefa8c433648f1436",
        json: "c8eb40aad0640283bd22fe181a5ea2564d1702d1ad1c4de68484f4d8cb6709b2",
        bin: "a207aca98fbbf7bf3e744b272d9a8a9e3e3565b555961c164c9b06b26347556e",
    },
    polygon_notches => Hashes {
        glb: "6170df7802cc8858d891fa1d4026f0c42e77f4f24f46c687c3514d8a005d241b",
        json: "310e4b579ec104cc349242c5ba697329aaeb1e8fa3210b1b672a4f66fb1e7bb9",
        bin: "1326a5c5015e8eb028129d47bc8fb1a72b0be5784373639c55023b8546002b41",
    },
    polygon_offset => Hashes {
        glb: "ad328244d9ee026380771f57975ac10a1959eca977748067f42a88fe15f32cbe",
        json: "ea35cd8cfb1e472353c294ea7f315d13cf9de88c91b1b8439712c8ab07854e5a",
        bin: "a786293280f130f6560743aa6725400de28f06bc97f703c784687833634fe08f",
    },
    polygon_reflex_start => Hashes {
        glb: "7a950805e9bdd134cca378c35667a9a5684f5bee60e66b2dadd3347eeaf63421",
        json: "150485842c5c51a6ffdfacb850e14c17281f41d59be431f6d7383c2596b73893",
        bin: "e45a9139cc3d009b6adf15f7a76c6fd8c9e95f7ec8e41cc37632eb448d1ac938",
    },
    polygon_reversed => SQUARE,
    polygon_shifted_seam => Hashes {
        glb: "6473c4cb3a78d4c90e92a34bd7028322acbc3e381fb2cdac94496909e84fbeca",
        json: "571b6dc0b39ce2597e4c03f55e42e10b332eaefa3a83e6c97d09119a5c0f2632",
        bin: "c7ee3d1c287e3edee6486c8120d19a5138510b7a50be89c51c610898ff78777e",
    },
    polygon_square => SQUARE,
    polygon_triangle => Hashes {
        glb: "74956eb946b51ad10e2cd5441c542d19eaaee1822525f559e847c6650fe5e561",
        json: "a9116bf9f02d464829951e906799c2a76e77a86fa2da14bf80a881dfa52347b9",
        bin: "3df7edd1f9ea4485ec095c40cfdc1a3f6c459cdf867e5fe2ec59a952d3eb7a3a",
    },
}

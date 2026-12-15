use super::Hashes;

const SQUARE: Hashes<'static> = Hashes {
    glb: "491a4253d8866b00f6c0d6c63f835fac19490992dee6164379b4167c271209c4",
    json: "571b6dc0b39ce2597e4c03f55e42e10b332eaefa3a83e6c97d09119a5c0f2632",
    bin: "0bb39c9bef8fcfbb3985422ba6710697dde0b32c80bf5d81b8039da7416249e1",
};

golden_tests! {
    "polygons";
    polygon_negative_zero_last => Hashes {
        glb: "1083527540ff1fa5b9868fa3247ec25e78f0c94f035d96d2da6bfbc5953664b5",
        json: "6ac06dee4e918c397659f6fe072881dbd3307460acef01647189ba89b65da10e",
        bin: "5b9eb251f2d76a708a5639632c7993b1a002f4cc9b51c6a118d498759110905a",
    },
    polygon_negative_zero_first => Hashes {
        glb: "735d8291df8a5a1c0d88f70830958cd22b0a864cff549346ae6ece7326819f03",
        json: "c4ff80703aa6c373fbfd1057093106ff0658c9488b511447e7b97ef1c4bc43ca",
        bin: "e2ff78b0cc6c9a78880cb0c7ed4cc2bcde327926ba77110b9401f9a6ab6af119",
    },
    polygon_collinear => Hashes {
        glb: "63aa8f52d1b2eafc5a47d70dd35183d24dfa68485c63f1b923f5c62db7a0dfb5",
        json: "2cc70b11c8a8a2ef031c16dd2d4ea9711c56dc0f3a11778a5d54e1d62bf3b1b9",
        bin: "b5ba007d559b7c37af3640550f96c30a48a34c6ac0fdb9019c6e13776fd59297",
    },
    polygon_collinear_seam => Hashes {
        glb: "a7acea20447b2a68c67cdfebd05ac61990cc0793a537d3f8af25740ee5355900",
        json: "2cc70b11c8a8a2ef031c16dd2d4ea9711c56dc0f3a11778a5d54e1d62bf3b1b9",
        bin: "4f6f781c9b3a01c1400607725ff2fca4f1d7de2e4058191e5a9937d887f88c0a",
    },
    polygon_concave => Hashes {
        glb: "ecbc8cf6f0db153c9193ec1317847a2c2bd0c55c42d9942361bbc2b2110c656c",
        json: "fa1f5dd5b61eae36c209aea626a6377c3f8d8e8451c9c2d50181c36fee8984a8",
        bin: "b02db2ad5904848fd28d43348d3549dc42c53fb8d14c391f7ec52258cc058ded",
    },
    polygon_convex => Hashes {
        glb: "645cf0f98d2faee8e2146a24f5e6da5057083377987ff3ff08bd4b59f5ae2253",
        json: "50227dd6609f7f8d4115eb6584417ce0d023f4cd78d00891df35f2ec75aff4de",
        bin: "d37f5dfcf0056f4414ba78164678c8ec06414411aef8fb7bf8bae4a2fd54014a",
    },
    polygon_nearly_collinear => Hashes {
        glb: "fa6c4bcae520651e3d551e951600c5a411ecf740960b2ee5b6c93c09ff8b035a",
        json: "2cc70b11c8a8a2ef031c16dd2d4ea9711c56dc0f3a11778a5d54e1d62bf3b1b9",
        bin: "0f540bb8792d0dbfd2d8394d4e8b21a33aed37f04e8ae861e18f50fc7fdb67dd",
    },
    polygon_negative => Hashes {
        glb: "f940f7d28121982c837f9d94ad2a6046132508e27bbada10724c93f8868cd58c",
        json: "c8eb40aad0640283bd22fe181a5ea2564d1702d1ad1c4de68484f4d8cb6709b2",
        bin: "1aab8313f7945e90d66230bcb2b01fd307cdf6c003082bd1059a15583cf27bd2",
    },
    polygon_notches => Hashes {
        glb: "f764d7b8329541b71cd78c45ebe234b4d6f7e858b90d1b90648756e117d5d9da",
        json: "310e4b579ec104cc349242c5ba697329aaeb1e8fa3210b1b672a4f66fb1e7bb9",
        bin: "67a72a02ccd1a6cf5dd5bcd39fd079ac065111135b4ea3d52f341f7f4aa59013",
    },
    polygon_offset => Hashes {
        glb: "ad328244d9ee026380771f57975ac10a1959eca977748067f42a88fe15f32cbe",
        json: "ea35cd8cfb1e472353c294ea7f315d13cf9de88c91b1b8439712c8ab07854e5a",
        bin: "a786293280f130f6560743aa6725400de28f06bc97f703c784687833634fe08f",
    },
    polygon_reflex_start => Hashes {
        glb: "c1d41c689322eed2f4d695912f88cf19b40249ae8f8e33caef80f73285172e1c",
        json: "150485842c5c51a6ffdfacb850e14c17281f41d59be431f6d7383c2596b73893",
        bin: "d86667edb4f8e521463ee0b70c7c07c5b178f9a4c598a488023caa6776f90b1e",
    },
    polygon_reversed => SQUARE,
    polygon_shifted_seam => Hashes {
        glb: "a0b7aebedbe2534fd128442b2f78088c8a0553fce98c30fc114dfeae22353380",
        json: "571b6dc0b39ce2597e4c03f55e42e10b332eaefa3a83e6c97d09119a5c0f2632",
        bin: "10c0bacbf9db44c518e01e05b8dacd092c6d214e7273089f42805db8c500b2a3",
    },
    polygon_square => SQUARE,
    polygon_triangle => Hashes {
        glb: "c95b6e863a43adce3d09add6902674233d5d51e59949619e48126897b8e9368e",
        json: "a9116bf9f02d464829951e906799c2a76e77a86fa2da14bf80a881dfa52347b9",
        bin: "041d3eab18334193f2ba9fd837d03012367490fe2e7d2f8caf9714348fb80f50",
    },
}

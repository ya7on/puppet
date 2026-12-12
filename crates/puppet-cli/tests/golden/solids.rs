use super::{BOX, Hashes};

const CENTERED: Hashes<'static> = Hashes {
    glb: "2ebf57a214e1e876734731f73237c01d3d62082e198b2ef9d7be60bd6a05025d",
    json: "572142d40bf2f2a467c0e61eeb59c5901f12c294f0786ad1ff9379833b02aad4",
    bin: "f3fa858be7214fdec1dc880100fa6c76d4f6eef43ede493baa857e7017302d65",
};

golden_tests! {
    "solids";
    box_compact => BOX,
    box_cube => Hashes {
        glb: "f075d1782510b4ee1364f9f69b8de1a7a1121862d8b3647a0d2724355d6e0fc0",
        json: "e4105ba9135cf1ac0741c7f8bffe6fc0c96d1de79d9720d8549a8478da3a1029",
        bin: "c277de180043d35dc6854ac8b30cb865f997baccd635e4997d018ffc96f51438",
    },
    box_explicit_defaults => BOX,
    box_finite_limits => Hashes {
        glb: "0882a3e6d818ca1639bd82454267eee28b57ca63479f42b514681cf61b8a9ada",
        json: "c0ad58650ab1eeb6526faf42593426e769db114b60255df4ee322f6302c6459d",
        bin: "bdfbeb7dbcd2bd2c03dd406a91e64eca4eb5e17603326405d376edeb82789c9e",
    },
    box_flat => Hashes {
        glb: "40c51f3192dd2b13415ba5d05ef8082da586112ed89e1769c6c8a83ed9cf0319",
        json: "9263a25e6d6dc6324cc72ff5c957e3826e47b019c7368ea7c1a57dadcfa3f15b",
        bin: "ae8ef5d989e61f6dabaa000910f6d9ebb1852a946ee83b7a1a6e11fa9b87f3cf",
    },
    box_fractional => Hashes {
        glb: "5d99bae18987e440b15b78cd740042454c89399ea868ca08c192aed817a05404",
        json: "bee2bfb34268b0e3fc8f269e41c1870d18ade746df8c6034560563564e3e6ef1",
        bin: "b3a091e732e151d6d7babfb3bcd0dd58637d7db67721126a2e98e1479097574c",
    },
    box_implicit_defaults => BOX,
    box_rounding => Hashes {
        glb: "a2980356281f7f17d4e3c2da85aeea0f2709391d2c633fee5410a88439602041",
        json: "f9a55136617116e415cae5d848d725b9ea61ef54997f3223f2369d720ce58dbc",
        bin: "46160cf7de9edf9e1b5390702e08bde344f8bfa609bdd9e03cbc24f023de33bb",
    },
    box_unused_material => BOX,
    plane => Hashes {
        glb: "944e94b28657f1be0a7bd0d618ced90f2d4c78c98adc8c5058e789faf769818e",
        json: "d8b2cc78d7a5a69926ecb0908966ebab0a6de5ed87a6b9e567cbf691a769b585",
        bin: "12b88c92d16e3d0d476fbae1d15266cfa835a8e4a6c829ff73b2687a1ebd7d29",
    },
    plane_narrow => Hashes {
        glb: "60239414ef8d46b869469d80e2129f9a06a7b8649fb0b93a5e02518cf176cd05",
        json: "229135d64ff0a2ad56d152f3770d201e0d7ff39e45e5b3ca9a34224339a8a71f",
        bin: "de81457850511b097f8a4ed0b7d1088a12101079ef4c090bedffdc15654c51f7",
    },
    plane_square => Hashes {
        glb: "b6d88024fb315dc6d22a3b0482c2dd1cc12e7f391a3dc4a1d4e0fb802bb6fe9c",
        json: "6dbf8e24b298048d2fbaab8295c1deb3e3fbf43c09b56c4ade447eee9647fa7a",
        bin: "fe3495d7bc7f959aa8650bd0534f7f07ef4864a631308810900d56ca9d95a13b",
    },
    plane_subnormal => Hashes {
        glb: "292089447d4bd915edc6ec5d0d4a1101697d5390b38d82fc7e567606d368c764",
        json: "d9bd4a67d4e6976f408041cb17c129b6b545cce10decd81c68c3561c8aec5574",
        bin: "d569747dd6ead198b92a1a00ef9bc10bd2c0924118f2cc88e36e22916465c51b",
    },
    plane_wide => Hashes {
        glb: "8086f9f112bdabdcf5a858425452adc4769dce4c86c12d5ce144294c4d05a08d",
        json: "0297f3cd5c34ec64edea81b8c7f6e507afc35e345db5b3d52d1ecd27675c6379",
        bin: "0ad653d9476c41e8a321b7e15e66cf123dfb71eed282fd50f87f2dff953a16a4",
    },
    prism => CENTERED,
    prism_asymmetric => Hashes {
        glb: "2280c315280b9018e1e506cfe34d942bd6f82d96c075923a9bc01534931c0a26",
        json: "572142d40bf2f2a467c0e61eeb59c5901f12c294f0786ad1ff9379833b02aad4",
        bin: "e0ebd9435918d67b5470e65e2bbf7ef4093c687ec129e4c0959dd6ed187e4b9e",
    },
    prism_center => CENTERED,
    prism_left => Hashes {
        glb: "49551884edec86a11e80706566ba2452b475ff8eebd9602b7931ad664c969a59",
        json: "572142d40bf2f2a467c0e61eeb59c5901f12c294f0786ad1ff9379833b02aad4",
        bin: "54cadb79df7d09492ef2425ac7e863f2984ccc5472a417ac3a102871e0094c74",
    },
    prism_ridges => Hashes {
        glb: "8f5ab69e60351e84cfdc16520bd308732328982252ef41e10431a85b22e66fb0",
        json: "7e7d9757c92481732250ed696952527f918f1cc079d95649cec98e8830048ea2",
        bin: "38f892fc8c8dddf08a0e6670cab8420dcbb8c9c59cdfd679b28bc7acb04d1b38",
    },
    prism_right => Hashes {
        glb: "ac446a98c5cf4e0f83e902d51879f706bae46d121faf6c0573ccbed37c55f788",
        json: "572142d40bf2f2a467c0e61eeb59c5901f12c294f0786ad1ff9379833b02aad4",
        bin: "4ff8878e19291f49516df8f1728ee3d3f95e68213f2e4dbde4266f028c969f4a",
    },
    prism_steep => Hashes {
        glb: "785b78bb9d66593faf5ca1567ff6313e6064701c29578d07adf85bcee8606a26",
        json: "6c68b2a26be72a3ee2ca65884867d0e3bfe7eb1b119278eba678780e29905101",
        bin: "2508a22084e80cf86d9af85ee66b96c8c5e0310c4432b5949a3b960967a79b6c",
    },
}

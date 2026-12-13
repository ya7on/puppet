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
        glb: "b67bc0494c1e415ab89b27e4691872a46dd1554f3c80899ecec152cc904bff4a",
        json: "bc3b7907309186769bf41f870f71423e3d0f76f6f0425e346a11585de3887e5a",
        bin: "bdfbeb7dbcd2bd2c03dd406a91e64eca4eb5e17603326405d376edeb82789c9e",
    },
    box_flat => Hashes {
        glb: "e15f0c07162bb602a582ea3055f96c6be83dc50e1e592618e67cee42bdbf3c5d",
        json: "e61eb34c7d6d8e571e832187e4fed40cc6cf3e138eccd21a430faaedf0905e29",
        bin: "ae8ef5d989e61f6dabaa000910f6d9ebb1852a946ee83b7a1a6e11fa9b87f3cf",
    },
    box_fractional => Hashes {
        glb: "f02878d2fe75bde7a1ab3d3afb4278409ef1e7a43eaa7ed65b17045325a670da",
        json: "9effe33aff7efbfff49a80a23fafc79c603355260468d974a3e97bddf488adfb",
        bin: "b3a091e732e151d6d7babfb3bcd0dd58637d7db67721126a2e98e1479097574c",
    },
    box_implicit_defaults => BOX,
    box_rounding => Hashes {
        glb: "9b4a752f3da8b1e75064af2e256095a98becfcf22ea941c970ce131b6480ab90",
        json: "b110b5244c4a82b79745bb419a58e25729b50a5cca9a902c5458a7a5662f37f2",
        bin: "46160cf7de9edf9e1b5390702e08bde344f8bfa609bdd9e03cbc24f023de33bb",
    },
    box_unused_material => BOX,
    plane => Hashes {
        glb: "944e94b28657f1be0a7bd0d618ced90f2d4c78c98adc8c5058e789faf769818e",
        json: "d8b2cc78d7a5a69926ecb0908966ebab0a6de5ed87a6b9e567cbf691a769b585",
        bin: "12b88c92d16e3d0d476fbae1d15266cfa835a8e4a6c829ff73b2687a1ebd7d29",
    },
    plane_narrow => Hashes {
        glb: "95d55937e1aa23d300f8ae81e04b205af9181a3cd71f368ec016c727e8abc9bd",
        json: "372526d47824548fd481a0bd967a75cd7be321384a01578f2fea839293bee721",
        bin: "de81457850511b097f8a4ed0b7d1088a12101079ef4c090bedffdc15654c51f7",
    },
    plane_square => Hashes {
        glb: "4574111961f27995f26529966bf93ccf4677b95fccb97e96657fbacfee5f3357",
        json: "7a9d0c866c8d086c58a184626c0559f4b84aa718923f70427640b55eb555b0a6",
        bin: "fe3495d7bc7f959aa8650bd0534f7f07ef4864a631308810900d56ca9d95a13b",
    },
    plane_subnormal => Hashes {
        glb: "6936de7c0dd2be1d352fd4492fa123daa270ee8b1b1493f12572cf9162fb841a",
        json: "8c49f6d5c3e9fc9a7933c5190bbe0ff18cea6468abb4b0e1678237fbe45d8da3",
        bin: "d569747dd6ead198b92a1a00ef9bc10bd2c0924118f2cc88e36e22916465c51b",
    },
    plane_wide => Hashes {
        glb: "06ce1de3b474a9d55d20b7e889db93346580db8d6ac2bd9cb7692b9b1e1563bc",
        json: "efd5e47a9983e70c72d0e63001d0a86d9b34a4bc5236fbe511414513804d8b63",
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
        glb: "f35d4f409c86630de52cd0a2c41f16183b7c45b28eca1dbcb86b940492d8e425",
        json: "5147257fcab0bd0ddd4a95901316eed289eae6a20160d4b59fb099d3e75bb921",
        bin: "38f892fc8c8dddf08a0e6670cab8420dcbb8c9c59cdfd679b28bc7acb04d1b38",
    },
    prism_right => Hashes {
        glb: "ac446a98c5cf4e0f83e902d51879f706bae46d121faf6c0573ccbed37c55f788",
        json: "572142d40bf2f2a467c0e61eeb59c5901f12c294f0786ad1ff9379833b02aad4",
        bin: "4ff8878e19291f49516df8f1728ee3d3f95e68213f2e4dbde4266f028c969f4a",
    },
    prism_steep => Hashes {
        glb: "b07b7722fa71a44e11eab436c5960345f13fc90d3b442df8f5d662d3e7cf56e9",
        json: "1721864babf424a24bc357fb7ab9feb6e5ea4fff31f72548743a8a4cdfeb078f",
        bin: "2508a22084e80cf86d9af85ee66b96c8c5e0310c4432b5949a3b960967a79b6c",
    },
}

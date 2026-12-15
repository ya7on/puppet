use super::{BOX, Hashes};

const ROTATION: Hashes<'static> = Hashes {
    glb: "04da2810e6bd10761cd198e18d33dc4a594fc08eca0f19f6d8dbff153bf5bfed",
    json: "c91a82b340c90677b800e76ee3acabe3192a4a4b411e3990593259b71bbf1f02",
    bin: BOX.bin,
};

golden_tests! {
    "transforms";
    rotation_cancellation => Hashes {
        glb: "df1f1001a090979a1d45b580be9b3da38ef12446e852994eb48cb81fb0e9425b",
        json: "c116686327331631fe4f0009a5bed71b772de6ebd2b2adc2b6e7dfadb40eec54",
        bin: "c277de180043d35dc6854ac8b30cb865f997baccd635e4997d018ffc96f51438",
    },
    position_large => Hashes {
        glb: "7f18cae7b72628913129cbc94656be6c2189fe2c3abefd9d7e4e5ce30206e72b",
        json: "867a82462bb24928190e3b969a86d2f2a8385de9570c4022720bb2d60c02ae20",
        bin: BOX.bin,
    },
    position_negative_zero => Hashes {
        glb: "e2a36450e5e93f85579d93974a84fb3eb6f608df1c5c7ec005a5bcbd92ed5958",
        json: "bab3051d34a16141303cc41781761f6385dbe03aed38d3c646c5cc56079a1c00",
        bin: BOX.bin,
    },
    position_subnormal => Hashes {
        glb: "944f99632d6e88c36f830ed086f75aa2dde697e4e9f11f24bd39fb257e892e62",
        json: "9384021d7e3be48623b72535f3adc3c620e88b9ae604acdf13c0ce94970a46ba",
        bin: BOX.bin,
    },
    position_x => Hashes {
        glb: "2314253229af3aa05ac3f5a079a2edbc8c740666886c2071509752e90a7d22dc",
        json: "cefbb8642e89f11a2f2c9b4b3129c426feaae428380a447cd791fe248332eb2f",
        bin: BOX.bin,
    },
    position_y => Hashes {
        glb: "9962f7f46dc4a852517717c1447774746a50f4d234eced3285d956ae57fe9d8b",
        json: "dbde5876a0c4c82935b13a494dd449b373cc3bf8398f757910d6f91c8f4925c4",
        bin: BOX.bin,
    },
    position_z => Hashes {
        glb: "90b0c1eeea85eeec6eab88bd3ddda451f45d55c9f6f76ca1b851342a74160ae6",
        json: "174e63b90d6c415b2a1fbdfa7778d607457f277be6dc5027a2734ffe76a3f21c",
        bin: BOX.bin,
    },
    rotation_fractional => Hashes {
        glb: "e9f7719679d590232e018535cf873ca66d4a4a479e2b3f62d8baf89a0e397bbb",
        json: "7959580b64cb7559fd1e6be59faff6284930f3fd1a1b7989be25bda851058972",
        bin: BOX.bin,
    },
    rotation_full_turn => BOX,
    rotation_large => Hashes {
        glb: "53e170bd2cd420d6e2c7c7d381743d06f01e39957bdb743fa69b44dc33dea39e",
        json: "12b84816b5dda992a358fafe611160f63674f6cf3d38703777d6eeab179e597b",
        bin: BOX.bin,
    },
    rotation_negative_turn => Hashes {
        glb: "f5e70774b72159cee24081055b9bd5914f501e63ba5864e356ffcb50db928fd4",
        json: "7b70dcab40d23d6521e59577c44d9abd33adbceb24009ea377288f40fc4bbc56",
        bin: BOX.bin,
    },
    rotation_reordered => ROTATION,
    rotation_tiny => Hashes {
        glb: "d1ba637f36e3e089e5009eafe042f04adcc67a05ce3cb0ab11ea7f6aeccc13b0",
        json: "194ea0edc6ef6456e32ce1d0d73e1556d0bcbd8194f5887179964593dad977cc",
        bin: BOX.bin,
    },
    rotation_wrap => Hashes {
        glb: "68cfe3822108c6958812f53be39dd53a4871cc86ebb99bf47db7ef9273953f21",
        json: "4b5eb4a84d8ead1c759445d786cf92ce2ae017d53762d75f874a37abf5a389b0",
        bin: "57e681795e59062da427fee80342cc1326574e7261086dbcad2da5d6cc9c5e7a",
    },
    rotation_x => Hashes {
        glb: "aae540ca6886292a822d6cc42fbe37be262c68976690a2a0b3de9f1ca216fb6e",
        json: "f127ef7428eea63450773afd384164e4107d249340b588358bbdee13e720c247",
        bin: BOX.bin,
    },
    rotation_y => Hashes {
        glb: "b01b7c378d2bd95f40246d96ab5f020156f2916508188383d95bb2618b5d8917",
        json: "e38aed4981199c4f425d58250b46b585e685bb18ae6418b6081eab4af83956e1",
        bin: BOX.bin,
    },
    rotation_yxz => ROTATION,
    rotation_z => Hashes {
        glb: "b6857987ce3b8ece9aa0a6972598c1e49e18307e88612b2e42d507f79a2e2ed9",
        json: "41f898af5a2fc983ad6dd1712ea6ccb7536009091df9097b4ab7c37d9d0bf6c0",
        bin: BOX.bin,
    },
    scale_nonuniform => Hashes {
        glb: "7cca2644099369d6035c6d05c50a701511c0bc1cd30115a14b422ae8e4595385",
        json: "54be86d15cdf10d5e44af567f2a2d2fa39e77e49b9777adc3e210ae25cd2ac19",
        bin: BOX.bin,
    },
    scale_uniform => Hashes {
        glb: "4832be928f5c6fd3873ecb9045b5ae64b5c334daf3976371a5aef2dfa6813d4b",
        json: "04c780febbdfce36fbd31a96e575c938165d7c13755c88542260763c4ac65f5c",
        bin: BOX.bin,
    },
    scale_x => Hashes {
        glb: "696d9c4d0183780f0c08603793c5aa5428612c8fcae4d9b75f5b3c61c9afc9d0",
        json: "dbebaee98d5504e6ba581ffe2347e6cdb5cc30a9bc28d33a1203e1fe825da2ec",
        bin: BOX.bin,
    },
    scale_y => Hashes {
        glb: "e56c1ac773fef00bb635d570f462eef80525ee07e36763fae50dcd82d7e5c76c",
        json: "3da86fe4ba3b8be474e6e16e7fa623c12c97cae0329881f93fb16b9e755309f6",
        bin: BOX.bin,
    },
    scale_z => Hashes {
        glb: "2a1a7c9548b1d21126fc57e32a89d18d5463507b76c5fdf9b497795cfb3e4c07",
        json: "75990f948a9cc8b393ddad4dc51ca5c7437f9d218c7bdc124f1983a204c11089",
        bin: BOX.bin,
    },
    transforms => Hashes {
        glb: "abca841f228a23d027e4e74f6d3c34b17fc5ff5cd0e550995f66ac06f326ec45",
        json: "638af3a76c9380b1addf52c166620b25599a39030ba35ca60f34e07e99ac3cb3",
        bin: "affee6833615bcf09a67a49605a83112573597ca9d06c15be65ff28e042c82dd",
    },
}

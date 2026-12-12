use super::Hashes;

const SQUARE: Hashes<'static> = Hashes {
    glb: "f652c95e8ffb1d823af2c2c3c341ac4891dc6a8ff9ee342a916af236f526d567",
    json: "f212dd446e7608a8e61646ee3f34c3449adc2cebad6a61644bb880d49483bd8d",
    bin: "0bb39c9bef8fcfbb3985422ba6710697dde0b32c80bf5d81b8039da7416249e1",
};

golden_tests! {
    "polygons";
    polygon_collinear => Hashes {
        glb: "727a4c00cf1dc5809e9ebd007d54bb423819324339b3599b2a14ba8e1cd57da1",
        json: "f29e8b834b35490cc6707a4882a9f72f24270b42e97e2272ccb91186280b9e45",
        bin: "b5ba007d559b7c37af3640550f96c30a48a34c6ac0fdb9019c6e13776fd59297",
    },
    polygon_collinear_seam => Hashes {
        glb: "6ad4c75737882f1c84e0c1cac8622fff575fc77416514339ea8a363cbf4a1997",
        json: "f29e8b834b35490cc6707a4882a9f72f24270b42e97e2272ccb91186280b9e45",
        bin: "4f6f781c9b3a01c1400607725ff2fca4f1d7de2e4058191e5a9937d887f88c0a",
    },
    polygon_concave => Hashes {
        glb: "ecbc8cf6f0db153c9193ec1317847a2c2bd0c55c42d9942361bbc2b2110c656c",
        json: "fa1f5dd5b61eae36c209aea626a6377c3f8d8e8451c9c2d50181c36fee8984a8",
        bin: "b02db2ad5904848fd28d43348d3549dc42c53fb8d14c391f7ec52258cc058ded",
    },
    polygon_convex => Hashes {
        glb: "89814d19127dfdcdfb6230d06ca7f847406be6705860c8489f81479ec51c0c0a",
        json: "15b0616e57e162d28e2c68855cc6feb098f315e897a39539e80091d18cf6e50b",
        bin: "d37f5dfcf0056f4414ba78164678c8ec06414411aef8fb7bf8bae4a2fd54014a",
    },
    polygon_nearly_collinear => Hashes {
        glb: "2b85a5c5d0ccc2fd88e35d072662697d5d8d7d18bf0c1e87508fbd29fc38839f",
        json: "f29e8b834b35490cc6707a4882a9f72f24270b42e97e2272ccb91186280b9e45",
        bin: "0f540bb8792d0dbfd2d8394d4e8b21a33aed37f04e8ae861e18f50fc7fdb67dd",
    },
    polygon_negative => Hashes {
        glb: "422128723f977df1469bf5f9edfde8edede0aaed024e86eabd0a0548751f0e5a",
        json: "0c0a0a982460889f0b7658c7a9d8d362849a527786c5235e36857821d1795da6",
        bin: "1aab8313f7945e90d66230bcb2b01fd307cdf6c003082bd1059a15583cf27bd2",
    },
    polygon_notches => Hashes {
        glb: "8e6545deee71af10278c386a4b25f6ac93fc5f078e72d4eba4fc7ac3eecd7324",
        json: "8206e50b3e72cb9d7d2f2d817f791f90bff958ea71d6033be0d64a1b0b4a6143",
        bin: "67a72a02ccd1a6cf5dd5bcd39fd079ac065111135b4ea3d52f341f7f4aa59013",
    },
    polygon_offset => Hashes {
        glb: "fcd16ec0795d06fde2d6b61bccb96800a55c0f980e10db88140182c47f503a35",
        json: "fe94125e4f3ef9694b2200c356e0a5209d0c5494165363b51d988375d714019c",
        bin: "a786293280f130f6560743aa6725400de28f06bc97f703c784687833634fe08f",
    },
    polygon_reflex_start => Hashes {
        glb: "7ee05d2393f5012acd92049680cc1fb072d8e31b96046b59367b5a88aa51e5c8",
        json: "310a0ede30da0b62ee51cfb08bee31e4cfbadb5c68b5044b051dc12b85d557f9",
        bin: "d86667edb4f8e521463ee0b70c7c07c5b178f9a4c598a488023caa6776f90b1e",
    },
    polygon_reversed => SQUARE,
    polygon_shifted_seam => Hashes {
        glb: "58fe8df30a9c7b3e0852a34abc4e48cd99abe1a4bd8c3b85b352dba55ff362d3",
        json: "f212dd446e7608a8e61646ee3f34c3449adc2cebad6a61644bb880d49483bd8d",
        bin: "10c0bacbf9db44c518e01e05b8dacd092c6d214e7273089f42805db8c500b2a3",
    },
    polygon_square => SQUARE,
    polygon_triangle => Hashes {
        glb: "c95b6e863a43adce3d09add6902674233d5d51e59949619e48126897b8e9368e",
        json: "a9116bf9f02d464829951e906799c2a76e77a86fa2da14bf80a881dfa52347b9",
        bin: "041d3eab18334193f2ba9fd837d03012367490fe2e7d2f8caf9714348fb80f50",
    },
}

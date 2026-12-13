use super::Hashes;

const RING: Hashes<'static> = Hashes {
    glb: "240dd53bcf1b66c7a36f476685c015045f778f1ad2ac3c2011e09a6f1d77a22f",
    json: "15d8e3a62063c59cd9f6e8a3b3b0eeb6ae0cab3ad9dfd3af073883a83229b419",
    bin: "a985a57c5d3a84fc5ee641613a718a5bdb4db5d9962bdbf22dcc70debbf6e7d3",
};

golden_tests! {
    "tori";
    torus => RING,
    torus_large => Hashes {
        glb: "7ddd3f8c8bd11fb8880a3fedf9982ef398c0c7562edb9562c3d70aef5e3107a3",
        json: "5059854b670dadef17c8e5cde2ea2d72b99dd0e0ceb14dd0e35d5fa45f9d39b7",
        bin: "c6e651546f47f144a9da14a096a6e349291d26ed02c9dcd818cdd3bad8e38bc2",
    },
    torus_narrow_tube => Hashes {
        glb: "db748ec4747f1ce111824debcce3051beb810e1adad51f49bdf0619a0c4b5ab5",
        json: "f555f17ac8a38936852dc560f7a1ab20247ae877a8748df521ba40383ad063ad",
        bin: "8fbfc23c8952b3c8d946aecd508be2bd402cc27e61b034f9986a380f0321a7ae",
    },
    torus_segments_3 => Hashes {
        glb: "d392136e8967462f8e7ea74cc3e5dedb28e3ffddb5424bfffedab0d3af88f091",
        json: "a8834c147ed2cb07209b21425c85148c18ccd1be238e29a06a70089a3d910713",
        bin: "a52af584ff321988baaeb171d5a0b32126d26016d7fe9a831f4fb352256f1d73",
    },
    torus_segments_4 => Hashes {
        glb: "53dde4fb239acd0a0fbb971d4f6f5e633e48eb4645f5a3ff9b5632e4df91e13f",
        json: "693589d75b33167d7687c675ee21a3cdbea6e5956e20d8c303be458dea6ca42b",
        bin: "7775fe68d38275e35cbcce9e707a26f50d836bfcc11e9dcfecbb016843d0c458",
    },
    torus_segments_5 => Hashes {
        glb: "2c9bcdb8393d5eca8e17838504b76677b2b30dbee1ce3479e5096b408de77c67",
        json: "da32b95da0bd701114abdb7a17776cd0d5511cc61ff64faccc484c779aae4f4d",
        bin: "21e8fe893de31782fe947b8df798a071c915755dee5bacaf96f7b29a747cb387",
    },
    torus_segments_7 => Hashes {
        glb: "c1a1bbc3a31d3e44c81d8f301ca3b4e04d4e58e41bd204ea5a09ab0848abf762",
        json: "458d6f8f4694b88f384654a0c75ba7b1ec7c3f6a0f33949efdab23ecc8512d3f",
        bin: "2e9276146c877e6245afde0904f988f25f5aae2626c60abdb9e0b6dd74800916",
    },
    torus_segments_8 => Hashes {
        glb: "7a30f6b1fdcb67e9cc6f5bb26c87f32937ea0589ba0e7fffc78ddc3a2991fc47",
        json: "b727041b1d400f8450e70be5ee6fac9d8eeb05d5477296316de6340d66c29a40",
        bin: "b8127bc36ff6bd8aaf828423561903c803780ba414b346459cd6807924501329",
    },
    torus_segments_9 => Hashes {
        glb: "57c078b68364d54480aa39cbfb614455ef05d7a5b3217f5e31af93d417bacaf4",
        json: "79cb5ad52905f4bcfc2bfe97b23fb4fe8aa3648129d13ad4e0e02f7880ce28db",
        bin: "5a9cf5fc04c3cae3a2f21c215145ca92fc3df42ce080411d92280564e02811b9",
    },
    torus_segments_16 => Hashes {
        glb: "ec1936f3b3dc7e1f3f6c740624b2700fed999e214ef2d3bd5e277425d70e7d68",
        json: "caaeffb059836f33c805551f600bf6a995077c96d3e43eb301f381715329d770",
        bin: "de509762437f9b608bcbbcc5859114cc14631e86fc79385ed7e4652b4e081a88",
    },
    torus_segments_31 => Hashes {
        glb: "890e41ad6014538532433b12ca10f6b117f0e00f578833a6bd0909a2583270a8",
        json: "eb17e64d2f9eb9191ff7423a59035ed7e61f26b2b6ba690bd3a45a73d54be8fe",
        bin: "4b21c39505b0fbcdf7aa5f26de87ca51ee3b78eab96ea4b69c8af943c0f5b3f1",
    },
    torus_segments_32 => RING,
    torus_segments_33 => Hashes {
        glb: "378d928bc3428b14168894a5577200fc118675932c3ad2898d20c65d6181b132",
        json: "eed739eaae5baf96f51e036140ea63f3c43d967490b2ecfd0d0176cd1a2d3a7d",
        bin: "c1d82b12fd7a2e9fa22772323c17b0a16bafb33569dc5f0228c461df361d3b66",
    },
    torus_segments_64 => Hashes {
        glb: "1b83c438489273f332bad3b3437d3b1868db0b083e10977e6ef40bba49ab9aa4",
        json: "978a3638af781593b9e942733430ba03a07fcacbaf96b76c45b6355ee45280ba",
        bin: "fa1c009758a4a6ae09776d84500affd62fa314af5d30f00e0f261f68a34ff3de",
    },
    torus_segments_128 => Hashes {
        glb: "7a9c823063fb594e79ac655121177adfb8eea396cdbc32df5f75e090915ad5ad",
        json: "62b1cde7c727bdba63ec4875c79b6a5bed0942f84ce62f3eb7d1f2c40c18456e",
        bin: "6870b86f0d7db28acc9a443759fc3e4ef3972417726ac47cca9111af36c698ca",
    },
    torus_segments_255 => Hashes {
        glb: "45fa5326f065d86eac2bf5752ff3d8d41fffdbc9d7f8a7b16e8d8c6d8ba997fc",
        json: "a86206ae4af850cbfb2439412b68e1653de7d37441995e2aa0c7eaad765fbebc",
        bin: "0997cdcf09c25c057eb93595674a66f02db29cb51d3563277171b345841f7ae4",
    },
    torus_segments_256 => Hashes {
        glb: "bfdccb2164fb0ada6586c862a5dbae28c9c287d9a3e0a7ba4b54fa2d5ae8de26",
        json: "d5a2b1bc9754878bb2aa175b32690bf02c2524ab516a41bd7d7826f0d45b1db9",
        bin: "5f17c6feabbd551b6b0fe19ec8ea5ef8e49bb3082fb773473855a27eecc94ce2",
    },
    torus_thin => Hashes {
        glb: "6d79c61bcb53899e1cb850a1500b5fc3fa57a5cb05d24e86e382cc4fdedc5d4b",
        json: "18e45e77f1495b40face289d6ff1576dcbaff24215fad969fe1a15110e850e62",
        bin: "5c9231074c191fcad185b3b7f4820a2484c86f4565c2a6ea99ddfd67f6bc52f4",
    },
    torus_tiny_hole => Hashes {
        glb: "f21d891dfe7f40cd350f7b50a64bc2322126b21a6ce434cdd565a43b41e245e1",
        json: "1579baed9e2a767736525c1e9f10e706a0d9d58a8d894b0170764ad05f9ad3b2",
        bin: "d33ffcf1c286388a65f9690df7ff732d443ea0375addd9ffa09d6da7ee1aae01",
    },
}

use super::Hashes;

const CYLINDER: Hashes<'static> = Hashes {
    glb: "88a55c54ecfb2f6d1b41a8d75ee9882cf74f79c16e6bf143107b6e1e319cb7ca",
    json: "b03f19239f8e42436e49083eb7ce1868ce2df58452f562ecdd24a83bbbccf7d4",
    bin: "a24bc910d3a7336686386d5124def0d47d1a24c6c44b99ea7531a72365368c78",
};

golden_tests! {
    "cylinders";
    cone_down => Hashes {
        glb: "c2c1ccb8fe47e6c522d73f640951d06dc67290e64225ccf11d048ec9321d0171",
        json: "a914c55c9c03db6a37e983cb3befa5e37843cbe8ea71f5a4f61a86d377f5b0f1",
        bin: "25af929eee11941651c3454d56c81b199d5946f5f250bba6e275cb96ae552a9f",
    },
    cone_flat => Hashes {
        glb: "17bb668df9757bb77c9669777f98f826fc865fee0a0fa5c5abc3d0072940c662",
        json: "b271af31c5ac98722077d6026f7abcc91b55d1b4b93d48305353387728289eda",
        bin: "e764fc5ce11d898e5c7f26651542888abd690c48e68a921496e9db5d1f3aebb9",
    },
    cone_tall => Hashes {
        glb: "227252198bd18f972410271c7a26daa74e4b6a0849ffff764d9dd0033c25c9b9",
        json: "cc25e575950ba98a1e5ebb892ae6bfacb1086efd00759a31a7133983a8d96f10",
        bin: "af00c6bdc44debdda4542923c86155d079d71b4c59710b93e343a2a33318b9e3",
    },
    cone_tips => Hashes {
        glb: "827f9d5c44965ac3b51529ca1ea5d3eb09fcebcf5810e7b388e1567a06af4115",
        json: "41b26c40fad9b80216db7e82753be77ec49a2834d78fa12ef7fad39199d51064",
        bin: "2124c5ae1963ac49b9d5023c2112e8e808e2a9fe403c1e4774c07d78760fadc4",
    },
    cone_up => Hashes {
        glb: "07bc14233c5072c9f8e9b823891c14d312f1b519d864fc7ad3d890e9b21c6733",
        json: "a914c55c9c03db6a37e983cb3befa5e37843cbe8ea71f5a4f61a86d377f5b0f1",
        bin: "2de9bbee826f1f91660422450ccff53e27122770ae94d8170fd75b8d5ea2a8f8",
    },
    cylinder => CYLINDER,
    cylinder_almost_straight => Hashes {
        glb: "69b33d7400f58f2a70b02ec80efbff98ed9d51aa32ded1089533c9481fae35e6",
        json: "97e0a2f88d149066f95341b24c1c78b4c7c946bcbac68f6ba3e9cde69b5f4bea",
        bin: "094091e5da44c32b653f516d8345edbc27d95163d060e1f7bfb9207e9115a51c",
    },
    cylinder_flared => Hashes {
        glb: "cbb938eb616e9d5db556c2a8c93c4152b9a29711c60c210ce12fa53e62bc037c",
        json: "1870d9f19cc6770104e9ba0dd3ae9dfa7fc0fce3cf894396c7b6ff570ebde45a",
        bin: "566ccc534e3b1b45c5ddc95810007c88587743e5386e47bcc4674165d1a6d030",
    },
    cylinder_segments_3 => Hashes {
        glb: "70482422d7d9e5ec21244fafd4a20a4764f9a628de9b441f1403e9e50b324cd9",
        json: "126fe454c07e246a67f9e41fe29e8a29cf21f479dea90ffe5e240b26b1b97c0d",
        bin: "dc463d2a1e224991bd20a07a8611077895f50d8f09ebe16940eb60fc43620835",
    },
    cylinder_segments_4 => Hashes {
        glb: "f9e728d3776d24e31bf082d1f9d34d669e88fb024dd4d756dac6faf17473530d",
        json: "bce9f9df54ce74abc159c800dba900162fdbab7309e4f198bf1675bfc90a3255",
        bin: "975044967a043487fec11765dd668a9c4c165835c20d5d6981dd892710c0537d",
    },
    cylinder_segments_5 => Hashes {
        glb: "b206109c9b2c99776aa66f3aa89cd77042b21e9e59d7ab4c5b178fbbe597428a",
        json: "6f83dbdb58b7ca3f963d12407bf275be25a2091a5e800cf7c358da7d5672eb75",
        bin: "dc9e7500d37eb53d9d7087a869ac76fd15cf06c7392e2bbadfb4417e0cb12b70",
    },
    cylinder_segments_7 => Hashes {
        glb: "1b482300bebec66227f0836e1da0305feedd42b9de4fbc2f4959354bb29d03a3",
        json: "6adf42c5c4e268e32c430419d389b91a2451118214a8b6aef2df73779143a645",
        bin: "0db6d019387c747f758d234450b09a0ccfee831f9cb9b6284a8a5349011780ed",
    },
    cylinder_segments_8 => Hashes {
        glb: "41e45c0ce3432646c5fde044274843c40dd8f7d8ea01a2562e44319507d67fda",
        json: "e98a9e759393d927d3d53a06f5609a7c446bcc353b0809832d125020e3cc9216",
        bin: "94a35fea2ab5f1c04a4e9e8bb8adfe4a590382bbd61ff8f64a5e43373805969a",
    },
    cylinder_segments_9 => Hashes {
        glb: "da5c5b13603347b2f6a05639d25d8192a7f7f0e427e9fdf2cba1f6b6a935ebdf",
        json: "23d99ae95be57657143bfb1ae4c2f1881139e4489fa6bc811a6637f715c8b691",
        bin: "36709fc205d5609ad0a63f5b529fa10028ec2f387a5388febb5ee962703804cf",
    },
    cylinder_segments_16 => Hashes {
        glb: "ae50c8616d407678789f3be32ab29d177e962b083686fbfc3a380ab201381a25",
        json: "6c92fc7a9f6af22937e21d381cf5022e6b8305c153e8e31cc6fc09b458a1e0c7",
        bin: "ed4eb50752049589616c467936bce1105b4b2e55a55748d2afeb3b5785b5953a",
    },
    cylinder_segments_31 => Hashes {
        glb: "77c43574087367b23a88f56321f090dce8358edd05d64ab46757ac76bfd5eab1",
        json: "9391355391325829f14a84ea20856cc24a1951840cc67a01fe40f3d2126bb50b",
        bin: "a7ce965dbe9d5f3618ce31d32e11668a6ef24d78633d937596805cac8bd89e27",
    },
    cylinder_segments_32 => CYLINDER,
    cylinder_segments_33 => Hashes {
        glb: "51903d7f6eacc3f8992811da7660513600e420c658205ca8e3ff5d0c453bdef4",
        json: "557bde1d9d227e80c5336840f4dcb779935cdfa9b814195875dfc71217f9866f",
        bin: "7e0dfc5de13dd6193c1cc88440d116455bfc1f124084c74575a16bfb71f3817f",
    },
    cylinder_segments_64 => Hashes {
        glb: "1988ec7fcc14785abd422f2e82c6a2f00d06e9bd2f8caa96d924c3b7e005b386",
        json: "e051ce4651c6f6f6d125b194f48ae94b239dd07578841bc29b9b74a703199920",
        bin: "df2fffed03df171ca200281e0fd2e271b02cc98e001c6e8fda646a71dc5f1830",
    },
    cylinder_segments_128 => Hashes {
        glb: "813fa1cab8ec655afac9e195636de74d0888c3f5118f8355ea942ca3a1607dde",
        json: "f0f927fcff141faf2b061aebe89178f48c9f79b1b72bbe60a4390e7367774ecd",
        bin: "51ad4c415806b8b668ab91da53185d2ca3cb6bd8346b11cb18c2ee38ac379830",
    },
    cylinder_segments_255 => Hashes {
        glb: "7b521c55d5b87819717a4fb8a1ef16dc8cfbb7a5b67c9c9de3a211d97e1b653a",
        json: "c070202e11933e0ff2b04148674c8277b0c7f23eddc1a4e4e2efe9e23b7a2ca1",
        bin: "e80873424588d2fb3d2fc245203e5de234291e9dd57834a93eb949209231e8ce",
    },
    cylinder_segments_256 => Hashes {
        glb: "585f2a4978d7cb969f5bf88ba83f81afa9c56cd9d8372a7918acfd532e42657c",
        json: "fb46c1d71203aea42d08134afcffe145f676a3f6d601955f322e2b77f45e1365",
        bin: "3f5ab73bb7876299de34d36fc831713f85d7fc630c71882039200e5645155f0b",
    },
    cylinder_split_normals => Hashes {
        glb: "b20d6e5f0238232d153f23b7763e284748e767a07643186367c931b1fa57093a",
        json: "3d221ba98ee00d90e2df73c682beed0302db13bf643d746c8c92d4f4563ebde9",
        bin: "ec756d847d3cfa100dba48bdf5c1e21c62601609a50697c802ffc9045d9639d1",
    },
    cylinder_subnormal => Hashes {
        glb: "d5dbd18484d0e82a30d58e11e23ac2e7c9d465e6075225a69641f3fa18739eb5",
        json: "3ed0d9b4f399b755d7748accbd085957f0b83e756fdd493521d69a821019d959",
        bin: "2f08a8e1bff1b91dd6edd486936f52e4d451d1c927db538c056b05a6806b53ec",
    },
    cylinder_tapered => Hashes {
        glb: "a8127ccedcfffbef252fc957e07a979ed97c656da984463aa0ba5d9784630396",
        json: "d132e52a447c0c43fdb496932ddd342d45f8c807c5a247df390e73541321f8f1",
        bin: "37e7b59bafc846e850e7ceb2b08d0a59f7dfb6b5b499148e82904d7062f7fc13",
    },
}

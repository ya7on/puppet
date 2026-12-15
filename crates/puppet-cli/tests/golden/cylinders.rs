use super::Hashes;

const CYLINDER: Hashes<'static> = Hashes {
    glb: "b08613140b470393a48384dbe955c4305fea58b27c7fbc6c30ee76b72f3eb11a",
    json: "52dca9cc3c572181b3561be79a88844746c22433a02dbb3fde95f323703d9e89",
    bin: "a686a48dddbf092910291699ab61fbe39a5433a15fde711e023063ba4ab11b9f",
};

golden_tests! {
    "cylinders";
    cone_down => Hashes {
        glb: "c568e632e5a2d295e752ed7260cf8f544758e7d2aa4a1a24b34eefa6c991262f",
        json: "c44b28b9c2f63840ab823cadfbd12ca4df0278270c090a8a8216af74e382043e",
        bin: "972dcb4156b8b08d050b64b601864a1b8016da8786ff9468d53ee89ef54304da",
    },
    cone_flat => Hashes {
        glb: "2135aacf9a4193207b69d2a1ac1f021f7bf4315a952e7f864cccde6b558ff2df",
        json: "f2a8ee4ce4170e1e0b00a5ef15e7fec8cf785682cf0a18f504d7a1038ae0d84f",
        bin: "e8a244ba729255b405921a0ba4d0882d490dd840be2358286686bbaf0f043723",
    },
    cone_tall => Hashes {
        glb: "05e897ff5db1cca2aaf831d50624cf4273158e274ab2ede35f3b3511ff45e508",
        json: "dba283cd96825f0cc09592493344179b8bc12679370cbe0f65bc065cad473441",
        bin: "bfda9ddfc52b812d62631c5966e1a29df56d563fc4f90903cb7916cc1b8bb3b2",
    },
    cone_tips => Hashes {
        glb: "46bf0e3830eabdb2b925a50829ca86c8a3875d03fa986ec1833a9bfd29e38f8e",
        json: "05ef28c4a40b8fe562f1183a8b541f1b525e2ccb6bf9f813c818eb2e5cf86a92",
        bin: "41b3328efb4b47f61bb775c88a9141a1b5177581cef43ea80eeeba6a88f3d571",
    },
    cone_up => Hashes {
        glb: "38f43db6ff7f0bb817904b662ddd8ff6a593907a99f66c8796d59b7826f9eb24",
        json: "c44b28b9c2f63840ab823cadfbd12ca4df0278270c090a8a8216af74e382043e",
        bin: "d5656eaddd3165354c87daef91ba1a2d8a80cc4f9ea48348f2e72d66fefdd6ae",
    },
    cylinder => CYLINDER,
    cylinder_almost_straight => Hashes {
        glb: "c3e6bfe3fc47d339e2026ae0a73ca83b5feeb42a48fc8d2ae719a9769e1fe699",
        json: "6d733b3d6a671e1eed52c5d71d8ad12c40a7526101b1e857a2e559d5252966f1",
        bin: "690b35aa88a21641b7903bbb3acd0a7d46142130e6776014164448ee4e930bca",
    },
    cylinder_flared => Hashes {
        glb: "a3e886977cd59fb01e8987c0b515b84dc49bf4b25d4b041b7eb79b9a3b68cf87",
        json: "f47df549487f4f8723d15c833f2875390810ef9d817a3bc682caccb4970b65a3",
        bin: "12e048f9e949c8fa8218c009cef5845232d10360769b65e8af521cd194ba16a0",
    },
    cylinder_segments_3 => Hashes {
        glb: "bdf2f04a215935d1b834030f6b7ec122994fb530ccb405d7fab9689116e02e06",
        json: "5f03cca6691cfe52ca74ce2be2d31951377d61ec51fcdcbead7bc97a24e04aa7",
        bin: "6ea899bff409e5a939d3d91be889f248c668f36e0ba070916bc4a5095fa9ec4e",
    },
    cylinder_segments_4 => Hashes {
        glb: "ec7d903627f313d301b344630b700403c1b55203bd1c88a5f39dd5345f8a8c65",
        json: "88c07c619f6d924ccb3dd880f085acb9aaf1c8dc8b4192afce4da7b726e754fd",
        bin: "f74c1dcb216f9bc885ba5bbf1257ac7d6ec34486535d2bd74ae6f75930c30966",
    },
    cylinder_segments_5 => Hashes {
        glb: "b0e5046c25747ff06801cdb4c881adb4153d9570ea20b044be80881563e54cd8",
        json: "e18e9714ed9269ce1f0ad3a8fed7378ed301fe193ecd9212f1008bb05cd1255b",
        bin: "80f883bea6959abd48f2c17e40ec5e6a7ef86ada68e04d7def107160166b3fd5",
    },
    cylinder_segments_7 => Hashes {
        glb: "2122e953f0939fe9c35daf8b1573503959a40cf64f0f8e068918c1ba6da2a396",
        json: "9fd4681255285d0c269d676f2e3a1f8768045d8fc77067ffc91a4e36dd9b88e1",
        bin: "2feb1346e33993f3f2fe15f9ef85d1a06372d170fcf1276645463e3f8cfa0a99",
    },
    cylinder_segments_8 => Hashes {
        glb: "4999a5f586b088ba850e7b0410b9a140a62a40353ec3ef003a164b6d764d41a0",
        json: "46a1f3323c0a23b58fce71c35c5ef8f0c312de4571a1e400ec39e4a95e6d8050",
        bin: "8b249f2b7aea1743cabcdd15dae9b6084e8cd4c8854787d9fe9808c4a41c020f",
    },
    cylinder_segments_9 => Hashes {
        glb: "b70d8a2613ac2f58b8749541677712d654cf306b90e74383a3f6321cf73865f5",
        json: "eb38c63e670cd2d7b40186a879e35ca7d856d7935b37498111d565f70fec6c45",
        bin: "f799eb995c39049ff62de47524572d913d7f582f2c1364322f18b0e435306f12",
    },
    cylinder_segments_16 => Hashes {
        glb: "7838b48ce2be854888f947cf160e8fd84719e2232e7dd48122a4573d8d058730",
        json: "4a272fd7ce43c6eb96d52634fb35e8e171b5f0d1347c20869fa18226172d6f49",
        bin: "fd094732a7fb4d9745a8514949d4ff4a5cde93c96bb181ee5d5ff393461a33fe",
    },
    cylinder_segments_31 => Hashes {
        glb: "7b3f810219af0ed38bf323653bb1f127775f7c1c3e9f1073bba062ed24d6fbab",
        json: "17a8a84d799c9ae75d9236c403e914caef6d15e14c90991f9f7407169d3fe3fa",
        bin: "1dbd32aa1893124d9c2939ca3916f3a2e3644b3b933abebe209bdf3230fbfcc6",
    },
    cylinder_segments_32 => CYLINDER,
    cylinder_segments_33 => Hashes {
        glb: "6566565e2ed6988c4e7d4382af5b9923e4a3fae0283271789844ec7538de2eed",
        json: "7505cce0787351d24177f367a5b6f82d19e4638e44abf0edd0d26d49b09df216",
        bin: "7acd50f63b55802531600c03eb2a024a6ca381cb02ff6986189146fe36df5c70",
    },
    cylinder_segments_64 => Hashes {
        glb: "5e824f7b8623fdd279ca1d431f2dda9cd4c2f616453b556861219c07d0bfa2a6",
        json: "b16f916caa5298884bc4c96d36c5d062a8c5dc606cae9188846029be8e99ae2c",
        bin: "6cecc97a24de35c15db709cd2178513f3b175e25b024ffde94fad731b7dd8d5e",
    },
    cylinder_segments_128 => Hashes {
        glb: "77221a8d76bbc13c24c1f59d068572878e1ccf0809f3195e90d52b30bd2d6482",
        json: "c3caf185f9484fdd4ee20815aceefb311dccc2027db630021aff9216d21e2b66",
        bin: "065e07b558e8cbf2b383149f906a4199316263fcefc704eea24104b00956b548",
    },
    cylinder_segments_255 => Hashes {
        glb: "c3414a455fc29a422831284a9e504754f1162e2018509e4286028c6611672fc8",
        json: "f684b01981f0b9f1fe26ae2543c292a21e72803641b4cfee8a425c44e231f4d2",
        bin: "cb5419c03692885a19d8728eea7f9e7a89d4f8f5fcd780197dbb895020d1e6f7",
    },
    cylinder_segments_256 => Hashes {
        glb: "da94f4b26bc881718ec080662a10308bf76c73ec871b8e6669edeba56861fc3e",
        json: "ccac639836544c2b5c8b4959dc298defcc2ef3f49a09d311bcc8bd89a6836d31",
        bin: "4fdaab3d321360883b5ca9df4eae18ac47ba6c2152ddaf036ac9f62a9def8774",
    },
    cylinder_split_normals => Hashes {
        glb: "b05e5371fad8df89612e089985ebdefdd4782ca1c5ac98cacaa5e6ce3b98f525",
        json: "a37c77c1d0455418243b441141fa0a8fe19b604a1cad23d2f29158294db95efc",
        bin: "ec756d847d3cfa100dba48bdf5c1e21c62601609a50697c802ffc9045d9639d1",
    },
    cylinder_subnormal => Hashes {
        glb: "8546d767a34dd0e6623ffa6d043fbabd615cc7084b7768745da42ceabe54ce40",
        json: "b9e8724d1c93ffbeb6a6aaca9f2363c3cca6ceb559e4039d5f18bfc2846b4cb5",
        bin: "e81367675bf56c9b2b57b161802b87b721e8ad9c2f59c9bacef101cce6230a9b",
    },
    cylinder_tapered => Hashes {
        glb: "cd41b9bac7030d54a1b2c94f18195e7c304eb8eca0a014347ae9150f8c33c194",
        json: "9190a20ee2bd8876ea62f566b77e094356c95843e69a6f39c77df60640dbc202",
        bin: "9d2cd2f05761613585e67af01371910e4aaa81089bb6146efe5eef612223139f",
    },
}

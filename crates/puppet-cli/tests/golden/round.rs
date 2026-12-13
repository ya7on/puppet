use super::Hashes;

const CAPSULE: Hashes<'static> = Hashes {
    glb: "ccb2682640fc335b0615ed5a7e31697504d3e918fa81b95604106581f4a7bd4f",
    json: "a6f5fa80ceeeb98298196ef108a58146fbb8763ed7ebd4852c1ae4f82b82a232",
    bin: "e316bc50b856ddf5ca23dbae07f1629dc571f27b3c91c835f3cfd7165b3092a9",
};

const SPHERE: Hashes<'static> = Hashes {
    glb: "e68cbcd81928fb807cd61ac832937631dece60f2b8a98f892755091825c0c3d7",
    json: "14af4c9f1d5a6b4947f6cb914b94bf4d0bbc9d8073ed08842caa72593d7bc4bd",
    bin: "a3d7866930148a35dcc83dd0e966f6a8f4053b7ab4a648f46126776772c69b01",
};

const SPHERE_SEVEN: Hashes<'static> = Hashes {
    glb: "4f94d66a1d13e2557657cbcd00bf08e2bf25ff03a78f6550bb3f1431dd4c470e",
    json: "c06ae27aef237da33c855e1cc83480a965ddda26817a5e9eba7034f85b410573",
    bin: "79325cf0c9d8540046d2a71a1b4235e1a64b152e2af5a044e4a212ca3f3ee46c",
};

golden_tests! {
    "round";
    capsule => Hashes {
        glb: "b792cacd1b0746eb5d0b89b1032dc768499763b009e8e26d524e93d945dd2e76",
        json: "13a569d545d0249608ddd69aa76d9a60354a8641e575fd8117ad6469d3f9b601",
        bin: "bdff968fc30d8a743678a165699fec0d3f295b5e0a879583f9f3437098fbafd2",
    },
    capsule_at_diameter => SPHERE,
    capsule_default => CAPSULE,
    capsule_odd_diameter => SPHERE_SEVEN,
    capsule_segments_3 => Hashes {
        glb: "217046480876ff9038e0edb1eea4382fc4959c8915dcfdd95cf17dce683e45b3",
        json: "f36938a5f431605b4a8609acc0d04493348ff5feedd0930c32ad4aefc64becc5",
        bin: "60ffd33f336c601ffb9a18602737c5af6d38d258124729cb1e0064de27ce8f07",
    },
    capsule_segments_4 => Hashes {
        glb: "7c1f422a1db69702d3ca389c6fffe18ec9dd7a9c2151e5a50448d28c10712285",
        json: "bef9b38ed2fc04ed4e3e0b90de669d1258d1b357a1a58982468ddadad25e447c",
        bin: "ef06cbc8d9ed0b52573ec67a77e7ea7b83c670cf8f6863a43eaa5e84bd5352b7",
    },
    capsule_segments_5 => Hashes {
        glb: "4e55690e7e139ebad7ae75bf53e1899c876a65664d905f7b0ff5e1974d97d8c8",
        json: "ce4acaada452dc7fe5c2eb68f6f799ef22d452c739d816361b7139b5ac01d346",
        bin: "5a10d91ec739071fada7c4756874977d1de66d8c3f0067cc11b9ff83b30fdd53",
    },
    capsule_segments_7 => Hashes {
        glb: "bd6d421df89b0c301524abd45e836fd6d01ca172ebbef3eec935eb9092b2aa26",
        json: "08da517afa7f0460754e5801745636faf64f2099aa55ebff5cea72523bba4646",
        bin: "ba2ea8b7cfbcee4ae548ff7c9514ce6d6906cf81eefe63ae571f45394005990c",
    },
    capsule_segments_8 => Hashes {
        glb: "cc41b9a8f91e8c6e7a32ad999c178e72f237f355951436c2ba2e6d742a0a3084",
        json: "d22bd1a75218046be3cd9fae89d362c0ea8fd91de6e810bbe34bb492328008af",
        bin: "f30fe2fe4039b913da8cb595db7b571751331d1e43e0cd85b84d845b6821b3bb",
    },
    capsule_segments_9 => Hashes {
        glb: "9730a2d8956149662e4eac9467b0b8a54d388ee96a44ba48ae956194f81adf79",
        json: "e9f4fca27a3d2f24391f1cb065e71426858156cb06a479b256eec7d16efce724",
        bin: "6d3b0bc8306585cb1818994267826f419091dcc0d58ee19c6e2d4f781d45e71b",
    },
    capsule_segments_16 => Hashes {
        glb: "99c2775a73e778c69f2992cacc69cc2e7c2e24685bfdb74d33eac6334eeb64eb",
        json: "22ca9852f37e4c334e2858fccf46c8028be44bbf6964552028071bab3eece025",
        bin: "54923f406c51943f5008121203f997a364ee155e8bac5cbee6428b8dafe70457",
    },
    capsule_segments_31 => Hashes {
        glb: "68c0fb770e50e1f614562806d16144f21d5eee131f933f0178b0a5934937ec45",
        json: "41cd7545eb5cc36b102f5fd2f535f548d047269b9fbe2bf2c27167c309477a58",
        bin: "c53cbc053f0331ed36123b81f9a7f4fb61ea19d4ed0ad8d82c5c18c24f90d6ed",
    },
    capsule_segments_32 => CAPSULE,
    capsule_segments_33 => Hashes {
        glb: "376811add09f8d7e4582b73f92b723a975bba1e23c4bfe368d4052fce1e01383",
        json: "921b5026173fcae58fa8cbaa9fddf0924b069ab83f6aa284278a35280cfb1dae",
        bin: "983acd5e54bfc429941dea974d7d70d329fc0fce8494c62b78295bde6e16a1e3",
    },
    capsule_segments_64 => Hashes {
        glb: "47a19d85d87879cce1a79c40615e49491ccf8a6ebdf40fc1a71934a67b41e5a0",
        json: "2a7a71dd872651705e24285e22d7c1323616b11971abfc1afdd1915dba996dce",
        bin: "33cbc850bfb74a80c740bbdc4a6d5b1fa4ba9645a85b579f4818f5f2977f47c1",
    },
    capsule_segments_128 => Hashes {
        glb: "bcb875426b90a8203a977d867a6b5528dd464c7b9c8197ca4726db806ca2997f",
        json: "b594ccda6842104c1b7c714b60049ab03930c3175211d64c18406abb8c993dba",
        bin: "0fa8f543646ad71c84db292bf2d13728c3483a4e96efa84e66b2d5e89a1574e4",
    },
    capsule_segments_255 => Hashes {
        glb: "1a0646439e6a764aa3bf1c962ab7ea2ca3a0bfbcc248aa48e52014a226f5ebf3",
        json: "7484555c83d48c522a5c6575bd179879fdcfcc3d84c23332d95fa6d460bd9f3c",
        bin: "c08da5613e0bdef1b674bfcf4555dde6e49cb77aebd2fe90422908b3fdb4020c",
    },
    capsule_segments_256 => Hashes {
        glb: "6bd4d578c5b48595d287dbbe0ac43ff960d2fbcd10c73e5db154a05889641959",
        json: "5361ecfdb22a28c8ab851d5c487896410dddbf995f1cb233e3cf48f7bc1d3cf1",
        bin: "d66851ad366195bf69e6c0dd19abef4587e123300e3a7a9ab374a1670df77e38",
    },
    capsule_short_section => Hashes {
        glb: "41712a4e7beea4e710de8f4daa54e9f030d5991b98feef909cc11fe52b51e7bd",
        json: "ab83c9db41f4c919855692bc55a584b6676155ec3d8ccbc813a3185662e6cc54",
        bin: "428158d51420dbe13c93f9b2381fb4f227096e4bda4fe424c9844a07a27dd108",
    },
    capsule_thin => Hashes {
        glb: "f73bdf0ef88afb5f4e4fc5433b2dd91cad26196a97bc51b0e73a43dc47085e73",
        json: "c7cc9c101f42e06d6a90a9cbe34ff54da19ec98415de424234ebd6446880eaa4",
        bin: "7f723b043caf06bd6003cd3fe0370b2ab6d0388cc12ed56879410798a146eba8",
    },
    sphere => SPHERE,
    sphere_large => Hashes {
        glb: "0152c673920fabc6c501c55afe4de95ab6741e90cbf0611177d665a4bbee6fa8",
        json: "0a93b547ff0fcdfa2bd8469eb5529a4c3538f899f20097561b5aee9e6e3463e6",
        bin: "0e4defe62455fa58ecf455e7185addd75f80bc94659a1bdea577b9e723a0af27",
    },
    sphere_max_segments => Hashes {
        glb: "ebd5df312cbd2151c85983be0aa94ca9765d225fd8b95d32957b40e444efac9e",
        json: "76bf23f043a8e3e9e6ff146cb4b156e24f61300fc04172a992291b37a118b83d",
        bin: "bf5310c0094f04d4ca3dd9c6c695c3f27e457f48c7c4aacb2a4c9e6fe34b9f4d",
    },
    sphere_min_segments => Hashes {
        glb: "294bc12990adcd8755c9e7f5bbc1d2feccf6225b59d2a9eb40e9a8c7b7ae8e1d",
        json: "d2b1d8dfd76dedbc45e21c57a1346af6091dea9211a395901c680c9db3f1bbb3",
        bin: "2a61dbd0b5d42ebb96656ed56aadf5952d7ca1998d4da64b07de1c99a8bd6698",
    },
    sphere_segments_4 => Hashes {
        glb: "44ad5f5b5e602350d6f8c41de5400839e0b3ea849f625b4fa9eda94fe3b119ad",
        json: "24b8939dc697e71522376ffada2264a96415fb6a70911f87d019a5a5f6b59859",
        bin: "b5f66806cda5c748204737c4a865fbcc56ac5a499ebc77eb4bfc0528ebe91fc7",
    },
    sphere_segments_5 => Hashes {
        glb: "9384f427db8bf0f83814819bf88dd1f340fc028c5142a88a3a85f24819d8b326",
        json: "f0317299594b3ce95f367aab92f6a72bc58fb447f4e8748b828291ed5d10f6fc",
        bin: "deee22dfa43a50c15b4703b77e97bf44ba8e0a50873a759ce6c5b604b0ea302d",
    },
    sphere_segments_7 => SPHERE_SEVEN,
    sphere_segments_8 => Hashes {
        glb: "a93f46adbf73a75663d775ba3e3c754477cd77a6a3094d09fe0946ed47b46bcb",
        json: "760f5ffe37ad388f09eec5c73c42ceb6eb4c8684b4e897256724e923bd1cdb41",
        bin: "ce79343ce79fc00894f3731993fad494a7aa0b1e8a0a41d546d6c3d1c2814f5f",
    },
    sphere_segments_9 => Hashes {
        glb: "2ca37f86f5608ea0917bd3600ab1c3b62fb4b730932f894208be2a89b804c33c",
        json: "27416fbda1865810039787d63bee1c9e52ce6d17809f0bb025e6a79f489bfdb2",
        bin: "fc36fc6a42aafd8990eeb63ff3bee7ef15de1a4185c6332b97a52d975610b107",
    },
    sphere_segments_16 => Hashes {
        glb: "70bc5f406edc56441663b314473699d90a9a849daf94fcb9bd3c9c3a34495404",
        json: "b1db635bd812bf5c9dc310e71aa9930eadf8339fdc2cadb288e23837b742d390",
        bin: "f96652f646b7013add1617730a75036a206a292294705960ca48859afbaee8a9",
    },
    sphere_segments_31 => Hashes {
        glb: "ed6c79817511aa30ea0d5a8b4475fa530fb13e53922253a674d2e0229ef31e04",
        json: "8627b071441c0ce61f416373fd432698f91657fa381a07c6c1fbdc270a8fe415",
        bin: "47129abb818ce15591fb6875b6a75daa57d35188b6a0a0275ead15b729ba34d4",
    },
    sphere_segments_32 => SPHERE,
    sphere_segments_33 => Hashes {
        glb: "67d273ac4eb4523c7435d79234ab4799050e28c2048261bf84a5c20760c3ad9d",
        json: "03809b41c271c736848cb1cf1854b7a9b48ce653083ad1136aa4f59f334fbbee",
        bin: "657ed5aa79a8f640f4f5a2bcf7b9c70475824ef4015ea41f50fff723e3ce0301",
    },
    sphere_segments_64 => Hashes {
        glb: "b584b5895bcd3300b9bbcac6ea62e981d7b4407a222bc19e96a0287516ac74f1",
        json: "88b001320b03d6cbda3c6160974d5622bb42171a62f0a92916a47fff2a972282",
        bin: "1cc81541b673173e1e9d7c928865d6e0a50efcaf3a873e30e6b317aad6444b9f",
    },
    sphere_segments_128 => Hashes {
        glb: "a909b0460cb9981e867b9b792be07f766bfb498c6beef286b99d5ffe4fd137d5",
        json: "cd4decabb9bded15776af827fd9d6402b6c09dbcda812ace7f4072c218bea1f9",
        bin: "03eaa98090a953868eb78f8bfc1d937c954d04281b0673b0ac334811f98f6941",
    },
    sphere_segments_255 => Hashes {
        glb: "6caa08db3baaecba0d5eb541ac48fd6eb88825dd97e4d7b45db8081885b9b458",
        json: "6f9c7ecd89f681ca1ac8bb8b6781af2b7dbfce7c627a990fdc3868d9cf4463d8",
        bin: "b61820453d2ac8514fabba16376db02c2e57846700682c43f846d83b736eefc6",
    },
    sphere_tiny => Hashes {
        glb: "318fc922c520bd5128b6ee9296c8813cc9faf53fc5f7ccc7f4250aa25ed92bb4",
        json: "a3e1fde04f1a093d83c20b84791ef84348fd2960f8ca6652356d04355712dc78",
        bin: "52dce3e0cb5241a61db7bcf813206c9e00e5e15a66c5a872e72f53c6d5bb7275",
    },
}

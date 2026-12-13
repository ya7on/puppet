use super::Hashes;

const CAPSULE: Hashes<'static> = Hashes {
    glb: "fd49f47376686c2ff5d7c4e5d609c1ac471bdef12673b0136d6e196962999d3c",
    json: "bebc881eb0847a090a43f0208c723897b7421bcb8cba427828d6ae20000f7c35",
    bin: "e316bc50b856ddf5ca23dbae07f1629dc571f27b3c91c835f3cfd7165b3092a9",
};

const SPHERE: Hashes<'static> = Hashes {
    glb: "70de0b6892dd7fcefc86d5b11599ad20b28ceaa7190511a035712910b2014211",
    json: "141a4f5bcd059db4f523c4ff770690b9eee8149cc5246fda089124812e5fe9b8",
    bin: "a3d7866930148a35dcc83dd0e966f6a8f4053b7ab4a648f46126776772c69b01",
};

const SPHERE_SEVEN: Hashes<'static> = Hashes {
    glb: "276f5dd0ed7c5a99e2d3fa0a02f9d4c6d08342af661d48f9d94e4b7319b3e4dc",
    json: "5506d751d1f9a922b87c6f484a40adcd78bae318203775da58786085070c8538",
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
        glb: "ea68a597d7575410c11a9bd18c3fcfadfd7b90ce3d181fa7707da9b7559e0135",
        json: "d3067b7f9791315ffc5a4977f815b1a5cba03061230399986ddfded186d84dd0",
        bin: "60ffd33f336c601ffb9a18602737c5af6d38d258124729cb1e0064de27ce8f07",
    },
    capsule_segments_4 => Hashes {
        glb: "c9c7e88bcd4932728d44ca1930272fe8e9ae74611ad83bd192eb92b70b34dead",
        json: "33a35a70bca6e88799d5c61462fb791b599f613255eff783f5cd630260a481cf",
        bin: "ef06cbc8d9ed0b52573ec67a77e7ea7b83c670cf8f6863a43eaa5e84bd5352b7",
    },
    capsule_segments_5 => Hashes {
        glb: "ba07dbdc499a445d08addbf89c7bf0073436906752289da961391ebbf8f9d24a",
        json: "7d1e2e1e64f750707bc66ebcaf2c7a374643ec9a7347ed9e27b405d40c256348",
        bin: "5a10d91ec739071fada7c4756874977d1de66d8c3f0067cc11b9ff83b30fdd53",
    },
    capsule_segments_7 => Hashes {
        glb: "6654a8f8888174a880f85c1cc83fbe3de0b48082d828ddea39c13127d5dbfc72",
        json: "3613264756c8f48dfb282f0a5f133e0e452b4c2ca9a4ed56d52aa6d4bd1cf28f",
        bin: "ba2ea8b7cfbcee4ae548ff7c9514ce6d6906cf81eefe63ae571f45394005990c",
    },
    capsule_segments_8 => Hashes {
        glb: "2646774873881ffffbb7425645074260dd2381e9454db8877baf5afe7ba31b82",
        json: "d1a9c96bbe3b9f1cb19b0cd9affe2b81c892ef18a15c65a8273d6f3277827a23",
        bin: "f30fe2fe4039b913da8cb595db7b571751331d1e43e0cd85b84d845b6821b3bb",
    },
    capsule_segments_9 => Hashes {
        glb: "8954e99df385c0c229d7abfc5c0eef7aa20a403363da553bc860f1c6d67878d7",
        json: "39eafaa69c2aa99c8ec967490c5ce8f4368804f452081a6f7ff29c7eba6ac033",
        bin: "6d3b0bc8306585cb1818994267826f419091dcc0d58ee19c6e2d4f781d45e71b",
    },
    capsule_segments_16 => Hashes {
        glb: "76f238d528ab8064ce0b377f6492e70d85aa4e46d70fb3b6bc33454c3fbff0da",
        json: "9dcca07ac2081d28867a37c18c46134f414d8c04bbbc7772d9d3a313c6b30a55",
        bin: "54923f406c51943f5008121203f997a364ee155e8bac5cbee6428b8dafe70457",
    },
    capsule_segments_31 => Hashes {
        glb: "eff96fb28f2c554a5976172c8433bd663770203d7e7e562e7c343c4df2972a89",
        json: "6fd6de5b8dcb691149cd450b0133552eab719a6a132fd0e860578691a463fda7",
        bin: "c53cbc053f0331ed36123b81f9a7f4fb61ea19d4ed0ad8d82c5c18c24f90d6ed",
    },
    capsule_segments_32 => CAPSULE,
    capsule_segments_33 => Hashes {
        glb: "7356b652b907c4333d1d9aefa617c40cc193aabbbc68b776aa1fb85395a02fc6",
        json: "588c2823c730761acdf8ade0c397a1a28106a9698a995825816804dae5223180",
        bin: "983acd5e54bfc429941dea974d7d70d329fc0fce8494c62b78295bde6e16a1e3",
    },
    capsule_segments_64 => Hashes {
        glb: "8783eb739ff990980c25030d140cf921db01a76f36a02393ef33c8c58d3b24d6",
        json: "8565174e8387cfa1b8549549055bcfa8f794033b084a0a19d8be6a7bef284919",
        bin: "33cbc850bfb74a80c740bbdc4a6d5b1fa4ba9645a85b579f4818f5f2977f47c1",
    },
    capsule_segments_128 => Hashes {
        glb: "5386262c5487bff2b9edc76411415f35c7d98b2009d78edb6b1fc86e239f0bd8",
        json: "f2e9dca1cb9e80eba450910dc7ea597b5c2506bc19be1350b763c2c707d274a8",
        bin: "0fa8f543646ad71c84db292bf2d13728c3483a4e96efa84e66b2d5e89a1574e4",
    },
    capsule_segments_255 => Hashes {
        glb: "e4b5e887f0d14a447f76338816094566fc28e8415881d66705ac70c199704f4c",
        json: "a3d4dfbeaff224d671e86ef88a2199ad803ff19295a1e032fee42abcade96f01",
        bin: "c08da5613e0bdef1b674bfcf4555dde6e49cb77aebd2fe90422908b3fdb4020c",
    },
    capsule_segments_256 => Hashes {
        glb: "f4defd5b5ffcd466bb063509641b7553dc0cc911ff7b1f249e6e25fdc2b6d078",
        json: "d9f153e3cdb55f90a94bfa53fa0af3aa7e22e980778e68c03b2e7365fd472b47",
        bin: "d66851ad366195bf69e6c0dd19abef4587e123300e3a7a9ab374a1670df77e38",
    },
    capsule_short_section => Hashes {
        glb: "7cac263c616b52a7ed7207408963bd3874bfc31b47f77fe493a463fd6f37a644",
        json: "288c7781c839a1d59e80ecccdb00bdd0c7fe0229140bd385b3a34d25c3c50754",
        bin: "428158d51420dbe13c93f9b2381fb4f227096e4bda4fe424c9844a07a27dd108",
    },
    capsule_thin => Hashes {
        glb: "47be82ba345dbd5d3bc5bd2d323f67408d82a15e7d96c7f7271b98a774b70769",
        json: "ce5e2f19ddfcd7dbcb092b850c577d419fcc37a7c9dba49be3ea8889f00b1cd5",
        bin: "7f723b043caf06bd6003cd3fe0370b2ab6d0388cc12ed56879410798a146eba8",
    },
    sphere => SPHERE,
    sphere_large => Hashes {
        glb: "5aa2ec39a85214875b9bbbb78123692f5c1aa42cd70f29e459c277564332d2f8",
        json: "b2225a64fd929bf17780ffa314ef46263847edbf750de1d33b20ab2fd49f87ce",
        bin: "0e4defe62455fa58ecf455e7185addd75f80bc94659a1bdea577b9e723a0af27",
    },
    sphere_max_segments => Hashes {
        glb: "b0cb1b94877fd84fb687e376c5451d3624ae686e6f8412e39b391967fdb823b6",
        json: "5caed46a497edc656abffdd76d0930aa8f9ad750cc207dd467a603872fb2a097",
        bin: "bf5310c0094f04d4ca3dd9c6c695c3f27e457f48c7c4aacb2a4c9e6fe34b9f4d",
    },
    sphere_min_segments => Hashes {
        glb: "d79d89d30c589cc5d012a04b570663f6c7772dec1f0dc7c5257f7c79039948ba",
        json: "a892a009de42978dd101813bbccd1024ef20a1579bebe719b1e8d12fae37fa76",
        bin: "2a61dbd0b5d42ebb96656ed56aadf5952d7ca1998d4da64b07de1c99a8bd6698",
    },
    sphere_segments_4 => Hashes {
        glb: "3c60d0853abd6da0271b0ab9a16e5bf3ac96330d2e9696eb9f93becfc865f9e3",
        json: "ce6fc97599d93b35e7f63574c25a534e873b74b70784046209db9614c2a553cf",
        bin: "b5f66806cda5c748204737c4a865fbcc56ac5a499ebc77eb4bfc0528ebe91fc7",
    },
    sphere_segments_5 => Hashes {
        glb: "e1b835984621519ca0843ab2fa71794c3b1a84ef0964caab85fc7b391eb74b9f",
        json: "19cbf659286280ccafc0638d768e6bb506238881fb2e78f3a7ead9ba56f10c4c",
        bin: "deee22dfa43a50c15b4703b77e97bf44ba8e0a50873a759ce6c5b604b0ea302d",
    },
    sphere_segments_7 => SPHERE_SEVEN,
    sphere_segments_8 => Hashes {
        glb: "56ed5c66d9881166b13ee2db1f82103ac5b537c4bdf3146c66d00f1e5b1f44f4",
        json: "81dbdfc562c129efdf314e64abab2def2add9b97022a41ce0ddbfeb4635ad7d2",
        bin: "ce79343ce79fc00894f3731993fad494a7aa0b1e8a0a41d546d6c3d1c2814f5f",
    },
    sphere_segments_9 => Hashes {
        glb: "d6f76dc84972827691302fbe8f89e2ad8b7cec32c7f7fea6de715d9d3b751fc4",
        json: "53f560d1e657d6d51ecf716f5044f80d7f3c75397602455fe36ef4c4111bd61e",
        bin: "fc36fc6a42aafd8990eeb63ff3bee7ef15de1a4185c6332b97a52d975610b107",
    },
    sphere_segments_16 => Hashes {
        glb: "77016bc6e4e6c24872ca4fec7b2c9eaa25cf1063958146f49aaf2eea89c4e127",
        json: "510c470099f2766428c4b393e723862b5b0ae72553749206a85f609ab14a9ef0",
        bin: "f96652f646b7013add1617730a75036a206a292294705960ca48859afbaee8a9",
    },
    sphere_segments_31 => Hashes {
        glb: "0e6c7ae3b870ed9537ed68c92f24acc18254c296c9d6c2fb1043e4d58499553e",
        json: "102aa9b1fab847f65688cf370257a14f7e3e6cd6468a7c6bea5df6f3e833cc28",
        bin: "47129abb818ce15591fb6875b6a75daa57d35188b6a0a0275ead15b729ba34d4",
    },
    sphere_segments_32 => SPHERE,
    sphere_segments_33 => Hashes {
        glb: "574f57c346635516eca7e21a468828b1fb5433a3c162af5d1574de529d7d2868",
        json: "19dd85be60e462ace6f4de7f43930804c3d68278b336144e53b470eea34dd547",
        bin: "657ed5aa79a8f640f4f5a2bcf7b9c70475824ef4015ea41f50fff723e3ce0301",
    },
    sphere_segments_64 => Hashes {
        glb: "84c625a1e5076e23e2e84c3d479703160fd8dd90add5130f6d513400b3e2b98f",
        json: "9d563060a445bb71ff838d5d610a75ea89ea249fa1c74c1052ac027c4d6cd0b4",
        bin: "1cc81541b673173e1e9d7c928865d6e0a50efcaf3a873e30e6b317aad6444b9f",
    },
    sphere_segments_128 => Hashes {
        glb: "dd99e05cd5c7c92d9b0f91e5f2b8a07d34d227a3fed0bc16894b106ab33ac17a",
        json: "2048c178130c73c39a2930f0242ed5420d8f256e4673bd9bcc7f067ea13a97c5",
        bin: "03eaa98090a953868eb78f8bfc1d937c954d04281b0673b0ac334811f98f6941",
    },
    sphere_segments_255 => Hashes {
        glb: "6d3f12b0e48546a170c234c471607002378840e41f15fd62002ea6796ceff463",
        json: "03d89fa4960d6b3fbd877fa954a77a70915d92921e500d23fdd512346b1e34a7",
        bin: "b61820453d2ac8514fabba16376db02c2e57846700682c43f846d83b736eefc6",
    },
    sphere_tiny => Hashes {
        glb: "687f4fdec31257d088b889a8aa48288df92ee1540de51d133aedf886cdc3c705",
        json: "62da514a9c1d6b255935020ea586d292b1daf0a9d4d51af95ac7e5c54fbd3a2d",
        bin: "52dce3e0cb5241a61db7bcf813206c9e00e5e15a66c5a872e72f53c6d5bb7275",
    },
}

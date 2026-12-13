use super::Hashes;

// Track placement, forward references and explicit linear interpolation preserve the clip.
const LINEAR_RISE: Hashes<'static> = Hashes {
    glb: "2a895433eab7ed6788664fae47ac53598d42b10746f6041d54f7e409b83ae8b5",
    json: "dea7d1417c313d697c3e9104987f68a37a5aae915eaf9832613331ed84598e88",
    bin: "fb83d0d9842c89dea86940e721bb7a7cf09f079c6ed4eebc7b4eba680874ddab",
};

// These three curves have the same sampler layout but different position samples.
const EASED_RISE_JSON: &str = "350d90ea4462115b80c14884f714048d013bd8d3adcce7d821d83ce44d8aa1e6";

golden_tests! {
    "animations";
    all_transforms => Hashes {
        glb: "383c4568a357c7cb0c7969e7ad3a472848281bf3d9c04af8021a81c2dc99d66d",
        json: "d9f0eb302be4f7a145150adc6aa6550509cdc801d8d104a2ebb4d1267764cce4",
        bin: "6542f46a52a87c0430abfb44de2c29568f9581c78092de404579bf4daad998c8",
    },
    anonymous_clip => Hashes {
        glb: "23bf9d5793feeee1728898cdbd48737d45acf85a74452eda00ae6f6b5ee00bee",
        json: "cbe0c4188799c399788231575183bf6fb4d304e35d0c6ef23309861f224920db",
        bin: LINEAR_RISE.bin,
    },
    compound_turn => Hashes {
        glb: "873b3229b28403529d3f68386fc07bf66956cc1a43ae5662cd8ad3d2dfb39645",
        json: "db7aa92f3ac099163ed39ed5110583faf656f5731434b34307f2439759071cce",
        bin: "6dd5e7f6c56b5cfd56502ddf6cdf43b32e5b7cd1dedc5dadfd3f0b28a5f70533",
    },
    constant_eased_span => Hashes {
        glb: "52ffa7e1749aea68355e9aec18426ca1bcb2c97ed9035e671df055479829deab",
        json: "32f68d63d36ce9a51575a4cefcd1c4d93c3ec703e7622ccc0066b82cf3f8781a",
        bin: "1ea350e2ff0a441e8b0f22507ce3db223bf1567e60709d3ccaa3236d93a44278",
    },
    default_linear => LINEAR_RISE,
    ease_in => Hashes {
        glb: "994a076411a53a8caade1319333db9c9d1988db3f91d3bb30e533ce6dedd16d9",
        json: EASED_RISE_JSON,
        bin: "79a1af93f75f80c5508dba18f65dc16d53b8c63e2387d5ed9e56170c1a52d288",
    },
    ease_in_out => Hashes {
        glb: "07f01016e2d67a218a73b596b89045e183358d75855d106168802afe7306f6a4",
        json: EASED_RISE_JSON,
        bin: "ac24d3ceddbe632561ad7a79230bc452a7158f1015b09bdb2c584129722ac3d9",
    },
    ease_out => Hashes {
        glb: "43794a350a1557ad522d0e554fd44a34069ececf06b7af1154c1aa1833c73b41",
        json: EASED_RISE_JSON,
        bin: "e0cfda606431fa25635c871ad5eb0dfe4fbb583ee01bbc853147cb957cefcaaf",
    },
    forward_references => LINEAR_RISE,
    full_turn => Hashes {
        glb: "d58c2f105f40a19f56cce53ec923aebf376755ce01fbf278097c170e9c6ea8f1",
        json: "48559a288170ab31e69b8ca5096ad73869c78e464f924d87f27d6e75d021d0eb",
        bin: "e164060eca32ec56633ccfee7ca68d308fea2aeccfed20e271328e3bc00bf927",
    },
    linear => LINEAR_RISE,
    mixed_curves => Hashes {
        glb: "881129dff108c218c82eb5f686965fe9dd5ee22e4497536e9fa2d84eea36d213",
        json: "d2bcf4a6f2f7ad8f63fff6a719acaabf944794fd5673b58488efcedac300dcb5",
        bin: "74ef291e49919d3b6522f4fd982131bcae60c0b0d3f00befeb28ea8f74b473ab",
    },
    negative_turn => Hashes {
        glb: "fa2666453cb34ef242f99d920400f72d35f3fbd082367fb7d68b1691531d4645",
        json: "c97179ef5ccd27caabe5062998480a177fc059e8b667b0c4017eb93d0e4b5bb2",
        bin: "25fc3d8097654f3d2a24b01f15506a2b1a39f714c24dc78bda91f55b52ebd639",
    },
    nested_membership => LINEAR_RISE,
    outgoing_modes => Hashes {
        glb: "515eb8cca01f0719cbfebdbf0d88373e92993002902ea6beee4d31d475082c35",
        json: "cd033b72d470f9915de9ecd67e66d30a7d2b132015ca68944247ce62adcdede6",
        bin: "a5ba2dd1d83b08bb94d53df18ec4f389137f4943fc2d15d7994f8ae6c3126111",
    },
    parent_and_child => Hashes {
        glb: "231acf30f7154051b52dd34de989e9043f51cfdf9a89c0b3c9891611409006fd",
        json: "a0e8b82062b439e36dde6d20e92640c137f2bd1322b6079866442eafaddee70a",
        bin: "a401a14ae65705d01c255b31eb9536d2d363a1ad044c6514a4f1c1ce51dff412",
    },
    repeated_turns => Hashes {
        glb: "ff5dc89ad3d3bc2184f23f2a7c35ea9b8055506339228effc752d121a1b6aa94",
        json: "e933c079c9a7eb81079fb22e14c011f5a9fa884d880d0c930a2983b9ce19fa1c",
        bin: "51e0b1d243bb9282233562dc54e019f88af9d202316c24ed5b96de3328e20327",
    },
    rotation_preserves_static_axes => Hashes {
        glb: "8bfbe38833304739f7b77b8a62b23824299874dfd984b1fbad075dd983511a8a",
        json: "784172e09979e16ddc8f136b781b840e00e7dd4c5ab2dcc7fdf45b84e2017b04",
        bin: "4aa5714bcd258725cbb726bb52fb6a93ef72b150a36cac18573eed38eda349af",
    },
    scale_preserves_static_axes => Hashes {
        glb: "785d419283ffe2e5f88fecb93a4c01db95c84aa4414b3402ec0638e27e78b416",
        json: "0418c55c64d9b71c8a7e445ba66ed3f153780eea76f87641076dd55addb407b2",
        bin: "7a22dd43cb768a5c4955ad1c6543feea09e1e94daaed12a2a1d726cdbbdda20e",
    },
    scale_tracks_in_zxy_order => Hashes {
        glb: "8c00b95c87a3d4b525c437a1fed2a48337eded5dc9128b57cb0e129f0d3b830b",
        json: "71aa58c07e159e826c70778ef551b5a871df975f025c80fcdefdc9bf7b3f4067",
        bin: "8300348f8af2710467f8b09b0ae1d52151d270c0609abf6ebd25a384912499d6",
    },
    separate_clips => Hashes {
        glb: "de7dd04347bbca1b9fb305bdbf68bec9cb16699e379167553e6ae6006bcaa0cc",
        json: "eeef69983a337a011be583458981f2b42e68d5ca2b28a99d80e4640c473a223f",
        bin: "08e55ada674a7b5b1918ac1e79dd6c7ff78482c4a53560b6e369d7137e58032e",
    },
    shared_track => Hashes {
        glb: "4b2ead36d9b23153cc76263129d3f3170b13b84b410eba8d7d77d0544310f9ca",
        json: "f3eaa3946834116e062281ce3ad68e6cf01813bdc65976919ef0ec83166c6407",
        bin: "6eac14068cefe44c42f58b4e5c56504f6b897cfb517ff55eddf19f5afe9219f8",
    },
    sibling_targets => Hashes {
        glb: "32cca7c5821c807a028416ff88582af218b3f0d384a591f4a236b406c97468b4",
        json: "493aace4bd80a047b931285de01207b556f261ef846dddae96f148e66b00dea9",
        bin: "0ea5ec52b61cf50048cbe78803c590a5ceba99bdf25030fcd1333b719e211f73",
    },
    single_key => Hashes {
        glb: "bcd65b7f7f63018a76f56fbdf2056b0a18814c3165d37af38d860b590a814cff",
        json: "701e6469528a7836065b71ab33edc50c8df0dd94cedfc1ed041e2a71f8bd677e",
        bin: "8ca0a442e3c6401769c398ec72f31efad949088ed555d1b4131fa3b491cf737d",
    },
    staggered_translation => Hashes {
        glb: "81a78b22a19be943be603974ef8b25f07f9cd27e02e72eddd3ca9a810ec8fe1e",
        json: "0ab40735a854ead0575112f1552c2344f6de2918b424a0f70b5e18a8b68c5857",
        bin: "75e3658088fb32bc921074551f7cc08be0a20dce4f912892d4529604f47e0211",
    },
    turn_across_360 => Hashes {
        glb: "70ebfa1a090964d708a49f5ba1d16ae4c38789e89bf7507544507d39f2c15357",
        json: "52ccfbc2e46febb8653719d88732fda3bbb3138f1d3f09f1b75bc4f66a197849",
        bin: "3b5f0e879186f9899666b8aca86bc736c51b71eb958d5ccc59808a47770576cb",
    },
    turn_at_large_start_angle => Hashes {
        glb: "75399707e0ad7782477b24d05dd48c8253c4fa2aed4e4a119ac272684bc6d30e",
        json: "48559a288170ab31e69b8ca5096ad73869c78e464f924d87f27d6e75d021d0eb",
        bin: "30157b12f9a5d2aafa36887a89f5167205a7cf4b11babc8a937fdd8e2659525a",
    },
}

use proptest::{prelude::*, test_runner::FileFailurePersistence};
use puppet_texture::{RgbImage, write_png};

proptest! {
    #![proptest_config(ProptestConfig {
        failure_persistence: Some(Box::new(FileFailurePersistence::WithSource("regressions"))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn png_round_trip_ignores_bytes_after_the_last_pixel(
        width in 1u32..=16,
        height in 1u32..=16,
        start in any::<u8>(),
        tail in prop::collection::vec(any::<u8>(), 1..=128),
    ) {
        let visible = (width * height * 3) as usize;
        let mut bytes: Vec<_> = (0..visible).map(|i| start.wrapping_add(i as u8)).collect();
        bytes.extend(tail);
        let image = RgbImage::from_raw(width, height, bytes).unwrap();
        let mut png = Vec::new();
        write_png(&image, &mut png).unwrap();
        let decoded = image::load_from_memory_with_format(&png, image::ImageFormat::Png).unwrap();
        let rgb = decoded.as_rgb8().expect("opaque RGB8 output");
        prop_assert_eq!(rgb.dimensions(), (width, height), "PNG dimensions");
        prop_assert_eq!(rgb.as_raw().as_slice(), &image.as_raw()[..visible], "visible samples");
    }
}

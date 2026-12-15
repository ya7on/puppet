use puppet_texture::{MAX_DIMENSION, MAX_SCALE, Size, WhiteNoise, write_png};

#[test]
fn sizes_and_cell_counts_are_checked_before_allocation() {
    let max = Size::new(MAX_DIMENSION, MAX_DIMENSION).unwrap();
    assert_eq!(max.dimensions(), (4096, 4096), "largest grid");
    for bad in [i64::MIN, -1, 0, MAX_DIMENSION + 1, i64::MAX] {
        assert!(Size::new(bad, 1).is_none(), "width {bad}");
        assert!(Size::new(1, bad).is_none(), "height {bad}");
    }
    for bad in [i64::MIN, -1, 0, MAX_SCALE + 1, i64::MAX] {
        assert!(WhiteNoise::new(0, bad).is_none(), "scale {bad}");
    }
    let noise = WhiteNoise::new(0, MAX_SCALE).unwrap();
    let strip = noise.render(Size::new(1, MAX_DIMENSION).unwrap());
    assert_eq!(strip.dimensions(), (1, 4096), "maximum scale");
}

#[test]
fn seed_and_cell_coordinates_determine_all_three_channels() {
    for (seed, expected) in [
        (0, [72, 23, 157, 50]),
        (-1, [68, 187, 25, 214]),
        // The seed increment wraps to zero. The origin must stay black.
        (7_046_029_254_386_353_131, [0, 215, 86, 16]),
        (i64::MIN, [158, 125, 201, 49]),
        (i64::MAX, [229, 153, 89, 179]),
    ] {
        let noise = WhiteNoise::new(seed, 2).unwrap();
        let pixels = noise.render(Size::new(2, 2).unwrap());
        assert_eq!(
            pixels.into_raw(),
            expected
                .into_iter()
                .flat_map(|v| [v; 3])
                .collect::<Vec<_>>(),
            "seed {seed}"
        );
    }
}

#[test]
fn cell_boundaries_use_pixel_centers_on_each_axis() {
    let grid = WhiteNoise::new(0, 2)
        .unwrap()
        .render(Size::new(3, 4).unwrap());
    let values: Vec<_> = grid.pixels().map(|pixel| pixel[0]).collect();
    assert_eq!(values, [72, 23, 23, 72, 23, 23, 157, 50, 50, 157, 50, 50]);
}

#[test]
fn maximum_scale_preserves_pixel_centers_on_a_rectangular_grid() {
    let image = WhiteNoise::new(0, MAX_SCALE)
        .unwrap()
        .render(Size::new(3, 2).unwrap());
    let values: Vec<_> = image.pixels().map(|pixel| pixel[0]).collect();
    assert_eq!(
        values,
        [47, 143, 229, 99, 22, 217],
        "full-width cell coordinates"
    );
}

#[test]
fn png_round_trip_preserves_dimensions_and_pixels() {
    let pixels = WhiteNoise::new(5, 1)
        .unwrap()
        .render(Size::new(9, 4).unwrap());
    let mut png = Vec::new();
    write_png(&pixels, &mut png).unwrap();
    let decoded = image::load_from_memory_with_format(&png, image::ImageFormat::Png).unwrap();
    assert_eq!(decoded.to_rgb8(), pixels);
}

#[test]
fn a_short_write_preserves_the_io_error() {
    let pixels = WhiteNoise::new(1, 1)
        .unwrap()
        .render(Size::new(1, 1).unwrap());
    let mut complete = Vec::new();
    write_png(&pixels, &mut complete).unwrap();
    for length in [3, complete.len() - 1] {
        let mut short = vec![0; length];
        let error = write_png(&pixels, short.as_mut_slice()).unwrap_err();
        assert!(
            matches!(error, png::EncodingError::IoError(e) if e.kind() == std::io::ErrorKind::WriteZero),
            "short write at byte {length}"
        );
    }
}

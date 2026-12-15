mod common;

use std::collections::{BTreeMap, BTreeSet};

use proptest::{prelude::*, test_runner::FileFailurePersistence};
use puppet_core::{Mesh, Scene, analyze_scene};
use puppet_parser::parse;

fn polygon(points: &[[usize; 2]]) -> Scene<Mesh> {
    let doc = parse(&format!("ExtrudedPolygon {{points:{points:?} height:2}}")).unwrap();
    analyze_scene(&doc).unwrap().into_scene().into_meshes()
}

fn keys(axis: &BTreeMap<i32, i32>) -> Vec<[i32; 2]> {
    axis.iter().map(|(&time, &value)| [time, value]).collect()
}

proptest! {
    #![proptest_config(ProptestConfig {
        failure_persistence: Some(Box::new(FileFailurePersistence::WithSource("regressions"))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn reversing_a_simple_polygon_preserves_the_closed_mesh(
        heights in prop::collection::vec(1usize..=16, 2..=12),
    ) {
        // Increasing X above a flat baseline keeps even concave contours simple.
        let mut points = vec![[0, 0]];
        points.extend(heights.iter().enumerate().map(|(x, &z)| [x, z]));
        points.push([heights.len() - 1, 0]);
        let forward = polygon(&points);
        common::topology::assert_closed(forward.nodes()[0].geometry().unwrap(), "polygon");
        points[1..].reverse(); // Keep the UV seam at the original first point.
        prop_assert_eq!(forward, polygon(&points), "mesh after reversing winding");
    }

    #[test]
    fn merging_linear_tracks_keeps_each_time_once_and_preserves_authored_values(
        x in prop::collection::btree_map(0..=16, -100..=100, 1..=8),
        y in prop::collection::btree_map(0..=16, -100..=100, 1..=8),
    ) {
        let doc = parse(&format!(r#"
            Sphere ball {{radius:1}}
            Track x {{target:ball parameter:"position_x" keys:{:?}}}
            Track y {{target:ball parameter:"position_y" keys:{:?}}}
            Animation {{tracks:[x,y]}}"#, keys(&x), keys(&y))).unwrap();
        let scene = analyze_scene(&doc).unwrap().into_scene();
        let samples = &scene.animations()[0].channels[0].keys;
        let times: BTreeSet<_> = x.keys().chain(y.keys()).copied().collect();
        prop_assert_eq!(samples.len(), times.len(), "merged key count");
        for (sample, time) in samples.iter().zip(times) {
            prop_assert_eq!(sample.time, time as f32, "time in merged order");
            for (axis, value) in [(&x, sample.value.x), (&y, sample.value.y)] {
                if let Some(&expected) = axis.get(&time) {
                    prop_assert_eq!(value, f64::from(expected), "authored key at {}", time);
                }
            }
        }
    }
}

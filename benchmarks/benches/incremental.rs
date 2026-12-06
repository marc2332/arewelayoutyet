use std::time::Instant;

use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion};
use taffy_benchmarks::incremental::{IncrementalTree, TaffyIncrementalTree, Workload, VIEWPORT};
use taffy_benchmarks::pangui_template::LayoutNode;

fn run<Tree: IncrementalTree>(
    group: &mut criterion::BenchmarkGroup<'_, criterion::measurement::WallTime>,
    workload: &Workload,
    name: &str,
    build: impl Fn(&LayoutNode) -> Tree,
) {
    assert_eq!(workload.root.width.map(|size| size.value), Some(VIEWPORT));
    assert_eq!(workload.root.height.map(|size| size.value), Some(VIEWPORT));
    let mut tree = build(&workload.root);
    tree.relayout();
    let initial = tree.frames();
    assert!(!initial.is_empty(), "{name}: empty layout");
    for height in [24.0, 16.0, 24.0, 16.0] {
        for path in &workload.mutations {
            tree.set_height(path, height);
        }
        tree.relayout();
        let actual = tree.frames();
        let mut template = workload.root.clone();
        workload.apply_template(&mut template, height);
        let mut fresh = build(&template);
        fresh.relayout();
        let expected = fresh.frames();
        assert_eq!(actual.len(), expected.len(), "{name}: geometry count");
        for (index, (actual, expected)) in actual.iter().zip(&expected).enumerate() {
            for axis in 0..4 {
                let tolerance = 0.001 + expected[axis].abs() * 0.00001;
                assert!(
                    actual[axis].is_finite() && (actual[axis] - expected[axis]).abs() <= tolerance,
                    "{name}/{}: frame {index}, axis {axis}: {} != {}",
                    workload.name,
                    actual[axis],
                    expected[axis]
                );
            }
        }
        if height == 24.0 {
            assert_ne!(actual, initial, "{name}: mutation did not change geometry");
        }
    }
    let mut expanded = false;
    group.bench_function(BenchmarkId::new(workload.name, name), |bencher| {
        taffy_benchmarks::iter_timed(bencher, || {
            expanded = !expanded;
            let height = if expanded { 24.0 } else { 16.0 };
            let start = Instant::now();
            for path in &workload.mutations {
                tree.set_height(path, height);
            }
            tree.relayout();
            start.elapsed()
        });
    });
}

fn incremental_benchmarks(criterion: &mut Criterion) {
    let mut group = taffy_benchmarks::benchmark_group(criterion, "Incremental");
    for workload in Workload::all() {
        run(&mut group, &workload, "Taffy main", |root| {
            TaffyIncrementalTree::new(root).unwrap_or_else(|error| panic!("Taffy: {error}"))
        });
        #[cfg(feature = "yoga")]
        run(
            &mut group,
            &workload,
            "Yoga",
            taffy_benchmarks::yoga_helpers::YogaIncrementalTree::new,
        );
        #[cfg(feature = "cephal")]
        run(&mut group, &workload, "Cephal", |root| {
            taffy_benchmarks::cephal_helpers::CephalTree::new(root, VIEWPORT, VIEWPORT)
        });
        #[cfg(feature = "hooke")]
        run(&mut group, &workload, "hooke", |root| {
            taffy_benchmarks::hooke_helpers::HookeTree::new(root, VIEWPORT, VIEWPORT)
        });
        macro_rules! native {
            ($feature:literal, $module:ident, $tree:ident, $name:expr) => {
                #[cfg(feature = $feature)]
                run(&mut group, &workload, $name, |root| {
                    taffy_benchmarks::$module::$tree::new(root, VIEWPORT, VIEWPORT)
                        .unwrap_or_else(|| panic!("{}: unsupported workload {}", $name, workload.name))
                });
            };
        }
        native!(
            "morphorm",
            morphorm_helpers,
            MorphormTree,
            taffy_benchmarks::morphorm_helpers::MorphormTree::NAME
        );
        native!("torin", torin_helpers, TorinTree, taffy_benchmarks::torin_helpers::TorinTree::NAME);
        native!("keru_layout", keru_layout_helpers, KeruLayoutTree, "keru_layout");
        native!("clay", clay_helpers, ClayTree, "Clay (full pass)");
        native!("ply", ply_helpers, PlyTree, "Ply (full pass)");
        native!("backer", backer_helpers, BackerTree, "Backer (rebuild + full pass)");
        native!(
            "ui-layout",
            ui_layout_helpers,
            UiLayoutTree,
            "ui_layout (reset + full pass)"
        );
    }
    group.finish();
}

criterion_group!(name = benches; config = taffy_benchmarks::criterion_config(); targets = incremental_benchmarks);
criterion_main!(benches);

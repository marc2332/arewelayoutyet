# Are we layout yet?

[arewelayoutyet.mespin.me](https://arewelayoutyet.mespin.me)

A comparison of Rust UI layout libraries:

- [Taffy](https://crates.io/crates/taffy)
- [Morphorm](https://crates.io/crates/morphorm)
- [Torin](https://crates.io/crates/torin)
- [yoga-rs](https://crates.io/crates/yoga), through Rust bindings to the C++ engine
- [ui-layout (WIP 🚧)](https://github.com/098orin/ui_layout-rs), experimental and pinned to a Git revision
- [clay-rs](https://crates.io/crates/clay-layout), through Rust bindings to the C engine
- [Ply](https://crates.io/crates/ply-engine), through its pure-Rust layout context
- [Backer](https://crates.io/crates/backer), an independent dependency-free layout library
- [Cephal](https://github.com/zortax/cephal), a retained CSS layout engine pinned to a Git revision
- [keru_layout](https://crates.io/crates/keru_layout)
- [hooke](https://crates.io/crates/hooke), a flexbox-only layout engine for persistent, copy-on-write trees

## What is compared?

**Features:** layout models, wrapping, sizing, spacing, constraints, aspect ratios, custom content measurement, and pixel-grid rounding.

**Performance:** daily benchmarks of shared PanGUI workloads, adapted from Taffy's benchmark suite. Results include mean layout times, confidence intervals, and historical runs. Retained-tree engines time uncached layout computation without tree construction. Clay and Ply time their full native passes, including element declaration and render-command generation, because intrinsic sizing occurs during declaration. No commands are consumed or drawn.

Cephal runs all 13 workloads serially, clearing cached answers and layout state outside timing before each pass.

hooke runs all 13 workloads serially, invalidating every node's layout state outside timing before each pass.

Keru Layout runs ten workloads, skipping automatic wrapping and in-flow margins. Its cold-layout path retains the author's compact Vec-backed tree adapter and full solve each iteration.

Backer runs seven workloads. Its input tree is rebuilt outside timing to clear private resolved state, and its full native resolve/allocation passes are timed without draw callbacks.

The graph offers relative time, total milliseconds, and average nanoseconds per workload node. Per-node values divide the mean and confidence bounds by the expanded template node count, including the root, rather than engine-specific internal nodes. This does not make different tree shapes or layout features equivalent.

The engines have different layout semantics. Missing results (`/`) mean the adapter cannot translate that workload or the library was not included in that historical run. Timings do not establish equivalent output or an overall winner.

Text measurement is not currently compared. See [benchmark provenance](benchmarks/UPSTREAM.md) for attribution and adapter details.

Select **Incremental updates** to compare warm-tree local, propagating, and batched mutations across all 11 libraries. These timings include mutation, invalidation, and layout. Full-pass fallbacks and exploratory local runs are labelled.

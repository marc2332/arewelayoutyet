use crate::pangui_template::{BenchmarkSize, FlowDirection, LayoutNode};

pub const VIEWPORT: f32 = 16384.0;
pub type Frame = [f32; 4];

pub trait IncrementalTree {
    fn set_height(&mut self, path: &[usize], height: f32);
    fn relayout(&mut self);
    fn frames(&self) -> Vec<Frame>;
}

pub struct Workload {
    pub name: &'static str,
    pub root: LayoutNode,
    pub mutations: Vec<Vec<usize>>,
}

impl Workload {
    pub fn all() -> Vec<Self> {
        let local = branch(4, 5, true);
        let mut propagation = branch(4, 5, false);
        for _ in 0..8 {
            propagation = LayoutNode {
                children: vec![propagation],
                ..Default::default()
            };
        }
        let panels = LayoutNode {
            children: (0..32).map(|_| branch(5, 3, true)).collect(),
            ..Default::default()
        };
        let local_leaves = leaf_paths(&local);
        let propagation_leaves = leaf_paths(&propagation);
        let panel_leaves = leaf_paths(&panels.children[0]);
        let clustered = panel_leaves
            .iter()
            .take(16)
            .map(|path| {
                let mut full = vec![0];
                full.extend(path);
                full
            })
            .collect();
        let spread = (0..16)
            .map(|panel| {
                let mut full = vec![panel];
                full.extend(&panel_leaves[0]);
                full
            })
            .collect();
        vec![
            Self {
                name: "local_1365",
                root: viewport(local),
                mutations: vec![local_leaves[512].clone()],
            },
            Self {
                name: "propagation_1373",
                root: viewport(propagation),
                mutations: vec![propagation_leaves[512].clone()],
            },
            Self {
                name: "batch_clustered_4993",
                root: viewport(panels.clone()),
                mutations: clustered,
            },
            Self {
                name: "batch_spread_4993",
                root: viewport(panels),
                mutations: spread,
            },
        ]
    }

    pub fn apply_template(&self, root: &mut LayoutNode, height: f32) {
        for path in &self.mutations {
            let mut node = &mut *root;
            for &index in path {
                node = &mut node.children[index];
            }
            node.height = Some(BenchmarkSize::pixels(height));
        }
    }
}

fn viewport(mut root: LayoutNode) -> LayoutNode {
    root.width = Some(BenchmarkSize::pixels(VIEWPORT));
    root.height = Some(BenchmarkSize::pixels(VIEWPORT));
    root
}

fn branch(fanout: usize, depth: usize, fixed: bool) -> LayoutNode {
    if depth == 0 {
        return LayoutNode {
            width: Some(BenchmarkSize::pixels(16.0)),
            height: Some(BenchmarkSize::pixels(16.0)),
            ..Default::default()
        };
    }
    let child = branch(fanout, depth - 1, fixed);
    let horizontal = depth % 2 == 0;
    LayoutNode {
        width: fixed.then(|| BenchmarkSize::pixels(16.0 * (fanout as f32).powi((depth / 2) as i32))),
        height: fixed.then(|| BenchmarkSize::pixels(16.0 * (fanout as f32).powi(depth.div_ceil(2) as i32))),
        flow_direction: Some(if horizontal {
            FlowDirection::Horizontal
        } else {
            FlowDirection::Vertical
        }),
        children: vec![child; fanout],
        ..Default::default()
    }
}

fn leaf_paths(root: &LayoutNode) -> Vec<Vec<usize>> {
    fn visit(node: &LayoutNode, path: &mut Vec<usize>, paths: &mut Vec<Vec<usize>>) {
        if node.children.is_empty() {
            paths.push(path.clone());
        }
        for (index, child) in node.children.iter().enumerate() {
            path.push(index);
            visit(child, path, paths);
            path.pop();
        }
    }
    let mut paths = Vec::new();
    visit(root, &mut Vec::new(), &mut paths);
    paths
}

pub fn flex_style(node: &LayoutNode) -> taffy::Style {
    use taffy::prelude::*;
    taffy::Style {
        size: Size {
            width: node.width.map_or(auto(), |size| length(size.value)),
            height: node.height.map_or(auto(), |size| length(size.value)),
        },
        flex_direction: if node.flow_direction == Some(FlowDirection::Horizontal) {
            FlexDirection::Row
        } else {
            FlexDirection::Column
        },
        flex_shrink: 0.0,
        align_items: AlignItems::FLEX_START,
        ..Default::default()
    }
}

pub struct TaffyIncrementalTree {
    tree: taffy::TaffyTree,
    root: taffy::NodeId,
}

impl TaffyIncrementalTree {
    pub fn new(root: &LayoutNode) -> Result<Self, taffy::TaffyError> {
        fn build(tree: &mut taffy::TaffyTree, node: &LayoutNode) -> Result<taffy::NodeId, taffy::TaffyError> {
            let children = node
                .children
                .iter()
                .map(|child| build(tree, child))
                .collect::<Result<Vec<_>, _>>()?;
            tree.new_with_children(flex_style(node), &children)
        }
        let mut tree = taffy::TaffyTree::new();
        let root = build(&mut tree, root)?;
        Ok(Self { tree, root })
    }
}

impl IncrementalTree for TaffyIncrementalTree {
    fn set_height(&mut self, path: &[usize], height: f32) {
        let mut node = self.root;
        for &index in path {
            node = self
                .tree
                .child_at_index(node, index)
                .unwrap_or_else(|error| panic!("{error}"));
        }
        let mut style = self.tree.style(node).unwrap_or_else(|error| panic!("{error}")).clone();
        style.size.height = taffy::prelude::length(height);
        self.tree
            .set_style(node, style)
            .unwrap_or_else(|error| panic!("{error}"));
    }

    fn relayout(&mut self) {
        self.tree
            .compute_layout(
                self.root,
                taffy::geometry::Size {
                    width: taffy::style::AvailableSpace::Definite(VIEWPORT),
                    height: taffy::style::AvailableSpace::Definite(VIEWPORT),
                },
            )
            .unwrap_or_else(|error| panic!("{error}"));
        std::hint::black_box(&self.tree);
    }

    fn frames(&self) -> Vec<Frame> {
        fn visit(tree: &taffy::TaffyTree, node: taffy::NodeId, frames: &mut Vec<Frame>) {
            let layout = tree.layout(node).unwrap_or_else(|error| panic!("{error}"));
            frames.push([
                layout.location.x,
                layout.location.y,
                layout.size.width,
                layout.size.height,
            ]);
            for child in tree.children(node).unwrap_or_else(|error| panic!("{error}")) {
                visit(tree, child, frames);
            }
        }
        let mut frames = Vec::new();
        visit(&self.tree, self.root, &mut frames);
        frames
    }
}

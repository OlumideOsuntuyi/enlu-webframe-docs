//! The contract between enlu Webframe and a visual style.
//!
//! A style is a pure function from a laid-out [`Scene`] to an SVG string. The built-in
//! styles and the plugins loaded from GitHub implement the same [`Style`] trait, so a
//! plugin can do anything a built-in style can.
//!
//! ```ignore
//! use webframe_style::*;
//!
//! struct Terminal;
//! impl Style for Terminal {
//!     fn meta(&self) -> StyleMeta { StyleMeta::new("acme.terminal", "Terminal") }
//!     fn render(&self, scene: &Scene) -> String { /* build an <svg> */ String::new() }
//! }
//! export_style!(Terminal);
//! ```

pub mod abi;
pub mod geom;
pub mod glyph;
pub mod svg;

pub use geom::{Pt, Rect, Side};

use serde::{Deserialize, Serialize};

/// Version of the plugin ABI and of the [`Scene`] shape. Bumped on breaking changes.
pub const API_VERSION: u32 = 1;

/// Everything a style needs to draw one diagram. Coordinates are world pixels.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Scene {
    pub title: String,
    /// `"dark"` or `"light"`: the app theme, for styles that follow it.
    pub theme: String,
    /// `"LR"` or `"TB"`: the main flow direction.
    pub direction: String,
    /// The area to draw, already padded.
    pub bounds: Rect,
    pub nodes: Vec<SceneNode>,
    pub edges: Vec<SceneEdge>,
    /// Outermost first, so drawing in order puts children on top.
    pub groups: Vec<SceneGroup>,
    /// Number of flow layers (ranks) in the graph.
    pub ranks: usize,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SceneNode {
    pub id: String,
    pub label: String,
    /// One of the kinds in [`glyph::KINDS`]; unknown kinds should draw as `service`.
    pub kind: String,
    pub tech: String,
    pub owner: String,
    /// `planned`, `building`, `live` or `deprecated`.
    pub status: String,
    pub description: String,
    pub tags: Vec<String>,
    pub group: Option<String>,
    /// The node's hit box. For `dot` styles the label is drawn below it.
    pub rect: Rect,
    /// Flow layer, 0 for sources.
    pub rank: usize,
    /// Number of connections.
    pub degree: usize,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SceneEdge {
    pub id: String,
    pub from: String,
    pub to: String,
    pub label: String,
    /// `sync`, `async`, `dependency` or `duplex`.
    pub kind: String,
    pub protocol: String,
    /// Orthogonal route from `start` to `end`, endpoints included.
    pub points: Vec<Pt>,
    /// Anchor on the source border.
    pub start: Pt,
    /// Anchor on the target border.
    pub end: Pt,
    pub start_side: Side,
    pub end_side: Side,
    /// Where the caption goes on the route, chosen so captions do not cover each other or
    /// components. `None` when there is no caption.
    pub label_at: Option<Pt>,
}

impl SceneEdge {
    /// The label to show: the label, else the protocol.
    pub fn caption(&self) -> &str {
        if self.label.is_empty() { &self.protocol } else { &self.label }
    }

    /// Where to draw the caption on the orthogonal route.
    pub fn caption_at(&self) -> Pt {
        self.label_at.unwrap_or_else(|| geom::midpoint(&self.points).0)
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SceneGroup {
    pub id: String,
    pub label: String,
    pub rect: Rect,
    /// 0 for top-level groups.
    pub depth: usize,
    /// The group this one sits in.
    pub parent: Option<String>,
}

/// How the engine sizes nodes for a style.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NodeShape {
    /// A card sized to its label.
    #[default]
    Card,
    /// A small round marker with the label underneath.
    Dot,
}

/// What the app shows about a style and how it prepares scenes for it.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct StyleMeta {
    /// Unique id; plugins use reverse-DNS (`acme.terminal`).
    pub id: String,
    pub name: String,
    pub description: String,
    pub author: String,
    /// Layout the style looks best with: `layered`, `force`, `radial` or `grid`.
    pub layout: String,
    pub shape: NodeShape,
    /// Canvas colour behind the drawing.
    pub background: String,
    /// Canvas colour in the light theme, when the style follows the theme.
    pub background_light: Option<String>,
    pub api_version: u32,
}

impl Default for StyleMeta {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            description: String::new(),
            author: String::new(),
            layout: "layered".into(),
            shape: NodeShape::Card,
            background: "#000000".into(),
            background_light: None,
            api_version: API_VERSION,
        }
    }
}

impl StyleMeta {
    pub fn new(id: &str, name: &str) -> Self {
        Self { id: id.into(), name: name.into(), ..Self::default() }
    }

    pub fn background_for(&self, theme: &str) -> &str {
        match (&self.background_light, theme) {
            (Some(light), "light") => light,
            _ => &self.background,
        }
    }
}

/// A visual style: turns a scene into a complete `<svg>` document.
pub trait Style {
    fn meta(&self) -> StyleMeta;
    fn render(&self, scene: &Scene) -> String;
}

/// Exports a [`Style`] from a `cdylib` built for `wasm32-unknown-unknown`, so enlu
/// Webframe can load it as a plugin. The module imports nothing: it cannot reach the
/// network, the file system or the page.
#[macro_export]
macro_rules! export_style {
    ($style:expr) => {
        #[unsafe(no_mangle)]
        pub extern "C" fn wf_alloc(len: u32) -> *mut u8 {
            $crate::abi::alloc(len)
        }

        /// # Safety
        /// `ptr` must come from `wf_alloc` (or a result) with the same `len`.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn wf_free(ptr: *mut u8, len: u32) {
            unsafe { $crate::abi::free(ptr, len) }
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn wf_api_version() -> u32 {
            $crate::API_VERSION
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn wf_meta() -> u64 {
            let meta = $crate::Style::meta(&$style);
            $crate::abi::output(&$crate::abi::to_json(&meta))
        }

        /// # Safety
        /// `ptr`/`len` must describe a buffer written by the host after `wf_alloc`.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn wf_render(ptr: *mut u8, len: u32) -> u64 {
            let input = unsafe { $crate::abi::take_input(ptr, len) };
            let svg = match $crate::abi::from_json::<$crate::Scene>(&input) {
                Ok(scene) => $crate::Style::render(&$style, &scene),
                Err(err) => $crate::svg::error_svg(&err),
            };
            $crate::abi::output(&svg)
        }
    };
}

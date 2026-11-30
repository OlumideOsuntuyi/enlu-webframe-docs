//! An example enlu Webframe style: green phosphor on black.
//!
//! Change `meta()` (keep `id` equal to the one in manifest.json) and `render()`, push to
//! GitHub, and install it in Webframe from Styles → Add from GitHub.

use webframe_style::geom::{arrow_head, end_dir, polyline_path};
use webframe_style::svg::{self, esc, num, truncate};
use webframe_style::{Scene, Style, StyleMeta, export_style, glyph};

struct Terminal;

const SCREEN: &str = "#060b07";
const PHOSPHOR: &str = "#39ff7a";
const DIM: &str = "rgba(57,255,122,0.45)";
const FONT: &str = "'JetBrains Mono', 'Cascadia Mono', Consolas, monospace";

impl Style for Terminal {
    fn meta(&self) -> StyleMeta {
        StyleMeta {
            description: "Green phosphor on black, like an old terminal.".into(),
            author: "Your name".into(),
            background: SCREEN.into(),
            ..StyleMeta::new("acme.terminal", "Terminal")
        }
    }

    fn render(&self, scene: &Scene) -> String {
        let b = scene.bounds;
        let mut out = svg::open(&b, SCREEN, FONT);
        // Scanlines.
        out.push_str(&format!(
            "<defs><pattern id=\"term-scan\" width=\"3\" height=\"3\" patternUnits=\"userSpaceOnUse\">\
             <rect width=\"3\" height=\"1\" fill=\"rgba(57,255,122,0.04)\"/></pattern></defs>\
             <rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"url(#term-scan)\"/>",
            num(b.x - 4000.0),
            num(b.y - 4000.0),
            num(b.w + 8000.0),
            num(b.h + 8000.0)
        ));
        for g in &scene.groups {
            let r = g.rect;
            out.push_str(&format!(
                "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"none\" stroke=\"{DIM}\" stroke-dasharray=\"2 6\"/>{}",
                num(r.x),
                num(r.y),
                num(r.w),
                num(r.h),
                svg::text(r.x + 12.0, r.y + 22.0, 11.0, 400, DIM, "start", &format!("$ cd {}/", g.label.to_lowercase()))
            ));
        }
        for e in &scene.edges {
            let dash = if e.kind == "async" { " stroke-dasharray=\"6 4\"" } else { "" };
            out.push_str(&format!(
                "<path d=\"{}\" fill=\"none\" stroke=\"{DIM}\" stroke-width=\"1.2\"{dash}/>\
                 <polygon points=\"{}\" fill=\"{PHOSPHOR}\"/>",
                polyline_path(&e.points),
                arrow_head(e.end, end_dir(&e.points), 7.0)
            ));
        }
        for n in &scene.nodes {
            let r = n.rect;
            let chars = ((r.w - 20.0) / 7.4) as usize;
            out.push_str(&format!(
                "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{SCREEN}\" stroke=\"{PHOSPHOR}\" stroke-width=\"1.2\"/>\
                 <text x=\"{}\" y=\"{}\" font-size=\"10\" fill=\"{DIM}\">[{}]</text>\
                 <text x=\"{}\" y=\"{}\" font-size=\"13\" fill=\"{PHOSPHOR}\">&gt; {}</text>",
                num(r.x),
                num(r.y),
                num(r.w),
                num(r.h),
                num(r.x + 10.0),
                num(r.y + 18.0),
                esc(glyph::kind(&n.kind).id),
                num(r.x + 10.0),
                num(r.y + 40.0),
                esc(&truncate(&n.label, chars))
            ));
            if !n.tech.is_empty() {
                out.push_str(&svg::text(r.x + 10.0, r.y + 56.0, 10.0, 400, DIM, "start", &truncate(&n.tech, chars + 2)));
            }
        }
        out.push_str("</svg>");
        out
    }
}

export_style!(Terminal);

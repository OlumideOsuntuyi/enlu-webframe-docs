//! Metro: the system as a subway map. Connections are coloured lines with rounded bends,
//! components are stations, and busy components become interchanges.

use webframe_style::geom::rounded_path;
use webframe_style::svg::{self, esc, num, truncate};
use webframe_style::{NodeShape, Scene, Style, StyleMeta, export_style};

struct Metro;

const PAPER: &str = "#f6f3ea";
const INK: &str = "#1d1d1b";
const LINES: [&str; 8] = ["#e32017", "#0098d4", "#00782a", "#ffd300", "#9b0056", "#f3a9bb", "#a0a5a9", "#ee7c0e"];

impl Style for Metro {
    fn meta(&self) -> StyleMeta {
        StyleMeta {
            description: "The system as a subway map: lines, stations and interchanges.".into(),
            author: "ENLU".into(),
            shape: NodeShape::Dot,
            background: PAPER.into(),
            ..StyleMeta::new("enlu.metro", "Metro")
        }
    }

    fn render(&self, scene: &Scene) -> String {
        let mut out = svg::open(&scene.bounds, PAPER, "'Helvetica Neue', Arial, sans-serif");
        // Each source component runs its own line colour.
        let colour = |id: &str| {
            let i = scene.nodes.iter().position(|n| n.id == id).unwrap_or(0);
            LINES[i % LINES.len()]
        };
        for g in &scene.groups {
            let r = g.rect;
            out.push_str(&format!(
                "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"24\" fill=\"#ece7d8\"/>{}",
                num(r.x), num(r.y), num(r.w), num(r.h),
                svg::text(r.x + 16.0, r.y + 24.0, 12.0, 700, "#8a8576", "start", &g.label.to_uppercase())
            ));
        }
        for e in &scene.edges {
            let dash = if e.kind == "async" { " stroke-dasharray=\"14 8\"" } else { "" };
            out.push_str(&format!(
                "<path d=\"{}\" fill=\"none\" stroke=\"{}\" stroke-width=\"8\" stroke-linecap=\"round\" stroke-linejoin=\"round\"{dash}/>",
                rounded_path(&e.points, 22.0),
                colour(&e.from)
            ));
        }
        for n in &scene.nodes {
            let c = n.rect.center();
            if n.degree > 2 {
                out.push_str(&format!(
                    "<rect x=\"{}\" y=\"{}\" width=\"28\" height=\"28\" rx=\"14\" fill=\"#fff\" stroke=\"{INK}\" stroke-width=\"4\"/>",
                    num(c.x - 14.0),
                    num(c.y - 14.0)
                ));
            } else {
                out.push_str(&format!(
                    "<circle cx=\"{}\" cy=\"{}\" r=\"9\" fill=\"#fff\" stroke=\"{INK}\" stroke-width=\"4\"/>",
                    num(c.x),
                    num(c.y)
                ));
            }
            out.push_str(&format!(
                "<text x=\"{}\" y=\"{}\" font-size=\"13\" font-weight=\"700\" fill=\"{INK}\" text-anchor=\"middle\">{}</text>",
                num(c.x),
                num(c.y + 34.0),
                esc(&truncate(&n.label, 24))
            ));
            if !n.tech.is_empty() {
                out.push_str(&svg::text(c.x, c.y + 49.0, 10.5, 400, "#6b675d", "middle", &truncate(&n.tech, 26)));
            }
        }
        out.push_str("</svg>");
        out
    }
}

export_style!(Metro);

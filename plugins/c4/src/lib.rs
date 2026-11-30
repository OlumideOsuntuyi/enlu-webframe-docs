//! C4: the conventions of the C4 model for software architecture. People and systems in
//! blue, external systems in grey, a [Type: technology] line, and dashed boundaries.

use webframe_style::geom::{arrow_head, end_dir, polyline_path};
use webframe_style::svg::{self, num, truncate, wrap};
use webframe_style::{Rect, Scene, SceneNode, Style, StyleMeta, export_style, glyph};

struct C4;

const FONT: &str = "Arial, Helvetica, sans-serif";

impl Style for C4 {
    fn meta(&self) -> StyleMeta {
        StyleMeta {
            description: "C4 model notation: blue containers, grey externals, typed labels.".into(),
            author: "ENLU".into(),
            background: "#ffffff".into(),
            ..StyleMeta::new("enlu.c4", "C4 model")
        }
    }

    fn render(&self, scene: &Scene) -> String {
        let mut out = svg::open(&scene.bounds, "#ffffff", FONT);
        for g in &scene.groups {
            let r = g.rect;
            out.push_str(&format!(
                "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"none\" stroke=\"#444\" stroke-dasharray=\"8 6\"/>{}{}",
                num(r.x), num(r.y), num(r.w), num(r.h),
                svg::text(r.x + 10.0, r.bottom() - 22.0, 12.0, 700, "#444", "start", &g.label),
                svg::text(r.x + 10.0, r.bottom() - 8.0, 10.0, 400, "#666", "start", "[Boundary]")
            ));
        }
        for e in &scene.edges {
            out.push_str(&format!(
                "<path d=\"{}\" fill=\"none\" stroke=\"#707070\" stroke-width=\"1.4\"{}/><polygon points=\"{}\" fill=\"#707070\"/>",
                polyline_path(&e.points),
                if e.kind == "async" { " stroke-dasharray=\"6 4\"" } else { "" },
                arrow_head(e.end, end_dir(&e.points), 9.0)
            ));
            let caption = e.caption();
            if !caption.is_empty() {
                let at = e.caption_at();
                out.push_str(&format!(
                    "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"30\" fill=\"#fff\"/>",
                    num(at.x - 60.0),
                    num(at.y - 13.0),
                    120
                ));
                out.push_str(&svg::text(at.x, at.y, 11.0, 700, "#444", "middle", &truncate(&e.label, 22)));
                if !e.protocol.is_empty() {
                    out.push_str(&svg::text(at.x, at.y + 13.0, 10.0, 400, "#666", "middle", &format!("[{}]", truncate(&e.protocol, 18))));
                }
            }
        }
        for n in &scene.nodes {
            out.push_str(&element(n));
        }
        out.push_str("</svg>");
        out
    }
}

fn element(n: &SceneNode) -> String {
    let external = n.kind == "external";
    let fill = match n.kind.as_str() {
        "person" => "#08427b",
        "external" => "#999999",
        _ => "#1168bd",
    };
    let r = n.rect;
    let mut o = String::new();
    let body = Rect::new(r.x, r.y, r.w, r.h);
    match n.kind.as_str() {
        "database" | "cache" => o.push_str(&format!(
            "<path d=\"M{x0} {y1} A{rx} 7 0 0 1 {x2} {y1} V{y3} A{rx} 7 0 0 1 {x0} {y3} Z\" fill=\"{fill}\" stroke=\"#0b4884\"/>\
             <path d=\"M{x0} {y1} A{rx} 7 0 0 0 {x2} {y1}\" fill=\"none\" stroke=\"#0b4884\"/>",
            x0 = num(body.x), x2 = num(body.right()), y1 = num(body.y + 7.0), y3 = num(body.bottom() - 7.0), rx = num(body.w / 2.0),
        )),
        "person" => o.push_str(&format!(
            "<circle cx=\"{}\" cy=\"{}\" r=\"12\" fill=\"{fill}\"/><rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"18\" fill=\"{fill}\"/>",
            num(body.center().x), num(body.y - 4.0), num(body.x), num(body.y + 6.0), num(body.w), num(body.h - 6.0),
        )),
        _ => o.push_str(&format!(
            "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"6\" fill=\"{fill}\" stroke=\"{}\"/>",
            num(body.x), num(body.y), num(body.w), num(body.h), if external { "#8a8a8a" } else { "#0b4884" },
        )),
    }
    let c = body.center();
    let kind = glyph::kind(&n.kind).name;
    let typed = if n.tech.is_empty() { format!("[{kind}]") } else { format!("[{kind}: {}]", n.tech) };
    o.push_str(&svg::text(c.x, body.y + 24.0, 12.5, 700, "#ffffff", "middle", &truncate(&n.label, 26)));
    o.push_str(&svg::text(c.x, body.y + 38.0, 9.5, 400, "#e8f0fb", "middle", &truncate(&typed, 34)));
    if let Some(line) = wrap(&n.description, 32, 1).first() {
        o.push_str(&svg::text(c.x, body.y + 52.0, 9.5, 400, "#ffffff", "middle", line));
    }
    o
}

export_style!(C4);

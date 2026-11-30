//! Small helpers for writing SVG text.

use crate::Rect;

/// Escapes text for SVG content and attribute values.
pub fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

/// A coordinate with at most one decimal and no trailing `.0`. It formats straight into
/// the surrounding `format!`/`write!`, so drawing thousands of points allocates nothing
/// per number.
pub fn num(v: f64) -> Num {
    Num(v)
}

#[derive(Clone, Copy, Debug)]
pub struct Num(pub f64);

impl std::fmt::Display for Num {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let r = (self.0 * 10.0).round() / 10.0;
        if r == r.trunc() { write!(f, "{}", r as i64) } else { write!(f, "{r:.1}") }
    }
}

/// Rough width of `text` at `size` px in a proportional UI face.
pub fn text_width(text: &str, size: f64) -> f64 {
    text.chars()
        .map(|c| match c {
            'i' | 'l' | 'j' | '.' | ',' | ':' | ';' | '!' | '|' | '\'' => 0.3,
            'f' | 't' | 'r' | ' ' | '(' | ')' | '-' => 0.4,
            'm' | 'w' | 'M' | 'W' => 0.85,
            c if c.is_uppercase() => 0.66,
            _ => 0.56,
        })
        .sum::<f64>()
        * size
}

/// Cuts `text` to `max` characters, ending with an ellipsis.
pub fn truncate(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_string();
    }
    let mut out: String = text.chars().take(max.saturating_sub(1)).collect();
    out.push('…');
    out
}

/// Splits `text` into at most `lines` lines of about `width` characters.
pub fn wrap(text: &str, width: usize, lines: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut cur = String::new();
    for word in text.split_whitespace() {
        if !cur.is_empty() && cur.chars().count() + 1 + word.chars().count() > width {
            out.push(std::mem::take(&mut cur));
        }
        if !cur.is_empty() {
            cur.push(' ');
        }
        cur.push_str(word);
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    if out.len() > lines {
        out.truncate(lines);
        let last = out.pop().unwrap_or_default();
        out.push(truncate(&(last + "…"), width));
    }
    out
}

/// Opens an `<svg>` element sized to `bounds`, with a background rectangle and the kind
/// symbols for [`glyph_use`].
pub fn open(bounds: &Rect, background: &str, font: &str) -> String {
    let b = bounds;
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{x} {y} {w} {h}\" width=\"{w}\" height=\"{h}\" \
         font-family=\"{font}\"><rect x=\"{bx}\" y=\"{by}\" width=\"{bw}\" height=\"{bh}\" fill=\"{bg}\"/><defs>{defs}</defs>",
        x = num(b.x),
        y = num(b.y),
        w = num(b.w),
        h = num(b.h),
        font = esc(font),
        bx = num(b.x - 4000.0),
        by = num(b.y - 4000.0),
        bw = num(b.w + 8000.0),
        bh = num(b.h + 8000.0),
        bg = background,
        defs = glyph_defs(),
    )
}

/// `<text>` with the usual attributes.
pub fn text(x: f64, y: f64, size: f64, weight: u32, fill: &str, anchor: &str, content: &str) -> String {
    format!(
        "<text x=\"{}\" y=\"{}\" font-size=\"{}\" font-weight=\"{weight}\" fill=\"{fill}\" text-anchor=\"{anchor}\">{}</text>",
        num(x),
        num(y),
        num(size),
        esc(content)
    )
}

/// A glyph from [`crate::glyph`] drawn as a stroked icon of `size` px at (`x`, `y`).
pub fn glyph(kind: &str, x: f64, y: f64, size: f64, stroke: &str, width: f64) -> String {
    format!(
        "<path d=\"{}\" transform=\"translate({} {}) scale({})\" fill=\"none\" stroke=\"{stroke}\" \
         stroke-width=\"{}\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>",
        crate::glyph::path(kind),
        num(x),
        num(y),
        size / 24.0,
        num(width * 24.0 / size),
    )
}

/// One `<symbol>` per component kind, for [`glyph_use`]. Put it inside `<defs>` once.
pub fn glyph_defs() -> String {
    let mut out = String::new();
    for k in crate::glyph::KINDS {
        out.push_str(&format!("<symbol id=\"wf-g-{}\" viewBox=\"0 0 24 24\"><path d=\"{}\"/></symbol>", k.id, crate::glyph::path(k.id)));
    }
    out
}

/// Like [`glyph`], but reuses the symbol from [`glyph_defs`]: far smaller SVG for big
/// diagrams. Stroke colour and width come from the `<use>`.
pub fn glyph_use(kind: &str, x: f64, y: f64, size: f64, stroke: &str, width: f64) -> String {
    let id = if crate::glyph::is_kind(kind) { kind } else { "service" };
    format!(
        "<use href=\"#wf-g-{id}\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"none\" stroke=\"{stroke}\" stroke-width=\"{}\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>",
        num(x),
        num(y),
        num(size),
        num(size),
        num(width * 24.0 / size)
    )
}

/// A small SVG that shows an error instead of a diagram.
pub fn error_svg(message: &str) -> String {
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 480 80\" width=\"480\" height=\"80\">\
         <rect width=\"480\" height=\"80\" fill=\"#17171b\"/>\
         <text x=\"16\" y=\"44\" font-size=\"13\" fill=\"#ff5a5f\" font-family=\"monospace\">{}</text></svg>",
        esc(&truncate(message, 64))
    )
}

# Writing a style plugin

A style plugin adds a new look to Webframe. It is a small Rust crate compiled to WebAssembly:
it receives the laid-out diagram (a *scene*) and returns an SVG drawing. The built-in styles
are written the same way, against the same crate, so a plugin can do anything they do.

## Make one

1. Copy the Terminal example (`plugins/terminal` in the
   [public docs repository](https://github.com/OlumideOsuntuyi/enlu-webframe-docs)) into a
   new GitHub repository.
2. In `manifest.json` set your `id` (reverse-DNS, like `acme.terminal`), `name` and
   `description`. Use the same `id` in `meta()` in `src/lib.rs`.
3. Change `render()` in `src/lib.rs`.
4. Push to `main`. The included workflow builds `plugin.wasm` and publishes it with the
   manifest to the repository's `dist` branch.
5. In Webframe: **Styles → Add from GitHub**, type `owner/repository`.

Try it locally before pushing: `cargo build --release --target wasm32-unknown-unknown`,
then **Styles → Add from GitHub → Load a .wasm file** and pick the file from
`target/wasm32-unknown-unknown/release/`.

## The style

```rust
use webframe_style::*;

struct Terminal;

impl Style for Terminal {
    fn meta(&self) -> StyleMeta {
        StyleMeta { background: "#060b07".into(), ..StyleMeta::new("acme.terminal", "Terminal") }
    }

    fn render(&self, scene: &Scene) -> String {
        let mut out = svg::open(&scene.bounds, "#060b07", "monospace");
        // draw scene.groups, scene.edges, scene.nodes …
        out.push_str("</svg>");
        out
    }
}

export_style!(Terminal);
```

`StyleMeta` also sets the layout your style looks best with (`layered`, `force`, `radial`,
`grid`), the node shape the engine sizes for (`Card`, or `Dot` for small round markers with
the label underneath) and an optional `background_light` for styles that follow the app's
light theme (`scene.theme` is then `"light"`).

## The scene

All coordinates are pixels. Everything is already placed and routed.

| Field | What it holds |
|---|---|
| `bounds` | The area to draw, padded. Draw the background beyond it; the viewBox should match it (or be larger, for title blocks and the like) |
| `nodes[]` | `id`, `label`, `kind`, `tech`, `owner`, `status`, `description`, `tags`, `group`, `rect`, `rank` (flow layer), `degree` (connection count) |
| `edges[]` | `from`, `to`, `label`, `kind` (`sync`, `async`, `dependency`, `duplex`), `protocol`, `points` (an orthogonal route), `start`/`end` anchors and their sides |
| `groups[]` | `id`, `label`, `rect`, `depth`, `parent`; outermost first |
| `title`, `theme`, `direction`, `ranks` | Document facts |

The crate has helpers: `geom` (rounded and curved paths, arrow heads, midpoints, convex
hulls, seeded randomness for hand-drawn jitter), `svg` (escaping, text, wrapping) and
`glyph` (the 24 px stroke icon for every kind).

## What a plugin can and cannot do

The module is instantiated with **no imports**: it cannot reach the network, files, the page
or the clock. Webframe refuses modules that ask for imports, runs plugins in a separate
worker and stops one that takes longer than 5 seconds. The SVG it returns is cleaned before
it is shown: scripts, `<style>`, `<foreignObject>`, images, event handlers and links that
leave the drawing are removed. Use presentation attributes and SMIL (`<animate>`,
`<animateMotion>`) for animation.

## The ABI

For people writing plugins in another language that compiles to WebAssembly. All strings
are UTF-8. A result is returned as a `u64`: `(pointer << 32) | length`.

| Export | Signature | Does |
|---|---|---|
| `memory` | memory | The module's memory |
| `wf_alloc` | `(len: u32) -> ptr` | Allocates a buffer for the host to write into |
| `wf_free` | `(ptr, len: u32)` | Frees a buffer from `wf_alloc` or a result |
| `wf_api_version` | `() -> u32` | Must return `1` |
| `wf_meta` | `() -> u64` | The `StyleMeta` as JSON |
| `wf_render` | `(ptr, len: u32) -> u64` | Takes the scene JSON (and frees it), returns SVG text |

## manifest.json

```json
{
  "id": "acme.terminal",
  "name": "Terminal",
  "version": "0.1.0",
  "description": "Green phosphor on black.",
  "author": "ACME",
  "apiVersion": 1,
  "wasm": "plugin.wasm"
}
```

Webframe reads it from `https://raw.githubusercontent.com/<owner>/<repo>/<ref>/manifest.json`,
trying the `dist` branch, then `main` (or the ref given as `owner/repo@ref`).

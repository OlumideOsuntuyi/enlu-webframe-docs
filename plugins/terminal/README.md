# Webframe style plugin template

A starting point for a new [enlu Webframe](https://github.com/OlumideOsuntuyi/enlu-webframe-docs)
style. It contains a complete example, **Terminal** (green phosphor on black).

1. Create a repository from this template.
2. Set your `id`, `name` and `description` in `manifest.json`, and the same `id` in
   `meta()` in `src/lib.rs`.
3. Change `render()` in `src/lib.rs`. It gets the laid-out diagram and returns SVG.
4. Push to `main`. The workflow in `.github/workflows/build.yml` builds `plugin.wasm` and
   publishes it with `manifest.json` to the `dist` branch.
5. In Webframe, open **Styles → Add from GitHub** and enter `your-name/your-repository`.

Build and try it locally:

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown
```

Then in Webframe: **Styles → Add from GitHub → Load a .wasm file**, and pick the file in
`target/wasm32-unknown-unknown/release/`.

The scene, the helpers and the sandbox rules are described in
[Writing a style plugin](https://github.com/OlumideOsuntuyi/enlu-webframe-docs/blob/main/docs/plugins.md).

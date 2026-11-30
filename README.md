# enlu Webframe: docs, SDK and plugins

enlu Webframe is a system architecture planner by ENLU. Teams draw components, connections
and boundaries, write them as text, review them with comments, edit together live, present
them as Markdown slides, and export them for docs, slides and git. It runs on the web,
Windows, macOS, Linux and Android, and works offline.

This repository is public. It holds the documentation, the style SDK and example style
plugins. The application itself is closed source.

| Read | |
|---|---|
| [Getting started](docs/index.md) | What Webframe does and where it runs |
| [The text format](docs/text-format.md) | Diagrams as code (`.wf`) |
| [Slides](docs/slides.md) | Markdown presentations with a live diagram |
| [Working together](docs/collaboration.md) | Live sessions, comments, files and links; self-hosting the session server |
| [Writing a style plugin](docs/plugins.md) | The SDK, the scene, the sandbox and publishing |
| [llms.txt](llms.txt) | Everything an AI assistant needs to write Webframe diagrams |

## Style plugins in this repository

| Plugin | Install in Webframe (Styles → Add from GitHub) |
|---|---|
| [Terminal](plugins/terminal): green phosphor on black | `OlumideOsuntuyi/enlu-webframe-docs@dist-terminal` |
| [Metro](plugins/metro): the system as a subway map | `OlumideOsuntuyi/enlu-webframe-docs@dist-metro` |
| [C4 model](plugins/c4): C4 notation | `OlumideOsuntuyi/enlu-webframe-docs@dist-c4` |

Each push to `main` builds every plugin and publishes it to its `dist-<name>` branch.

## Make your own

Copy `plugins/terminal` into a new repository, change `manifest.json` and `src/lib.rs`, and
push. Its `Cargo.toml` already depends on this repository's SDK
(`webframe-style = { git = "https://github.com/OlumideOsuntuyi/enlu-webframe-docs" }`).
See [Writing a style plugin](docs/plugins.md).

Webframe also accepts `owner/repo` (reads the `dist` branch, then `main`) and
`owner/repo@branch`.

## Licence

The SDK and plugins in this repository are Apache-2.0. Webframe is © ENLU.

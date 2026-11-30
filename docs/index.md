# enlu Webframe

Plan and draw system architecture with your team.

- **Draw** components, connections and boundaries on a canvas, or **write** them as text
  (`api -> db: reads`). Both stay in sync.
- **Describe** each part: kind, technology, owner, status (planned, building, live,
  deprecated), tags, notes and links.
- **Arrange** automatically: layered, force, radial or grid.
- **Style** it seven ways (ENLU, Flowchart, Blueprint, Sci-fi HUD, Spider web, Neural
  network, Sketch) and add more with [plugins](plugins.md).
- **Review** with comments and with checks that catch request cycles, shared databases,
  clients reaching into storage and more.
- **Work together** live, with cursors and presence, or through files and links. See
  [Working together](collaboration.md).
- **Present** with Markdown [slides](slides.md) framed on the live diagram.
- **Export** SVG, PNG, Markdown, HTML, a presentation, Mermaid, D2, PlantUML and Graphviz.
  Pictures exported from Webframe open again as diagrams.
- **Ask an AI** to draw a system: give it [llms.txt](llms.txt) (also under Help → Guide for
  AI assistants) and paste its answer into the text panel.

## Where it runs

| Platform | |
|---|---|
| Web | Any modern browser; install it as an app from Chrome or Edge |
| Windows, macOS, Linux | Desktop app with native open and save, about 4 MB |
| Android | App for 64-bit ARM phones and tablets |
| Command line | `webframe` renders, exports, checks and formats diagrams in scripts and CI |

Diagrams never leave your device unless you share them. Nothing is uploaded for share links:
the diagram travels inside the link.

## Guides

- [The text format](text-format.md)
- [Slides](slides.md)
- [Working together](collaboration.md)
- [Writing a style plugin](plugins.md)

# Presenting: Markdown slides with a live diagram

A Webframe deck is Markdown that lives inside the diagram. Each slide can show the
architecture framed on the components it talks about, in any style, so the deck never goes
stale: change the diagram and every slide follows.

Open the text panel (`` Ctrl ` ``), choose **Slides .md**, and write. Press **F5** (or the
play button in the title bar) to present: arrows or a click to move, `N` for speaker notes,
`Esc` to stop.

```text
# Shop platform
How an order moves through the system.

@diagram

---
## Taking the order
@diagram user, web, gateway, orders
- The gateway checks the session
- Orders owns the order from here

Note: mention the rate limits.

---
## Payments, in detail
@diagram payments, psp style=blueprint

---
## A sketch for discussion
```wf
orders ~> bus: OrderPlaced
bus ~> fraud: score it
fraud -> payments
```
```

| Write | Get |
|---|---|
| `---` on its own line | A new slide |
| `@diagram` | The whole diagram |
| `@diagram a, b, group` | The diagram framed on those components or groups, the rest dimmed |
| `style=scifi` after `@diagram` | That slide in another style |
| A ```` ```wf ```` block | A small diagram drawn from the text on that slide |
| `Note:` | Speaker notes from there to the end of the slide |

Markdown: headings, paragraphs, lists, quotes, code blocks, **bold**, *italic*, `code` and
links. A slide with text and a diagram puts them side by side; a diagram alone fills the
slide.

**Slide for selection** in the Slides tab adds a slide framed on what is selected.
**Export → Presentation** saves the deck as one HTML page that runs in any browser, and
`webframe export shop.webframe --format deck -o shop.html` does the same from the command line.

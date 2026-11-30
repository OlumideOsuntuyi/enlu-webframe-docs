# Working together

Webframe has three ways for a team to work on one architecture.

## Live sessions

Everyone in a session edits the same diagram at once: changes, comments and selections
appear for everyone as they happen, with each person's cursor and name.

1. Open **Share → Work together live**.
2. Enter your team's session server (or, in the desktop app, press **Host on this network**).
3. Press **Start live session** and send the link. Whoever opens it joins.

How it stays consistent: each change is sent as a small operation on one field of one item
(a component's label, a connection's protocol, a comment). The server applies operations in
the order they arrive, so the last change to a field wins and every copy ends up the same.
Two people editing different things never overwrite each other. Undo reverts only your own
changes. If the connection drops, you keep working; your changes are sent when it returns.

### The session server

`webframe-server` is one small program. It keeps rooms in memory (or on disk with `--data`)
and can serve the web app itself, so a team can self-host everything from one binary:

```sh
webframe-server --port 8080 --data ./rooms --web ./web
```

Then open `http://<server>:8080`; the share dialog fills in its own session address.

With Docker (the `Dockerfile` at the root of the Webframe source):

```sh
docker build -t webframe .
docker run -p 8080:8080 -v webframe-rooms:/data webframe
```

For use over the internet, put it behind HTTPS (any reverse proxy) so the address is
`wss://…`. A web app hosted elsewhere (for example on Vercel) can point at it by setting
`<meta name="webframe-collab-url" content="wss://your-server/ws">` in `web/index.html`.

**Access.** A room id is the key: anyone with the link can join. The app makes 16-character
random ids. Run the server on a private network or behind your own sign-in proxy if the
diagrams are confidential.

## Comments

Select a component, connection or group and press **M** (or **Comment** in the inspector).
Threads have replies and can be resolved. They are part of the document, so they travel in
files, share links and live sessions, and open comments are listed in the Markdown export.
A speech bubble on the canvas marks items with open threads.

## Files and links

- **Share link**: the whole diagram in the link; nothing is uploaded. Each person gets their
  own copy.
- **Files**: `.webframe` (everything) and `.wf` (text) diff cleanly in git, so the
  architecture can be reviewed in pull requests next to the code.
- **Pictures that open again**: PNG, SVG and HTML exported from Webframe carry the diagram.
  Drop one onto Webframe to edit it.
- **Send…**: where the system supports it (phones, Windows, macOS), the share dialog sends
  the file or picture through the system share sheet.

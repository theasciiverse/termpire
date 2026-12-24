# Changes from upstream

This is the Asciiverse packaging of
[Termpire](https://github.com/KakiGit/Termpire) by Kaki, a survivor game in
Rust on the Termforge engine (MIT, `LICENSE`). Upstream is the `upstream`
remote and has no tags; this build is `main` at fbd8089 (December 20, 2026).
The `asciiverse` branch carries the changes below, so that updates merge
easily. Rules, enemies, gear and texts are upstream's.

## Code

- **Text cells by default** (`src/main.rs`): the engine picks the GPU and
  Kitty graphics by itself where it finds them. Here the game starts with half
  blocks from the CPU, the same in every terminal, over ssh and in tmux. The
  engine's own variables (`TERMFORGE_GPU`, `TERMFORGE_RESOLUTION`,
  `TERMFORGE_GRAPHICS`) still choose the others.
- **State folder** (`src/store.rs`): the save is in `$XDG_STATE_HOME/termpire`
  (default `~/.local/state/termpire`; Windows `%LOCALAPPDATA%\termpire`)
  instead of the data folder. A save in the old place moves over once.
  `--save` and `TERMPIRE_SAVE` work as before.
- **Session log** (`src/log.rs`, new): `LOG_LEVEL=info termpire
  2>termpire.log` has the game's messages and the runs; `debug` adds keys.
- **Frame cap** (`src/app.rs`): `TERMPIRE_FPS=20` sends fewer frames, for slow
  connections and for recordings.

## Packaging

- Upstream's workflows are removed on this branch (its release workflow starts
  on tags like ours).
- `.github/workflows/asciiverse-release.yml` (new): av archives for Linux
  (static), macOS and Windows, on x86-64 and ARM64, plus SHA256SUMS, on a
  `*-av.*` tag.
- `.github/workflows/asciiverse-smoke.yml`, `asciiverse/smoke-local.py` (new):
  hub's smoke test against this repo's own release, for the time before the
  title is in the public catalog.
- `asciiverse/record-preview.sh`, `asciiverse/drive.py`,
  `asciiverse/castthin.py` (new): the catalog preview.
- `asciiverse/termpire.toml`, `.md`, `.cast` (new): the catalog manifest, store
  page and preview.
- `README.md`: the save's place and the defaults above.
- `CLAUDE.md`, `PATCHES.md`, `UPSTREAM.md` (new): notes.

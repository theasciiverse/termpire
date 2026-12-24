# Termpire (Asciiverse packaging)

Kaki's survivor game (Rust, Termforge, MIT), packaged for
the Asciiverse catalog (id `termpire`, kind `game`, genre `action`). Not
our code: keep our changes small and separate, and list every one in
PATCHES.md.

- `upstream` is github.com/KakiGit/Termpire (branch `main`, no tags); ours is
  branch `asciiverse`, `origin` github.com/theasciiverse/termpire.
- Build: `cargo build --release --locked`; test:
  `cargo test --locked`.
- Release: tag `v<version>+<date of upstream's last commit>-av.<n>`, push it.
- State is in `$XDG_STATE_HOME/termpire`. Scripted runs set a scratch
  `HOME` and `XDG_STATE_HOME` in the same command.
- Preview: `asciiverse/record-preview.sh target/release/termpire`.
- Catalog drafts: `asciiverse/termpire.toml` and `.md`, copied to hub.

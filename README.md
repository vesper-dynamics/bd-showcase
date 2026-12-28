# bd-showcase

<img align="right" src="assets/repo-mark.svg" alt="Baby Dragon Showcase repository mark: component gallery with a highlighted sample" width="96" height="96">

Explore ten pages built from public Rust APIs. All samples are synthetic. The editor and monitor run without Weft, process access, a model or a daemon. Changes live only in memory.

[Build & run](#run-the-gallery) · [Checks](scripts/check) · [Development checkpoint](HANDOFF.md) · [Baby Dragon](https://github.com/vesper-dynamics/baby-dragon)

## Run the gallery

Use Rust 1.100.1 on Linux. Keep `bd-cli`, `bd-editor`, `bd-search`, `bd-terminal`, `bd-theme` and `bd-ui` as siblings.

```sh
cargo build --release --locked
./target/release/bdshowcase run --page Spinners
./target/release/bdshowcase run --page Editor
./target/release/bdshowcase run --page Monitor
./target/release/bdshowcase run --page Controls --design ../bd-theme/examples/dusk.toml
./target/release/bdshowcase preview --page Monitor --width 120 --height 32
./target/release/bdshowcase bench --format json
```

Interactive mode takes stdin and stderr. Preview and bench write to stdout. Press 1–9 or 0, click a tab or use the arrow keys outside input modes. On Controls, 0 resets the controls and Tab opens Spinners. F1 or `?` opens help, `c` shows sample code and Esc closes a dialog. Use `t` for themes, `b` for borders, `r` to reload a design, Ctrl+Z to suspend and `q` to exit from browse mode. Exit an active input or overlay first.

## 0 · Spinners

Compare Dots, Dots9, Dots10, Arc, CircleQuarters, GrowVertical, GrowHorizontal and ASCII. The scanner sweeps a red light across the bottom track in the default theme. Space pauses or resumes the page. Use `preview --page Spinners` for a single frame.

A design file with `reduced_motion = true` keeps the markers and light still. With `ascii = true`, each loop uses the same four strokes and the scanner uses a text trail. The [widget guide](https://github.com/vesper-dynamics/bd-ui/blob/main/docs/framework.md#activity-and-progress) explains how to use these indicators in an application.

## 8 · Editor

One million lines are shared between A and B. The first pane starts at line 1 and the second near the end. Enter starts editing. Ctrl+T inserts a tab. Type or paste, then press Esc to return to view mode. All input is disposable.

| Gesture | Behaviour |
| --- | --- |
| Tab, click | Switch panes |
| Drag divider, wheel | Resize or scroll the pane under the pointer |
| Shift and arrows, drag text | Select graphemes |
| Home, End, Ctrl+Home, Ctrl+End | Line or document boundary |
| Ctrl+A, Ctrl+W | Select all or toggle wrapping in the active pane |
| Ctrl+F, Enter, Ctrl+N | Enter a literal query, find, find next |
| Ctrl+U, Ctrl+Y | Undo or redo one global transaction |
| Ctrl+P twice | Stage a synthetic assistant insertion, then review it |

Try staging in B, inserting a line in A and returning to review with Ctrl+P. A disjoint edit moves the target. An overlapping edit blocks acceptance. Press `y` to accept, `n` to discard or Esc to defer. A pasted `y` has no authority. Both views follow the same accepted revision. The host orders reviewed edits. Weft's replicated command path remains separate.

## 7 · Monitor

Use Tab and Shift+Tab to cycle focus. Navigate processes with arrows, PgUp, PgDn, Home, End or the wheel. Press `/` to filter, Enter to keep a valid expression or Esc to restore the previous query and row. `s` switches sort columns, `d` reverses direction and Shift-click adds a tie breaker. A nonempty search ranks relevance before sort order. Space pauses sampling. CPU, memory, disk, network and process snapshots use independent deadlines.

## Other pages

1. **Overview** shows a synthetic chart. Space pauses motion.
2. **Layout** supports dragging or − and + to resize.
3. **Forms** uses Enter to edit, Ctrl+U to clear and Space to toggle preview.
4. **Table** provides one million lazy rows. End jumps to the last row.
5. **Themes** previews semantic roles.
6. **Events** displays input classes without recording key or paste content.

**9 · Controls.** Enter opens a searchable command palette. Use + and − for intensity, Space to show or hide the animated activity row and 0 to reset. Wider layouts also show a diff and bounded log.

Try `NO_COLOR=1` for monochrome. A failed custom reload leaves the previous snapshot active. The gallery asks for 42 × 12 cells at minimum. Preview accepts 1–4096 per dimension with a combined 262,144-cell limit. Oversized interactive terminals fall back to a bounded viewport.

Read [application architecture](docs/architecture.md) for workload and measurement boundaries. Run `./scripts/check` for Rust, headless and PTY checks.

On **Monitor**, press `p` to filter commands while synthetic data continues to update. Use arrows and Enter to choose or Esc to return. The Editor page uses shared views. Run `cargo test --locked independent_million_line_peers` for disconnected editing and selective undo.

The built-in theme choices follow `bd_theme::Theme::NAMES` plus the original paper design. Use `--theme ocean` (or `--theme arctic` for a light palette) to preview.

## Native GUI reference

Run `./scripts/gui` to launch the sibling bd-gui native reference gallery.
The terminal Controls menu and native Interaction page use the same
renderer-neutral typed action registry. Both examples operate on synthetic
data; the million-row virtual table does not read local files.

## Desktop entries and packaging

Both reference galleries can have real application-menu entries. The
terminal entry launches `bdshowcase run` through the configured terminal;
the separate native entry matches the GUI example's
`org.babydragon.gallery` app ID and launches that binary directly.

```sh
cargo build --release --locked
(cd ../bd-gui && cargo build --release --locked --features document --example gallery)
./scripts/install-desktop /tmp/bd-showcase-package release both
# Optional, only when desired:
# ./scripts/install-desktop "$HOME/.local" release both
```

Use the final argument `tui`, `gui` or `both` to stage only the matching
prebuilt binaries and entries. The native executable is copied from the
sibling example as `bin/bdshowcase-gui`. If that example was built with
a different custom Cargo target directory, specify `BD_GUI_TARGET_DIR`.
Both entries require their corresponding executable on PATH, and the
prefix's share directory in the desktop's XDG data roots.

Both entries use the same interim original repository mark as a scalable
XDG icon, with separate desktop IDs. This is not Concept B artwork.
When approved artwork is supplied, replace each scalable mark or remove
it and supply PNG sizes in `assets/icons/hicolor/<size>/apps/<desktop-id>.png`
using `org.babydragon.showcase` or `org.babydragon.gallery`. The desktop IDs
and Icon names stay unchanged.

# How a page reaches the terminal

`main.rs` uses bd-cli before acquiring a screen. Only `run` installs the Linux single-thread signal guard. It drops the screen before suspension and creates a fresh lease after continuation. `app.rs` implements the optional bd-ui application contract. The session coalesces timed changes and input before the next presentation. Screen output goes to stderr. Preview and benchmark results go to stdout.

## Workloads

- [Monitor](../src/dashboard.rs) schedules CPU every 250 ms, network every 500 ms, memory and processes every second and disk every two seconds. Five bounded histories feed four cached panels. The [view](../src/dashboard/view.rs) changes from four columns to two rows when there is room. Sorting and refresh preserve the synthetic process ID. A real host must handle identifier reuse.
- [Editor](../src/editor.rs) streams one million logical lines into a shared document on first use. Each pane has its own selection and anchor. [Input](../src/editor/input.rs) handles grapheme motion, paste and pointer capture. The [view](../src/editor/view.rs) decorates visible lines and displays an explicit assistant review. No files or model calls are involved.
- [Controls](../src/laboratory.rs) maps shortcut labels and palette choices to the same typed actions. A malformed filter cannot dispatch the previous command.
- [Spinners](../src/spinners.rs) and the Controls activity row each track visible time on the existing event loop. The gallery advances the dots, arc and scanner every 80 ms and the other loops every 160 ms. The clocks skip missed frames and stop requesting redraws on focus loss, under a dialog, below the minimum size or with reduced motion. Pausing the gallery leaves Controls independent.

## Measurement

`bench --format json` preserves the original 240-frame, six-page layout and encoding workload at 120 × 32. Each additional workload warms a reusable surface, checks an identical redraw and times 240 updates. The monitor alternates Down and Up with simulated 250 ms clock steps. The editor alternates insertion of 猫 and backspace. Both include handling, paint, cell comparison and row encoding. The first frame is timed separately, including initial document generation for Editor. Percentiles use nearest ranks.

No terminal device, key decoding, process startup or CPU affinity is included. Encoded bytes exclude terminal framing. Use the [PTY driver](../scripts/tui-test.py) to verify real input sequences and terminal cleanup separately. A PTY cannot establish physical rendering speed or screen reader compatibility.

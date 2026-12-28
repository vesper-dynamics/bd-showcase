# Animated gallery · 0.5.0-dev

Run `cargo run --release --locked -- run --page Spinners`. Press Space to pause or resume. From Controls press Tab because 0 still resets the controls. The two pages keep independent clocks. See [timing](docs/architecture.md#workloads).

`./scripts/check` and the release PTY driver passed. All names fit at 42 × 12. A separate 80 × 24 release PTY probe observed the default red light and no terminal writes during 360 ms samples while paused or unfocused. Focus handling requires terminal reports. No physical Kwi window or screen reader was tested.

# bd-showcase checkpoint · 2026-12-17

## Local verification

Press p on Monitor for a command palette over continuing samples. scripts/check passed including resize, focus and independent million-line replica tests. In one 240-frame release run at 120×32, monitor p95 was 0.194 ms, commands over monitor 0.244 ms and shared editor 0.145 ms. Respective encoded row counts were 4,722, 3,281 and 481. Idle draws encoded zero rows. This measures decoded input to prepared rows, excluding terminal writes.

The benchmark now reports the overlay workload separately as Monitor commands. To reproduce, run cargo run --release --locked -- bench --format json.

## Original acceptance criteria

Use public APIs from [bd-ui](../bd-ui/HANDOFF.md) and [bd-editor](../bd-editor/HANDOFF.md). Keep examples synthetic and the framework mechanics in their owning crates.

- Exercise a palette over the updating monitor. Check modal input isolation, resize and dismissal back to current data and prior focus. Compare frame preparation and output with the previous workload.
- Keep the shared million-line split view. Add a reproducible independent-peer demonstration or integration test with disconnected edits, merge, selective undo and stable view positions. Distinguish the shared views from replica evidence.

Run `./scripts/check` and inspect the preview below. Report the workload and measurement boundary. Keep this a focused consumer check, with no new application or live telemetry.

## Prior checkpoint

Add the shared million-line editor, multi-rate monitor and command palette. Exercise synthetic review and modal capture in a PTY. See [the measurement procedure](docs/architecture.md).

The executable is `bdshowcase`. Run `./scripts/check`, then `cargo run --release --locked -- preview --page Layout`. See [architecture](docs/architecture.md) for page ownership. Use `--design ../bd-theme/examples/dusk.toml` with `run` to check reload.

The development build passed virtual resize, field routing, modal navigation and Linux PTY checks. The PTY driver also verifies that split OSC and complete DCS payloads never invoke gallery shortcuts. Physical terminals, multiplexers and screen reader behavior need independent review. Keep examples and fixtures synthetic.

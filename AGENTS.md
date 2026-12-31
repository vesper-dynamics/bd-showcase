# Working on bd-showcase

Demonstrate the shared terminal surfaces as an ordinary consumer.

Follow the [shared rules](../baby-dragon/AGENTS.md). [HANDOFF.md](HANDOFF.md) says what is true now.

**Start in** [docs/architecture.md](docs/architecture.md).

**Rules here**

- Consume published surfaces only. UI primitives belong in bd-ui.
- Use synthetic samples, redact keystrokes and paste, and never sample the host or call models.
- Keep presentation independent of event handling.
- Inspect at least one preview after a change.

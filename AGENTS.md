# Working on bd-showcase

Check the branch, working state and HANDOFF.md first. Keep this application a consumer of published surfaces. UI primitives belong in bd-ui. Use only synthetic samples, redact keystrokes and paste, never sample the host or call models. Keep presentation independent of event handling. Format with Rustfmt, document public APIs and begin modules with an ownership comment. Run `./scripts/check` and inspect at least one preview. Review staged changes before local commits and include `Agent:` and `Requested-by:` trailers.

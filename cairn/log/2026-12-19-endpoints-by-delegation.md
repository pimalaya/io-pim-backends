---
cairn: log
change: endpoints-by-delegation
landed: 2026-12-19
---

# Endpoints by delegation

The crate is new, made by io-pim's endpoints-by-delegation change: `Backend`, the seven bindings as io-pim endpoints behind their features, delegated through io-pim's `pim_backend!` (a compiled-out variant aliased to `PimNone`), and `BackendKind`. Commits 01f039c and 233a7f7, local, not pushed or published.

Gate: clippy with every feature alone and every feature left out once; the three Stalwart tests of tests/stalwart.rs (a send with copy and a list sharing one IMAP session with the secret command run once, a pool on four threads, a pool on tokio tasks).

Capabilities moved: backends new ("One variant per binding, behind its feature", "Every capability delegated", "The kind of a backend").

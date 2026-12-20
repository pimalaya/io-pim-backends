---
cairn: log
change: the-store-on-io-free
landed: 2026-12-20
---

# The pimdir backend

`Backend::Pimdir(PimEndpoint<PimdirPimConfig>)` and `BackendKind::Pimdir` (`pimdir`), behind the feature `pimdir`, which takes io-pimdir with `client` and `pim`. The feature is not on by default: io-pimdir's client needs std, and the default build is `no_std`. The backend blocks inside its futures, said in the crate's documentation. Before it, the search hit moved into the bindings (io-pim's search-evaluated-in-the-binding): the Stalwart tests lost their `search` host module, which answered `PimSearchMatch`. The change and its night plan are io-pimdir's cairn, changes/the-store-on-io-free.

Commits: 3e1ac5e, 0b06c6e. Local, unsigned, path patches, not pushed.

Gate: clippy with each backend alone and all but one (17 sets); Himalaya's tests and parities at baseline on top.

Capabilities moved: backends ("One variant per binding, behind its feature" rewritten for `Pimdir` and its default; "The pimdir backend blocks" added).

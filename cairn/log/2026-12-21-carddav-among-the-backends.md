---
cairn: log
change: carddav-among-the-backends
landed: 2026-12-21
---

# CardDAV among the backends

`Backend::Carddav` holds io-webdav's `CarddavPimConfig` behind the feature `carddav`, off by default, and delegates the contact capabilities alone. `BackendKind` gains `Carddav`, after `Msgraph`.

- Spec: backends.md, the variant list, the CardDAV requirement and the kind's lists.
- Gate: `carddav` alone, with IMAP, and with every backend that needs no io-pimdir; the last set compiles for thumbv7em-none-eabi and wasm32v1-none.

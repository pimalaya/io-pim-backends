---
cairn: log
change: sieve-among-the-backends
landed: 2026-12-20
---

# ManageSieve among the backends

`Backend::Sieve` holds io-managesieve's `ManagesievePimConfig` behind the default feature `sieve`, declaring no capability. `BackendKind` gains `Sieve`, `ALL`, `COMPILED` and `FromStr` (`BackendKindParseError`), its variants ordered as Himalaya lists them (`imap`, `jmap`, `gmail`, `msgraph`, `maildir`, `mbox`, `pimdir`, `smtp`, `sieve`). A build turning no binding on holds no `Backend`, only `BackendKind`, so an application compiled without any binding still names kinds.

- Spec: backends.md, the variant list, the ManageSieve requirement and the kind's lists and parsing.
- Gate: the default build compiles for thumbv7em-none-eabi and wasm32v1-none.

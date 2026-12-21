---
cairn: change
id: carddav-among-the-backends
status: landed
created: 2026-12-21
---

# CardDAV among the backends

## Why

Cardamum moves onto `PimBackends<Backend>` (its cairn, changes/on-endpoints), and io-webdav now binds CardDAV to io-pim.

## What

A feature `carddav`, `Backend::Carddav` delegating the contact capabilities, and `BackendKind::Carddav`, `carddav`, listed after the other remote stores. The feature is off by default: the default features are those of a mail application, which would compile a backend it cannot use.

A new kind breaks a match on `BackendKind` with no wildcard, and shows in a list built from `BackendKind::ALL`: Himalaya does both.

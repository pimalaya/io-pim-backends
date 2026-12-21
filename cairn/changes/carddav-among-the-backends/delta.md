---
cairn: delta
change: carddav-among-the-backends
---

# Delta

## ADDED Requirements

### Requirement: The CardDAV backend serves contacts alone

`Backend::Carddav` SHALL hold a `PimEndpoint<CarddavPimConfig>` (io-webdav's `pim::carddav`), its variant delegating the contact capabilities alone. It needs a random source of its host beside the network, to name the cards it adds.

#### Scenario: Mail beside contacts
- GIVEN backends CardDAV then IMAP
- WHEN envelopes are listed
- THEN IMAP serves the list and no CardDAV session opens

## MODIFIED Requirements

- **One variant per binding, behind its feature**: `Carddav` joins the variants, and `carddav` joins `pimdir` among the features off by default.
- **The kind of a backend**: `carddav` follows `msgraph`.

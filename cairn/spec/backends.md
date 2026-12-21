---
cairn: spec
capability: backends
status: current
---

# Backends

The family's bindings as one enum of io-pim endpoints.

### Requirement: One variant per binding, behind its feature

`Backend` SHALL hold one variant per binding (`Imap`, `Jmap`, `Gmail`, `Msgraph`, `Gpeople`, `Gcal`, `Caldav`, `Carddav`, `Vdir`, `Maildir`, `Mbox`, `Pimdir`, `Smtp`, `Sieve`), each an io-pim `PimEndpoint` of the binding's configuration, compiled with the feature of the binding's name. Every feature but `pimdir`, `gpeople`, `gcal`, `caldav`, `carddav` and `vdir` SHALL be on by default: the default build stays `no_std` and serves mail, where `pimdir` needs std and `carddav` serves contacts alone. A build leaving a binding out SHALL still compile, its variant gone; a build turning no binding on SHALL hold no `Backend`, only `BackendKind`.

#### Scenario: A build with IMAP alone
- GIVEN the crate built with `--no-default-features --features imap`
- WHEN an application declares `Backend::Imap`
- THEN it builds and depends on no other binding

### Requirement: The ManageSieve backend serves nothing

`Backend::Sieve` SHALL hold a `PimEndpoint<ManagesievePimConfig>` (io-managesieve's `pim`), whose session opens, keeps alive (NOOP) and closes (LOGOUT) as the other network backends' do, and which declares no capability: a router never picks it, and an application lends its session to its ManageSieve commands (`PimEndpoint::session_mut`).

#### Scenario: An account with IMAP and ManageSieve
- GIVEN backends IMAP then ManageSieve
- WHEN envelopes are listed
- THEN IMAP serves the list and no ManageSieve session opens

### Requirement: The backends without mail serve their own domains alone

`Backend::Carddav` SHALL hold a `PimEndpoint<CarddavPimConfig>` (io-webdav's `pim::carddav`), its variant delegating the contact capabilities alone. It needs a random source of its host beside the network, to name the cards it adds. `Backend::Caldav` SHALL hold a `PimEndpoint<CaldavPimConfig>` (io-webdav's `pim::caldav`) and delegate the calendar capabilities alone, asking its host the same. `Backend::Gpeople` SHALL hold a `PimEndpoint<GpeoplePimConfig>` (io-gpeople's `pim`) and delegate the contact capabilities alone. `Backend::Vdir` SHALL hold a `PimEndpoint<VdirPimConfig>` (io-vdir's `pim`) and delegate the contact and calendar capabilities, asking its host a filesystem and a random source. `Backend::Gcal` SHALL hold a `PimEndpoint<GcalPimConfig>` (io-gcal's `pim`) and delegate the calendar capabilities alone.

#### Scenario: Mail beside contacts
- GIVEN backends CardDAV then IMAP
- WHEN envelopes are listed
- THEN IMAP serves the list and no CardDAV session opens

### Requirement: The pimdir backend blocks

`Backend::Pimdir` SHALL hold a `PimEndpoint<PimdirPimConfig>` (io-pimdir's `client::pim`, features `client` and `pim`; the application asks io-pimdir for the domains it serves, `mail`, `contact` or `calendar`, a domain left out being refused), a local store read and written through SQLite and the filesystem. Its capabilities SHALL block inside their futures: an async application runs them on a thread of its own (`spawn_blocking`).

#### Scenario: A default build
- GIVEN the crate built with its default features
- WHEN an application matches on `Backend`
- THEN it holds no `Pimdir` variant and depends on no io-pimdir

### Requirement: Every capability delegated

`Backend` SHALL implement every io-pim endpoint trait in both variants, the session's opening, closing and keeping, and `PimSupports`, each handed to the variant held, so that `PimBackends<Backend>` runs on `PimRun` and `PimRunAsync`.

#### Scenario: A send and a list on one IMAP session
- GIVEN backends IMAP, its password printed by a command, then SMTP
- WHEN a message is sent with a copy and envelopes are listed
- THEN SMTP submits and closes, IMAP files the copy and lists on one session, and the command runs once

#### Scenario: A pool on tokio tasks
- GIVEN a pool of clients over `PimBackends<PimEndpoint<ImapPimConfig>>` and an async app
- WHEN tasks spawned on a multi-thread runtime list envelopes through `PimRunAsync`
- THEN they compile and succeed, the futures being `Send`

### Requirement: The kind of a backend

`Backend::kind` SHALL name the binding of the variant held as a `BackendKind`, whose `name` and `Display` give the feature's name and `FromStr` reads it back, refusing any other name with `BackendKindParseError`. `BackendKind::ALL` SHALL list every kind, compiled in or not, and `BackendKind::COMPILED` those whose feature the build turns on, both in the order of the enum: `imap`, `jmap`, `gmail`, `msgraph`, `carddav`, `maildir`, `mbox`, `pimdir`, `smtp`, `sieve`.

#### Scenario: An SMTP backend
- GIVEN `Backend::Smtp`
- WHEN its kind is displayed
- THEN it reads `smtp`, which reads back as `BackendKind::Smtp`

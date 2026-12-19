---
cairn: spec
capability: backends
status: current
---

# Backends

The family's bindings as one enum of io-pim endpoints.

### Requirement: One variant per binding, behind its feature

`Backend` SHALL hold one variant per binding (`Imap`, `Smtp`, `Jmap`, `Gmail`, `Msgraph`, `Maildir`, `Mbox`), each an io-pim `PimEndpoint` of the binding's configuration, compiled with the feature of the binding's name; every feature SHALL be on by default. A build leaving a binding out SHALL still compile, its variant gone.

#### Scenario: A build with IMAP alone
- GIVEN the crate built with `--no-default-features --features imap`
- WHEN an application declares `Backend::Imap`
- THEN it builds and depends on no other binding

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

`Backend::kind` SHALL name the binding of the variant held as a `BackendKind`, whose `name` and `Display` give the feature's name.

#### Scenario: An SMTP backend
- GIVEN `Backend::Smtp`
- WHEN its kind is displayed
- THEN it reads `smtp`

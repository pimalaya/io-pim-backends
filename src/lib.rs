#![no_std]
#![cfg_attr(docsrs, feature(doc_cfg))]
#![cfg_attr(
    not(any(
        feature = "gmail",
        feature = "imap",
        feature = "jmap",
        feature = "maildir",
        feature = "mbox",
        feature = "msgraph",
        feature = "pimdir",
        feature = "sieve",
        feature = "smtp",
    )),
    allow(dead_code)
)]

//! # io-pim-backends
//!
//! The backends of the Pimalaya family as one enum, [`Backend`], each
//! variant a binding's [endpoint](io_pim::endpoint::PimEndpoint) behind
//! the feature of its name, every capability of io-pim delegated to the
//! variant held. An application maps its configuration into
//! [`PimBackends`](io_pim::backends::PimBackends) of [`Backend`] and runs
//! the capabilities on its app through
//! [`PimRun`](io_pim::run::PimRun) or
//! [`PimRunAsync`](io_pim::run::PimRunAsync); [`BackendKind`] names the
//! binding of a variant.
//!
//! The pimdir backend reads and writes a local store through SQLite and
//! the filesystem, blocking inside its futures: an async application runs
//! its capabilities on a thread of its own (`spawn_blocking`). It needs
//! std, so it is not on by default.
//!
//! The ManageSieve backend serves no capability: a router never picks it,
//! and an application lends its session to the ManageSieve commands.
//!
//! A build turning no binding on holds no [`Backend`], only
//! [`BackendKind`].

use core::{error::Error, fmt, str::FromStr};

#[cfg(any(
    feature = "gmail",
    feature = "imap",
    feature = "jmap",
    feature = "maildir",
    feature = "mbox",
    feature = "msgraph",
    feature = "pimdir",
    feature = "sieve",
    feature = "smtp",
))]
use io_pim::endpoint::PimEndpoint;
#[cfg(not(all(
    feature = "gmail",
    feature = "imap",
    feature = "jmap",
    feature = "maildir",
    feature = "mbox",
    feature = "msgraph",
    feature = "pimdir",
    feature = "sieve",
    feature = "smtp",
)))]
use io_pim::endpoint::PimNone;

#[cfg(feature = "gmail")]
type Gmail = io_gmail::pim::GmailPimConfig;
#[cfg(not(feature = "gmail"))]
type Gmail = PimNone;
#[cfg(feature = "imap")]
type Imap = io_imap::pim::ImapPimConfig;
#[cfg(not(feature = "imap"))]
type Imap = PimNone;
#[cfg(feature = "jmap")]
type Jmap = io_jmap::pim::JmapPimConfig;
#[cfg(not(feature = "jmap"))]
type Jmap = PimNone;
#[cfg(feature = "maildir")]
type Maildir = io_maildir::pim::MaildirPimConfig;
#[cfg(not(feature = "maildir"))]
type Maildir = PimNone;
#[cfg(feature = "mbox")]
type Mbox = io_mbox::pim::MboxPimConfig;
#[cfg(not(feature = "mbox"))]
type Mbox = PimNone;
#[cfg(feature = "msgraph")]
type Msgraph = io_msgraph::pim::MsgraphPimConfig;
#[cfg(not(feature = "msgraph"))]
type Msgraph = PimNone;
#[cfg(feature = "pimdir")]
type Pimdir = io_pimdir::client::pim::PimdirPimConfig;
#[cfg(not(feature = "pimdir"))]
type Pimdir = PimNone;
#[cfg(feature = "sieve")]
type Sieve = io_managesieve::pim::ManagesievePimConfig;
#[cfg(not(feature = "sieve"))]
type Sieve = PimNone;
#[cfg(feature = "smtp")]
type Smtp = io_smtp::pim::SmtpPimConfig;
#[cfg(not(feature = "smtp"))]
type Smtp = PimNone;

#[cfg(any(
    feature = "gmail",
    feature = "imap",
    feature = "jmap",
    feature = "maildir",
    feature = "mbox",
    feature = "msgraph",
    feature = "pimdir",
    feature = "sieve",
    feature = "smtp",
))]
io_pim::pim_backend! {
    /// A backend of the family, one variant per binding feature.
    pub enum Backend {
        /// IMAP (RFC 9051).
        #[cfg(feature = "imap")]
        Imap(PimEndpoint<Imap>),
        /// SMTP submission (RFC 5321).
        #[cfg(feature = "smtp")]
        Smtp(PimEndpoint<Smtp>),
        /// JMAP for Mail (RFC 8621).
        #[cfg(feature = "jmap")]
        Jmap(PimEndpoint<Jmap>),
        /// The Gmail API.
        #[cfg(feature = "gmail")]
        Gmail(PimEndpoint<Gmail>),
        /// Microsoft Graph.
        #[cfg(feature = "msgraph")]
        Msgraph(PimEndpoint<Msgraph>),
        /// A Maildir store.
        #[cfg(feature = "maildir")]
        Maildir(PimEndpoint<Maildir>),
        /// An mbox file or spool.
        #[cfg(feature = "mbox")]
        Mbox(PimEndpoint<Mbox>),
        /// A pimdir store, blocking inside its futures.
        #[cfg(feature = "pimdir")]
        Pimdir(PimEndpoint<Pimdir>),
        /// ManageSieve (RFC 5804), serving no capability.
        #[cfg(feature = "sieve")]
        Sieve(PimEndpoint<Sieve>),
    }
}

#[cfg(any(
    feature = "gmail",
    feature = "imap",
    feature = "jmap",
    feature = "maildir",
    feature = "mbox",
    feature = "msgraph",
    feature = "pimdir",
    feature = "sieve",
    feature = "smtp",
))]
impl Backend {
    /// The binding of the variant.
    pub fn kind(&self) -> BackendKind {
        match self {
            #[cfg(feature = "imap")]
            Self::Imap(_) => BackendKind::Imap,
            #[cfg(feature = "smtp")]
            Self::Smtp(_) => BackendKind::Smtp,
            #[cfg(feature = "jmap")]
            Self::Jmap(_) => BackendKind::Jmap,
            #[cfg(feature = "gmail")]
            Self::Gmail(_) => BackendKind::Gmail,
            #[cfg(feature = "msgraph")]
            Self::Msgraph(_) => BackendKind::Msgraph,
            #[cfg(feature = "maildir")]
            Self::Maildir(_) => BackendKind::Maildir,
            #[cfg(feature = "mbox")]
            Self::Mbox(_) => BackendKind::Mbox,
            #[cfg(feature = "pimdir")]
            Self::Pimdir(_) => BackendKind::Pimdir,
            #[cfg(feature = "sieve")]
            Self::Sieve(_) => BackendKind::Sieve,
        }
    }
}

/// The failure of reading a [`BackendKind`] from a name no binding has.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BackendKindParseError;

impl fmt::Display for BackendKindParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("unknown backend kind")
    }
}

impl Error for BackendKindParseError {}

/// The binding of a backend, named by [`fmt::Display`] and read back by
/// [`FromStr`]: `imap`, `smtp`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BackendKind {
    /// IMAP.
    Imap,
    /// JMAP.
    Jmap,
    /// Gmail.
    Gmail,
    /// Microsoft Graph.
    Msgraph,
    /// Maildir.
    Maildir,
    /// mbox.
    Mbox,
    /// pimdir.
    Pimdir,
    /// SMTP.
    Smtp,
    /// ManageSieve.
    Sieve,
}

impl BackendKind {
    /// Every binding, compiled in or not, in the order of the enum.
    pub const ALL: &[Self] = &[
        Self::Imap,
        Self::Jmap,
        Self::Gmail,
        Self::Msgraph,
        Self::Maildir,
        Self::Mbox,
        Self::Pimdir,
        Self::Smtp,
        Self::Sieve,
    ];

    /// The bindings whose feature this build turns on, in the order of the
    /// enum.
    pub const COMPILED: &[Self] = &[
        #[cfg(feature = "imap")]
        Self::Imap,
        #[cfg(feature = "jmap")]
        Self::Jmap,
        #[cfg(feature = "gmail")]
        Self::Gmail,
        #[cfg(feature = "msgraph")]
        Self::Msgraph,
        #[cfg(feature = "maildir")]
        Self::Maildir,
        #[cfg(feature = "mbox")]
        Self::Mbox,
        #[cfg(feature = "pimdir")]
        Self::Pimdir,
        #[cfg(feature = "smtp")]
        Self::Smtp,
        #[cfg(feature = "sieve")]
        Self::Sieve,
    ];

    /// The name of the binding, its feature's.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Imap => "imap",
            Self::Jmap => "jmap",
            Self::Gmail => "gmail",
            Self::Msgraph => "msgraph",
            Self::Maildir => "maildir",
            Self::Mbox => "mbox",
            Self::Pimdir => "pimdir",
            Self::Smtp => "smtp",
            Self::Sieve => "sieve",
        }
    }
}

impl fmt::Display for BackendKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl FromStr for BackendKind {
    type Err = BackendKindParseError;

    /// The binding of the name [`Self::name`] gives, compiled in or not;
    /// the name is matched exactly.
    fn from_str(name: &str) -> Result<Self, Self::Err> {
        let mut all = Self::ALL.iter().copied();
        all.find(|kind| kind.name() == name)
            .ok_or(BackendKindParseError)
    }
}

#[cfg(test)]
mod tests {
    use crate::*;

    /// Every binding reads back from its name, and only those names.
    #[test]
    fn a_kind_reads_back_from_its_name() {
        for kind in BackendKind::ALL {
            let name = kind.name();
            assert_eq!(Ok(*kind), name.parse::<BackendKind>());
        }

        assert_eq!(Err(BackendKindParseError), "auto".parse::<BackendKind>());
        assert_eq!(Err(BackendKindParseError), "IMAP".parse::<BackendKind>());
    }
}

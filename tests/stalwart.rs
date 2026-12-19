//! # Stalwart live test
//!
//! The backends against a local Stalwart (IMAP and SMTP submission in
//! cleartext) and a scratch Maildir; ignored by default.
//!
//! ```sh
//! ./tests/stalwart.sh
//! cargo test --test stalwart -- --ignored --test-threads 1
//! ```

#![cfg(all(feature = "imap", feature = "maildir", feature = "smtp"))]

use std::{
    fs,
    path::{Path, PathBuf},
    sync::Arc,
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use io_free::app;
use io_imap::{
    pim::ImapPimConfig,
    session::{ImapSessionOpenOptions, ImapSessionTransport},
};
use io_maildir::{pim::MaildirPimConfig, store::MaildirStore};
use io_net_std::view::NetView;
use io_pim::{
    backends::PimBackends,
    client::PimClient,
    endpoint::PimEndpoint,
    mail::{envelope::PimEnvelopeListParams, flag::PimFlag, message::PimMessageAddParams},
    pool::PimPool,
    run::{PimRun, PimRunAsync, PimSent},
    sasl::PimSasl,
    session::PimSession,
};
use io_pim_backends::{Backend, BackendKind};
use io_smtp::{
    pim::SmtpPimConfig, rfc5321::ehlo_domain::SmtpEhloDomain,
    session::transport::SmtpSessionTransport,
};
use pimalaya_config::{command::CommandConfig, secret::Secret};
use secrecy::SecretString;

/// The address of the user tests/stalwart.sh provisions.
const USER: &str = "test@pimalaya.org";

/// The local fixture password of that user.
const PASSWORD: &str = "P!malaya-test-2026";

/// The socket deadline of every network operation.
const TIMEOUT: Duration = Duration::from_secs(30);

/// The filesystem module: io-mbox's lock host when mbox is built.
mod files {
    #[cfg(not(feature = "mbox"))]
    pub use io_fs_std::{Module, Slot};
    #[cfg(feature = "mbox")]
    pub use io_mbox::lock::host::{Module, Slot};
}

/// The search module the Maildir envelope search asks: every message a
/// hit.
mod search {
    use io_free::{
        app::{self, Serve},
        buffer::HostBuffers,
        pump::Answer,
        vocab::Yields,
    };
    use io_pim::mail::search::{PimSearchMatch, PimSearchMatchParams};

    /// Answers every message a hit.
    #[derive(Default)]
    pub struct AllHost;

    impl app::Module<'_> for AllHost {
        type Vocab = PimSearchMatch;
        type View = ();

        fn new((): ()) -> Self {
            Self
        }
    }

    impl<V: Yields<PimSearchMatch>> Serve<PimSearchMatch, V> for AllHost {
        fn serve<B: HostBuffers>(&mut self, _: PimSearchMatchParams, answer: Answer<'_, V, B>) {
            answer.reply(V::reply(true));
        }
    }

    pub type Module<'a> = AllHost;
    pub type Slot = PimSearchMatch;
}

/// A blocking module answering on an async app, and a TCP module on
/// tokio.
mod host_tokio {
    use io_free::{
        app::{self, Serve, ServeAsync},
        buffer::HostBuffers,
        pump::Answer,
        vocab::Vocab,
    };

    /// A blocking module served on an async app.
    pub struct Blocking<M>(M);

    impl<'a, M: app::Module<'a>> app::Module<'a> for Blocking<M> {
        type Vocab = M::Vocab;
        type View = M::View;

        fn new(view: Self::View) -> Self {
            Self(M::new(view))
        }
    }

    impl<Q: Vocab, V: Vocab, M: Serve<Q, V> + Send> ServeAsync<Q, V> for Blocking<M>
    where
        Q::Yield: Send,
    {
        async fn serve<B: HostBuffers>(&mut self, ask: Q::Yield, answer: Answer<'_, V, B>) {
            self.0.serve(ask, answer);
        }
    }

    pub mod net {
        use std::io;

        use io_free::{
            app::{self, ServeAsync},
            buffer::{Handle, HostBuffers},
            pump::Answer,
            vocab::Yields,
        };
        use io_net::{
            Net, NetAnswer, NetClose, NetError, NetIo, NetRead, NetSlot, NetWrite, NetYield,
            connect::{NetConnect, NetConnectTo, NetEndpoint},
        };
        use tokio::{
            io::{AsyncReadExt, AsyncWriteExt},
            net::TcpStream,
        };

        /// TCP streams on tokio.
        pub struct NetTokio {
            streams: Vec<Option<TcpStream>>,
        }

        impl app::Module<'_> for NetTokio {
            type Vocab = Net;
            type View = ();

            fn new((): ()) -> Self {
                Self {
                    streams: Vec::new(),
                }
            }
        }

        impl<V: NetIo> ServeAsync<Net, V> for NetTokio {
            async fn serve<B: HostBuffers>(&mut self, ask: NetYield, mut answer: Answer<'_, V, B>) {
                match ask {
                    NetYield::Connect(to) => {
                        let opened = self.connect(to).await;
                        answer.reply(<V as Yields<NetConnect>>::reply(opened));
                    }
                    NetYield::Read(params) => {
                        let handle = params.handle;

                        let Some(Some(stream)) = self.streams.get_mut(handle.0 as usize) else {
                            return answer.fail::<NetRead>(NetError::failed(closed()));
                        };

                        let spare = match answer.spare(handle) {
                            Ok(spare) => spare,
                            Err(err) => return answer.fail::<NetRead>(err.into()),
                        };

                        match stream.read(spare).await.map_err(NetError::failed) {
                            Ok(n) => answer.filled(handle, n),
                            Err(err) => answer.fail::<NetRead>(err),
                        }
                    }
                    NetYield::Write(params) => {
                        let written = match self.streams.get_mut(params.handle.0 as usize) {
                            Some(Some(stream)) => stream.write_all(&params.bytes).await,
                            _ => Err(closed()),
                        };

                        let written = written.map_err(NetError::failed);
                        answer.reply(<V as Yields<NetWrite>>::reply(written));
                    }
                    NetYield::Close(handle) => {
                        if let Some(stream) = self.streams.get_mut(handle.0 as usize) {
                            stream.take();
                        }

                        answer.reply(<V as Yields<NetClose>>::reply(Ok(())));
                    }
                    _ => unreachable!("the test asks no other network request"),
                }
            }
        }

        impl NetTokio {
            async fn connect(&mut self, to: NetConnectTo) -> Result<Handle, NetError> {
                let NetEndpoint::Tcp { host, port } = to.endpoint else {
                    return Err(NetError::failed(io::Error::other("TCP only")));
                };

                let stream = TcpStream::connect((host.as_str(), port)).await;
                self.streams.push(Some(stream.map_err(NetError::failed)?));
                Ok(Handle(self.streams.len() as u32 - 1))
            }
        }

        fn closed() -> io::Error {
            io::Error::from(io::ErrorKind::NotConnected)
        }

        pub type Module<'a> = NetTokio;
        pub type Slot = NetSlot;
    }

    pub mod random {
        pub type Module<'a> = super::Blocking<io_random_std::Module<'a>>;
        pub type Slot = io_random_std::Slot;
    }

    pub mod process {
        pub type Module<'a> = super::Blocking<io_process_std::Module<'a>>;
        pub type Slot = io_process_std::Slot;
    }

    pub mod catalogue {
        io_free::app_async! {
            net: crate::host_tokio::net;
            random: crate::host_tokio::random;
            process: crate::host_tokio::process;
        }
    }
}

app! {
    net: io_net_std;
    env: io_env_std;
    fs: crate::files;
    process: io_process_std;
    random: io_random_std;
    time: io_time_std;
    search: crate::search;
}

/// The configuration of the App: the net view alone.
struct Config(Arc<NetView>);

impl AsRef<Arc<NetView>> for Config {
    fn as_ref(&self) -> &Arc<NetView> {
        &self.0
    }
}

fn view() -> Config {
    Config(Arc::new(NetView {
        connect_timeout: Some(TIMEOUT),
        read_timeout: Some(TIMEOUT),
        write_timeout: Some(TIMEOUT),
        ..Default::default()
    }))
}

fn nanos() -> u128 {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    nanos.as_nanos()
}

/// A scratch directory under the system's, unique to the call.
fn scratch(prefix: &str) -> PathBuf {
    let name = format!(
        "io-pim-backends-{prefix}-{}-{}",
        std::process::id(),
        nanos()
    );
    let root = std::env::temp_dir().join(name);
    fs::create_dir_all(&root).unwrap();
    root
}

/// A scratch Maildir holding one message in its INBOX.
fn maildir() -> PathBuf {
    let root = scratch("maildir");
    for dir in ["cur", "new", "tmp"] {
        fs::create_dir_all(root.join(dir)).unwrap();
    }
    let message = "From: a@localhost\r\nTo: b@localhost\r\nSubject: local\r\n\r\nHi\r\n";
    fs::write(root.join("new").join("1.local"), message).unwrap();
    root
}

fn sasl() -> Option<PimSasl> {
    Some(PimSasl::Plain {
        authzid: None,
        authcid: USER.into(),
    })
}

/// The IMAP configuration, the session plain TCP.
fn imap() -> ImapPimConfig {
    ImapPimConfig {
        transport: ImapSessionTransport::Tcp {
            host: "127.0.0.1".into(),
            port: 31143,
        },
        session: ImapSessionOpenOptions::default(),
        sasl: sasl(),
        sort_fallback: None,
    }
}

/// The password printed by a command logging each run to `log`.
fn counted(log: &Path) -> Secret {
    let log = log.display();
    let line = format!("echo run >> '{log}'; printf %s '{PASSWORD}'");
    Secret::Command(CommandConfig::Shell(line))
}

/// How many times the command of [`counted`] ran.
fn runs(log: &Path) -> usize {
    fs::read_to_string(log).map_or(0, |log| log.lines().count())
}

/// IMAP first, its password printed by a command, then SMTP, holding it
/// raw.
fn backends(log: &Path) -> PimBackends<Backend> {
    let smtp = SmtpPimConfig {
        transport: SmtpSessionTransport::Tcp {
            host: "127.0.0.1".into(),
            port: 31465,
        },
        domain: SmtpEhloDomain::try_from("localhost").unwrap(),
        session: Default::default(),
        sasl: sasl(),
    };
    let raw = Secret::Raw(SecretString::from(PASSWORD));

    let mut backends = PimBackends::new();
    let imap = PimEndpoint::new(imap(), Some(counted(log)));
    backends.push("imap", Backend::Imap(imap));
    backends.push("smtp", Backend::Smtp(PimEndpoint::new(smtp, Some(raw))));
    backends
}

/// The handles of the IMAP session kept, `None` without one.
fn imap_handles(backends: &PimBackends<Backend>) -> Option<Vec<io_free::buffer::Handle>> {
    match backends.get("imap")? {
        Backend::Imap(imap) => imap.session().map(PimSession::handles),
        _ => None,
    }
}

fn smtp_open(backends: &PimBackends<Backend>) -> bool {
    matches!(backends.get("smtp"), Some(Backend::Smtp(smtp)) if smtp.is_open())
}

const SENT: PimEnvelopeListParams<'static> = PimEnvelopeListParams {
    mailbox: "sent",
    page: 0,
    size: Some(50),
    attachment: false,
};

/// A send filing its copy on IMAP, then an envelope list on the same IMAP
/// session, the secret command run once; a Maildir listed and added to
/// beside them.
#[test]
#[ignore = "requires tests/stalwart.sh and --ignored"]
fn a_send_and_a_list_share_one_session() {
    let scratch = scratch("log");
    let log = scratch.join("runs");
    let mut backends = backends(&log);
    let view = view();
    let mut app = App::new(&view);

    let subject = format!("io-pim-backends {}", nanos());
    let message = format!(
        "From: {USER}\r\nTo: {USER}\r\nSubject: {subject}\r\n\
         Message-ID: <{}@io-pim-backends.test>\r\n\r\nHello\r\n",
        nanos()
    );
    let flags = [PimFlag::from_raw("\\Seen")];
    let copy = PimMessageAddParams {
        mailbox: "sent",
        message: message.as_bytes(),
        flags: &flags,
    };

    let sent = app.send(&mut backends, message.as_bytes(), Some(copy));
    assert!(matches!(sent, Ok(PimSent::Filed(_))), "{sent:?}");
    assert!(!smtp_open(&backends), "SMTP is closed after each call");
    let first = imap_handles(&backends).expect("an IMAP session kept");

    let listed = app.envelope_list(&mut backends, &SENT).unwrap();
    let subjects = Vec::from_iter(listed.envelopes.iter().map(|e| e.subject.as_deref()));
    assert!(subjects.contains(&Some(subject.as_str())), "{subjects:?}");
    assert_eq!(Some(first.clone()), imap_handles(&backends));

    app.keep(&mut backends).unwrap();
    assert_eq!(Some(first), imap_handles(&backends));
    assert_eq!(1, runs(&log));

    app.close(&mut backends).unwrap();
    assert_eq!(None, imap_handles(&backends));

    let root = maildir();
    let mut local = PimBackends::new();
    let store = MaildirStore {
        root: root.to_str().unwrap().into(),
        ..Default::default()
    };
    let maildir = MaildirPimConfig {
        store,
        options: Default::default(),
    };
    local.push("maildir", Backend::Maildir(PimEndpoint::new(maildir, None)));
    assert_eq!(
        Some(BackendKind::Maildir),
        local.iter().next().map(|(_, b)| b.kind())
    );

    let inbox = PimEnvelopeListParams {
        mailbox: "INBOX",
        ..SENT
    };
    let listed = app.envelope_list(&mut local, &inbox).unwrap();
    assert_eq!(1, listed.envelopes.len());
    let add = PimMessageAddParams {
        mailbox: "INBOX",
        ..copy
    };
    let added = app.message_add(&mut local, &add).unwrap();
    assert!(added.id.is_some());
    let listed = app.envelope_list(&mut local, &inbox).unwrap();
    assert_eq!(2, listed.envelopes.len());

    fs::remove_dir_all(root).unwrap();
    fs::remove_dir_all(scratch).unwrap();
}

/// A pool of clients on four threads, three lists each: four sessions at
/// most, the secret command run once per session.
#[test]
#[ignore = "requires tests/stalwart.sh and --ignored"]
fn a_pool_lends_clients_to_threads() {
    let scratch = scratch("pool");
    let log = scratch.join("runs");
    let view = view();
    let pool = PimPool::new(|| PimClient::new(App::new(&view), backends(&log)));

    thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                for _ in 0..3 {
                    let mut client = pool.take();
                    let PimClient { app, backends } = &mut client;
                    app.envelope_list(backends, &SENT).unwrap();
                    pool.put(client);
                }
            });
        }
    });

    assert!((1..=4).contains(&pool.opened()), "{}", pool.opened());
    assert_eq!(pool.opened(), runs(&log));
    fs::remove_dir_all(scratch).unwrap();
}

/// The same pool on tokio tasks, the envelope list run through the
/// generic async run.
#[test]
#[ignore = "requires tests/stalwart.sh and --ignored"]
fn a_pool_lends_clients_to_tokio_tasks() {
    let scratch = scratch("tokio");
    let log = scratch.join("runs");
    let open = {
        let log = log.clone();
        move || {
            let app = host_tokio::catalogue::App::new(&());
            let mut backends = PimBackends::new();
            backends.push("imap", PimEndpoint::new(imap(), Some(counted(&log))));
            PimClient::new(app, backends)
        }
    };
    let pool = Arc::new(PimPool::new(open));

    let runtime = tokio::runtime::Runtime::new().unwrap();
    runtime.block_on(async {
        let mut tasks = Vec::new();
        for _ in 0..4 {
            let pool = pool.clone();
            tasks.push(tokio::spawn(async move {
                for _ in 0..3 {
                    let mut client = pool.take();
                    let PimClient { app, backends } = &mut client;
                    PimRunAsync::envelope_list(app, backends, &SENT)
                        .await
                        .unwrap();
                    pool.put(client);
                }
            }));
        }
        for task in tasks {
            task.await.unwrap();
        }
    });

    assert!((1..=4).contains(&pool.opened()), "{}", pool.opened());
    assert_eq!(pool.opened(), runs(&log));
    fs::remove_dir_all(scratch).unwrap();
}

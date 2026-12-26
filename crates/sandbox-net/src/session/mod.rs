//! Cancellable, bounded account/game transport. No rendering or preview fallback.
use crate::{
    Result,
    crypto::{self, AccountCipher, Cfb},
    packet,
    profile::{Endpoint, Profile, TextEncoding, TlsConfig},
};
use num_bigint::BigUint;
use std::{
    cell::RefCell,
    io::{Read, Write},
    net::{IpAddr, Shutdown, SocketAddr, TcpStream, ToSocketAddrs},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc::{self, Receiver, SyncSender},
    },
    thread,
    time::{Duration, Instant},
};

/// The current map's walkable cells, shared with the worker for chase planning.
type WalkGrid = Arc<Mutex<Option<(u32, Arc<crate::pathing::Grid>)>>>;
/// Pending events the host may leave undrained (map loads, window drags).
const EVENT_QUEUE: usize = 64;
/// The worker holds a map-transfer pause at most this long waiting for the
/// host's `world_ready`/`configure_portals`; the network side must not depend
/// on a rendering callback to resume.
const TRANSFER_PAUSE_LIMIT: Duration = Duration::from_secs(30);

/// Delivers the terminal event even when the queue is momentarily full,
/// giving up after about two seconds or when the receiver is gone.
fn deliver_final(sender: &SyncSender<Event>, mut event: Event) {
    for _ in 0..200 {
        match sender.try_send(event) {
            Ok(()) | Err(mpsc::TrySendError::Disconnected(_)) => return,
            Err(mpsc::TrySendError::Full(returned)) => {
                event = returned;
                thread::sleep(Duration::from_millis(10));
            }
        }
    }
}

pub use crate::enums::session::{Event, Phase};
impl Phase {
    pub fn label(self) -> &'static str {
        match self {
            Self::ConnectingAccount => "Connecting to account server",
            Self::Authenticating => "Authenticating",
            Self::ConnectingGame => "Connecting to game server",
            Self::KeyExchange => "Exchanging game keys",
            Self::WaitingForCharacter => "Waiting for character data",
            Self::CharacterReceived => "Received character data",
            Self::WaitingForWorld => "Synchronizing world entry",
            Self::WorldReceived => "Loading server world assets",
        }
    }
    pub fn progress(self) -> f32 {
        match self {
            Self::ConnectingAccount => 0.05,
            Self::Authenticating => 0.2,
            Self::ConnectingGame => 0.35,
            Self::KeyExchange => 0.5,
            Self::WaitingForCharacter => 0.7,
            Self::CharacterReceived => 0.85,
            Self::WaitingForWorld => 0.9,
            Self::WorldReceived => 0.95,
        }
    }
}

pub struct Login {
    pub target: Endpoint,
    pub game_override: Option<Endpoint>,
    pub profile: Profile,
    packet: [u8; 52],
    creation: Option<crate::creation::Credentials>,
    realm: [u8; 16],
    after_creation: bool,
    retried_admission: bool,
}
impl Drop for Login {
    fn drop(&mut self) {
        crypto::wipe_bytes(&mut self.packet);
    }
}
impl Login {
    pub fn new(
        target: SocketAddr,
        game_override: Option<SocketAddr>,
        realm: &str,
        account: &str,
        password: &str,
    ) -> Result<Self> {
        Self::build(
            Endpoint::from(target),
            game_override.map(Endpoint::from),
            Profile::Legacy,
            realm,
            account,
            password,
        )
    }

    pub fn modern(
        target: Endpoint,
        game_override: Option<Endpoint>,
        tls: TlsConfig,
        realm: &str,
        account: &str,
        password: &str,
    ) -> Result<Self> {
        Self::build(
            target,
            game_override,
            Profile::Modern(tls),
            realm,
            account,
            password,
        )
    }

    fn build(
        target: Endpoint,
        game_override: Option<Endpoint>,
        profile: Profile,
        realm: &str,
        account: &str,
        password: &str,
    ) -> Result<Self> {
        if !profile.is_websocket()
            && (target.path.is_some() || game_override.as_ref().is_some_and(|e| e.path.is_some()))
        {
            return Err("Endpoint paths require --modern --websocket".into());
        }
        let encoding = profile.text_encoding();
        let account = packet::encode_short(account, 15, encoding)?;
        let mut password = packet::encode_short(password, 15, encoding)?;
        let realm = packet::encode_short(realm, 15, encoding)?;
        if account.is_empty() || password.is_empty() || realm.is_empty() {
            crypto::wipe_bytes(&mut password);
            return Err("Enter an account/password and a valid server endpoint".into());
        }
        let mut secret = [0; 16];
        secret[..password.len()].copy_from_slice(&password);
        crypto::wipe_bytes(&mut password);
        let mut bytes = [0; 52];
        bytes[..2].copy_from_slice(&52_u16.to_le_bytes());
        bytes[2..4].copy_from_slice(&1051_u16.to_le_bytes());
        bytes[4..4 + account.len()].copy_from_slice(&account);
        if profile.is_modern() {
            bytes[20..36].copy_from_slice(&secret);
        } else {
            bytes[20..36].copy_from_slice(&crypto::rc5_encrypt(crypto::PASSWORD_KEY, secret));
        }
        let mut creation = crate::creation::Credentials {
            password: secret,
            ..Default::default()
        };
        creation.account[..account.len()].copy_from_slice(&account);
        crypto::wipe_bytes(&mut secret);
        bytes[36..36 + realm.len()].copy_from_slice(&realm);
        let mut realm_field = [0; 16];
        realm_field[..realm.len()].copy_from_slice(&realm);
        Ok(Self {
            target,
            game_override,
            profile,
            packet: bytes,
            creation: Some(creation),
            realm: realm_field,
            after_creation: false,
            retried_admission: false,
        })
    }
    fn retry_allowed(&self) -> bool {
        !self.after_creation && !self.retried_admission
    }
    fn fresh_admission(
        &self,
        credentials: &crate::creation::Credentials,
        after_creation: bool,
    ) -> Self {
        let mut packet = [0; 52];
        packet[..2].copy_from_slice(&52_u16.to_le_bytes());
        packet[2..4].copy_from_slice(&1051_u16.to_le_bytes());
        packet[4..20].copy_from_slice(&credentials.account);
        if self.profile.is_modern() {
            packet[20..36].copy_from_slice(&credentials.password);
        } else {
            packet[20..36].copy_from_slice(&crypto::rc5_encrypt(
                crypto::PASSWORD_KEY,
                credentials.password,
            ));
        }
        packet[36..52].copy_from_slice(&self.realm);
        Self {
            target: self.target.clone(),
            game_override: self.game_override.clone(),
            profile: self.profile.clone(),
            packet,
            creation: Some(crate::creation::Credentials {
                account: credentials.account,
                password: credentials.password,
                ..Default::default()
            }),
            realm: self.realm,
            after_creation,
            retried_admission: !after_creation || self.retried_admission,
        }
    }
}

// Keep the guard off the wire. A dialog can be replaced while its answer
// is waiting behind other commands, even at the same map coordinates.
struct QueuedCommand {
    bytes: Vec<u8>,
    dialog_revision: Option<u64>,
    restore_form: Option<(u64, u32)>,
}
impl From<Vec<u8>> for QueuedCommand {
    fn from(bytes: Vec<u8>) -> Self {
        Self {
            bytes,
            dialog_revision: None,
            restore_form: None,
        }
    }
}
type Commands = Mutex<std::collections::VecDeque<QueuedCommand>>;

/// Documented lock acquisition order shared between `Session` (UI thread) and
/// `Worker` (network thread):
/// `movement -> state -> dialog -> entities -> chase -> repeat -> intent -> commands -> portals -> grid -> creation -> telemetry -> socket`.
/// Prefer short single-lock scopes; never hold two locks across unrelated
/// operations or invert this order.
pub(super) fn lock<'a, T>(
    mutex: &'a Mutex<T>,
    name: &'static str,
) -> Result<std::sync::MutexGuard<'a, T>> {
    mutex
        .lock()
        .map_err(|_| crate::NetError::LockPoisoned(name))
}

pub struct Session {
    encoding: TextEncoding,
    repeat: Arc<Mutex<Option<crate::combat::Repeat>>>,
    telemetry: Arc<Mutex<crate::telemetry::Telemetry>>,
    state: Arc<Mutex<crate::state::State>>,
    creation: Arc<Mutex<crate::creation::Credentials>>,
    pub events: Receiver<Event>,
    cancelled: Arc<AtomicBool>,
    socket: Arc<Mutex<Option<TcpStream>>>,
    packets: Arc<AtomicU64>,
    entities: Arc<Mutex<crate::entities::Entities>>,
    movement: Arc<Mutex<crate::movement::Movement>>,
    intent: Arc<Mutex<Option<crate::movement::Plan>>>,
    dialog: Arc<Mutex<crate::dialog::Conversation>>,
    commands: Arc<Commands>,
    paused: Arc<AtomicBool>,
    portals: Arc<Mutex<crate::portals::Portals>>,
    chase: Arc<Mutex<Option<crate::chase::Chase>>>,
    grid: WalkGrid,
}
struct Worker {
    encoding: TextEncoding,
    repeat: Arc<Mutex<Option<crate::combat::Repeat>>>,
    telemetry: Arc<Mutex<crate::telemetry::Telemetry>>,
    state: Arc<Mutex<crate::state::State>>,
    creation: Arc<Mutex<crate::creation::Credentials>>,
    sender: SyncSender<Event>,
    cancelled: Arc<AtomicBool>,
    socket: Arc<Mutex<Option<TcpStream>>>,
    packets: Arc<AtomicU64>,
    entities: Arc<Mutex<crate::entities::Entities>>,
    movement: Arc<Mutex<crate::movement::Movement>>,
    intent: Arc<Mutex<Option<crate::movement::Plan>>>,
    dialog: Arc<Mutex<crate::dialog::Conversation>>,
    commands: Arc<Commands>,
    paused: Arc<AtomicBool>,
    portals: Arc<Mutex<crate::portals::Portals>>,
    chase: Arc<Mutex<Option<crate::chase::Chase>>>,
    grid: WalkGrid,
    output: RefCell<Option<Output>>,
    portal_deadline: RefCell<Option<Instant>>,
}
enum ModernStream {
    RawTls(rustls::StreamOwned<rustls::ClientConnection, TcpStream>),
    WebSocket(crate::websocket::WsStream<rustls::StreamOwned<rustls::ClientConnection, TcpStream>>),
}
impl ModernStream {
    fn tcp(&self) -> &TcpStream {
        match self {
            Self::RawTls(s) => s.get_ref(),
            Self::WebSocket(ws) => ws.get_ref().get_ref(),
        }
    }
}
impl Read for ModernStream {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        match self {
            Self::RawTls(s) => s.read(buf),
            Self::WebSocket(ws) => ws.read(buf),
        }
    }
}
impl Write for ModernStream {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        match self {
            Self::RawTls(s) => s.write(buf),
            Self::WebSocket(ws) => ws.write(buf),
        }
    }
    fn flush(&mut self) -> std::io::Result<()> {
        match self {
            Self::RawTls(s) => s.flush(),
            Self::WebSocket(ws) => ws.flush(),
        }
    }
}

enum GameTransport {
    Legacy {
        stream: TcpStream,
        rx: Box<Cfb>,
        tx: Box<Cfb>,
    },
    Modern(Box<ModernStream>),
}
struct Output {
    transport: GameTransport,
    started: Instant,
}
fn cancel_attacks(repeat: &Mutex<Option<crate::combat::Repeat>>, commands: &Commands) {
    if let Ok(mut repeat) = repeat.lock() {
        *repeat = None;
    }
    if let Ok(mut commands) = commands.lock() {
        commands.retain(|command| {
            let bytes = &command.bytes;
            !(packet::word(bytes, 2).ok() == Some(1022)
                && matches!(packet::word(bytes, 20).ok(), Some(2 | 25)))
        });
    }
}
struct Entry {
    identity: u32,
    expected: u16,
    location: Option<packet::WorldLocation>,
}
impl Entry {
    fn new(identity: u32) -> Result<Self> {
        if identity == 0 {
            return Err("Invalid character identity".into());
        }
        Ok(Self {
            identity,
            expected: 74,
            location: None,
        })
    }
    fn request(&self, started: Instant) -> packet::Action {
        packet::Action {
            timestamp: started.elapsed().as_millis() as u32,
            identity: self.identity,
            data: 0,
            x: 0,
            y: 0,
            facing: 0,
            subtype: self.expected,
        }
    }
    fn accept(&mut self, action: packet::Action) -> Result<bool> {
        // The original type-74 receiver overwrites its actor field with the
        // local character ID; it is not a reliable server identity field.
        if action.subtype != self.expected
            || self.expected == 130
            || (action.subtype != 74 && action.identity != self.identity)
        {
            return Ok(false);
        }
        if action.subtype == 74 {
            if action.data == 0 || action.facing > 7 {
                return Err("Invalid initial server map/facing".into());
            }
            self.location = Some(packet::WorldLocation {
                map: action.data,
                x: action.x,
                y: action.y,
                facing: action.facing,
            });
        }
        self.expected = match self.expected {
            74..=77 => self.expected + 1,
            78 => 97,
            97 => 130,
            _ => unreachable!(),
        };
        Ok(true)
    }
}

/// The account server names the game host; it can be any reachable address, but
/// never one that cannot be a single server (unspecified, broadcast, multicast).
fn redirect_address(ip: IpAddr) -> Result<SocketAddr> {
    let broadcast = matches!(ip, IpAddr::V4(v4) if v4.is_broadcast());
    if ip.is_unspecified() || ip.is_multicast() || broadcast {
        return Err("Account server redirected to an unusable game address".into());
    }
    Ok(SocketAddr::new(ip, 5816))
}

fn redirect_endpoint(raw: &[u8]) -> Result<Endpoint> {
    let host = std::str::from_utf8(raw)?;
    if let Ok(ip) = host.parse::<IpAddr>() {
        return Ok(Endpoint::from(redirect_address(ip)?));
    }
    Endpoint::new(host, 5816)
}

/// Key material that is overwritten when dropped, including on error paths.
struct Wiped(Vec<u8>);
impl std::ops::Deref for Wiped {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        &self.0
    }
}
impl Drop for Wiped {
    fn drop(&mut self) {
        crypto::wipe_bytes(&mut self.0);
    }
}

fn exchange(greeting: &packet::Greeting) -> Result<(String, Wiped)> {
    let p = BigUint::parse_bytes(greeting.prime.as_bytes(), 16).ok_or("Invalid DH prime")?;
    let peer =
        BigUint::parse_bytes(greeting.public.as_bytes(), 16).ok_or("Invalid DH public key")?;
    if peer <= BigUint::from(1_u8) || peer >= &p - BigUint::from(1_u8) {
        return Err("Invalid server DH public range".into());
    }
    let mut exponent = [0; 32];
    random(&mut exponent)?;
    let private = BigUint::from_bytes_be(&exponent) + BigUint::from(2_u8);
    crypto::wipe_bytes(&mut exponent);
    let public = BigUint::from(5_u8).modpow(&private, &p);
    let minimal = Wiped(peer.modpow(&private, &p).to_bytes_be());
    if minimal.is_empty() || minimal.len() > 64 {
        return Err("Invalid native shared-secret width".into());
    }
    let mut key = Wiped(vec![0; 64]);
    key.0[..minimal.len()].copy_from_slice(&minimal);
    let mut public = public.to_str_radix(16).to_ascii_uppercase();
    if public.len() % 2 != 0 {
        public.insert(0, '0');
    }
    Ok((public, key))
}
pub(crate) fn random(bytes: &mut [u8]) -> Result<()> {
    #[cfg(windows)]
    {
        #[link(name = "advapi32")]
        unsafe extern "system" {
            #[link_name = "SystemFunction036"]
            fn random_system(buffer: *mut u8, length: u32) -> u8;
        }
        // RtlGenRandom fills exactly the supplied, bounded buffer.
        if unsafe { random_system(bytes.as_mut_ptr(), bytes.len() as u32) } == 0 {
            return Err("System randomness unavailable".into());
        }
    }
    #[cfg(not(windows))]
    {
        std::fs::File::open("/dev/urandom")?.read_exact(bytes)?;
    }
    Ok(())
}

mod chase;
mod client;
mod combat_requests;
mod connection;
mod inventory;
mod movement_pump;
mod social_requests;
mod trading;
pub mod training;
mod travel;
mod worker;
mod world_attributes;
mod world_packets;

#[cfg(test)]
#[path = "../tests/session.rs"]
mod tests;

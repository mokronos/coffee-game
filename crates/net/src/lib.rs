//! Lines between computers that play together. They find each other in the same network by themselves, and everywhere else
//! by the code of the valley. Nobody has to open a port or run a server: `iroh` connects them directly, and where that
//! fails, through public relays that cannot read along. What is said on a line is up to the game.

mod code;

use std::{
    collections::HashMap,
    sync::{Arc, Mutex, mpsc as events},
    thread,
    time::Duration,
};

use bytes::Bytes;
pub use code::Code;
pub use iroh::EndpointId as Id;
use iroh::{
    Endpoint, EndpointId,
    endpoint::{Builder, Connection, ConnectionError, QuicTransportConfig, RecvStream, SendStream, VarInt, presets},
};
use iroh_mdns_address_lookup::{DiscoveryEvent, MdnsAddressLookup};
use n0_future::StreamExt;
use tokio::{
    runtime::Runtime,
    sync::mpsc,
    time::{sleep, timeout},
};

const PLAY: &[u8] = b"coffee-game/play/1";
const PEEK: &[u8] = b"coffee-game/peek/1";
const SERVICE: &str = "coffee-game";

const SILENCE: Duration = Duration::from_secs(10);
const KEEP_ALIVE: Duration = Duration::from_secs(2);
const PATIENCE: Duration = Duration::from_secs(20);
const GLANCE: Duration = Duration::from_secs(8);
const FAREWELL: Duration = Duration::from_secs(2);
const LAST_WORDS: Duration = Duration::from_millis(300);
const LARGEST: usize = 16 << 20;
const LARGEST_GREETING: usize = 4096;

/// The valley here is not open.
pub const CLOSED: u32 = 0;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Line(u64);

#[derive(Debug)]
pub enum Event {
    /// A relay was reached, so friends outside this network can call as well.
    Online,
    /// There is no network at all.
    Broken(String),
    /// Somebody shows up in the same network, or is gone again.
    Near(Id, bool),
    /// What a valley says about itself, or nothing if it is not open.
    Seen(Id, Option<Vec<u8>>),
    /// Somebody called, or answered a call.
    Joined { line: Line, id: Id, called: bool },
    Said(Line, Vec<u8>),
    /// May get lost or overtake others.
    Quick(Line, Vec<u8>),
    Quality { line: Line, ping: Duration, direct: bool },
    /// The other side hung up with a number, or the line was cut.
    Lost(Line, Option<u32>),
    /// Nobody answered, or they hung up at once.
    Missed(Id, Option<u32>),
}

enum Order {
    Greet(Option<Vec<u8>>),
    Peek(Id),
    Call(Id),
    Say(Line, Bytes),
    Quick(Line, Bytes),
    Hang(Line, u32),
}

/// Runs in threads of its own until it is dropped, which hangs up everywhere.
pub struct Net {
    orders: Option<mpsc::UnboundedSender<Order>>,
    events: Mutex<events::Receiver<Event>>,
    thread: Option<thread::JoinHandle<()>>,
}

impl Net {
    pub fn start(code: Code) -> Self {
        Self::run(move || Endpoint::builder(presets::N0).secret_key(code.key()), true)
    }

    fn run(builder: impl FnOnce() -> Builder + Send + 'static, look_around: bool) -> Self {
        let (orders, inbox) = mpsc::unbounded_channel();
        let (outbox, events) = events::channel();
        let thread = thread::spawn(move || match Runtime::new() {
            Ok(runtime) => runtime.block_on(async {
                let transport = QuicTransportConfig::builder().keep_alive_interval(KEEP_ALIVE).max_idle_timeout(SILENCE.try_into().ok()).build();
                match builder().transport_config(transport).alpns(vec![PLAY.into(), PEEK.into()]).bind().await {
                    Ok(endpoint) => exchange(endpoint, inbox, outbox, look_around).await,
                    Err(error) => _ = outbox.send(Event::Broken(error.to_string())),
                }
            }),
            Err(error) => _ = outbox.send(Event::Broken(error.to_string())),
        });
        Self { orders: Some(orders), events: Mutex::new(events), thread: Some(thread) }
    }

    fn order(&self, order: Order) {
        if let Some(orders) = &self.orders {
            _ = orders.send(order);
        }
    }

    pub fn events(&self) -> Vec<Event> {
        self.events.lock().map(|events| events.try_iter().collect()).unwrap_or_default()
    }

    /// Opens the valley with something about it for whoever looks, or closes it.
    pub fn greet(&self, greeting: Option<Vec<u8>>) {
        self.order(Order::Greet(greeting));
    }

    pub fn peek(&self, id: Id) {
        self.order(Order::Peek(id));
    }

    pub fn call(&self, id: Id) {
        self.order(Order::Call(id));
    }

    pub fn say(&self, line: Line, what: impl Into<Bytes>) {
        self.order(Order::Say(line, what.into()));
    }

    pub fn quick(&self, line: Line, what: impl Into<Bytes>) {
        self.order(Order::Quick(line, what.into()));
    }

    /// Everything said before still arrives.
    pub fn hang_up(&self, line: Line, why: u32) {
        self.order(Order::Hang(line, why));
    }
}

impl Drop for Net {
    fn drop(&mut self) {
        self.orders = None;
        if let Some(thread) = self.thread.take() {
            _ = thread.join();
        }
    }
}

type Greeting = Arc<Mutex<Option<Vec<u8>>>>;
type Lines = Arc<Mutex<Book>>;

#[derive(Default)]
struct Book {
    count: u64,
    open: HashMap<Line, Open>,
}

struct Open {
    connection: Connection,
    words: mpsc::UnboundedSender<Word>,
}

enum Word {
    Say(Bytes),
    Bye(u32),
}

#[derive(Clone)]
struct Exchange {
    endpoint: Endpoint,
    greeting: Greeting,
    lines: Lines,
    outbox: events::Sender<Event>,
}

async fn exchange(endpoint: Endpoint, mut inbox: mpsc::UnboundedReceiver<Order>, outbox: events::Sender<Event>, look_around: bool) {
    let here = Exchange { endpoint: endpoint.clone(), greeting: Greeting::default(), lines: Lines::default(), outbox };
    if look_around {
        tokio::spawn(here.clone().look_around());
        tokio::spawn(here.clone().get_online());
    }
    tokio::spawn(here.clone().answer());
    while let Some(order) = inbox.recv().await {
        here.follow(order);
    }
    for open in here.lines.lock().unwrap().open.values() {
        _ = open.words.send(Word::Bye(CLOSED));
    }
    _ = timeout(FAREWELL, async {
        while !here.lines.lock().unwrap().open.is_empty() {
            sleep(Duration::from_millis(20)).await;
        }
    })
    .await;
    _ = timeout(LAST_WORDS, endpoint.close()).await;
}

impl Exchange {
    fn tell(&self, event: Event) {
        _ = self.outbox.send(event);
    }

    fn follow(&self, order: Order) {
        let write = |line: Line, word: Word| {
            if let Some(open) = self.lines.lock().unwrap().open.get(&line) {
                _ = open.words.send(word);
            }
        };
        match order {
            Order::Greet(greeting) => *self.greeting.lock().unwrap() = greeting,
            Order::Peek(id) => _ = tokio::spawn(self.clone().peek(id)),
            Order::Call(id) => _ = tokio::spawn(self.clone().call(id)),
            Order::Say(line, what) => write(line, Word::Say(what)),
            Order::Hang(line, why) => write(line, Word::Bye(why)),
            Order::Quick(line, what) => {
                if let Some(open) = self.lines.lock().unwrap().open.get(&line) {
                    _ = open.connection.send_datagram(what);
                }
            }
        }
    }

    async fn get_online(self) {
        self.endpoint.online().await;
        self.tell(Event::Online);
    }

    async fn look_around(self) {
        let Ok(mdns) = MdnsAddressLookup::builder().service_name(SERVICE).build(self.endpoint.id()) else { return };
        let mut found = mdns.subscribe().await;
        if let Ok(lookup) = self.endpoint.address_lookup() {
            lookup.add(mdns);
        }
        while let Some(event) = found.next().await {
            match event {
                DiscoveryEvent::Discovered { endpoint_info, .. } => self.tell(Event::Near(endpoint_info.endpoint_id, true)),
                DiscoveryEvent::Expired { endpoint_id } => self.tell(Event::Near(endpoint_id, false)),
                _ => {}
            }
        }
    }

    async fn answer(self) {
        while let Some(incoming) = self.endpoint.accept().await {
            let here = self.clone();
            tokio::spawn(async move {
                let Ok(connection) = incoming.await else { return };
                let greeting = here.greeting.lock().unwrap().clone();
                match greeting {
                    None => connection.close(CLOSED.into(), b""),
                    Some(greeting) if connection.alpn() == PEEK => {
                        if let Ok(mut send) = connection.open_uni().await {
                            _ = send.write_all(&greeting).await;
                            _ = send.finish();
                            _ = timeout(GLANCE, connection.closed()).await;
                        }
                    }
                    Some(_) => {
                        if let Ok(Ok((send, recv))) = timeout(GLANCE, connection.accept_bi()).await {
                            here.talk(connection, send, recv, false).await;
                        }
                    }
                }
            });
        }
    }

    async fn peek(self, id: EndpointId) {
        let look = async {
            let connection = self.endpoint.connect(id, PEEK).await.ok()?;
            let greeting = connection.accept_uni().await.ok()?.read_to_end(LARGEST_GREETING).await.ok();
            connection.close(CLOSED.into(), b"");
            greeting
        };
        let greeting = timeout(GLANCE, look).await.ok().flatten();
        self.tell(Event::Seen(id, greeting));
    }

    async fn call(self, id: EndpointId) {
        let call = async {
            let connection = self.endpoint.connect(id, PLAY).await.map_err(|_| None)?;
            let (mut send, mut recv) = connection.open_bi().await.map_err(|e| why(&e))?;
            // The other side hears of a stream when something is written, and says that it is there with something too.
            let ready = async {
                send.write_all(&[0]).await.ok()?;
                recv.read_exact(&mut [0]).await.ok()
            };
            match ready.await {
                Some(()) => Ok((connection, send, recv)),
                None => Err(why(&connection.closed().await)),
            }
        };
        match timeout(PATIENCE, call).await.unwrap_or(Err(None)) {
            Ok((connection, send, recv)) => self.talk(connection, send, recv, true).await,
            Err(why) => self.tell(Event::Missed(id, why)),
        }
    }

    async fn talk(self, connection: Connection, mut send: SendStream, mut recv: RecvStream, called: bool) {
        if !called && (recv.read_exact(&mut [0]).await.is_err() || send.write_all(&[0]).await.is_err()) {
            return;
        }
        let (words, mut spoken) = mpsc::unbounded_channel();
        let line = {
            let mut book = self.lines.lock().unwrap();
            book.count += 1;
            let line = Line(book.count);
            book.open.insert(line, Open { connection: connection.clone(), words });
            line
        };
        self.tell(Event::Joined { line, id: connection.remote_id(), called });

        let speak = async {
            while let Some(word) = spoken.recv().await {
                match word {
                    Word::Say(what) => {
                        let sent = async {
                            send.write_all(&(what.len() as u32).to_le_bytes()).await.ok()?;
                            send.write_all(&what).await.ok()
                        };
                        if sent.await.is_none() {
                            break;
                        }
                    }
                    Word::Bye(why) => {
                        _ = send.finish();
                        _ = timeout(FAREWELL, send.stopped()).await;
                        connection.close(why.into(), b"");
                        break;
                    }
                }
            }
        };
        let listen = async {
            let mut size = [0; 4];
            while recv.read_exact(&mut size).await.is_ok() {
                let size = u32::from_le_bytes(size) as usize;
                if size > LARGEST {
                    break;
                }
                let mut what = vec![0; size];
                if recv.read_exact(&mut what).await.is_err() {
                    break;
                }
                self.tell(Event::Said(line, what));
            }
        };
        let glimpse = async {
            while let Ok(what) = connection.read_datagram().await {
                self.tell(Event::Quick(line, what.into()));
            }
        };
        let measure = async {
            loop {
                if let Some(path) = connection.paths().iter().find(|path| path.is_selected()) {
                    self.tell(Event::Quality { line, ping: path.rtt(), direct: path.is_ip() });
                }
                sleep(KEEP_ALIVE).await;
            }
        };
        let end = tokio::select! {
            (_, _, end) = async { tokio::join!(listen, glimpse, connection.closed()) } => why(&end),
            (_, end) = async { tokio::join!(speak, connection.closed()) } => why(&end),
            () = measure => None,
        };
        self.lines.lock().unwrap().open.remove(&line);
        self.tell(Event::Lost(line, end));
    }
}

/// The number somebody hung up with.
fn why(end: &ConnectionError) -> Option<u32> {
    match end {
        ConnectionError::ApplicationClosed(close) => u32::try_from(VarInt::into_inner(close.error_code)).ok(),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use iroh::{EndpointAddr, SecretKey, TransportAddr, address_lookup::MemoryLookup, endpoint::RelayMode};

    use super::*;

    /// Computers that know where the others are, without any network outside of this one.
    struct Street {
        book: MemoryLookup,
        port: u16,
    }

    impl Street {
        fn house(&mut self) -> (Net, Id) {
            let key = SecretKey::generate();
            let id = key.public();
            self.port += 1;
            let at = ([127, 0, 0, 1], self.port).into();
            self.book.add_endpoint_info(EndpointAddr::from_parts(id, [TransportAddr::Ip(at)]));
            let book = self.book.clone();
            let builder = move || Endpoint::builder(presets::Minimal).relay_mode(RelayMode::Disabled).secret_key(key).address_lookup(book).clear_ip_transports().bind_addr(at).unwrap();
            (Net::run(builder, false), id)
        }
    }

    fn street(port: u16) -> Street {
        Street { book: MemoryLookup::new(), port }
    }

    fn wait<T>(net: &Net, mut find: impl FnMut(Event) -> Option<T>) -> T {
        let since = Instant::now();
        while since.elapsed() < PATIENCE + SILENCE {
            if let Some(found) = net.events().into_iter().find_map(&mut find) {
                return found;
            }
            thread::sleep(Duration::from_millis(5));
        }
        panic!("nothing happened");
    }

    fn join(host: &Net, guest: &Net, id: Id) -> (Line, Line) {
        guest.call(id);
        let joined = |event| match event {
            Event::Joined { line, .. } => Some(line),
            _ => None,
        };
        (wait(host, joined), wait(guest, joined))
    }

    #[test]
    fn friends_visit_and_everything_arrives_in_order() {
        let mut street = street(47100);
        let ((host, id), (mia, _), (tom, _)) = (street.house(), street.house(), street.house());
        host.greet(Some(b"Seb".to_vec()));
        mia.peek(id);
        assert_eq!(wait(&mia, |e| if let Event::Seen(_, greeting) = e { Some(greeting) } else { None }), Some(b"Seb".to_vec()));
        let (to_mia, from_mia) = join(&host, &mia, id);
        let (to_tom, _) = join(&host, &tom, id);
        for i in 0..2000u32 {
            mia.say(from_mia, i.to_le_bytes().to_vec());
        }
        mia.say(from_mia, vec![7; 3 << 20]);
        let mut next = 0u32;
        let last = wait(&host, |e| match e {
            Event::Said(line, what) if line == to_mia && what.len() == 4 => {
                assert_eq!(what, next.to_le_bytes());
                next += 1;
                None
            }
            Event::Said(_, what) => Some(what.len()),
            _ => None,
        });
        assert_eq!((next, last), (2000, 3 << 20));
        host.quick(to_tom, vec![1, 2, 3]);
        assert_eq!(wait(&tom, |e| if let Event::Quick(_, what) = e { Some(what) } else { None }), [1, 2, 3]);
        host.say(to_mia, b"bye".to_vec());
        host.hang_up(to_mia, 4);
        let mut said = Vec::new();
        let end = wait(&mia, |e| match e {
            Event::Said(_, what) => {
                said = what;
                None
            }
            Event::Lost(_, why) => Some(why),
            _ => None,
        });
        assert_eq!((said, end), (b"bye".to_vec(), Some(4)));
    }

    #[test]
    fn a_closed_valley_and_an_empty_house_do_not_answer() {
        let mut street = street(47200);
        let ((_host, id), (guest, _)) = (street.house(), street.house());
        let missed = |e| if let Event::Missed(_, why) = e { Some(why) } else { None };
        guest.call(id);
        assert_eq!(wait(&guest, missed), Some(CLOSED));
        guest.call(SecretKey::generate().public());
        assert_eq!(wait(&guest, missed), None);
    }

    #[test]
    fn whoever_leaves_says_so() {
        let mut street = street(47300);
        let ((host, id), (guest, _)) = (street.house(), street.house());
        host.greet(Some(Vec::new()));
        let (_, from_guest) = join(&host, &guest, id);
        guest.say(from_guest, b"see you".to_vec());
        let since = Instant::now();
        drop(guest);
        assert!(since.elapsed() < FAREWELL);
        let mut said = false;
        assert_eq!(
            wait(&host, |e| match e {
                Event::Said(..) => {
                    said = true;
                    None
                }
                Event::Lost(_, why) => Some(why),
                _ => None,
            }),
            Some(CLOSED)
        );
        assert!(said);
    }

    /// Needs the internet, and two computers in one network find each other only if it lets them.
    #[test]
    #[ignore]
    fn strangers_meet_by_code() {
        let (host_code, guest_code) = (Code::generate(), Code::generate());
        let (host, guest) = (Net::start(host_code), Net::start(guest_code));
        host.greet(Some(Vec::new()));
        wait(&host, |e| matches!(e, Event::Online).then_some(()));
        let since = Instant::now();
        let (_, line) = join(&host, &guest, host_code.id());
        println!("joined after {:?}", since.elapsed());
        thread::sleep(Duration::from_secs(5));
        for event in guest.events() {
            println!("{event:?}");
        }
        guest.hang_up(line, 1);
    }
}

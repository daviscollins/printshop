//! An encrypted connection to one printer. It's only ever read, apart from what's in `mqtt::Say`.

use crate::certificate::{Checked, configure};
use crate::clock::new_id;
use crate::mqtt::{self, Heard, Say};
use crate::web::said;
use rules::json::Object;
use rustls::pki_types::ServerName;
use rustls::{ClientConnection, StreamOwned};
use serde_json::Value;
use std::io::{self, ErrorKind, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::sync::Arc;
use std::time::Duration;

/// For connecting, and for each step until it let us in.
const PATIENCE: Duration = Duration::from_secs(8);
/// How long one look for a report takes, so that a change in the setup is soon noticed.
const READ_TIMEOUT: Duration = Duration::from_secs(4);

#[derive(Debug)]
pub enum Problem {
    /// Its certificate isn't the one that was saved. Nothing was sent to it.
    AnotherDevice,
    WrongCode,
    /// It accepted the code and then said nothing that makes sense.
    OddReply,
    /// It accepted the code and then didn't report anything.
    NothingSaid,
    /// It said something that isn't MQTT.
    BadData,
    Closed,
    /// It hasn't said anything for too long.
    Silent,
    /// No way of encrypting could be agreed on, for this reason.
    NotSecure(String),
    Network(io::Error),
}

impl Problem {
    /// Whether it may be over in a moment. If not, the owner has to do something.
    pub fn may_pass(&self) -> bool {
        !matches!(self, Self::AnotherDevice | Self::WrongCode)
    }

    /// What to tell the owner.
    pub fn said(&self, ip: &str) -> String {
        match self {
            Self::AnotherDevice => format!(
                "The device at {ip} is not the printer that was connected before. If the printer was replaced or reset, \
                 enter its access code again in Settings: press Change beside the printer."
            ),
            Self::WrongCode => "The printer rejected the access code. It changes if you refresh it on the printer's \
                 screen; enter the new one in Settings: press Change beside the printer."
                .to_owned(),
            Self::OddReply => "Unexpected reply from the printer".to_owned(),
            Self::NothingSaid => {
                "The printer accepted the code but sent nothing back. Check the serial number.".to_owned()
            }
            Self::BadData => "Bad data from the printer".to_owned(),
            Self::Closed => "The printer closed the connection".to_owned(),
            Self::Silent => "The printer stopped responding".to_owned(),
            Self::NotSecure(reason) => format!("Couldn't agree on a secure connection with the printer ({reason})"),
            Self::Network(error) => match error.kind() {
                ErrorKind::ConnectionRefused => format!(
                    "Something answered at {ip}, but not a printer. Check the IP address on the printer's screen."
                ),
                ErrorKind::ConnectionReset | ErrorKind::ConnectionAborted | ErrorKind::BrokenPipe => said(error),
                _ => format!("No answer from the printer at {ip}. It may be off, or its IP address may have changed."),
            },
        }
    }
}

impl From<io::Error> for Problem {
    fn from(error: io::Error) -> Self {
        // It hung up without a goodbye
        if error.kind() == ErrorKind::UnexpectedEof { Self::Closed } else { Self::Network(error) }
    }
}

type Stream = StreamOwned<ClientConnection, TcpStream>;

/// Connects and shakes hands, without saying who we are. `pin` is the fingerprint it has to have, or "" the first time.
pub fn shake_hands(address: impl ToSocketAddrs, pin: &str) -> Result<(Stream, Arc<Checked>), Problem> {
    let mut error = io::Error::from(ErrorKind::NotFound);
    let mut plain = None;
    for address in address.to_socket_addrs()? {
        match TcpStream::connect_timeout(&address, PATIENCE) {
            Ok(connected) => {
                plain = Some(connected);
                break;
            }
            Err(failed) => error = failed,
        }
    }
    let mut plain = plain.ok_or(error)?;
    plain.set_read_timeout(Some(PATIENCE))?;
    plain.set_write_timeout(Some(PATIENCE))?;
    let (config, checked) = configure(pin);
    let name = ServerName::try_from("printer").expect("it's a name");
    let mut secure = ClientConnection::new(config, name).map_err(|error| Problem::NotSecure(error.to_string()))?;
    while secure.is_handshaking() {
        let Err(error) = secure.complete_io(&mut plain) else { continue };
        if checked.is_another() {
            return Err(Problem::AnotherDevice);
        }
        let refusal = error.get_ref().and_then(|inner| inner.downcast_ref::<rustls::Error>());
        return Err(match refusal {
            Some(refusal) => Problem::NotSecure(format!("{refusal}; {}", checked.describe())),
            None => error.into(),
        });
    }
    Ok((StreamOwned::new(secure, plain), checked))
}

pub struct Connection {
    stream: Stream,
    serial: String,
    buffer: Vec<u8>,
    pub fingerprint: String,
}

impl Connection {
    /// Connects, checks that it's the right printer, and only then logs in.
    pub fn open(address: (&str, u16), serial: &str, access_code: &str, pin: &str) -> Result<Self, Problem> {
        let (stream, checked) = shake_hands(address, pin)?;
        let fingerprint = checked.fingerprint().ok_or(Problem::OddReply)?;
        let mut connection = Self { stream, serial: serial.to_owned(), buffer: Vec::new(), fingerprint };
        connection.say(&Say::LogIn { client: &format!("printshop-{}", new_id(8)), access_code })?;
        match connection.hear()? {
            Some(Heard::LoggedIn) => {}
            Some(Heard::LoginRefused) => return Err(Problem::WrongCode),
            Some(_) => return Err(Problem::OddReply),
            None => return Err(Problem::Network(ErrorKind::TimedOut.into())),
        }
        let serial = connection.serial.clone();
        connection.say(&Say::Subscribe { serial: &serial })?;
        connection.stream.sock.set_read_timeout(Some(READ_TIMEOUT))?;
        Ok(connection)
    }

    pub fn ask_for_status(&mut self) -> Result<(), Problem> {
        let serial = self.serial.clone();
        self.say(&Say::AskForStatus { serial: &serial })
    }

    pub fn ping(&mut self) -> Result<(), Problem> {
        self.say(&Say::Ping)
    }

    fn say(&mut self, what: &Say) -> Result<(), Problem> {
        self.stream.write_all(&what.to_bytes())?;
        Ok(self.stream.flush()?)
    }

    /// The next thing the printer says, or None if it said nothing for a while.
    pub fn hear(&mut self) -> Result<Option<Heard>, Problem> {
        let mut received = [0; 16 * 1024];
        loop {
            if let Some(heard) = mqtt::take(&mut self.buffer)? {
                return Ok(Some(heard));
            }
            match self.stream.read(&mut received) {
                Ok(0) => return Err(Problem::Closed),
                Ok(count) => self.buffer.extend(&received[..count]),
                Err(error) => match error.kind() {
                    ErrorKind::WouldBlock | ErrorKind::TimedOut => return Ok(None),
                    ErrorKind::Interrupted => {}
                    _ => return Err(error.into()),
                },
            }
        }
    }
}

/// The report in a message, if there's one that can be read.
pub fn report_in(message: &[u8]) -> Option<Object> {
    match serde_json::from_slice(message).ok()? {
        Value::Object(mut message) => message.get_mut("print")?.as_object_mut().map(std::mem::take),
        _ => None,
    }
}

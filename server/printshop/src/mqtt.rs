//! Just enough MQTT 3.1.1 to log in to a printer, subscribe, and ask for a status report.

use crate::connection::Problem;

const LARGEST_PACKET: usize = 4_000_000;
const KEEP_ALIVE: u16 = 60;
const USERNAME_PASSWORD_CLEAN: u8 = 0xC2;

// Kinds of packets, in the high half of the first byte
const CONNECT: u8 = 0x10;
const CONNACK: u8 = 0x20;
const PUBLISH: u8 = 0x30;
const SUBSCRIBE: u8 = 0x82;
const PINGREQ: u8 = 0xC0;

/// Everything printshop can say to a printer. There's no way to send it anything else.
#[derive(Debug)]
pub enum Say<'a> {
    LogIn {
        client: &'a str,
        access_code: &'a str,
    },
    Subscribe {
        serial: &'a str,
    },
    /// "Tell me your full status": the only message printshop ever publishes.
    AskForStatus {
        serial: &'a str,
    },
    Ping,
}

/// What the printer said.
#[derive(Debug, PartialEq, Eq)]
pub enum Heard {
    LoggedIn,
    LoginRefused,
    /// The contents of a message, which should be JSON.
    Message(Vec<u8>),
    Other,
}

impl Say<'_> {
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut body = Vec::new();
        let kind = match self {
            Self::LogIn { client, access_code } => {
                string(&mut body, "MQTT");
                body.extend([4, USERNAME_PASSWORD_CLEAN]);
                body.extend(KEEP_ALIVE.to_be_bytes());
                for part in [client, "bblp", access_code] {
                    string(&mut body, part);
                }
                CONNECT
            }
            Self::Subscribe { serial } => {
                body.extend([0, 1]);
                string(&mut body, &format!("device/{serial}/report"));
                body.push(0);
                SUBSCRIBE
            }
            Self::AskForStatus { serial } => {
                string(&mut body, &format!("device/{serial}/request"));
                body.extend(br#"{"pushing": {"sequence_id": "0", "command": "pushall"}}"#);
                PUBLISH
            }
            Self::Ping => PINGREQ,
        };
        let mut packet = vec![kind];
        packet.extend(length(body.len()));
        packet.extend(body);
        packet
    }
}

/// Text, after its length in two bytes. All of it is a serial, an access code or our own, so none comes near the limit.
fn string(body: &mut Vec<u8>, value: &str) {
    let value = &value.as_bytes()[..value.len().min(usize::from(u16::MAX))];
    body.extend((value.len() as u16).to_be_bytes());
    body.extend(value);
}

/// MQTT's variable-length number: seven bits to a byte, with the top bit set on all but the last.
fn length(mut size: usize) -> Vec<u8> {
    let mut encoded = Vec::new();
    loop {
        let low = (size % 128) as u8;
        size /= 128;
        encoded.push(if size > 0 { low | 0x80 } else { low });
        if size == 0 {
            return encoded;
        }
    }
}

/// Takes the first packet out of the buffer, once it's whole.
pub fn take(buffer: &mut Vec<u8>) -> Result<Option<Heard>, Problem> {
    let Some((kind, body)) = take_packet(buffer)? else { return Ok(None) };
    Ok(Some(match (kind, body.as_slice()) {
        (CONNACK, [_, 0, ..]) => Heard::LoggedIn,
        (CONNACK, [_, _, ..]) => Heard::LoginRefused,
        (PUBLISH, [high, low, rest @ ..]) => {
            let topic = usize::from(u16::from_be_bytes([*high, *low]));
            rest.get(topic..).map_or(Heard::Other, |message| Heard::Message(message.to_vec()))
        }
        _ => Heard::Other,
    }))
}

fn take_packet(buffer: &mut Vec<u8>) -> Result<Option<(u8, Vec<u8>)>, Problem> {
    let (mut size, mut start) = (0, 1);
    loop {
        if start > 4 {
            return Err(Problem::BadData);
        }
        let Some(&byte) = buffer.get(start) else { return Ok(None) };
        size |= usize::from(byte & 0x7F) << (7 * (start - 1));
        start += 1;
        if byte & 0x80 == 0 {
            break;
        }
    }
    if size > LARGEST_PACKET {
        return Err(Problem::BadData);
    }
    if buffer.len() < start + size {
        return Ok(None);
    }
    let packet: Vec<u8> = buffer.drain(..start + size).collect();
    Ok(Some((packet[0] & 0xF0, packet[start..].to_vec())))
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::prelude::{BASE64_STANDARD, Engine};
    use serde_json::{Value, json};

    /// What today's server makes of the same packets.
    #[test]
    fn packets_are_taken_apart_as_always() {
        let recorded: Value =
            serde_json::from_str(include_str!("../../rules/tests/recorded/printer.json")).expect("it's JSON");
        let sent = |bytes: &[u8]| json!({"base64": BASE64_STANDARD.encode(bytes)});
        let mut checked = 0;
        for case in recorded["cases"].as_array().into_iter().flatten() {
            let given = &case["given"][0];
            let gives = match case["call"].as_str() {
                Some("mqtt.packet_length") => sent(&length(given.as_u64().unwrap() as usize)),
                Some("mqtt.take_packet") => {
                    let mut buffer = BASE64_STANDARD.decode(given["base64"].as_str().unwrap()).unwrap();
                    match take_packet(&mut buffer) {
                        Ok(packet) => {
                            packet.map_or(Value::Null, |(kind, body)| json!([kind, sent(&body), sent(&buffer)]))
                        }
                        Err(problem) => {
                            assert_eq!(case["refuses"], problem.said(""));
                            Value::Null
                        }
                    }
                }
                _ => continue,
            };
            checked += 1;
            assert_eq!(case.get("gives").unwrap_or(&Value::Null), &gives);
        }
        assert!(checked > 10);
    }

    #[test]
    fn a_packet_is_taken_once_its_whole() {
        for size in [5, 127, 128, 70_000] {
            let mut packet = vec![PUBLISH];
            packet.extend(length(size + 2));
            packet.extend(vec![0; size + 2]);
            let last = packet.pop().unwrap();
            assert_eq!(take(&mut packet).unwrap(), None);
            packet.push(last);
            packet.extend(b"next");
            assert_eq!(take(&mut packet).unwrap(), Some(Heard::Message(vec![0; size])));
            assert_eq!(packet, b"next");
        }
    }

    #[test]
    fn nonsense_is_an_error() {
        assert!(take(&mut b"\x30\xff\xff\xff\xff\xff".to_vec()).is_err());
        assert!(take(&mut b"\x30\xff\xff\xff\x7f".to_vec()).is_err()); // too big
        assert_eq!(take(&mut b"\x30\x03\x00\x09a".to_vec()).unwrap(), Some(Heard::Other)); // shorter than its topic
        assert_eq!(take(&mut b"\x20\x01\x00".to_vec()).unwrap(), Some(Heard::Other));
        assert_eq!(take(&mut b"\x20\x02\x00\x05".to_vec()).unwrap(), Some(Heard::LoginRefused));
    }

    /// The whole list, byte by byte, so that nothing else can slip in.
    #[test]
    fn this_is_all_that_can_be_said() {
        let said = [
            Say::LogIn { client: "printshop-1", access_code: "12345678" },
            Say::Subscribe { serial: "01P" },
            Say::AskForStatus { serial: "01P" },
            Say::Ping,
        ];
        let bytes: [&[u8]; 4] = [
            b"\x10\x27\x00\x04MQTT\x04\xc2\x00\x3c\x00\x0bprintshop-1\x00\x04bblp\x00\x0812345678",
            b"\x82\x15\x00\x01\x00\x11device/01P/report\x00",
            b"\x30\x4c\x00\x12device/01P/request{\"pushing\": {\"sequence_id\": \"0\", \"command\": \"pushall\"}}",
            b"\xc0\x00",
        ];
        for (say, bytes) in said.iter().zip(bytes) {
            let written = say.to_bytes();
            assert_eq!(written.len(), 2 + usize::from(written[1]), "{say:?}");
            assert_eq!(written[2..], bytes[2..], "{say:?}");
            assert_eq!(written[0], bytes[0], "{say:?}");
        }
    }
}

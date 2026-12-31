use serde::{Deserialize, Serialize};
use std::io::{self, Read, Write};
use uuid::Uuid;

pub const PROTOCOL_VERSION: u16 = 1;
pub const MAX_MESSAGE_BYTES: usize = 65_536;
pub const MAX_DEVICE_NAME_CHARS: usize = 128;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeviceRole {
    Teacher,
    Student,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DeviceIdentity {
    pub installation_id: Uuid,
    pub device_name: String,
    pub role: DeviceRole,
}

impl DeviceIdentity {
    pub fn is_valid(&self) -> bool {
        valid_uuid(&self.installation_id)
            && !self.device_name.trim().is_empty()
            && self.device_name.chars().count() <= MAX_DEVICE_NAME_CHARS
            && !self.device_name.chars().any(char::is_control)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    content = "payload",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum Message {
    Hello(DeviceIdentity),
    Ping { nonce: Uuid },
    Pong { nonce: Uuid },
    SessionAccepted,
    Goodbye,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Envelope {
    pub protocol_version: u16,
    pub message_id: Uuid,
    pub message: Message,
}

fn valid_uuid(value: &Uuid) -> bool {
    !value.is_nil() && value.get_version_num() == 4
}

fn invalid_data(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

impl Envelope {
    pub fn new(message: Message) -> Self {
        Self {
            protocol_version: PROTOCOL_VERSION,
            message_id: Uuid::new_v4(),
            message,
        }
    }

    pub fn validate(&self) -> io::Result<()> {
        if self.protocol_version != PROTOCOL_VERSION {
            return Err(invalid_data("Unsupported protocol version"));
        }

        if !valid_uuid(&self.message_id) {
            return Err(invalid_data("Invalid message identity"));
        }

        match &self.message {
            Message::Hello(identity) if !identity.is_valid() => {
                Err(invalid_data("Invalid device identity"))
            }
            Message::Ping { nonce } | Message::Pong { nonce } if !valid_uuid(nonce) => {
                Err(invalid_data("Invalid heartbeat nonce"))
            }
            _ => Ok(()),
        }
    }
}

/// Encodes a validated control message.
///
/// The first four bytes contain the payload length in
/// network byte order. The remaining bytes contain JSON.
pub fn encode_message(envelope: &Envelope) -> io::Result<Vec<u8>> {
    envelope.validate()?;

    let payload = serde_json::to_vec(envelope)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;

    if payload.is_empty() || payload.len() > MAX_MESSAGE_BYTES {
        return Err(invalid_data("Invalid message size"));
    }

    let mut frame = Vec::with_capacity(4 + payload.len());

    frame.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    frame.extend_from_slice(&payload);

    Ok(frame)
}

/// Writes one complete message to a transport.
///
/// Transport authentication and encryption are handled
/// independently by the networking layer.
pub fn write_message<W: Write>(writer: &mut W, envelope: &Envelope) -> io::Result<()> {
    let frame = encode_message(envelope)?;

    writer.write_all(&frame)?;
    writer.flush()
}

/// Reads exactly one bounded message from a transport.
///
/// The caller must configure transport deadlines.
pub fn read_message<R: Read>(reader: &mut R) -> io::Result<Envelope> {
    let mut header = [0u8; 4];

    reader.read_exact(&mut header)?;

    let length = u32::from_be_bytes(header) as usize;

    if length == 0 || length > MAX_MESSAGE_BYTES {
        return Err(invalid_data("Invalid frame length"));
    }

    let mut payload = vec![0u8; length];

    reader.read_exact(&mut payload)?;

    let envelope: Envelope = serde_json::from_slice(&payload)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;

    envelope.validate()?;

    Ok(envelope)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn student_identity() -> DeviceIdentity {
        DeviceIdentity {
            installation_id: Uuid::new_v4(),
            device_name: "PC-01".to_string(),
            role: DeviceRole::Student,
        }
    }

    #[test]
    fn hello_round_trip() {
        let message = Envelope::new(Message::Hello(student_identity()));

        let encoded = encode_message(&message).unwrap();
        let decoded = read_message(&mut Cursor::new(encoded)).unwrap();

        assert_eq!(message, decoded);
    }

    #[test]
    fn teacher_identity_is_supported() {
        let identity = DeviceIdentity {
            installation_id: Uuid::new_v4(),
            device_name: "Docente".to_string(),
            role: DeviceRole::Teacher,
        };

        assert!(identity.is_valid());
    }

    #[test]
    fn ping_round_trip() {
        let message = Envelope::new(Message::Ping {
            nonce: Uuid::new_v4(),
        });

        let encoded = encode_message(&message).unwrap();

        assert_eq!(read_message(&mut Cursor::new(encoded)).unwrap(), message);
    }

    #[test]
    fn pong_preserves_nonce() {
        let nonce = Uuid::new_v4();

        let message = Envelope::new(Message::Pong { nonce });

        let encoded = encode_message(&message).unwrap();
        let decoded = read_message(&mut Cursor::new(encoded)).unwrap();

        assert_eq!(decoded.message, Message::Pong { nonce });
    }

    #[test]
    fn goodbye_round_trip() {
        let message = Envelope::new(Message::Goodbye);
        let encoded = encode_message(&message).unwrap();

        assert_eq!(read_message(&mut Cursor::new(encoded)).unwrap(), message);
    }

    #[test]
    fn message_ids_are_distinct() {
        let first = Envelope::new(Message::Goodbye);
        let second = Envelope::new(Message::Goodbye);

        assert_ne!(first.message_id, second.message_id);
    }

    #[test]
    fn unsupported_version_is_rejected() {
        let mut message = Envelope::new(Message::Goodbye);

        message.protocol_version = PROTOCOL_VERSION + 1;

        assert!(encode_message(&message).is_err());
    }

    #[test]
    fn nil_message_id_is_rejected() {
        let mut message = Envelope::new(Message::Goodbye);

        message.message_id = Uuid::nil();

        assert!(encode_message(&message).is_err());
    }

    #[test]
    fn nil_installation_id_is_rejected() {
        let mut identity = student_identity();

        identity.installation_id = Uuid::nil();

        assert!(encode_message(&Envelope::new(Message::Hello(identity))).is_err());
    }

    #[test]
    fn empty_device_name_is_rejected() {
        let mut identity = student_identity();

        identity.device_name = "   ".to_string();

        assert!(!identity.is_valid());
    }

    #[test]
    fn excessive_device_name_is_rejected() {
        let mut identity = student_identity();

        identity.device_name = "A".repeat(MAX_DEVICE_NAME_CHARS + 1);

        assert!(!identity.is_valid());
    }

    #[test]
    fn control_characters_are_rejected() {
        let mut identity = student_identity();

        identity.device_name = "PC\n01".to_string();

        assert!(!identity.is_valid());
    }

    #[test]
    fn unicode_device_names_are_supported() {
        let mut identity = student_identity();

        identity.device_name = "Aula de informática".to_string();

        assert!(identity.is_valid());
    }

    #[test]
    fn invalid_nonce_is_rejected() {
        let message = Envelope::new(Message::Ping { nonce: Uuid::nil() });

        assert!(encode_message(&message).is_err());
    }

    #[test]
    fn empty_frame_is_rejected() {
        let mut reader = Cursor::new(0u32.to_be_bytes());

        assert!(read_message(&mut reader).is_err());
    }

    #[test]
    fn oversized_frame_is_rejected() {
        let length = (MAX_MESSAGE_BYTES + 1) as u32;

        let mut reader = Cursor::new(length.to_be_bytes());

        assert!(read_message(&mut reader).is_err());
    }

    #[test]
    fn truncated_header_is_rejected() {
        let mut reader = Cursor::new(vec![0u8; 2]);

        assert!(read_message(&mut reader).is_err());
    }

    #[test]
    fn truncated_payload_is_rejected() {
        let mut frame = 10u32.to_be_bytes().to_vec();

        frame.extend_from_slice(b"{}");

        assert!(read_message(&mut Cursor::new(frame)).is_err());
    }

    #[test]
    fn malformed_json_is_rejected() {
        let mut frame = 3u32.to_be_bytes().to_vec();

        frame.extend_from_slice(b"abc");

        assert!(read_message(&mut Cursor::new(frame)).is_err());
    }

    #[test]
    fn unknown_message_type_is_rejected() {
        let payload = serde_json::json!({
            "protocolVersion": PROTOCOL_VERSION,
            "messageId": Uuid::new_v4(),
            "message": {
                "type": "unknown_command"
            }
        });

        let bytes = serde_json::to_vec(&payload).unwrap();
        let mut frame = (bytes.len() as u32).to_be_bytes().to_vec();

        frame.extend_from_slice(&bytes);

        assert!(read_message(&mut Cursor::new(frame)).is_err());
    }

    #[test]
    fn consecutive_messages_are_read_independently() {
        let first = Envelope::new(Message::Ping {
            nonce: Uuid::new_v4(),
        });

        let second = Envelope::new(Message::Goodbye);

        let mut transport = Vec::new();

        write_message(&mut transport, &first).unwrap();
        write_message(&mut transport, &second).unwrap();

        let mut reader = Cursor::new(transport);

        assert_eq!(read_message(&mut reader).unwrap(), first);

        assert_eq!(read_message(&mut reader).unwrap(), second);
    }

    #[test]
    fn header_uses_network_byte_order() {
        let message = Envelope::new(Message::Goodbye);
        let frame = encode_message(&message).unwrap();

        let header: [u8; 4] = frame[..4].try_into().unwrap();

        assert_eq!(u32::from_be_bytes(header) as usize, frame.len() - 4);
    }
}

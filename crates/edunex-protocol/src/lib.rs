//! Protocolo y mensajes de Edunex.

pub mod wire;

pub use wire::{
    DeviceIdentity, DeviceRole, Envelope, MAX_MESSAGE_BYTES, Message, PROTOCOL_VERSION,
    encode_message, read_message, write_message,
};

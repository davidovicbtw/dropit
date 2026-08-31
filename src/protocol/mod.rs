//! Wire protocol definitions, framing codecs, and message structures.

pub mod codec;
pub mod messages;

pub use codec::{ProtocolCodec, MAX_FRAME_SIZE};
pub use messages::{FileMetadata, ProtocolMessage, TransferId, PROTOCOL_VERSION};

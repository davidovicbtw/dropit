//! Asynchronous framing and codec for Dropit protocol messages.
//!
//! Enforces length-prefixed framing (4-byte big-endian length prefix) with a maximum
//! frame limit (16 MiB) to prevent memory exhaustion attacks.

use crate::error::{DropitError, Result};
use crate::protocol::messages::ProtocolMessage;
use bytes::{Buf, BufMut, BytesMut};
use tokio_util::codec::{Decoder, Encoder};

/// Maximum allowed message frame size (16 MiB) to bound memory consumption.
pub const MAX_FRAME_SIZE: usize = 16 * 1024 * 1024;

/// Length of the frame header prefix in bytes (4 bytes for u32 length).
const HEADER_LEN: usize = 4;

/// Codec for encoding and decoding [`ProtocolMessage`] instances over async streams.
#[derive(Debug, Default, Clone)]
pub struct ProtocolCodec;

impl Decoder for ProtocolCodec {
    type Item = ProtocolMessage;
    type Error = DropitError;

    fn decode(&mut self, src: &mut BytesMut) -> Result<Option<Self::Item>> {
        if src.len() < HEADER_LEN {
            // Need more data to read frame length
            return Ok(None);
        }

        let mut length_bytes = [0u8; HEADER_LEN];
        length_bytes.copy_from_slice(&src[..HEADER_LEN]);
        let frame_len = u32::from_be_bytes(length_bytes) as usize;

        if frame_len > MAX_FRAME_SIZE {
            return Err(DropitError::Protocol(format!(
                "Frame size {frame_len} exceeds maximum allowed limit of {MAX_FRAME_SIZE} bytes"
            )));
        }

        if src.len() < HEADER_LEN + frame_len {
            // Full frame has not arrived yet; reserve space and wait
            src.reserve(HEADER_LEN + frame_len - src.len());
            return Ok(None);
        }

        // Advance buffer past header
        src.advance(HEADER_LEN);
        let frame_data = src.split_to(frame_len);

        let message: ProtocolMessage = serde_json::from_slice(&frame_data)?;
        Ok(Some(message))
    }
}

impl Encoder<ProtocolMessage> for ProtocolCodec {
    type Error = DropitError;

    fn encode(&mut self, item: ProtocolMessage, dst: &mut BytesMut) -> Result<()> {
        let serialized = serde_json::to_vec(&item)?;
        let len = serialized.len();

        if len > MAX_FRAME_SIZE {
            return Err(DropitError::Protocol(format!(
                "Outgoing frame size {len} exceeds maximum allowed limit of {MAX_FRAME_SIZE} bytes"
            )));
        }

        dst.reserve(HEADER_LEN + len);
        dst.put_u32(len as u32);
        dst.put_slice(&serialized);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identity::DeviceId;
    use crate::protocol::messages::{FileMetadata, TransferId};

    #[test]
    fn test_codec_encode_decode_roundtrip() {
        let mut codec = ProtocolCodec;
        let mut buffer = BytesMut::new();

        let message = ProtocolMessage::TransferRequest {
            transfer_id: TransferId::generate(),
            sender_id: DeviceId::generate(),
            sender_name: "MacBook Pro".to_string(),
            total_bytes: 1048576,
            files: vec![FileMetadata {
                file_id: 1,
                relative_path: "data/report.pdf".to_string(),
                size: 1048576,
                sha256: "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
                    .to_string(),
            }],
        };

        codec
            .encode(message.clone(), &mut buffer)
            .expect("encode failed");

        let decoded = codec.decode(&mut buffer).expect("decode failed");
        assert_eq!(decoded, Some(message));
        assert!(buffer.is_empty());
    }

    #[test]
    fn test_codec_frame_size_overflow_protection() {
        let mut codec = ProtocolCodec;
        let mut buffer = BytesMut::new();

        // Put fake header indicating 32 MB frame
        buffer.put_u32(32 * 1024 * 1024);

        let result = codec.decode(&mut buffer);
        assert!(result.is_err());
    }
}

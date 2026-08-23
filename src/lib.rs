pub mod crc;
pub mod error;

pub use crc::{adler32, checksum_bytes, checksum_file, checksum_reader, crc32, Algorithm};
pub use error::CrcError;

use crate::error::CrcError;
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Algorithm {
    Crc32,
    Adler32,
}

impl Algorithm {
    pub fn parse(value: &str) -> Result<Self, CrcError> {
        match value.to_ascii_lowercase().as_str() {
            "crc32" | "crc-32" => Ok(Self::Crc32),
            "adler32" | "adler-32" => Ok(Self::Adler32),
            other => Err(CrcError::UnknownAlgorithm(other.to_string())),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Crc32 => "crc32",
            Self::Adler32 => "adler32",
        }
    }
}

fn crc32_update(mut crc: u32, byte: u8) -> u32 {
    crc ^= byte as u32;
    for _ in 0..8 {
        let mask = (crc & 1).wrapping_neg();
        crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
    }
    crc
}

pub fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFF;
    for &byte in data {
        crc = crc32_update(crc, byte);
    }
    !crc
}

pub fn adler32(data: &[u8]) -> u32 {
    let mut a = 1u32;
    let mut b = 0u32;
    for &byte in data {
        a = (a + byte as u32) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}

pub fn checksum_bytes(data: &[u8], algorithm: Algorithm) -> u32 {
    match algorithm {
        Algorithm::Crc32 => crc32(data),
        Algorithm::Adler32 => adler32(data),
    }
}

pub fn checksum_reader<R: Read>(reader: &mut R, algorithm: Algorithm) -> Result<u32, CrcError> {
    let mut buffer = [0u8; 8192];
    match algorithm {
        Algorithm::Crc32 => {
            let mut crc = 0xFFFF_FFFF;
            loop {
                let read = reader.read(&mut buffer)?;
                if read == 0 {
                    break;
                }
                for &byte in &buffer[..read] {
                    crc = crc32_update(crc, byte);
                }
            }
            Ok(!crc)
        }
        Algorithm::Adler32 => {
            let mut a = 1u32;
            let mut b = 0u32;
            loop {
                let read = reader.read(&mut buffer)?;
                if read == 0 {
                    break;
                }
                for &byte in &buffer[..read] {
                    a = (a + byte as u32) % 65521;
                    b = (b + a) % 65521;
                }
            }
            Ok((b << 16) | a)
        }
    }
}

pub fn checksum_file(path: &Path, algorithm: Algorithm) -> Result<u32, CrcError> {
    let file = File::open(path)?;
    let mut reader = BufReader::new(file);
    checksum_reader(&mut reader, algorithm)
}

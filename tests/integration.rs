use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use crcsum::{adler32, checksum_file, checksum_reader, crc32, Algorithm, CrcError};

#[test]
fn crc32_known_vector() {
    assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
}

#[test]
fn adler32_known_vector() {
    assert_eq!(adler32(b"123456789"), 0x091E_01DE);
}

#[test]
fn empty_input_has_expected_checksums() {
    assert_eq!(crc32(b""), 0);
    assert_eq!(adler32(b""), 1);
}

#[test]
fn checksum_file_matches_bytes() {
    let path = temp_file_path("crcsum");
    let mut file = fs::File::create(&path).expect("create temp file");
    file.write_all(b"123456789").expect("write temp file");
    drop(file);

    assert_eq!(checksum_file(&path, Algorithm::Crc32).unwrap(), 0xCBF4_3926);
    assert_eq!(checksum_file(&path, Algorithm::Adler32).unwrap(), 0x091E_01DE);

    fs::remove_file(path).expect("remove temp file");
}

#[test]
fn checksum_reader_matches_bytes() {
    let mut cursor = std::io::Cursor::new(b"123456789");
    assert_eq!(
        checksum_reader(&mut cursor, Algorithm::Crc32).unwrap(),
        0xCBF4_3926
    );
}

#[test]
fn unknown_algorithm_reports_name() {
    let error = Algorithm::parse("sha256").unwrap_err();
    match error {
        CrcError::UnknownAlgorithm(name) => assert_eq!(name, "sha256"),
        other => panic!("unexpected error: {other:?}"),
    }
}

fn temp_file_path(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock before epoch")
        .as_nanos();
    std::env::temp_dir().join(format!("{label}-{}-{nanos}.bin", std::process::id()))
}

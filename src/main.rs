use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use crcsum::{checksum_file, Algorithm, CrcError};

const USAGE: &str = "Usage: crcsum <file> [--algo crc32|adler32]\n\nCompute a CRC32 or Adler-32 checksum for a file.\n";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::from(1)
        }
    }
}

fn run() -> Result<(), CrcError> {
    let mut args = env::args().skip(1);
    let mut path: Option<PathBuf> = None;
    let mut algorithm = Algorithm::Crc32;

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                print!("{USAGE}");
                return Ok(());
            }
            "--algo" => {
                let value = args
                    .next()
                    .ok_or_else(|| CrcError::MissingValue("--algo".to_string()))?;
                algorithm = Algorithm::parse(&value)?;
            }
            _ if arg.starts_with("--algo=") => {
                algorithm = Algorithm::parse(&arg[7..])?;
            }
            _ if arg.starts_with('-') => {
                return Err(CrcError::UnknownArgument(arg));
            }
            _ => {
                if path.replace(PathBuf::from(arg)).is_some() {
                    return Err(CrcError::TooManyFiles);
                }
            }
        }
    }

    let path = path.ok_or(CrcError::MissingFile)?;
    let checksum = checksum_file(&path, algorithm)?;
    println!("{checksum:08x}  {}  {}", algorithm.name(), path.display());
    Ok(())
}

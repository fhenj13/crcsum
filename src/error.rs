use std::error::Error;
use std::fmt;
use std::io;

#[derive(Debug)]
pub enum CrcError {
    Io(io::Error),
    UnknownAlgorithm(String),
    MissingValue(String),
    UnknownArgument(String),
    MissingFile,
    TooManyFiles,
}

impl fmt::Display for CrcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(err) => write!(f, "I/O error: {err}"),
            Self::UnknownAlgorithm(name) => write!(f, "unknown algorithm: {name}"),
            Self::MissingValue(flag) => write!(f, "missing value for {flag}"),
            Self::UnknownArgument(arg) => write!(f, "unknown argument: {arg}"),
            Self::MissingFile => write!(f, "missing input file"),
            Self::TooManyFiles => write!(f, "expected exactly one input file"),
        }
    }
}

impl Error for CrcError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io(err) => Some(err),
            _ => None,
        }
    }
}

impl From<io::Error> for CrcError {
    fn from(err: io::Error) -> Self {
        Self::Io(err)
    }
}

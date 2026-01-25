use std::fmt;

#[derive(Debug)]
pub enum Error {
    UnsafePath(String),
    CommandFailed(&'static str, Option<i32>),
    UnknownFormat(String),
    Cli(String),
    Io(std::io::Error),
    Utf8(std::string::FromUtf8Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::UnsafePath(path) => {
                write!(f, "zip entry escapes extraction root: {path}")
            }
            Error::CommandFailed(cmd, status) => {
                write!(f, "command failed: {cmd} (status={status:?})")
            }
            Error::UnknownFormat(name) => {
                write!(f, "unknown archive format: {name}")
            }
            Error::Cli(msg) => write!(f, "{msg}"),
            Error::Io(err) => write!(f, "{err}"),
            Error::Utf8(err) => write!(f, "{err}"),
        }
    }
}
impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Io(err) => Some(err),
            Error::Utf8(err) => Some(err),
            _ => None,
        }
    }
}

impl From<std::io::Error> for Error {
    fn from(err: std::io::Error) -> Self {
        Error::Io(err)
    }
}

impl From<std::string::FromUtf8Error> for Error {
    fn from(err: std::string::FromUtf8Error) -> Self {
        Error::Utf8(err)
    }
}

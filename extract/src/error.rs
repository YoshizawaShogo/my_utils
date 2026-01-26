use std::fmt;

#[derive(Debug)]
pub enum Error {
    UnsafePath(String),

    CommandFailed {
        cmd: &'static str,
        status: Option<i32>,
        stderr: Option<String>,
    },

    UnknownFormat(String),

    /// CLI / sandbox / runner 由来のエラー
    Sandbox(String),

    Io(std::io::Error),
    Utf8(std::string::FromUtf8Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::UnsafePath(path) => {
                write!(f, "zip entry escapes extraction root: {path}")
            }
            Error::CommandFailed {
                cmd,
                status,
                stderr,
            } => {
                write!(f, "command failed: {cmd} (status={status:?})")?;
                if let Some(msg) = stderr {
                    write!(f, ": {msg}")?;
                }
                Ok(())
            }
            Error::UnknownFormat(name) => {
                write!(f, "unknown archive format: {name}")
            }
            Error::Sandbox(msg) => write!(f, "{msg}"),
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

/// run_sandbox / runner 用
impl From<String> for Error {
    fn from(msg: String) -> Self {
        Error::Sandbox(msg)
    }
}

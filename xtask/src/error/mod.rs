use std::io;

#[derive(Debug)]
pub enum XTaskError {
    IOError(io::Error),
    UsageError,
    InvalidAction,
}

impl std::fmt::Display for XTaskError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            XTaskError::IOError(err) => {
                let msg = err.to_string();

                write!(f, "I/O Error: {}", msg)
            }
            XTaskError::UsageError => write!(
                f,
                "Usage: cargo xtask [action_type] category/challenge_name"
            ),
            XTaskError::InvalidAction => write!(f, "The Action Provided is not valid"),
        }
    }
}

impl std::error::Error for XTaskError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match *self {
            XTaskError::IOError(ref err) => Some(err),
            _ => None,
        }
    }
}

impl From<io::Error> for XTaskError {
    fn from(err: io::Error) -> Self {
        XTaskError::IOError(err)
    }
}

use inflector::Inflector;

#[derive(Debug, thiserror::Error)]
pub enum ExecutionError {
    #[error("Internal io error: {0}")]
    IoError(#[from] std::io::Error),
    #[error("Internal error: no name in validation")]
    NoValidationName,
    #[cfg(feature = "clap3")]
    #[error("Internal match error: {0}")]
    MatchError(clap3::Error),
    #[cfg(feature = "clap4")]
    #[error("Internal match error: {0}")]
    MatchError(clap4::Error),
    #[error("Internal error: no child stdout or stderr")]
    NoStdoutOrStderr,
    #[error("Validation error in {}: '{}'", .name, .message)]
    ValidationError { name: String, message: String },
    #[error("{0}")]
    GuiError(String),
}

#[cfg(feature = "clap3")]
impl From<clap3::Error> for ExecutionError {
    fn from(err: clap3::Error) -> Self {
        match clap3::Error::kind(&err) {
            clap3::ErrorKind::ValueValidation => {
                if let Some(name) = err.info[0]
                    .split_once('<')
                    .and_then(|(_, suffix)| suffix.split_once('>'))
                    .map(|(prefix, _)| prefix.to_sentence_case())
                {
                    Self::ValidationError {
                        name,
                        message: err.info[2].clone(),
                    }
                } else {
                    Self::NoValidationName
                }
            }
            _ => Self::MatchError(err),
        }
    }
}

#[cfg(feature = "clap4")]
impl From<clap4::Error> for ExecutionError {
    fn from(err: clap4::Error) -> Self {
        use clap4::error::{ContextKind, ContextValue};
        match err.kind() {
            clap4::error::ErrorKind::ValueValidation => {
                let name = err
                    .context()
                    .find(|(k, _)| *k == ContextKind::InvalidArg)
                    .and_then(|(_, v)| {
                        if let ContextValue::String(s) = v {
                            Some(
                                s.trim_start_matches('-')
                                    .replace('-', " ")
                                    .to_sentence_case(),
                            )
                        } else {
                            None
                        }
                    });
                let message = err
                    .context()
                    .find(|(k, _)| *k == ContextKind::InvalidValue)
                    .and_then(|(_, v)| {
                        if let ContextValue::String(s) = v {
                            Some(s.clone())
                        } else {
                            None
                        }
                    })
                    .unwrap_or_else(|| err.to_string());
                match name {
                    Some(name) => Self::ValidationError { name, message },
                    None => Self::NoValidationName,
                }
            }
            _ => Self::MatchError(err),
        }
    }
}

impl From<String> for ExecutionError {
    fn from(str: String) -> Self {
        Self::GuiError(str)
    }
}

impl From<&str> for ExecutionError {
    fn from(str: &str) -> Self {
        Self::GuiError(str.to_string())
    }
}

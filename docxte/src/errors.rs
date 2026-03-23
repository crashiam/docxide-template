#[derive(Debug)]
pub enum DocxteError {
    IoError(std::io::Error),
    TemplateError(String),
}

impl std::fmt::Display for DocxteError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::IoError(e) => write!(f, "Io error: {}", e),
            Self::TemplateError(e) => write!(f, "Template error: {}", e),
        }
    }
}

impl std::error::Error for DocxteError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::IoError(e) => Some(e),
            Self::TemplateError(_) => None,
        }
    }
}

impl From<std::io::Error> for DocxteError {
    fn from(e: std::io::Error) -> Self {
        Self::IoError(e)
    }
}

impl From<zip::result::ZipError> for DocxteError {
    fn from(e: zip::result::ZipError) -> Self {
        match e {
            zip::result::ZipError::Io(e) => Self::IoError(e),
            other => Self::TemplateError(other.to_string()),
        }
    }
}

impl From<std::string::FromUtf8Error> for DocxteError {
    fn from(e: std::string::FromUtf8Error) -> Self {
        Self::TemplateError(e.to_string())
    }
}

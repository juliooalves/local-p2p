use thiserror::Error; 

#[derive(Debug, Error)]
pub enum AppError {

   #[error("Capture error {0}")]
    Capture(String),
   #[error("Encode error {0}")]
    Encode(String),
   #[error("Decode error {0}")]
    Decode(String),
   #[error("Transport error {0}")]
    Transport(String),
   #[error("Render error {0}")]
    Render(String),
}
pub type Result<T> = std::result::Result<T, AppError>;


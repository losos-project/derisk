//! Why there is no picture.

/// Why a picture was not decoded.
#[derive(Debug, thiserror::Error)]
pub enum Fault {
    /// The decoder could not be started or spoken to.
    #[error("the picture's decoder did not run: {0}")]
    Process(#[from] std::io::Error),
    /// The system calls could not be taken away, so nothing was decoded.
    #[error("the picture's decoder could not be locked in: {0}")]
    Cell(String),
    /// The decoder answered with something other than a picture, or ended.
    #[error("the picture is damaged")]
    Damaged,
}

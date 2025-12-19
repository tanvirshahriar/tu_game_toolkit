use thiserror::Error;

pub type Result<T> = std::result::Result<T, TUGameError>;

#[derive(Debug, Error)]
pub enum TUGameError {
    #[error("invalid number of players: {0} (must be 1..=63)")]
    InvalidPlayerCount(usize),

    #[error("invalid coalition bitmask {mask:#x} for n={n}")]
    InvalidCoalitionMask { mask: u64, n: usize },

    #[error("characteristic function table must have length 2^n (= {expected}), got {got}")]
    InvalidValueTableLen { expected: usize, got: usize },

    #[error("player id {0} out of range for n={1}")]
    PlayerOutOfRange(usize, usize),

    #[error("requested operation requires feature '{0}'")]
    FeatureRequired(&'static str),

    #[error("numerical error: {0}")]
    Numerical(&'static str),
}

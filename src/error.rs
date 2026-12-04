#[derive(Debug, thiserror::Error)]
pub enum DbError {
    #[error("Unsupported database URL")]
    InvalidUrl,
    #[error("Database unavailable")]
    Unavailable,
    #[error("SQLite requires a closed, consistent database copy")]
    UnsafeSnapshot,
    #[error("Unsupported database revision")]
    RevisionMismatch,
    #[error("Database read failed")]
    QueryFailed,
}

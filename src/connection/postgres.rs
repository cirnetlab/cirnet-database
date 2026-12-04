use sqlx::ConnectOptions;
use sqlx::postgres::PgConnectOptions;

use crate::DbError;

pub(crate) fn postgres_options(url: &str) -> Result<PgConnectOptions, DbError> {
    let normalized;
    let url = if let Some(rest) = url.strip_prefix("postgresql+psycopg://") {
        normalized = format!("postgresql://{rest}");
        &normalized
    } else if url.starts_with("postgresql://") || url.starts_with("postgres://") {
        url
    } else {
        return Err(DbError::InvalidUrl);
    };
    url.parse::<PgConnectOptions>()
        .map(ConnectOptions::disable_statement_logging)
        .map_err(|_| DbError::InvalidUrl)
}

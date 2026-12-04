use std::fs;
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use sqlx::postgres::PgConnection;
use sqlx::{Connection, Executor};
use tokio::process::Command;
use tokio::time::timeout;
use url::Url;

use super::output::Output;
use super::{AdminError, SQL_BUDGET, TRANSFER_BUDGET};
use crate::connection::postgres_options;

#[derive(Clone)]
struct PgSelection {
    host: String,
    port: String,
    user: String,
    password: String,
    name: String,
    sslmode: Option<String>,
}

fn decode(value: &str) -> Result<String, AdminError> {
    percent_encoding::percent_decode_str(value)
        .decode_utf8()
        .map(|text| text.into_owned())
        .map_err(|_| AdminError::InvalidInput)
}

impl PgSelection {
    fn parse(url: &str) -> Result<Self, AdminError> {
        let normalized;
        let url = if let Some(rest) = url.strip_prefix("postgresql+psycopg://") {
            normalized = format!("postgresql://{rest}");
            &normalized
        } else {
            url
        };
        let url = Url::parse(url).map_err(|_| AdminError::InvalidInput)?;
        if !matches!(url.scheme(), "postgres" | "postgresql") || url.fragment().is_some() {
            return Err(AdminError::InvalidInput);
        }
        let host = url
            .host_str()
            .ok_or(AdminError::InvalidInput)?
            .trim_matches(['[', ']']);
        let name = url
            .path()
            .strip_prefix('/')
            .ok_or(AdminError::InvalidInput)?;
        let mut sslmode = None;
        for (setting, value) in url.query_pairs() {
            if setting != "sslmode"
                || sslmode.is_some()
                || !matches!(
                    value.as_ref(),
                    "disable" | "prefer" | "require" | "verify-ca" | "verify-full"
                )
            {
                return Err(AdminError::InvalidInput);
            }
            sslmode = Some(value.into_owned());
        }
        let user = decode(url.username())?;
        let password = decode(url.password().unwrap_or_default())?;
        let name = decode(name)?;
        if user.is_empty() || !valid_schema_database_name(&name) {
            return Err(AdminError::InvalidInput);
        }
        Ok(Self {
            host: host.to_owned(),
            port: url.port().unwrap_or(5432).to_string(),
            user,
            password,
            name,
            sslmode,
        })
    }

    fn tool(&self, binary: &Path, expected: &str) -> Result<Command, AdminError> {
        let executable = binary.file_name().and_then(|stem| stem.to_str());
        if !binary.is_absolute()
            || !binary.is_file()
            || !executable.is_some_and(|name| {
                name.eq_ignore_ascii_case(expected)
                    || name
                        .strip_suffix(".exe")
                        .is_some_and(|stem| stem.eq_ignore_ascii_case(expected))
            })
        {
            return Err(AdminError::InvalidInput);
        }
        let mut command = Command::new(binary);
        command
            .env_clear()
            .kill_on_drop(true)
            .env("PGHOST", &self.host)
            .env("PGPORT", &self.port)
            .env("PGUSER", &self.user)
            .env("PGPASSWORD", &self.password)
            .env("PGDATABASE", &self.name)
            .env("PGCONNECT_TIMEOUT", "5")
            .env("PGCLIENTENCODING", "UTF8")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        if let Some(sslmode) = &self.sslmode {
            command.env("PGSSLMODE", sslmode);
        }
        #[cfg(windows)]
        if let Some(root) = std::env::var_os("SystemRoot") {
            command.env("SystemRoot", root);
        }
        Ok(command)
    }
}

fn valid_schema_database_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 63
        && name.as_bytes()[0].is_ascii_lowercase()
        && name
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
}

/// Create a new database with the connected role as its owner.
/// The caller supplies the PostgreSQL administrative connection explicitly.
pub async fn provision_postgres(admin: &str, name: &str) -> Result<(), AdminError> {
    if !valid_schema_database_name(name) || matches!(name, "postgres" | "template0" | "template1") {
        return Err(AdminError::InvalidInput);
    }
    let options = postgres_options(admin)?;
    timeout(SQL_BUDGET, async {
        let mut connection = PgConnection::connect_with(&options)
            .await
            .map_err(|_| AdminError::Failed)?;
        connection
            .execute(format!(r#"CREATE DATABASE "{name}" TEMPLATE template0"#).as_str())
            .await
            .map_err(|_| AdminError::Failed)?;
        Ok(())
    })
    .await
    .map_err(|_| AdminError::TimedOut)?
}

async fn run(command: &mut Command) -> Result<(), AdminError> {
    let mut child = command.spawn().map_err(|_| AdminError::Failed)?;
    match timeout(TRANSFER_BUDGET, child.wait()).await {
        Ok(Ok(status)) if status.success() => Ok(()),
        Ok(_) => Err(AdminError::Failed),
        Err(_) => {
            let _ = timeout(Duration::from_secs(5), child.kill()).await;
            Err(AdminError::TimedOut)
        }
    }
}

/// Write a PostgreSQL custom-format backup with the selected pg_dump.
pub async fn backup_postgres(
    url: &str,
    destination: &Path,
    pg_dump: &Path,
) -> Result<(), AdminError> {
    let selection = PgSelection::parse(url)?;
    let output = Output::new(destination)?;
    let mut command = selection.tool(pg_dump, "pg_dump")?;
    command
        .args([
            "--no-password",
            "--format=custom",
            "--no-owner",
            "--no-privileges",
            "--file",
        ])
        .arg(&output.temporary);
    run(&mut command).await?;
    if fs::metadata(&output.temporary)
        .map_err(|_| AdminError::Failed)?
        .len()
        == 0
    {
        return Err(AdminError::Integrity);
    }
    output.publish()
}

/// Restore to a newly provisioned database, with no destructive overwrite.
/// An unsuccessful restore leaves the new, normally empty database for review.
pub async fn restore_postgres(
    admin: &str,
    name: &str,
    backup: &Path,
    pg_restore: &Path,
) -> Result<(), AdminError> {
    if !backup.is_absolute() || !backup.symlink_metadata().is_ok_and(|item| item.is_file()) {
        return Err(AdminError::InvalidInput);
    }
    let mut selection = PgSelection::parse(admin)?;
    selection.name = name.to_owned();
    let mut command = selection.tool(pg_restore, "pg_restore")?;
    provision_postgres(admin, name).await?;
    command
        .args([
            "--no-password",
            "--exit-on-error",
            "--single-transaction",
            "--no-owner",
            "--no-privileges",
            "--dbname",
            name,
            "--",
        ])
        .arg(backup);
    run(&mut command).await
}

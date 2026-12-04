use std::path::Path;

use cirnet_database::admin;

const USAGE: &str = "cirnet-database <health|inventory|optimize|backup|restore|provision>
  health
  inventory
  optimize
  backup sqlite OUTPUT
  restore sqlite INPUT OUTPUT
  backup postgres OUTPUT ABSOLUTE_PG_DUMP
  restore postgres NEW_DATABASE INPUT ABSOLUTE_PG_RESTORE
  provision NEW_DATABASE

Set CIRNET_DATABASE_URL for every command except SQLite restore.";

fn selected_database() -> Result<String, &'static str> {
    std::env::var("CIRNET_DATABASE_URL").map_err(|_| "CIRNET_DATABASE_URL is required")
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> std::process::ExitCode {
    match run().await {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            std::process::ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<(), Box<dyn std::error::Error>> {
    if std::env::args_os().len() > 6 {
        return Err(USAGE.into());
    }
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|arg| arg.into_string().map_err(|_| "Expected UTF-8 arguments"))
        .collect::<Result<_, _>>()?;
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["--help"] | ["-h"] => println!("{USAGE}"),
        ["--version"] => println!("cirnet-database {}", env!("CARGO_PKG_VERSION")),
        ["health"] => println!(
            "read_only=true query_ms={:.3}",
            admin::health(&selected_database()?).await?.as_secs_f64() * 1000.0
        ),
        ["inventory"] => {
            let report = admin::inventory(&selected_database()?).await?;
            println!("backend={} tables={}", report.backend, report.tables.len());
            for name in report.tables {
                // Escape control characters in database-owned identifiers.
                println!("{name:?}");
            }
        }
        ["optimize"] => admin::optimize(&selected_database()?).await?,
        ["backup", "sqlite", output] => {
            admin::backup_sqlite(&selected_database()?, Path::new(output)).await?
        }
        ["restore", "sqlite", input, output] => {
            admin::restore_sqlite(Path::new(input), Path::new(output)).await?
        }
        ["backup", "postgres", output, dump] => {
            admin::backup_postgres(&selected_database()?, Path::new(output), Path::new(dump))
                .await?
        }
        ["restore", "postgres", name, input, restore] => {
            admin::restore_postgres(
                &selected_database()?,
                name,
                Path::new(input),
                Path::new(restore),
            )
            .await?
        }
        ["provision", name] => admin::provision_postgres(&selected_database()?, name).await?,
        _ => return Err(USAGE.into()),
    }
    Ok(())
}

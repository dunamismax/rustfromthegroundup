//! Thin `clap` CLI entry point for Lesson 64: Capstone Key-Value Store.

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};

use l64_capstone_key_value_store::protocol::Response;
use l64_capstone_key_value_store::server::{KvClient, KvServer};
use l64_capstone_key_value_store::store::KvStore;
use l64_capstone_key_value_store::{run_benchmark, run_demo};

#[derive(Parser)]
#[command(
    name = "kvstore",
    about = "Lesson 64 capstone: persistent append-only key-value store server and CLI client"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Run the self-contained capstone walkthrough (crash recovery, compaction, TCP, bench)
    Demo,
    /// Start the TCP key-value server until interrupted
    Serve {
        /// Socket address to bind
        #[arg(long, default_value = "127.0.0.1:7100")]
        addr: String,
        /// Path to the append-only log file
        #[arg(long, default_value = "kv.log")]
        data: PathBuf,
    },
    /// Send PING to a running server
    Ping {
        #[arg(long, default_value = "127.0.0.1:7100")]
        addr: String,
    },
    /// Store or update a key-value pair on a running server
    Set {
        #[arg(long, default_value = "127.0.0.1:7100")]
        addr: String,
        key: String,
        value: String,
    },
    /// Fetch a key from a running server
    Get {
        #[arg(long, default_value = "127.0.0.1:7100")]
        addr: String,
        key: String,
    },
    /// Delete a key from a running server
    Del {
        #[arg(long, default_value = "127.0.0.1:7100")]
        addr: String,
        key: String,
    },
    /// Ask a running server to compact its append-only log
    Compact {
        #[arg(long, default_value = "127.0.0.1:7100")]
        addr: String,
    },
    /// Query key count and log size from a running server
    Stats {
        #[arg(long, default_value = "127.0.0.1:7100")]
        addr: String,
    },
    /// Run the local storage engine microbenchmark
    Bench {
        /// Number of SET and GET operations to time
        #[arg(long, default_value_t = 2000)]
        ops: usize,
    },
}

#[tokio::main]
async fn main() -> ExitCode {
    let cli = Cli::parse();
    let command = cli.command.unwrap_or(Command::Demo);

    match execute(command).await {
        Ok(output) => {
            if !output.is_empty() {
                println!("{output}");
            }
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

async fn execute(command: Command) -> Result<String, String> {
    match command {
        Command::Demo => run_demo().await,
        Command::Bench { ops } => {
            let report = run_benchmark(ops).map_err(|e| e.to_string())?;
            Ok(report.format_summary())
        }
        Command::Serve { addr, data } => {
            let store = KvStore::open(&data).map_err(|e| e.to_string())?;
            let stats = store.stats();
            let server = KvServer::bind(&addr, store)
                .await
                .map_err(|e| format!("failed to bind {addr}: {e}"))?;
            println!(
                "Listening on {} (data: {}, {} live keys, {} bytes) -- press Enter to stop.",
                server.local_addr(),
                data.display(),
                stats.live_keys,
                stats.log_bytes
            );
            let _ = tokio::task::spawn_blocking(|| {
                let mut line = String::new();
                let _ = std::io::stdin().read_line(&mut line);
            })
            .await;
            server
                .shutdown()
                .await
                .map_err(|e| format!("server shutdown error: {e}"))?;
            Ok("Server shut down cleanly.".to_string())
        }
        Command::Ping { addr } => {
            let mut client = KvClient::connect(&addr).await?;
            format_cli_response(client.ping().await?)
        }
        Command::Set { addr, key, value } => {
            let mut client = KvClient::connect(&addr).await?;
            format_cli_response(client.set(&key, &value).await?)
        }
        Command::Get { addr, key } => {
            let mut client = KvClient::connect(&addr).await?;
            format_cli_response(client.get(&key).await?)
        }
        Command::Del { addr, key } => {
            let mut client = KvClient::connect(&addr).await?;
            format_cli_response(client.del(&key).await?)
        }
        Command::Compact { addr } => {
            let mut client = KvClient::connect(&addr).await?;
            format_cli_response(client.compact().await?)
        }
        Command::Stats { addr } => {
            let mut client = KvClient::connect(&addr).await?;
            format_cli_response(client.stats().await?)
        }
    }
}

fn format_cli_response(resp: Response) -> Result<String, String> {
    match resp {
        Response::Pong => Ok("PONG".to_string()),
        Response::Ok => Ok("OK".to_string()),
        Response::Value(val) => Ok(val),
        Response::Deleted => Ok("DELETED".to_string()),
        Response::NotFound => Ok("NOT_FOUND".to_string()),
        Response::Compacted {
            before_bytes,
            after_bytes,
            live_keys,
        } => Ok(format!(
            "COMPACTED {before_bytes} -> {after_bytes} bytes ({live_keys} live keys)"
        )),
        Response::Stats {
            live_keys,
            log_bytes,
        } => Ok(format!("keys={live_keys} bytes={log_bytes}")),
        Response::Bye => Ok("BYE".to_string()),
        Response::Err(msg) => Err(msg),
    }
}

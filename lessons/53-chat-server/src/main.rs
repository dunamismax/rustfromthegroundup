//! Binary entry point for Lesson 53: Chat Server.

use clap::Parser;
use l53_chat_server::run_demo_session;
use l53_chat_server::server::ChatServer;
use std::io;
use std::process::ExitCode;

#[derive(Debug, Parser)]
#[command(
    name = "chat-server",
    about = "Async multi-client TCP chat server (Lesson 53)"
)]
struct Cli {
    /// Listen on this address (for example `127.0.0.1:7000`) instead of
    /// running the built-in two-client demonstration.
    #[arg(long, value_name = "ADDR")]
    serve: Option<String>,
}

async fn run(cli: Cli) -> io::Result<()> {
    if let Some(addr) = cli.serve {
        let server = ChatServer::start(&addr).await?;
        println!("Listening on {} -- press Enter to stop.", server.addr());
        let _ = tokio::task::spawn_blocking(|| {
            let mut line = String::new();
            let _ = std::io::stdin().read_line(&mut line);
        })
        .await;
        server.shutdown().await?;
        println!("Chat server shut down cleanly.");
        return Ok(());
    }

    for line in run_demo_session().await? {
        println!("{line}");
    }
    Ok(())
}

#[tokio::main]
async fn main() -> ExitCode {
    let cli = Cli::parse();
    if let Err(err) = run(cli).await {
        eprintln!("error: {err}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

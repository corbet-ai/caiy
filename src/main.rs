// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception
//! Command-line entry point for `caiy`.

use std::path::PathBuf;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "caiy",
    version,
    about = "Yard of the cai family: decided reasons, conventions and open plans"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Validate every governed document under a yard root.
    Check {
        #[arg(long, default_value = ".")]
        root: PathBuf,
    },
    /// List governed documents under a yard root.
    List {
        #[arg(long, default_value = ".")]
        root: PathBuf,
    },
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Command::Check { root } => {
            let entries = caiy::store::collect(&root)?;
            println!("ok: {} documents", entries.len());
        }
        Command::List { root } => {
            let entries = caiy::store::collect(&root)?;
            for entry in entries {
                println!(
                    "{}/{}  {}  {}  {}",
                    entry.section.dir_name(),
                    entry.name,
                    entry.sha256,
                    entry.bytes,
                    entry.description
                );
            }
        }
    }
    Ok(())
}

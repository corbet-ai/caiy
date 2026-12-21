// SPDX-License-Identifier: LGPL-3.0-only WITH LGPL-3.0-linking-exception
//! Command-line entry point for `caiy`.

use clap::Parser;

#[derive(Parser)]
#[command(
    name = "caiy",
    version,
    about = "Yard of the cai family: decided reasons, conventions and open plans"
)]
struct Cli {}

fn main() {
    let _ = Cli::parse();
}

use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
struct Cli {
    #[command(subcommand)]
    cmd: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    Dev,
    Build,
    Preview,
}

fn main() {
    let args = Cli::parse();

    match args.cmd {
        Command::Dev => {
            println!("Dev Command");

            todo!();
        }
        Command::Build => {
            println!("Build Command");

            todo!();
        }
        Command::Preview => {
            println!("Preview Command");

            todo!();
        }
    }
}

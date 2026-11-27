use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(name = "f75", about = "TUI and LCI for EPOMAKER x AULA F74 MAX")]
pub struct Cli {
    ///Launch TUI in mock mode without hardware
    #[arg(long)]
    pub mock: bool,

    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    ///List detected HID interfaces
    Info {
        ///Show every HID device on the system
        #[arg(long)]
        all: bool,
    },
}
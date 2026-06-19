use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "wg")]
pub struct Cli{
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    Show{
        interface: Option<String>
    },
    Prikey,
    Pubkey,
    Set{
        interface: String,
        #[arg(long)]
        private_key: Option<String>,
        #[arg(long)]
        listen_port: Option<u16>,
    },
}
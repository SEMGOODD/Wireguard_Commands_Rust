mod netlrs;
mod crypt;
mod cli;


use clap::{Parser};
use cli::{Cli, Commands};


fn main(){
    let cli = Cli::parse();
    
    match cli.command {
        Commands::Prikey => {
            crypt::generate_pri_key();
        }
        Commands::Pubkey => {
            crypt::generate_pub_key();
        }
        Commands::Show{ interface } => {
            let name = interface.unwrap_or_else(|| "wg0".to_string()); //set the default interface name wg0 in case the user didn't choose the name
            netlrs::get_wg_info(&name);
        }
        Commands::Set{ interface, private_key, listen_port } => {
            if let Some(pri_key) = private_key {
                let port = listen_port.unwrap_or(0);
                netlrs::set_wg_info(&interface, &pri_key, port);
            } else {
                println!("Error: private key is required.")
            }
        }
    }
}

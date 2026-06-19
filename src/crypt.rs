use rand::RngCore;
use base64::prelude::{BASE64_STANDARD, Engine};
use std::io;
use x25519_dalek::{StaticSecret, PublicKey};


pub fn generate_pri_key(){
    let mut key = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut key);
    let pri_key_str = BASE64_STANDARD.encode(key);
    println!("{}", pri_key_str);
}

pub fn generate_pub_key(){
    let mut buffer = String::new();
    io::stdin().read_line(&mut buffer).expect("Error while reading");
    let buffer = buffer.trim();

    let pri_bytes = BASE64_STANDARD.decode(buffer).expect("Decoding Error: Invalid Base64");
    let pri_key_base64 : [u8; 32] = pri_bytes.try_into().expect("Key should be 32 octects");

    let secret_key = StaticSecret::from(pri_key_base64);
    let pub_key = PublicKey::from(&secret_key);

    let pri_key_str = BASE64_STANDARD.encode(pub_key);
    println!("{}", pri_key_str);
}
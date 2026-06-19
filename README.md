wg-rust: a remake of the Standard Wireguard command built in Rust.

For creating private and public keys, I've used x25519-dalek for more security.

You must use a linux OS (for Netlink socket communication).

Ensure the wireguard module is downloaded in your machine using this command: sudo modprobe wireguard.

I've used this list of crates: clap, nlrs, x25519-dalek, base64 (for standard Wireguard key encoding).

Usage

Build the project using:
cargo build

Create an interface if no interface exist:
> sudo ip link add dev wg0 type wireguard

Generate a Private key:
> ./target/debug/wireguard_project prikey > private.key

Derive a Public key:
> cat private.key | ./target/debug/wireguard_project pubkey > public.key

Configure the interface created:
> sudo ./target/debug/wireguard_project set wg0 --private-key $(cat private.key) --listen-port 51820

Show the interface status:
> sudo ./target/debug/wireguard_project show wg0
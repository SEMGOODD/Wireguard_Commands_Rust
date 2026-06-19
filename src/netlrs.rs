use nlrs::socket::NetlinkSocket;
use nlrs::netlink::socket::NlSocketType;
use nlrs::genetlink::socket::GenericNetlinkSocket;
use nlrs::genetlink::socket::GenericRequestBuilder;
use nlrs::wireguard::{GetDeviceByNameMessageBuilder, WIREGUARD_FAMILY};
use nlrs::wireguard::{WireguardConfig, SetDeviceByNameMessageBuilder};
use base64::prelude::{BASE64_STANDARD, Engine};



// I don't understand, you've said this is the easiest project but to be honest, there are rare information (codes particularly) in rust to communicate with the kernel
// Thank God, I've found some codes in the crates

pub fn get_wg_info(interface_name: &str){
    let socket = NetlinkSocket::new_vectored(NlSocketType::NETLINK_GENERIC)
                .expect("Error while creating the netlink socket.");

    let mut wireguard_socket = GenericNetlinkSocket::from_netlink_socket(socket, WIREGUARD_FAMILY.to_string())
                .expect("Failed to bind wireguard Family.");

    let get_device: GetDeviceByNameMessageBuilder<_> = wireguard_socket.message_builder(interface_name.to_string());

    match get_device.call(){
        Ok(result) => {
            println!("Interface : {}", interface_name);
            println!("{:#?}", result);
        }
        Err(e) => {
            eprintln!("Error: {:?}", e)
        }
    }
}

pub fn set_wg_info(interface_name: &str, pri_key: &str, port: u16){
    let socket = NetlinkSocket::new_vectored(NlSocketType::NETLINK_GENERIC)
                .expect("Error while creating the netlink socket");
    let mut wireguard_socket = GenericNetlinkSocket::from_netlink_socket(socket, WIREGUARD_FAMILY.to_string())
                .expect("Failed to bind wireguard Family.");

    let pri_bytes = BASE64_STANDARD.decode(pri_key).expect("Decoding Error: Invalid Base64");
    let private_key : [u8; 32] = pri_bytes.try_into().expect("Key should be 32 octects."); 

    let wg_config = WireguardConfig{
        private_key,
        listen_port: port,
        peers: vec![], // I think to define a WireguardPeerParsed struct and make peers: Option<Vec<WireguardPeerParsed>>, but for a simple exercise I will let empty
    };

    let set_device: SetDeviceByNameMessageBuilder <_> = wireguard_socket.message_builder((interface_name.to_string(),wg_config));

    match set_device.call(){
        Ok(_) => println!("Configuration of {} updated !", interface_name),
        Err(e) => eprintln!("Error in Set: {:?}", e),
    };
}

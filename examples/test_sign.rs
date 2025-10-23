use hmac::{Hmac, Mac};
use sha2::Sha256;
use hex::encode as hex_encode;

fn sign(query: &str, secret: &str) -> String {
    let mut mac = <Hmac<Sha256>>::new_from_slice(secret.as_bytes()).expect("HMAC key");
    mac.update(query.as_bytes());
    hex_encode(mac.finalize().into_bytes())
}

fn main() {
    let secret = "testsecret";
    let query  = "recvWindow=5000&timestamp=123456789";
    let sig = sign(query, secret);
    println!("Signatur-Test: {}", sig);
}

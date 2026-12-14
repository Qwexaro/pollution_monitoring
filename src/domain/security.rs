use sha2::{Digest, Sha256};
use zeroize::Zeroize;

pub fn compute_sha256(input: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(input.as_bytes());
    format!("{:X}", hasher.finalize())
}

pub fn wipe_secret(secret: &mut String) {
    secret.zeroize();
}

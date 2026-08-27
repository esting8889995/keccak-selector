use crate::keccak::keccak256;

pub fn normalize(signature: &str) -> String {
    signature.chars().filter(|ch| !ch.is_whitespace()).collect()
}

pub fn selector(signature: &str) -> [u8; 4] {
    let normalized = normalize(signature);
    let digest = keccak256(normalized.as_bytes());
    [digest[0], digest[1], digest[2], digest[3]]
}

pub fn selector_hex(signature: &str) -> String {
    let bytes = selector(signature);
    format!(
        "0x{:02x}{:02x}{:02x}{:02x}",
        bytes[0], bytes[1], bytes[2], bytes[3]
    )
}

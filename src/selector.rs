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

#[cfg(test)]
mod tests {
    use super::{normalize, selector_hex};

    #[test]
    fn transfer_selector_matches_known_value() {
        assert_eq!(selector_hex("transfer(address,uint256)"), "0xa9059cbb");
    }

    #[test]
    fn balance_of_selector_matches_known_value() {
        assert_eq!(selector_hex("balanceOf(address)"), "0x70a08231");
    }

    #[test]
    fn approve_selector_matches_known_value() {
        assert_eq!(selector_hex("approve(address,uint256)"), "0x095ea7b3");
    }

    #[test]
    fn whitespace_is_removed_before_hashing() {
        assert_eq!(selector_hex(" transfer( address, uint256 ) "), "0xa9059cbb");
    }

    #[test]
    fn normalization_keeps_type_names() {
        assert_eq!(normalize("foo( uint256 )"), "foo(uint256)");
    }
}

const ROUND_CONSTANTS: [u64; 24] = [
    0x0000000000000001,
    0x0000000000008082,
    0x800000000000808a,
    0x8000000080008000,
    0x000000000000808b,
    0x0000000080000001,
    0x8000000080008081,
    0x8000000000008009,
    0x000000000000008a,
    0x0000000000000088,
    0x0000000080008009,
    0x000000008000000a,
    0x000000008000808b,
    0x800000000000008b,
    0x8000000000008089,
    0x8000000000008003,
    0x8000000000008002,
    0x8000000000000080,
    0x000000000000800a,
    0x800000008000000a,
    0x8000000080008081,
    0x8000000000008080,
    0x0000000080000001,
    0x8000000080008008,
];

const ROTATIONS: [u32; 25] = [
    0, 1, 62, 28, 27,
    36, 44, 6, 55, 20,
    3, 10, 43, 25, 39,
    41, 45, 15, 21, 8,
    18, 2, 61, 56, 14,
];

pub fn keccak256(input: &[u8]) -> [u8; 32] {
    let mut state = [0u64; 25];
    let rate = 136;
    let mut offset = 0;

    while offset + rate <= input.len() {
        for i in 0..rate {
            state[i / 8] ^= (input[offset + i] as u64) << (8 * (i % 8));
        }
        keccak_f(&mut state);
        offset += rate;
    }

    let mut block = [0u8; 136];
    let remaining = &input[offset..];
    block[..remaining.len()].copy_from_slice(remaining);
    block[remaining.len()] ^= 0x01;
    block[rate - 1] ^= 0x80;

    for i in 0..rate {
        state[i / 8] ^= (block[i] as u64) << (8 * (i % 8));
    }
    keccak_f(&mut state);

    let mut digest = [0u8; 32];
    for i in 0..32 {
        digest[i] = ((state[i / 8] >> (8 * (i % 8))) & 0xff) as u8;
    }
    digest
}

fn keccak_f(state: &mut [u64; 25]) {
    for round in 0..24 {
        let mut c = [0u64; 5];
        for x in 0..5 {
            c[x] = state[x] ^ state[x + 5] ^ state[x + 10] ^ state[x + 15] ^ state[x + 20];
        }

        let mut d = [0u64; 5];
        for x in 0..5 {
            d[x] = c[(x + 4) % 5] ^ c[(x + 1) % 5].rotate_left(1);
        }

        for x in 0..5 {
            for y in 0..5 {
                state[x + 5 * y] ^= d[x];
            }
        }

        let mut b = [0u64; 25];
        for x in 0..5 {
            for y in 0..5 {
                let index = x + 5 * y;
                let next_x = y;
                let next_y = (2 * x + 3 * y) % 5;
                b[next_x + 5 * next_y] = state[index].rotate_left(ROTATIONS[index]);
            }
        }

        for y in 0..5 {
            for x in 0..5 {
                let index = x + 5 * y;
                let next_one = (x + 1) % 5 + 5 * y;
                let next_two = (x + 2) % 5 + 5 * y;
                state[index] = b[index] ^ ((!b[next_one]) & b[next_two]);
            }
        }

        state[0] ^= ROUND_CONSTANTS[round];
    }
}

#[cfg(test)]
mod tests {
    use super::keccak256;

    fn hex(bytes: &[u8]) -> String {
        let mut out = String::with_capacity(bytes.len() * 2);
        for byte in bytes {
            out.push_str(&format!("{:02x}", byte));
        }
        out
    }

    #[test]
    fn empty_input_matches_known_digest() {
        assert_eq!(
            hex(&keccak256(b"")),
            "c5d2460186f7233c927e7db2dcc703c0e500b653ca82273b7bfad8045d85a470"
        );
    }

    #[test]
    fn abc_matches_known_digest() {
        assert_eq!(
            hex(&keccak256(b"abc")),
            "4e03657aea45a94fc7d47ba826c8d667c0d1e6e33a64a036ec44f58fa12d6c45"
        );
    }
}

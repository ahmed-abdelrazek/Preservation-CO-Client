//! The classic 128-byte XOR/rotation DAT transform, verified against the local
//! DatCryptor reference and the supplied 5065 itemtype.dat and Monster.dat.
//!
//! This operates on bytes and preserves their original encoding. It has no
//! authentication or format detection: GameMap.dat, binary MagicType.dat and
//! plaintext 5065 Server.dat must not be passed through it indiscriminately.

const KEY: [u8; 128] = [
    173, 107, 79, 251, 221, 184, 14, 9, 19, 51, 143, 245, 67, 9, 21, 136, 93, 128, 163, 69, 45, 66,
    8, 86, 128, 248, 25, 197, 136, 27, 62, 239, 129, 7, 48, 54, 149, 82, 0, 247, 253, 91, 92, 188,
    106, 38, 14, 178, 163, 103, 197, 93, 111, 220, 24, 138, 181, 224, 200, 133, 226, 62, 69, 141,
    139, 67, 116, 133, 84, 23, 176, 236, 16, 77, 15, 15, 41, 184, 230, 125, 66, 128, 143, 188, 28,
    118, 105, 58, 182, 165, 33, 134, 185, 41, 48, 192, 18, 69, 165, 79, 225, 175, 37, 209, 146, 46,
    48, 88, 73, 103, 165, 211, 132, 244, 137, 202, 252, 183, 4, 79, 204, 110, 172, 49, 212, 135, 7,
    114,
];

/// Encrypt a complete file with offset zero, or a chunk at its absolute file offset.
pub fn encrypt(bytes: &mut [u8], offset: usize) {
    transform(bytes, offset, true);
}

/// Decrypt a complete file with offset zero, or a chunk at its absolute file offset.
pub fn decrypt(bytes: &mut [u8], offset: usize) {
    transform(bytes, offset, false);
}

fn transform(bytes: &mut [u8], offset: usize, encrypting: bool) {
    let mut phase = offset % KEY.len();
    for byte in bytes {
        let rotation = (phase % 8) as u32;
        *byte = if encrypting {
            byte.rotate_left(rotation) ^ KEY[phase]
        } else {
            (*byte ^ KEY[phase]).rotate_right(rotation)
        };
        phase = (phase + 1) % KEY.len();
    }
}

#[cfg(test)]
#[path = "tests/dat.rs"]
mod tests;

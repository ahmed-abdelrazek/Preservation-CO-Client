//! Blowfish/CFB64 compatibility implementation; independently checked with OpenSSL.
use crate::Result;
use sha2::{Digest, Sha256};

/// Overwrites every byte in `bytes` using volatile writes so the compiler
/// cannot elide secret clearing on drop or error paths.
pub(crate) fn wipe_bytes(bytes: &mut [u8]) {
    for slot in bytes {
        // SAFETY: `slot` is a valid, aligned, exclusively borrowed byte.
        unsafe { std::ptr::write_volatile(slot, 0) };
    }
    std::sync::atomic::compiler_fence(std::sync::atomic::Ordering::SeqCst);
}

/// Overwrites every word in `words` using volatile writes so the compiler
/// cannot elide key-schedule clearing on drop.
pub(crate) fn wipe_words(words: &mut [u32]) {
    for slot in words {
        // SAFETY: `slot` is a valid, aligned, exclusively borrowed word.
        unsafe { std::ptr::write_volatile(slot, 0) };
    }
    std::sync::atomic::compiler_fence(std::sync::atomic::Ordering::SeqCst);
}

/// File fingerprints use exactly two lowercase digits per byte.
pub fn digest_hex(digest: sha2::digest::Output<Sha256>) -> String {
    use std::fmt::Write;
    let mut text = String::with_capacity(64);
    for byte in digest {
        write!(text, "{byte:02x}").expect("writing to String");
    }
    text
}

#[test]
fn fingerprint_preserves_zeroes_and_lowercase() {
    assert_eq!(
        digest_hex(Sha256::digest(b"abc")),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

pub const CLIENT_SHA: &str = "97ccc3276d46d46bb91ad62e758d1fb622c036f6224eed5ea7c121a80e550a89";
pub fn native_seed(bytes: &[u8]) -> Result<Blowfish> {
    if digest_hex(Sha256::digest(bytes)) != CLIENT_SHA {
        return Err("Original 5065 cipher reference fingerprint mismatch".into());
    }
    if bytes.get(0x135a34..0x135a44) != Some(PASSWORD_KEY.as_slice()) {
        return Err("Original password-key reference mismatch".into());
    }
    let table = bytes
        .get(0x136bc0..0x136bc0 + 1042 * 4)
        .ok_or("Missing initial Blowfish constants")?;
    let mut words = [0; 1042];
    for (word, chunk) in words.iter_mut().zip(table.as_chunks::<4>().0.iter()) {
        *word = u32::from_le_bytes(*chunk);
    }
    let result = Blowfish { words };
    if result.clone().keyed(&[0; 8])?.block([0; 8])
        != [0x4e, 0xf9, 0x97, 0x45, 0x61, 0x98, 0xdd, 0x78]
    {
        return Err("Original Blowfish reference check failed".into());
    }
    Ok(result)
}

pub fn bootstrap(seed: &Blowfish) -> Result<Cfb> {
    Ok(Cfb {
        cipher: seed.clone().keyed(b"DR654dt34trg4UI6")?,
        iv: [0; 8],
        index: 0,
    })
}
#[derive(Clone)]
pub struct Blowfish {
    pub words: [u32; 1042],
}
impl Drop for Blowfish {
    fn drop(&mut self) {
        wipe_words(&mut self.words);
    }
}
impl Blowfish {
    fn f(&self, x: u32) -> u32 {
        let b = x.to_be_bytes();
        (self.words[18 + b[0] as usize].wrapping_add(self.words[274 + b[1] as usize])
            ^ self.words[530 + b[2] as usize])
            .wrapping_add(self.words[786 + b[3] as usize])
    }
    pub fn block(&self, block: [u8; 8]) -> [u8; 8] {
        let mut left = u32::from_be_bytes(block[..4].try_into().unwrap());
        let mut right = u32::from_be_bytes(block[4..].try_into().unwrap());
        for i in 0..16 {
            left ^= self.words[i];
            right ^= self.f(left);
            std::mem::swap(&mut left, &mut right);
        }
        std::mem::swap(&mut left, &mut right);
        right ^= self.words[16];
        left ^= self.words[17];
        let mut result = [0; 8];
        result[..4].copy_from_slice(&left.to_be_bytes());
        result[4..].copy_from_slice(&right.to_be_bytes());
        result
    }
    pub fn keyed(mut self, key: &[u8]) -> Result<Self> {
        // Native BF_set_key caps at 0x48, including the 64-byte DH path.
        if key.is_empty() || key.len() > 72 {
            return Err("Invalid Blowfish key length".into());
        }
        for i in 0..18 {
            let mut word = 0;
            for j in 0..4 {
                word = (word << 8) | u32::from(key[(i * 4 + j) % key.len()]);
            }
            self.words[i] ^= word;
        }
        let mut block = [0; 8];
        for i in (0..1042).step_by(2) {
            block = self.block(block);
            self.words[i] = u32::from_be_bytes(block[..4].try_into()?);
            self.words[i + 1] = u32::from_be_bytes(block[4..].try_into()?);
        }
        Ok(self)
    }
}
pub struct Cfb {
    pub cipher: Blowfish,
    pub iv: [u8; 8],
    pub index: usize,
}
impl Drop for Cfb {
    fn drop(&mut self) {
        wipe_bytes(&mut self.iv);
        self.index = 0;
    }
}
impl Cfb {
    pub fn encrypt(&mut self, bytes: &mut [u8]) {
        for byte in bytes {
            if self.index == 0 {
                self.iv = self.cipher.block(self.iv);
            }
            *byte ^= self.iv[self.index];
            self.iv[self.index] = *byte;
            self.index = (self.index + 1) & 7;
        }
    }
}

impl Cfb {
    pub fn decrypt(&mut self, bytes: &mut [u8]) {
        for byte in bytes {
            if self.index == 0 {
                self.iv = self.cipher.block(self.iv);
            }
            let encrypted = *byte;
            *byte ^= self.iv[self.index];
            self.iv[self.index] = encrypted;
            self.index = (self.index + 1) & 7;
        }
    }
}

pub struct AccountCipher {
    keys: [u8; 512],
    counter: u16,
}
impl Drop for AccountCipher {
    fn drop(&mut self) {
        wipe_bytes(&mut self.keys);
        self.counter = 0;
    }
}
impl AccountCipher {
    pub fn inverse(&mut self, bytes: &mut [u8]) {
        for b in bytes {
            *b = (*b
                ^ self.keys[(self.counter & 255) as usize]
                ^ self.keys[256 + (self.counter >> 8) as usize])
                .rotate_right(4)
                ^ 0xab;
            self.counter = self.counter.wrapping_add(1);
        }
    }
    pub fn new(ipc: bool) -> Self {
        let mut k = [0u8; 512];
        let mut x = if ipc { 126u8 } else { 157 };
        let mut y = if ipc { 211u8 } else { 98 };
        for i in 0..256 {
            k[i] = x;
            k[i + 256] = y;
            x = if ipc {
                (151u8.wrapping_add(x.wrapping_mul(18)))
                    .wrapping_mul(x)
                    .wrapping_add(25)
            } else {
                (15u8.wrapping_add(x.wrapping_mul(250)))
                    .wrapping_mul(x)
                    .wrapping_add(19)
            };
            y = if ipc {
                (81u8.wrapping_add(y.wrapping_mul(72)))
                    .wrapping_mul(y)
                    .wrapping_add(27)
            } else {
                (121u8.wrapping_sub(y.wrapping_mul(92)))
                    .wrapping_mul(y)
                    .wrapping_add(109)
            };
        }
        Self {
            keys: k,
            counter: 0,
        }
    }
    pub fn apply(&mut self, bytes: &mut [u8]) {
        for b in bytes {
            *b = (*b ^ 0xab).rotate_left(4)
                ^ self.keys[(self.counter & 255) as usize]
                ^ self.keys[256 + (self.counter >> 8) as usize];
            self.counter = self.counter.wrapping_add(1);
        }
    }
}
pub const PASSWORD_KEY: [u8; 16] = [
    0x3c, 0xdc, 0xfe, 0xe8, 0xc4, 0x54, 0xd6, 0x7e, 0x16, 0xa6, 0xf8, 0x1a, 0xe8, 0xd0, 0x38, 0xbe,
];
pub fn rc5_encrypt(key: [u8; 16], mut bytes: [u8; 16]) -> [u8; 16] {
    let mut l = [0u32; 4];
    for (i, b) in key.as_chunks::<4>().0.iter().enumerate() {
        l[i] = u32::from_le_bytes(*b);
    }
    let mut s = [0u32; 26];
    s[0] = 0xb7e15163;
    for i in 1..26 {
        s[i] = s[i - 1].wrapping_add(0x9e3779b9);
    }
    let (mut a, mut b, mut i, mut j) = (0u32, 0u32, 0usize, 0usize);
    for _ in 0..78 {
        a = s[i].wrapping_add(a).wrapping_add(b).rotate_left(3);
        s[i] = a;
        b = l[j]
            .wrapping_add(a)
            .wrapping_add(b)
            .rotate_left(a.wrapping_add(b));
        l[j] = b;
        i = (i + 1) % 26;
        j = (j + 1) % 4;
    }
    for block in bytes.as_chunks_mut::<8>().0.iter_mut() {
        a = u32::from_le_bytes(block[..4].try_into().unwrap()).wrapping_add(s[0]);
        b = u32::from_le_bytes(block[4..].try_into().unwrap()).wrapping_add(s[1]);
        for r in 1..=12 {
            a = (a ^ b).rotate_left(b).wrapping_add(s[2 * r]);
            b = (b ^ a).rotate_left(a).wrapping_add(s[2 * r + 1]);
        }
        block[..4].copy_from_slice(&a.to_le_bytes());
        block[4..].copy_from_slice(&b.to_le_bytes());
    }
    bytes
}

#[cfg(test)]
#[path = "tests/crypto.rs"]
mod tests;

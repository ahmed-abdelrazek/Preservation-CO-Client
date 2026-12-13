use super::*;

// Independent byte vector recorded by the reference's DatCryptorTests from
// executing the original utility on the byte sequence 0..255.
const ORIGINAL_VECTOR: &str = concat!(
    "ad6947e39d188f8a1b21a7ad83a8960f4da2ebdd6ce08ddd98ca711d49b8b960",
    "a145b82fd7f68964d509f4e5a883852593050dc42c7a95118d92205c2199ca12",
    "cbc17d9f10bf214f58df2655ed1175da1222c62659dcfc91ee17485c7c82a76f",
    "72872c54a703bc62fafc99038fca3e64f4164051bb1999f4b49c45ea132898cd",
    "2d6845e79508afca9b20a5a98bb8b64fcda3e9d964f0ad9d18cb731941a8992",
    "02144ba2bdfe6a9245508f6e1a093a56513040fc0246ab5510d9322582989ea5",
    "24bc07f9b18af010fd8de2451e501559a9223c42251ccdcd16e164a587492872f",
    "f2862e50af139c227afd9b0787da1e2474174255b309b9b4349d47ee1b38b88d",
);

fn original_ciphertext() -> Vec<u8> {
    (0..ORIGINAL_VECTOR.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&ORIGINAL_VECTOR[i..i + 2], 16).unwrap())
        .collect()
}

#[test]
fn both_directions_match_original_utility_across_key_boundary() {
    let plain: Vec<u8> = (0..=255).collect();
    let mut encrypted = plain.clone();
    encrypt(&mut encrypted, 0);
    assert_eq!(encrypted, original_ciphertext());
    let mut decrypted = original_ciphertext();
    decrypt(&mut decrypted, 0);
    assert_eq!(decrypted, plain);
}

#[test]
fn arbitrary_chunks_keep_the_absolute_file_phase() {
    for size in [1, 7, 8, 127, 128, 129, 255] {
        let mut encrypted: Vec<u8> = (0..=255).collect();
        for (index, chunk) in encrypted.chunks_mut(size).enumerate() {
            encrypt(chunk, index * size);
        }
        assert_eq!(encrypted, original_ciphertext());
        for (index, chunk) in encrypted.chunks_mut(size).enumerate() {
            decrypt(chunk, index * size);
        }
        assert_eq!(encrypted, (0..=255).collect::<Vec<u8>>());
    }
}

#[test]
fn phase_does_not_overflow_at_extreme_offsets() {
    let mut bytes = [0, 255, 128, 1];
    let original = bytes;
    encrypt(&mut bytes, usize::MAX);
    decrypt(&mut bytes, usize::MAX);
    assert_eq!(bytes, original);
    decrypt(&mut [], usize::MAX);
}

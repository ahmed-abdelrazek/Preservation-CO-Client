//! Offline field catalog, recovered from the fingerprinted original constructors.
//! This decodes one plaintext packet, excluding its encrypted-transport footer.
use crate::Result;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{ffi::OsString, fs, io::Read, path::Path};

fn word(bytes: &[u8], offset: usize) -> Result<u16> {
    Ok(u16::from_le_bytes(
        bytes
            .get(offset..offset + 2)
            .ok_or("Truncated packet word")?
            .try_into()?,
    ))
}
fn dword(bytes: &[u8], offset: usize) -> Result<u32> {
    Ok(u32::from_le_bytes(
        bytes
            .get(offset..offset + 4)
            .ok_or("Truncated packet dword")?
            .try_into()?,
    ))
}
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
fn text(bytes: &[u8], offset: usize) -> Result<&[u8]> {
    let field = bytes
        .get(offset..offset + 16)
        .ok_or("Truncated fixed text field")?;
    let end = field
        .iter()
        .position(|b| *b == 0)
        .ok_or("Unterminated native 16-byte text field")?;
    Ok(&field[..end])
}

pub(crate) fn decode(profile: &str, bytes: &[u8]) -> Result<Value> {
    if profile == "user-info" {
        return user_info(bytes);
    }
    let (kind, length) = match profile {
        "account-ack" | "admission" => (1052, 28),
        "creation" => (1001, 60),
        "walk" => (1005, 12),
        "action" => (1010, 24),
        _ => {
            return Err(
                "Specify account-ack, admission, creation, user-info, walk or action context"
                    .into(),
            );
        }
    };
    if bytes.len() != length || usize::from(word(bytes, 0)?) != length || word(bytes, 2)? != kind {
        return Err("Packet length/type does not match the selected native context; omit the transport footer".into());
    }
    Ok(match profile {
        "account-ack" => {
            json!({"identity":dword(bytes,4)?,"resourceValue":dword(bytes,8)?,"textHex":hex(text(bytes,12)?)})
        }
        "admission" => {
            json!({"identity":dword(bytes,4)?,"token":dword(bytes,8)?,"protocolVersion":word(bytes,12)?,"languageHex":hex(&bytes[14..16]),"clientBytesHex":hex(&bytes[16..22]),"unassignedWord":word(bytes,22)?,"resourceValue":dword(bytes,24)?})
        }
        "creation" => {
            // Preserve native GBK/byte fields without assuming UTF-8. Do not put
            // the third creation string (credential-related) in the report.
            let a = text(bytes, 4)?;
            let b = text(bytes, 20)?;
            let c = text(bytes, 36)?;
            json!({"accountFieldHex":hex(a),"characterNameHex":hex(b),"credentialFieldBytes":c.len(),"credentialFieldRedacted":true,"appearance":word(bytes,52)?,"profession":word(bytes,54)?,"identity":dword(bytes,56)?})
        }
        "walk" => {
            json!({"identity":dword(bytes,4)?,"directionByte":bytes[8],"direction":bytes[8]%8,"modeByte":bytes[9],"unassignedWord":word(bytes,10)?})
        }
        "action" => {
            json!({"timestamp":dword(bytes,4)?,"identity":dword(bytes,8)?,"data":dword(bytes,12)?,"dataLow":word(bytes,12)?,"dataHigh":word(bytes,14)?,"x":word(bytes,16)?,"y":word(bytes,18)?,"direction":word(bytes,20)?,"action":word(bytes,22)?})
        }
        _ => unreachable!(),
    })
}

fn user_info(bytes: &[u8]) -> Result<Value> {
    // Native server constructor 0x453705, client constructor 0x4e9dbf and
    // receive handler 0x4e9e9e. Server field offsets start after the wire header.
    if !(74..=104).contains(&bytes.len())
        || usize::from(word(bytes, 0)?) != bytes.len()
        || word(bytes, 2)? != 1006
        || bytes[71] != 2
    {
        return Err("Invalid native user-info header or two-string layout".into());
    }
    let mut offset = 72;
    let mut strings = Vec::new();
    for _ in 0..2 {
        let count = usize::from(*bytes.get(offset).ok_or("Missing user-info string length")?);
        offset += 1;
        let value = bytes
            .get(offset..offset + count)
            .ok_or("Truncated user-info string")?;
        // Native GetString uses a 16-byte destination and requires length < 16.
        if count >= 16 || value.contains(&0) {
            return Err("User-info string exceeds native name bounds".into());
        }
        strings.push(hex(value));
        offset += count;
    }
    if offset != bytes.len() {
        return Err("Trailing data after user-info strings; omit the transport footer".into());
    }
    Ok(json!({
        "identity":dword(bytes,4)?,"lookface":dword(bytes,8)?,"hair":word(bytes,12)?,
        "money":dword(bytes,14)?,"conquerPoints":dword(bytes,18)?,
        "experience":u64::from_le_bytes(bytes[22..30].try_into()?),
        "unassigned30To49Hex":hex(&bytes[30..50]),
        "strength":word(bytes,50)?,"agility":word(bytes,52)?,"vitality":word(bytes,54)?,"spirit":word(bytes,56)?,
        "freeAttributes":word(bytes,58)?,"health":word(bytes,60)?,"mana":word(bytes,62)?,
        "pkPoints":i16::from_le_bytes(bytes[64..66].try_into()?),"level":bytes[66],"profession":bytes[67],
        "unassignedByte68":bytes[68],"rebirth":bytes[69],"showName":bytes[70],
        "nameHex":strings[0],"spouseHex":strings[1]
    }))
}

pub fn run(args: &[OsString]) -> Result<()> {
    if args.len() != 4 {
        return Err("inspect-packet <repo> <account-ack|admission|creation|user-info|walk|action> <plaintext.bin> <new-private-report.json>".into());
    }
    let root = Path::new(&args[0]).canonicalize()?;
    let profile = args[1].to_str().ok_or("Invalid packet context")?;
    let input = Path::new(&args[2]).canonicalize()?;
    let output = Path::new(&args[3]);
    if !input.starts_with(&root)
        || output.exists()
        || !output
            .parent()
            .ok_or("Missing report parent")?
            .canonicalize()?
            .starts_with(root.join("private-validation").canonicalize()?)
    {
        return Err("Use repository-local input and a new private-validation report path".into());
    }
    let mut bytes = Vec::new();
    fs::File::open(&input)?.take(1025).read_to_end(&mut bytes)?;
    if bytes.len() > 1024 {
        return Err("Plaintext packet exceeds research bound".into());
    }
    let fields = decode(profile, &bytes)?;
    let report = json!({"schema":1,"profile":profile,"sourceSha256":sandbox_net::crypto::digest_hex(Sha256::digest(&bytes)),"declaredLength":bytes.len(),"packetType":word(&bytes,2)?,"plaintextOnly":true,"fullSessionVerified":false,"provenance":"unattested plaintext input; native static field layout only","fields":fields});
    let file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output)?;
    serde_json::to_writer_pretty(file, &report)?;
    println!("Decoded one {profile} packet; private report saved; full session remains unverified");
    Ok(())
}

#[cfg(test)]
#[path = "tests/protocol_packets.rs"]
mod tests;

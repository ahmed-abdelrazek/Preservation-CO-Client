//! Ordered, bounded original Server.dat catalog. No socket connections.
use crate::{
    VirtualPath,
    ini::{IniSection, SectionCatalog},
};

#[derive(Clone, Debug)]
pub struct Server {
    pub name: String,
    pub wire_name: String,
    pub address: String,
    pub port: u16,
    pub game_endpoint: Option<(String, u16)>,
    pub hint: String,
    pub picture: String,
}
#[derive(Clone, Debug)]
pub struct Group {
    pub name: String,
    pub movie: String,
    pub servers: Vec<Server>,
}
#[derive(Clone, Debug)]
pub struct ServerCatalog {
    pub groups: Vec<Group>,
}

fn property<'a>(section: &'a IniSection, key: &str) -> Result<Option<&'a str>, String> {
    if section
        .properties()
        .iter()
        .filter(|p| p.key.eq_ignore_ascii_case(key))
        .count()
        > 1
    {
        return Err(format!("Duplicate Server.dat property {key}"));
    }
    Ok(section.first(key))
}
fn required<'a>(section: &'a IniSection, key: &str) -> Result<&'a str, String> {
    property(section, key)?
        .filter(|s| !s.is_empty())
        .ok_or_else(|| format!("Missing Server.dat property {key}"))
}
fn legacy(s: &str, utf8: bool) -> Result<String, String> {
    if utf8 {
        if s.len() > 1024 || s.chars().any(|c| c == '\0') {
            return Err("Invalid or oversized Server.dat text".into());
        }
        return Ok(s.to_owned());
    }
    let bytes = s
        .chars()
        .map(|c| u8::try_from(c as u32).map_err(|_| "Invalid legacy INI byte"))
        .collect::<Result<Vec<_>, _>>()?;
    encoding_rs::GBK
        .decode_without_bom_handling_and_without_replacement(&bytes)
        .map(|s| s.into_owned())
        .filter(|s| s.len() <= 1024 && !s.chars().any(|c| c == '\0'))
        .ok_or_else(|| "Invalid or oversized Server.dat text".into())
}
fn asset(s: &str) -> Result<String, String> {
    VirtualPath::try_from(s)
        .map(|s| s.as_str().to_owned())
        .map_err(|_| "Invalid server artwork path".into())
}
impl ServerCatalog {
    pub fn parse(bytes: &[u8]) -> Result<Self, String> {
        Self::parse_with_encoding(bytes, false)
    }

    pub fn parse_with_encoding(bytes: &[u8], utf8: bool) -> Result<Self, String> {
        if bytes.len() > 4 * 1024 * 1024 {
            return Err("Server.dat exceeds size bound".into());
        }
        let ini = SectionCatalog::parse(bytes);
        if !ini.diagnostics().is_empty() {
            return Err("Malformed Server.dat".into());
        }
        let section = |name: &str| -> Result<&IniSection, String> {
            if ini.sections_named(name).count() != 1 {
                return Err(format!("Missing or duplicate Server.dat section {name}"));
            }
            ini.section(name)
                .ok_or_else(|| format!("Missing section {name}"))
        };
        let header = section("Header")?;
        let amount = required(header, "GroupAmount")?
            .parse::<usize>()
            .map_err(|_| "Invalid group count")?;
        if !(1..=128).contains(&amount) {
            return Err("Invalid group count".into());
        }
        let mut groups = Vec::new();
        let mut total = 0;
        for g in 1..=amount {
            let movie = asset(required(header, &format!("Group{g}"))?)?;
            let group = section(&format!("Group{g}"))?;
            let count = required(group, "ServerAmount")?
                .parse::<usize>()
                .map_err(|_| "Invalid server count")?;
            total += count;
            if count > 256 || total > 4096 {
                return Err("Server count exceeds bound".into());
            }
            let name = property(header, &format!("GroupName{g}"))?
                .map(|s| legacy(s, utf8))
                .transpose()?
                .unwrap_or_else(|| movie.trim_end_matches(".swf").to_owned());
            let mut servers = Vec::new();
            for s in 1..=count {
                let name = legacy(required(group, &format!("Server{s}"))?, utf8)?;
                let wire_name = legacy(required(group, &format!("ServerName{s}"))?, utf8)?;
                let address = required(group, &format!("Ip{s}"))?.to_owned();
                if address.len() > 253
                    || !address.is_ascii()
                    || address.chars().any(char::is_whitespace)
                {
                    return Err("Invalid server address".into());
                }
                let port = required(group, &format!("Port{s}"))?
                    .parse::<u16>()
                    .map_err(|_| "Invalid server port")?;
                if port == 0 {
                    return Err("Invalid server port".into());
                }
                let hint = legacy(
                    property(group, &format!("HintWord{s}"))?.unwrap_or(""),
                    utf8,
                )?;
                // Optional repository lab override; original catalogs omit it.
                let game_endpoint = match (
                    property(group, &format!("GameIp{s}"))?,
                    property(group, &format!("GamePort{s}"))?,
                ) {
                    (None, None) => None,
                    (Some(ip), Some(port))
                        if !ip.is_empty()
                            && ip.len() <= 253
                            && ip.is_ascii()
                            && !ip.chars().any(char::is_whitespace) =>
                    {
                        let port = port
                            .parse::<u16>()
                            .map_err(|_| "Invalid game override port")?;
                        if port == 0 {
                            return Err("Invalid game override port".into());
                        }
                        Some((ip.into(), port))
                    }
                    _ => return Err("GameIp/GamePort must be a complete valid pair".into()),
                };
                let picture = property(group, &format!("Pic{s}"))?
                    .filter(|s| !s.is_empty())
                    .map(asset)
                    .transpose()?
                    .unwrap_or_default();
                servers.push(Server {
                    name,
                    wire_name,
                    address,
                    port,
                    game_endpoint,
                    hint,
                    picture,
                });
            }
            groups.push(Group {
                name,
                movie,
                servers,
            });
        }
        Ok(Self { groups })
    }
}

#[cfg(test)]
#[path = "tests/servers.rs"]
mod tests;

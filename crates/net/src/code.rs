//! What friends tell each other to find a valley: twelve letters and digits, made into the key of a computer.

use std::{fmt, str::FromStr};

use iroh::{EndpointId, SecretKey};

/// Without the ones that are mistaken for others.
const LETTERS: &[u8; 32] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
const LENGTH: usize = 12;
const GROUP: usize = 4;

/// Whoever knows it can call this computer, and could pass themselves off as it. It is for friends only.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Code([u8; LENGTH]);

impl Code {
    pub fn generate() -> Self {
        let random = SecretKey::generate().to_bytes();
        Self(std::array::from_fn(|i| LETTERS[random[i] as usize % LETTERS.len()]))
    }

    pub(crate) fn key(&self) -> SecretKey {
        SecretKey::from_bytes(&blake3::derive_key("coffee-game 2026 valley code", &self.0))
    }

    pub fn id(&self) -> EndpointId {
        self.key().public()
    }
}

impl fmt::Display for Code {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for (i, letter) in self.0.iter().enumerate() {
            if i > 0 && i % GROUP == 0 {
                f.write_str("-")?;
            }
            write!(f, "{}", *letter as char)?;
        }
        Ok(())
    }
}

impl FromStr for Code {
    type Err = ();

    /// Spaces, dashes and small letters do not matter.
    fn from_str(text: &str) -> Result<Self, ()> {
        let letters: Vec<u8> = text.bytes().filter(|b| b.is_ascii_alphanumeric()).map(|b| b.to_ascii_uppercase()).collect();
        let known = letters.iter().all(|letter| LETTERS.contains(letter));
        letters.try_into().ok().filter(|_| known).map(Self).ok_or(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_code_survives_being_written_down() {
        let code = Code::generate();
        assert_eq!(code.to_string().parse(), Ok(code));
        assert_eq!(format!("  {} ", code.to_string().to_lowercase().replace('-', " ")).parse(), Ok(code));
        assert_eq!("ABCD-EFGH-JKL".parse::<Code>(), Err(()));
        assert_eq!("ABCD-EFGH-JKL0".parse::<Code>(), Err(()));
    }
}

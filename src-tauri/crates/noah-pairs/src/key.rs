//! The key two PCs have in common. Whoever has it can ask for whatever the other PC's user allows, so it is made
//! at random and long enough that nobody can try them all. It is not the key of Multi-Desk.

use std::fmt;

use sha2::{Digest, Sha256};

/// Without letters that look like a digit (I, L, O) or like another letter (U).
const LETTERS: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
/// The last one is worked out from the others, so that a slip in typing is noticed.
const LENGTH: usize = 20;

#[derive(Clone, PartialEq, Eq)]
pub struct Key([u8; LENGTH]);

/// Never the key itself: this ends up in logs.
impl fmt::Debug for Key {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("Key(…)")
    }
}

impl Key {
    /// `None` if Windows has no random numbers to give.
    pub fn random() -> Option<Key> {
        let mut bytes = [0; LENGTH];
        getrandom::fill(&mut bytes).ok()?;
        // 256 is a multiple of 32, so every letter is as likely as the others.
        let mut letters = bytes.map(|byte| LETTERS[usize::from(byte % 32)]);
        letters[LENGTH - 1] = check(&letters);
        Some(Key(letters))
    }

    /// What the user typed: small letters, spaces and dashes are fine.
    pub fn parse(text: &str) -> Option<Key> {
        let mut letters = Vec::with_capacity(LENGTH);
        for c in text.chars().filter(|c| !c.is_whitespace() && *c != '-') {
            let c = match c.to_ascii_uppercase() {
                'O' => '0',
                'I' | 'L' => '1',
                c => c,
            };
            letters.push(*LETTERS.iter().find(|letter| char::from(**letter) == c)?);
        }
        let letters: [u8; LENGTH] = letters.try_into().ok()?;
        (letters[LENGTH - 1] == check(&letters)).then_some(Key(letters))
    }

    /// In groups of five.
    pub fn text(&self) -> String {
        let groups = self.0.chunks(5).map(|group| {
            let letters = group.iter().map(|letter| char::from(*letter));
            letters.collect::<String>()
        });
        groups.collect::<Vec<_>>().join("-")
    }

    /// What the encrypted connection is made from.
    pub fn for_links(&self) -> [u8; 32] {
        let hash = Sha256::new_with_prefix(b"noah files 1 link");
        hash.chain_update(self.0).finalize().into()
    }
}

fn check(letters: &[u8; LENGTH]) -> u8 {
    let hash = Sha256::digest(&letters[..LENGTH - 1]);
    LETTERS[usize::from(hash[0] % 32)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_can_be_typed_the_way_people_type() {
        let key = Key::random().unwrap();
        let text = key.text();
        assert_eq!(text.len(), 23);
        assert_eq!(Key::parse(&text), Some(key.clone()));
        let sloppy = format!(
            " {} ",
            text.to_lowercase().replace('-', " ").replace('0', "o")
        );
        assert_eq!(Key::parse(&sloppy), Some(key.clone()));
        assert_ne!(Key::random(), Some(key.clone()));
        assert!(!format!("{key:?}").contains(&text[..5]));
    }

    #[test]
    fn a_slip_is_noticed() {
        assert_eq!(Key::parse(""), None);
        assert_eq!(Key::parse("ABC"), None);
        let text = Key::random().unwrap().text();
        assert_eq!(Key::parse(&format!("{text}0")), None);
        assert_eq!(Key::parse(&text.replacen(&text[..1], "U", 1)), None);
        // One wrong letter goes unnoticed once in 32 times.
        let wrong = LETTERS.iter().filter(|letter| {
            let changed = format!("{}{}", char::from(**letter), &text[1..]);
            changed != text && Key::parse(&changed).is_some()
        });
        assert!(wrong.count() < 8);
    }
}

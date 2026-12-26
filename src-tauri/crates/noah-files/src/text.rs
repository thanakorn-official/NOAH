//! A text file, so that changing one place leaves every other byte as it was.
use crate::Refusal;

const UTF8_MARK: &[u8] = b"\xef\xbb\xbf";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Encoding {
    Utf8,
    Utf8Mark,
    Utf16Le,
    Utf16Be,
}

impl Encoding {
    pub fn name(self) -> &'static str {
        match self {
            Self::Utf8 => "utf-8",
            Self::Utf8Mark => "utf-8 with BOM",
            Self::Utf16Le => "utf-16le",
            Self::Utf16Be => "utf-16be",
        }
    }
}

pub struct Text {
    encoding: Encoding,
    /// With its line ends as they are, without the mark.
    body: String,
}

fn from_units(bytes: &[u8], unit: fn([u8; 2]) -> u16) -> Option<String> {
    let (pairs, rest) = bytes.as_chunks::<2>();
    let units: Vec<_> = pairs.iter().map(|pair| unit(*pair)).collect();
    rest.is_empty().then(|| String::from_utf16(&units).ok())?
}

impl Text {
    pub fn read(bytes: &[u8]) -> Result<Self, Refusal> {
        let (encoding, body) = if let Some(rest) = bytes.strip_prefix(UTF8_MARK) {
            (Encoding::Utf8Mark, String::from_utf8(rest.into()).ok())
        } else if let Some(rest) = bytes.strip_prefix(b"\xff\xfe") {
            (Encoding::Utf16Le, from_units(rest, u16::from_le_bytes))
        } else if let Some(rest) = bytes.strip_prefix(b"\xfe\xff") {
            (Encoding::Utf16Be, from_units(rest, u16::from_be_bytes))
        } else {
            (Encoding::Utf8, String::from_utf8(bytes.into()).ok())
        };
        // Programs and pictures may be valid by chance, but not without a zero.
        let body = body.filter(|body| !body.contains('\0'));
        let body = body.ok_or(Refusal::NotText)?;
        Ok(Self { encoding, body })
    }

    pub fn bytes(&self) -> Vec<u8> {
        let units = |mark: [u8; 2], bytes: fn(u16) -> [u8; 2]| {
            let body = self.body.encode_utf16().flat_map(bytes);
            mark.into_iter().chain(body).collect()
        };
        match self.encoding {
            Encoding::Utf8 => self.body.clone().into_bytes(),
            Encoding::Utf8Mark => [UTF8_MARK, self.body.as_bytes()].concat(),
            Encoding::Utf16Le => units([0xff, 0xfe], u16::to_le_bytes),
            Encoding::Utf16Be => units([0xfe, 0xff], u16::to_be_bytes),
        }
    }

    pub fn encoding(&self) -> &'static str {
        self.encoding.name()
    }

    /// How many lines end with CR LF, and how many with LF alone.
    fn ends(&self) -> (usize, usize) {
        let both = self.body.matches("\r\n").count();
        (both, self.body.matches('\n').count() - both)
    }

    pub fn newline(&self) -> &'static str {
        match self.ends() {
            (0, 0) => "none",
            (0, _) => "lf",
            (_, 0) => "crlf",
            _ => "mixed",
        }
    }

    /// With LF alone, as an AI gets to see it.
    pub fn plain(&self) -> String {
        plain(&self.body)
    }

    /// Other words in the same encoding, with the line ends most lines had.
    pub fn with(&self, text: &str) -> Self {
        let body = match self.ends() {
            (0, 0) => text.into(),
            (both, alone) => ended(text, both > alone),
        };
        Self {
            encoding: self.encoding,
            body,
        }
    }

    /// Puts `new` where `old` is, which must be one place only. How the lines end does not count.
    pub fn replace(&self, old: &str, new: &str) -> Result<Self, Refusal> {
        let (seen, old, new) = (self.plain(), plain(old), plain(new));
        if old.is_empty() {
            return Err(Refusal::arguments("old_text is empty"));
        }
        if old == new {
            return Err(Refusal::arguments("old_text and new_text are the same"));
        }
        let start = seen.find(&old).ok_or(Refusal::NoMatch)?;
        // From the next letter on, so that places that overlap are two.
        let next = start + old.chars().next().map_or(1, char::len_utf8);
        if seen[next..].contains(&old) {
            return Err(Refusal::ManyMatches);
        }
        // Every CR that was left out before a place moves it by one.
        let mut cut = 0;
        let left_out: Vec<_> = (self.body.match_indices("\r\n"))
            .map(|(at, _)| {
                cut += 1;
                at + 1 - cut
            })
            .collect();
        let real = |at: usize| at + left_out.partition_point(|cr| *cr < at);
        let (start, end) = (real(start), real(start + old.len()));
        let place = &self.body[start..end];
        let both = match place.find('\n') {
            Some(at) => place[..at].ends_with('\r'),
            None => {
                let (both, alone) = self.ends();
                both > alone
            }
        };
        let body = [&self.body[..start], &ended(&new, both), &self.body[end..]].concat();
        Ok(Self {
            encoding: self.encoding,
            body,
        })
    }
}

fn plain(text: &str) -> String {
    text.replace("\r\n", "\n")
}

fn ended(text: &str, both: bool) -> String {
    let text = plain(text);
    if both {
        text.replace('\n', "\r\n")
    } else {
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_ends_next_to_the_place_stay() {
        let text = Text::read(b"a\r\nb\r\nc\n").unwrap();
        let done = |old, new| String::from_utf8(text.replace(old, new).unwrap().bytes()).unwrap();
        assert_eq!(done("b", "x"), "a\r\nx\r\nc\n");
        assert_eq!(done("\nb", "\nx"), "a\r\nx\r\nc\n");
        assert_eq!(done("b\n", ""), "a\r\nc\n");
        assert_eq!(done("c\n", "d\ne\n"), "a\r\nb\r\nd\ne\n");
        assert_eq!(done("b", "x\ny"), "a\r\nx\r\ny\r\nc\n");
    }

    #[test]
    fn half_letters_are_no_text() {
        for bytes in [
            &b"\xff\xfea"[..],
            b"\xff\xfe\x00\xd8",
            b"\xfe\xff\0\0",
            b"a\0b",
        ] {
            assert!(Text::read(bytes).is_err(), "{bytes:?}");
        }
    }
}

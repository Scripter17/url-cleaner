//! [`ByteSet`].

use crate::prelude::*;

/// A set of bytes.
///
/// Please note that this is a `[boo; 256]` and is thus 256 bytes in size.
///
/// The tradeoff here is that checking if a byte is in it takes like one instruction and is thus super fast.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ByteSet(pub [bool; 256]);

impl ByteSet {
    /// A new all-empty [`Self`].
    pub const fn new() -> Self {
        Self([false; 256])
    }

    /// If it contains `b`.
    pub const fn contains(self, b: u8) -> bool {
        self.0[b as usize]
    }



    /// Add `b` to the set.
    pub const fn add(mut self, b: u8) -> Self {
        self.0[b as usize] = true;
        self
    }

    /// [`Self::add`] each byte.
    pub const fn add_many(mut self, bs: &[u8]) -> Self {
        let mut i = 0;

        while i < bs.len() {
            self = self.add(bs[i]);
            i += 1;
        }

        self
    }



    /// Remove `b` from the set.
    pub const fn remove(mut self, b: u8) -> Self {
        self.0[b as usize] = false;

        self
    }

    /// [`Self::remove`] each byte.
    pub const fn remove_many(mut self, bs: &[u8]) -> Self {
        let mut i = 0;

        while i < bs.len() {
            self = self.remove(bs[i]);
            i += 1;
        }

        self
    }



    /// Merge `self` and `other`.
    pub const fn merge(mut self, other: Self) -> Self {
        let mut i = 0;
        while i < 256 {
            self.0[i] |= other.0[i];
            i += 1;
        }
        self
    }

    /// Invert the set.
    pub const fn invert(mut self) -> Self {
        let mut i = 0;
        while i < 256 {
            self.0[i] = !self.0[i];
            i += 1;
        }
        self
    }



    /// Add all non-ASCII bytes.
    pub const fn add_non_ascii(mut self) -> Self {
        let mut i = 128;
        while i < 256 {
            self.0[i] = true;
            i += 1;
        }
        self
    }

    /// Remove all non-ASCII bytes.
    pub const fn remove_non_ascii(mut self) -> Self {
        let mut i = 128;
        while i < 256 {
            self.0[i] = false;
            i += 1;
        }
        self
    }
}

impl Default for ByteSet {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for ByteSet {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for b in 0x00..=0xFF {
            match self.contains(b) {
                true  => formatter.write_str("1")?,
                false => formatter.write_str("0")?,
            }
        }

        Ok(())
    }
}

/** [`FORBIDDEN_HOST_LITERAL`] + [`OPAQUE_HOST`]. */ pub const FORBIDDEN_OPAQUE_HOST_LITERAL: ByteSet = OPAQUE_HOST.into_inner().merge(FORBIDDEN_HOST_INPUT);

/** [The forbidden host code point set](https://url.spec.whatwg.org/#forbidden-host-code-point).     */ pub const FORBIDDEN_HOST_INPUT           : ByteSet = ByteSet::new().add_many(b"\x00\t\n\r #/:<>?@[\\]^|");
/** [`FORBIDDEN_DOMAIN_SEGMENTS_INPUT`] plus `.`.                                                    */ pub const FORBIDDEN_DOMAIN_SEGMENT_INPUT : ByteSet = FORBIDDEN_DOMAIN_SEGMENTS_INPUT.add(b'.');
/** [`FORBIDDEN_HOST_INPUT`] plus [`C0`] and `%`.                                                    */ pub const FORBIDDEN_DOMAIN_SEGMENTS_INPUT: ByteSet = FORBIDDEN_HOST_INPUT.merge(C0.into_inner().remove_non_ascii()).add(b'%');
/** [the forbidden domain code point set](https://url.spec.whatwg.org/#forbidden-domain-code-point). */ pub const FORBIDDEN_DOMAIN_HOST_INPUT    : ByteSet = FORBIDDEN_DOMAIN_SEGMENTS_INPUT;

/** [`FORBIDDEN_HOST_INPUT`] with non-ASCII.            */ pub const FORBIDDEN_HOST_LITERAL           : ByteSet = FORBIDDEN_HOST_INPUT           .add_non_ascii().add_many(b"ABCDEFGHIJKLMNOPQRSTUVWXYZ");
/** [`FORBIDDEN_DOMAIN_SEGMENT_INPUT`] with non-ASCII.  */ pub const FORBIDDEN_DOMAIN_SEGMENT_LITERAL : ByteSet = FORBIDDEN_DOMAIN_SEGMENT_INPUT .add_non_ascii().add_many(b"ABCDEFGHIJKLMNOPQRSTUVWXYZ");
/** [`FORBIDDEN_DOMAIN_SEGMENTS_INPUT`] with non-ASCII. */ pub const FORBIDDEN_DOMAIN_SEGMENTS_LITERAL: ByteSet = FORBIDDEN_DOMAIN_SEGMENTS_INPUT.add_non_ascii().add_many(b"ABCDEFGHIJKLMNOPQRSTUVWXYZ");
/** [`FORBIDDEN_DOMAIN_HOST_INPUT`] with non-ASCII.     */ pub const FORBIDDEN_DOMAIN_HOST_LITERAL    : ByteSet = FORBIDDEN_DOMAIN_HOST_INPUT    .add_non_ascii().add_many(b"ABCDEFGHIJKLMNOPQRSTUVWXYZ");

/** The set of bytes forbidden from being used in a decimal IPv4 host. */ pub const FORBIDDEN_IPV4_DEC_INPUT: ByteSet = ByteSet::new().add_many(b"0123456789."              ).invert();
/** The set of bytes forbidden from being used in an IPv4 host.        */ pub const FORBIDDEN_IPV4_INPUT    : ByteSet = ByteSet::new().add_many(b"0123456789.abcdefABCDEFxX").invert();

/** [`FORBIDDEN_SPECIAL_NOT_FILE_SIMPLE_PQF_LITERAL`] plus `|` */                          pub const FORBIDDEN_FILE_SIMPLE_PQF_LITERAL            : ByteSet = FORBIDDEN_SPECIAL_NOT_FILE_SIMPLE_PQF_LITERAL.add(b'|');
/** [`SEGMENTED_PATH`] | [`SPECIAL_QUERY`] | [`FRAGMENT`] plus `\\` minus `?` and `#`.` */ pub const FORBIDDEN_SPECIAL_NOT_FILE_SIMPLE_PQF_LITERAL: ByteSet = SEGMENTED_PATH.merge(SPECIAL_QUERY    ).merge(FRAGMENT).add(b'\\').add(b'.').add(b'%').remove(b'?').remove(b'#').into_inner();
/** [`SEGMENTED_PATH`] | [`NON_SPECIAL_QUERY`] | [`FRAGMENT`] minus `?` and `#`.` */       pub const FORBIDDEN_NON_SPECIAL_SIMPLE_PQF_LITERAL     : ByteSet = SEGMENTED_PATH.merge(NON_SPECIAL_QUERY).merge(FRAGMENT)           .add(b'.').add(b'%').remove(b'?').remove(b'#').into_inner();

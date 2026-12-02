//! [`SpecialSchemeDetails`].

use crate::prelude::*;

/// Either [`FileSchemeDetails`] or [`SpecialNotFileSchemeDetails`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub enum SpecialSchemeDetails {
    /** [`FileSchemeDetails`].           */ File          (FileSchemeDetails          ),
    /** [`SpecialNotFileSchemeDetails`]. */ SpecialNotFile(SpecialNotFileSchemeDetails),
}

impl SpecialSchemeDetails {
    /// Parse a special [`Scheme`] literal.
    /// # Errors
    /// If `value` is not a valid special schme literal, returns the error [`InvalidSpecialScheme`].
    pub const fn parse(value: &str) -> Result<Self, InvalidSpecialScheme> {
        let temp = match *value.as_bytes() {
            [a, b         ] => u64::from_ne_bytes([a, b, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]),
            [a, b, c      ] => u64::from_ne_bytes([a, b, c   , 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]),
            [a, b, c, d   ] => u64::from_ne_bytes([a, b, c   , d   , 0xFF, 0xFF, 0xFF, 0xFF]),
            [a, b, c, d, e] => u64::from_ne_bytes([a, b, c   , d   , e   , 0xFF, 0xFF, 0xFF]),
            _ => return Err(InvalidSpecialScheme),
        };

        // The values of `temp` for valid inputs.
        // 1. If `value` is longer than 8 bytes, it's rejected above.
        // 1. If `value` contains a 0xFF byte, it's already UB.
        // 2. If `value` contains a non-ASCII byte, it won't become ASCII when bitwise OR'd with 0x20.
        const THING_FILE : u64 = u64::from_ne_bytes([b'f', b'i', b'l', b'e', 0xFF, 0xFF, 0xFF, 0xFF]);
        const THING_HTTP : u64 = u64::from_ne_bytes([b'h', b't', b't', b'p', 0xFF, 0xFF, 0xFF, 0xFF]);
        const THING_HTTPS: u64 = u64::from_ne_bytes([b'h', b't', b't', b'p', b's', 0xFF, 0xFF, 0xFF]);
        const THING_WS   : u64 = u64::from_ne_bytes([b'w', b's', 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]);
        const THING_WSS  : u64 = u64::from_ne_bytes([b'w', b's', b's', 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]);
        const THING_FTP  : u64 = u64::from_ne_bytes([b'f', b't', b'p', 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]);

        // Get really good codegen.
        match temp {
            THING_FILE  => Ok(Self::FILE ),
            THING_HTTP  => Ok(Self::HTTP ),
            THING_HTTPS => Ok(Self::HTTPS),
            THING_WS    => Ok(Self::WS   ),
            THING_WSS   => Ok(Self::WSS  ),
            THING_FTP   => Ok(Self::FTP  ),
            _ => Err(InvalidSpecialScheme),
        }
    }

    /// Parse a special [`Scheme`] input.
    /// # Errors
    /// If `value` is not a valid special schme input, returns the error [`InvalidSpecialScheme`].
    /// # Examples
    /// ```
    /// use better_url::prelude::*;
    ///
    /// assert_eq!(SpecialSchemeDetails::parse_input("file" ).unwrap(), (false, SpecialSchemeDetails::FILE ));
    /// assert_eq!(SpecialSchemeDetails::parse_input("FILE" ).unwrap(), (true , SpecialSchemeDetails::FILE ));
    ///
    /// assert_eq!(SpecialSchemeDetails::parse_input("https").unwrap(), (false, SpecialSchemeDetails::HTTPS));
    /// assert_eq!(SpecialSchemeDetails::parse_input("HTTPS").unwrap(), (true , SpecialSchemeDetails::HTTPS));
    ///
    /// SpecialSchemeDetails::parse_input("non-special").unwrap_err();
    /// SpecialSchemeDetails::parse_input("NON-SPECIAL").unwrap_err();
    /// ```
    pub const fn parse_input(value: &str) -> Result<(bool, Self), InvalidSpecialScheme> {
        let mut temp = match *value.as_bytes() {
            [a, b         ] => u64::from_ne_bytes([a, b, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]),
            [a, b, c      ] => u64::from_ne_bytes([a, b, c   , 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]),
            [a, b, c, d   ] => u64::from_ne_bytes([a, b, c   , d   , 0xFF, 0xFF, 0xFF, 0xFF]),
            [a, b, c, d, e] => u64::from_ne_bytes([a, b, c   , d   , e   , 0xFF, 0xFF, 0xFF]),
            _ => return Err(InvalidSpecialScheme),
        };

        let has_upper = temp | 0x2020202020202020 != temp;

        // Make all ASCII bytes lowercase.
        temp |= 0x2020202020202020;

        // The values of `temp` for valid inputs.
        // 1. If `value` is longer than 8 bytes, it's rejected above.
        // 1. If `value` contains a 0xFF byte, it's already UB.
        // 2. If `value` contains a non-ASCII byte, it won't become ASCII when bitwise OR'd with 0x20.
        const THING_FILE : u64 = u64::from_ne_bytes([b'f', b'i', b'l', b'e', 0xFF, 0xFF, 0xFF, 0xFF]);
        const THING_HTTP : u64 = u64::from_ne_bytes([b'h', b't', b't', b'p', 0xFF, 0xFF, 0xFF, 0xFF]);
        const THING_HTTPS: u64 = u64::from_ne_bytes([b'h', b't', b't', b'p', b's', 0xFF, 0xFF, 0xFF]);
        const THING_WS   : u64 = u64::from_ne_bytes([b'w', b's', 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]);
        const THING_WSS  : u64 = u64::from_ne_bytes([b'w', b's', b's', 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]);
        const THING_FTP  : u64 = u64::from_ne_bytes([b'f', b't', b'p', 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]);

        // Get really good codegen.
        match temp {
            THING_FILE  => Ok((has_upper, Self::FILE )),
            THING_HTTP  => Ok((has_upper, Self::HTTP )),
            THING_HTTPS => Ok((has_upper, Self::HTTPS)),
            THING_WS    => Ok((has_upper, Self::WS   )),
            THING_WSS   => Ok((has_upper, Self::WSS  )),
            THING_FTP   => Ok((has_upper, Self::FTP  )),
            _ => Err(InvalidSpecialScheme),
        }
    }

    /** [`FileSchemeDetails`].                  */ pub const FILE : Self = Self::File          (FileSchemeDetails                 );
    /** [`SpecialNotFileSchemeDetails::Http`].  */ pub const HTTP : Self = Self::SpecialNotFile(SpecialNotFileSchemeDetails::Http );
    /** [`SpecialNotFileSchemeDetails::Https`]. */ pub const HTTPS: Self = Self::SpecialNotFile(SpecialNotFileSchemeDetails::Https);
    /** [`SpecialNotFileSchemeDetails::Ws`].    */ pub const WS   : Self = Self::SpecialNotFile(SpecialNotFileSchemeDetails::Ws   );
    /** [`SpecialNotFileSchemeDetails::Wss`].   */ pub const WSS  : Self = Self::SpecialNotFile(SpecialNotFileSchemeDetails::Wss  );
    /** [`SpecialNotFileSchemeDetails::Ftp`].   */ pub const FTP  : Self = Self::SpecialNotFile(SpecialNotFileSchemeDetails::Ftp  );

    /// Either [`FileSchemeDetails::as_str`] or [`SpecialNotFileSchemeDetails::as_str`].
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::File          (x) => x.as_str(),
            Self::SpecialNotFile(x) => x.as_str(),
        }
    }

    /// The [`SchemeType`].
    pub const fn r#type(self) -> SchemeType {
        match self {
            Self::File          (x) => x.r#type(),
            Self::SpecialNotFile(x) => x.r#type(),
        }
    }



    /** If it's [`Self::SpecialNotFile`].          */ pub const fn is_special_not_file(self) -> bool {matches!(self, Self::SpecialNotFile(_))}

    /** If it's [`Self::FILE`].                    */ pub const fn is_file            (self) -> bool {matches!(self, Self::FILE               )}
    /** If it's [`Self::HTTP`].                    */ pub const fn is_http            (self) -> bool {matches!(self, Self::HTTP               )}
    /** If it's [`Self::HTTPS`].                   */ pub const fn is_https           (self) -> bool {matches!(self, Self::HTTPS              )}
    /** If it's [`Self::HTTP`] or [`Self::HTTPS`]. */ pub const fn is_http_or_https   (self) -> bool {matches!(self, Self::HTTP  | Self::HTTPS)}
    /** If it's [`Self::WS`].                      */ pub const fn is_ws              (self) -> bool {matches!(self, Self::WS                 )}
    /** If it's [`Self::WSS`].                     */ pub const fn is_wss             (self) -> bool {matches!(self, Self::WSS                )}
    /** If it's [`Self::WS`] or [`Self::WSS`].     */ pub const fn is_ws_or_wss       (self) -> bool {matches!(self, Self::WS    | Self::WSS  )}
    /** If it's [`Self::FTP`].                     */ pub const fn is_ftp             (self) -> bool {matches!(self, Self::FTP                )}



    /// [`SpecialNotFileSchemeDetails::default_port`].
    pub const fn default_port(self) -> Option<Port> {
        match self {
            Self::File          (_) => None,
            Self::SpecialNotFile(x) => Some(x.default_port()),
        }
    }

    /// [`SpecialNotFileSchemeDetails::default_port_num`].
    pub const fn default_port_num(self) -> Option<u16> {
        match self {
            Self::File          (_) => None,
            Self::SpecialNotFile(x) => Some(x.default_port_num()),
        }
    }

    /// [`SpecialNotFileSchemeDetails::default_port_str`].
    pub const fn default_port_str(self) -> Option<&'static str> {
        match self {
            Self::File          (_) => None,
            Self::SpecialNotFile(x) => Some(x.default_port_str()),
        }
    }
}

impl From<FileSchemeDetails          > for SpecialSchemeDetails {fn from(value: FileSchemeDetails          ) -> Self {Self::File          (value)}}
impl From<SpecialNotFileSchemeDetails> for SpecialSchemeDetails {fn from(value: SpecialNotFileSchemeDetails) -> Self {Self::SpecialNotFile(value)}}



impl FromStr for SpecialSchemeDetails {
    type Err = InvalidSpecialScheme;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

impl TryFrom<&str> for SpecialSchemeDetails {
    type Error = InvalidSpecialScheme;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::parse(value)
    }
}

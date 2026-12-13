//! [`SchemeDetails`].

use crate::prelude::*;

/// Either a [`SpecialSchemeDetails`] or a [`NonSpecialSchemeDetails`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub enum SchemeDetails {
    /** [`SpecialSchemeDetails`].    */ Special   (SpecialSchemeDetails   ),
    /** [`NonSpecialSchemeDetails`]. */ NonSpecial(NonSpecialSchemeDetails),
}

impl SchemeDetails {
    /// Parse a [`Scheme`] literal.
    /// # Errors
    /// If `value` is not a valid schme literal, returns the error [`InvalidScheme`].
    #[inline]
    pub const fn parse(value: &str) -> Result<Self, InvalidScheme> {
        Self::parse_bytes(value.as_bytes())
    }

    /// Parse a [`Scheme`] literal.
    /// # Errors
    /// If `value` is not a valid schme literal, returns the error [`InvalidScheme`].
    pub const fn parse_bytes(value: &[u8]) -> Result<Self, InvalidScheme> {
        match SpecialSchemeDetails::parse_bytes(value) {
            Ok(d) => Ok(Self::Special(d)),
            Err(_) => match Self::check_bytes(value) {
                Ok (()) => Ok(Self::NON_SPECIAL),
                Err(e ) => Err(e),
            }
        }
    }

    /// Parse a [`Scheme`] input.
    /// # Errors
    /// If `value` is not a valid schme input, returns the error [`InvalidScheme`].
    /// # Examples
    /// ```
    /// use better_url::prelude::*;
    ///
    /// assert_eq!(SchemeDetails::parse_input("file"       ).unwrap(), (false, SchemeDetails::FILE       ));
    /// assert_eq!(SchemeDetails::parse_input("FILE"       ).unwrap(), (true , SchemeDetails::FILE       ));
    ///
    /// assert_eq!(SchemeDetails::parse_input("https"      ).unwrap(), (false, SchemeDetails::HTTPS      ));
    /// assert_eq!(SchemeDetails::parse_input("HTTPS"      ).unwrap(), (true , SchemeDetails::HTTPS      ));
    ///
    /// assert_eq!(SchemeDetails::parse_input("non-special").unwrap(), (false, SchemeDetails::NON_SPECIAL));
    /// assert_eq!(SchemeDetails::parse_input("NON-SPECIAL").unwrap(), (true , SchemeDetails::NON_SPECIAL));
    /// ```
    #[inline]
    pub const fn parse_input(value: &str) -> Result<(bool, Self), InvalidScheme> {
        Self::parse_input_bytes(value.as_bytes())
    }

    /// Parse a [`Scheme`] input.
    /// # Errors
    /// If `value` is not a valid schme input, returns the error [`InvalidScheme`].
    pub const fn parse_input_bytes(value: &[u8]) -> Result<(bool, Self), InvalidScheme> {
        match SpecialSchemeDetails::parse_input_bytes(value) {
            Ok((c, d)) => Ok((c, Self::Special(d))),
            Err(_) => match Self::check_input_bytes(value) {
                Ok (c) => Ok((c, Self::NON_SPECIAL)),
                Err(e) => Err(e),
            }
        }
    }

    /// Check if `value` is a valid scheme literal.
    /// # Errors
    /// If `value` is not a valid schme literal, returns the error [`InvalidScheme`].
    #[inline]
    pub const fn check(value: &str) -> Result<(), InvalidScheme> {
        Self::check_bytes(value.as_bytes())
    }

    /// Check if `value` is a valid scheme literal.
    /// # Errors
    /// If `value` is not a valid schme literal, returns the error [`InvalidScheme`].
    pub const fn check_bytes(value: &[u8]) -> Result<(), InvalidScheme> {
        match value {
            [] => Err(InvalidScheme),
            &[first, ref rest @ ..] => {
                let mut class = SCHEME_PATH_BYTE_CLASS_DATA[first as usize];

                if class & 0b0101_0000 != 0 {
                    return Err(InvalidScheme);
                }

                let mut i = 0;
                while i < rest.len() {
                    class |= SCHEME_PATH_BYTE_CLASS_DATA[rest[i] as usize];
                    i += 1;
                }

                if class & 0b0110_0000 != 0 {
                    return Err(InvalidScheme);
                }

                Ok(())
            }
        }
    }

    /// Check if `value` is a valid scheme input and if it needs to be lowercased.
    /// # Errors
    /// If `value` is not a valid schme input, returns the error [`InvalidScheme`].
    #[inline]
    pub const fn check_input(value: &str) -> Result<bool, InvalidScheme> {
        Self::check_input_bytes(value.as_bytes())
    }

    /// Check if `value` is a valid scheme input and if it needs to be lowercased.
    /// # Errors
    /// If `value` is not a valid schme input, returns the error [`InvalidScheme`].
    pub const fn check_input_bytes(value: &[u8]) -> Result<bool, InvalidScheme> {
        match value {
            [] => Err(InvalidScheme),
            &[first, ref rest @ ..] => {
                let mut class = SCHEME_PATH_BYTE_CLASS_DATA[first as usize];

                if class & 0b0001_0000 != 0 {
                    return Err(InvalidScheme);
                }

                let mut i = 0;
                while i < rest.len() {
                    class |= SCHEME_PATH_BYTE_CLASS_DATA[rest[i] as usize];
                    i += 1;
                }

                if class & 0b0010_0000 != 0 {
                    return Err(InvalidScheme);
                }

                Ok(class & 0b0100_0000 != 0)
            }
        }
    }

    /** [`FileSchemeDetails`].                  */ pub const FILE       : Self = Self::Special   (SpecialSchemeDetails   ::File          (FileSchemeDetails                 ));
    /** [`SpecialNotFileSchemeDetails::Http`].  */ pub const HTTP       : Self = Self::Special   (SpecialSchemeDetails   ::SpecialNotFile(SpecialNotFileSchemeDetails::Http ));
    /** [`SpecialNotFileSchemeDetails::Https`]. */ pub const HTTPS      : Self = Self::Special   (SpecialSchemeDetails   ::SpecialNotFile(SpecialNotFileSchemeDetails::Https));
    /** [`SpecialNotFileSchemeDetails::Ws`].    */ pub const WS         : Self = Self::Special   (SpecialSchemeDetails   ::SpecialNotFile(SpecialNotFileSchemeDetails::Ws   ));
    /** [`SpecialNotFileSchemeDetails::Wss`].   */ pub const WSS        : Self = Self::Special   (SpecialSchemeDetails   ::SpecialNotFile(SpecialNotFileSchemeDetails::Wss  ));
    /** [`SpecialNotFileSchemeDetails::Ftp`].   */ pub const FTP        : Self = Self::Special   (SpecialSchemeDetails   ::SpecialNotFile(SpecialNotFileSchemeDetails::Ftp  ));
    /** [`NonSpecialSchemeDetails`].            */ pub const NON_SPECIAL: Self = Self::NonSpecial(NonSpecialSchemeDetails                                                    );

    /// The [`SchemeType`].
    pub const fn r#type(self) -> SchemeType {
        match self {
            Self::Special   (x) => x.r#type(),
            Self::NonSpecial(x) => x.r#type(),
        }
    }

    /** [`SchemeType::is_special`].          */ pub const fn is_special         (self) -> bool {self.r#type().is_special         ()}
    /** [`SchemeType::is_special_not_file`]. */ pub const fn is_special_not_file(self) -> bool {self.r#type().is_special_not_file()}
    /** [`SchemeType::is_non_special`].      */ pub const fn is_non_special     (self) -> bool {self.r#type().is_non_special     ()}



    /** If it's [`Self::FILE`].                    */ pub const fn is_file         (self) -> bool {matches!(self, Self::FILE               )}
    /** If it's [`Self::HTTP`].                    */ pub const fn is_http         (self) -> bool {matches!(self, Self::HTTP               )}
    /** If it's [`Self::HTTPS`].                   */ pub const fn is_https        (self) -> bool {matches!(self, Self::HTTPS              )}
    /** If it's [`Self::HTTP`] or [`Self::HTTPS`]. */ pub const fn is_http_or_https(self) -> bool {matches!(self, Self::HTTP  | Self::HTTPS)}
    /** If it's [`Self::WS`].                      */ pub const fn is_ws           (self) -> bool {matches!(self, Self::WS                 )}
    /** If it's [`Self::WSS`].                     */ pub const fn is_wss          (self) -> bool {matches!(self, Self::WSS                )}
    /** If it's [`Self::WS`] or [`Self::WSS`].     */ pub const fn is_ws_or_wss    (self) -> bool {matches!(self, Self::WS    | Self::WSS  )}
    /** If it's [`Self::FTP`].                     */ pub const fn is_ftp          (self) -> bool {matches!(self, Self::FTP                )}



    /// [`SpecialSchemeDetails::as_str`].
    pub const fn as_known_str(self) -> Option<&'static str> {
        match self {
            Self::Special   (x) => Some(x.as_str()),
            Self::NonSpecial(_) => None,
        }
    }



    /// [`SpecialSchemeDetails::default_port`].
    pub const fn default_port(self) -> Option<Port> {
        match self {
            Self::Special   (x) => x.default_port(),
            Self::NonSpecial(_) => None,
        }
    }

    /// [`SpecialSchemeDetails::default_port_num`].
    pub const fn default_port_num(self) -> Option<u16> {
        match self {
            Self::Special   (x) => x.default_port_num(),
            Self::NonSpecial(_) => None,
        }
    }

    /// [`SpecialSchemeDetails::default_port_str`].
    pub const fn default_port_str(self) -> Option<&'static str> {
        match self {
            Self::Special   (x) => x.default_port_str(),
            Self::NonSpecial(_) => None,
        }
    }
}

impl From<SpecialSchemeDetails       > for SchemeDetails {fn from(value: SpecialSchemeDetails       ) -> Self {Self::Special   (value       )}}
impl From<SpecialNotFileSchemeDetails> for SchemeDetails {fn from(value: SpecialNotFileSchemeDetails) -> Self {Self::Special   (value.into())}}
impl From<FileSchemeDetails          > for SchemeDetails {fn from(value: FileSchemeDetails          ) -> Self {Self::Special   (value.into())}}
impl From<NonSpecialSchemeDetails    > for SchemeDetails {fn from(value: NonSpecialSchemeDetails    ) -> Self {Self::NonSpecial(value       )}}

impl FromStr for SchemeDetails {
    type Err = InvalidScheme;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

impl TryFrom<&str> for SchemeDetails {
    type Error = InvalidScheme;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::parse(value)
    }
}

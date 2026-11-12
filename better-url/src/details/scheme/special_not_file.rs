//! [`SpecialNotFileSchemeDetails`].

use crate::prelude::*;

/// Details for a special but not file scheme.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub enum SpecialNotFileSchemeDetails {
    /** `http`.  */ Http ,
    /** `https`. */ Https,
    /** `ws`.    */ Ws   ,
    /** `wss`.   */ Wss  ,
    /** `ftp`.   */ Ftp  ,
}

impl SpecialNotFileSchemeDetails {
    /// Parse a special not file [`Scheme`] literal.
    /// # Errors
    /// If `value` is not a valid special not file scheme literal, returns the error [`InvalidSpecialNotFileScheme`].
    pub const fn parse(value: &str) -> Result<Self, InvalidSpecialNotFileScheme> {
        match Self::parse_input(value) {
            Ok((false, x)) => Ok(x),
            _ => Err(InvalidSpecialNotFileScheme),
        }
    }

    /// Parse a special not file [`Scheme`] input.
    /// # Errors
    /// If `value` is not a valid special not file scheme input, returns the error [`InvalidSpecialNotFileScheme`].
    /// # Examples
    /// ```
    /// use better_url::prelude::*;
    ///
    /// SpecialNotFileSchemeDetails::parse_input("file").unwrap_err();
    /// SpecialNotFileSchemeDetails::parse_input("FILE").unwrap_err();
    ///
    /// assert_eq!(SpecialNotFileSchemeDetails::parse_input("https").unwrap(), (false, SpecialNotFileSchemeDetails::Https));
    /// assert_eq!(SpecialNotFileSchemeDetails::parse_input("HTTPS").unwrap(), (true , SpecialNotFileSchemeDetails::Https));
    ///
    /// SpecialNotFileSchemeDetails::parse_input("non-special").unwrap_err();
    /// SpecialNotFileSchemeDetails::parse_input("NON-SPECIAL").unwrap_err();
    /// ```
    pub const fn parse_input(value: &str) -> Result<(bool, Self), InvalidSpecialNotFileScheme> {
        match SpecialSchemeDetails::parse_input(value) {
            Ok((c, SpecialSchemeDetails::SpecialNotFile(d))) => Ok((c, d)),
            _                                                => Err(InvalidSpecialNotFileScheme),
        }
    }

    /// The scheme as a [`str`].
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Http  => "http" ,
            Self::Https => "https",
            Self::Ws    => "ws"   ,
            Self::Wss   => "wss"  ,
            Self::Ftp   => "ftp"  ,
        }
    }

    /// The [`SchemeType`].
    pub const fn r#type(self) -> SchemeType {
        SchemeType::SpecialNotFile
    }



    /** If it's [`Self::Http`].                    */ pub fn is_http         (self) -> bool {matches!(self, Self::Http               )}
    /** If it's [`Self::Https`].                   */ pub fn is_https        (self) -> bool {matches!(self, Self::Https              )}
    /** If it's [`Self::Http`] or [`Self::Https`]. */ pub fn is_http_or_https(self) -> bool {matches!(self, Self::Http  | Self::Https)}
    /** If it's [`Self::Ws`].                      */ pub fn is_ws           (self) -> bool {matches!(self, Self::Ws                 )}
    /** If it's [`Self::Wss`].                     */ pub fn is_wss          (self) -> bool {matches!(self, Self::Wss                )}
    /** If it's [`Self::Ws`] or [`Self::Wss`].     */ pub fn is_ws_or_wss    (self) -> bool {matches!(self, Self::Ws    | Self::Wss  )}
    /** If it's [`Self::Ftp`].                     */ pub fn is_ftp          (self) -> bool {matches!(self, Self::Ftp                )}



    /// The default [`Port`].
    pub const fn default_port(self) -> Port {
        match self {
            Self::Http  => Port::DEFAULT_HTTP ,
            Self::Https => Port::DEFAULT_HTTPS,
            Self::Ws    => Port::DEFAULT_WS   ,
            Self::Wss   => Port::DEFAULT_WSS  ,
            Self::Ftp   => Port::DEFAULT_FTP  ,
        }
    }

    /// The default port as a [`u16`].
    pub const fn default_port_num(self) -> u16 {
        match self {
            Self::Http  | Self::Ws  =>  80,
            Self::Https | Self::Wss => 443,
            Self::Ftp               =>  21,
        }
    }

    /// The default port as a [`str`].
    pub const fn default_port_str(self) -> &'static str {
        match self {
            Self::Http  | Self::Ws  =>  "80",
            Self::Https | Self::Wss => "443",
            Self::Ftp               =>  "21",
        }
    }
}



impl FromStr for SpecialNotFileSchemeDetails {
    type Err = InvalidSpecialNotFileScheme;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

impl TryFrom<&str> for SpecialNotFileSchemeDetails {
    type Error = InvalidSpecialNotFileScheme;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::parse(value)
    }
}

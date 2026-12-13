//! Canon.

use crate::prelude::*;

impl<'a> RefBetterUrl<'a> {
    /// The official href getter.
    pub fn canon_get_href(&self) -> &'a str {
        self.serialization
    }

    /// The official protocol getter.
    pub fn canon_get_protocol(&self) -> &'a str {
        &self.serialization[..= self.details.scheme_mark as usize]
    }

    /// The official username getter.
    pub fn canon_get_username(&self) -> &'a str {
        self.username_str()
    }

    /// The official password getter.
    pub fn canon_get_password(&self) -> &'a str {
        self.password_str()
    }

    /// The official hostname getter.
    pub fn canon_get_hostname(&self) -> &'a str {
        self.host_str().unwrap_or_default()
    }

    /// The official host getter.
    pub fn canon_get_host(&self) -> &'a str {
        self.host_port_str().unwrap_or_default()
    }

    /// The official port getter.
    pub fn canon_get_port(&self) -> &'a str {
        self.port_str().unwrap_or_default()
    }

    /// The official pathname getter.
    pub fn canon_get_pathname(&self) -> &'a str {
        self.path_str()
    }

    /// The official search getter.
    pub fn canon_get_search(&self) -> &'a str {
        let x = match self.details.query_mark {
            Some(x) => unsafe {self.serialization.get_unchecked(x.get() as usize .. self.details.fragment_mark.map_or(self.len(), |x| x.get() as usize))},
            None    => "",
        };

        if x == "?" {
            ""
        } else {
            x
        }
    }

    /// The official hash getter.
    pub fn canon_get_hash(&self) -> &'a str {
        let x = match self.details.fragment_mark {
            Some(x) => unsafe {self.serialization.get_unchecked(x.get() as usize ..)},
            None    => "",
        };

        if x == "#" {
            ""
        } else {
            x
        }
    }
}

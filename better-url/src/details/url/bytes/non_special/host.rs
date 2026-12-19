//! Non-special with host.

use crate::prelude::*;

impl UrlDetails {
    /// Parse a non-special URL literal.
    #[inline(never)]
    pub(super) fn parse_non_special_host_bytes(value: &[u8], scheme_details: NonSpecialSchemeDetails, rest: &[u8]) -> Result<Self, InvalidUrlLiteral> {
        let scheme_mark = rest.addr() - 3 - value.addr();

        let (rest, fragment) = pop_fragment_bytes        (rest);
        let (rest, query   ) = pop_query_bytes           (rest);
        let (auth, path    ) = pop_non_special_path_bytes(rest);

        if !is_non_special_path_literal(path) {Err(InvalidUrlLiteral)?;}

        dispatch!(Level::new(), simd => {
            if !simd_is_maybe_non_special_query_literal(simd, query   ) {Err(InvalidUrlLiteral)?;}
            if !simd_is_maybe_fragment_literal         (simd, fragment) {Err(InvalidUrlLiteral)?;}

            Ok(())
        })?;

        let (userinfo, host, port) = split_auth_bytes(auth);

        if host.is_empty() && (userinfo.is_some() || port.is_some()) {
            Err(InvalidUrlLiteral)?;
        }

        if !is_maybe_userinfo_literal(userinfo) {Err(InvalidUrlLiteral)?;}

        let host_details = NonSpecialHostDetails::parse_bytes(host).map_err(|_| InvalidUrlLiteral)?;

        let port_num = match port {
            None => 0,
            Some(port_str) => {
                let port = Port::new(port_str).map_err(|_| InvalidUrlLiteral)?;

                if port.as_str().as_bytes() != port_str {
                    Err(InvalidUrlLiteral)?;
                }

                port.as_num()
            }
        };

        Ok(Self {
            scheme_mark   : scheme_mark as u32,
            username_after: userinfo.and_then(|userinfo| NonZero::new((scheme_mark + 3 + userinfo.memchr(b':').unwrap_or(userinfo.len())) as u32)),
            host_start    :                              NonZero::new((host    .addr()     - value.addr()) as u32) ,
            port_mark     : port    .and_then(|port    | NonZero::new((port    .addr() - 1 - value.addr()) as u32)),
            path_start    :                                           (path    .addr()     - value.addr()) as u32  ,
            query_mark    : query   .and_then(|query   | NonZero::new((query   .addr() - 1 - value.addr()) as u32)),
            fragment_mark : fragment.and_then(|fragment| NonZero::new((fragment.addr() - 1 - value.addr()) as u32)),
            scheme        : scheme_details.into(),
            host          : Some(host_details.into()),
            port          : port_num,
        })
    }
}


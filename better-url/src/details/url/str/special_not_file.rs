//! Special not file.

use crate::prelude::*;

impl UrlDetails {
    /// Parse a special-not-file URL literal.
    #[inline(never)]
    pub(super) fn parse_special_not_file(value: &str, scheme_details: SpecialNotFileSchemeDetails, rest: &str) -> Result<Self, InvalidUrlLiteral> {
        let scheme_mark = rest.addr() - 1 - value.addr();

        let rest = rest.strip_prefix("//").ok_or(InvalidUrlLiteral)?;

        // Path must be present and start with / to be a literal.
        // Authorities containing ? or # are invalid.

        let i = rest.memchr(b'/').ok_or(InvalidUrlLiteral)?;

        let auth = unsafe {rest.get_unchecked(..i)};
        let rest = unsafe {rest.get_unchecked(i..)};

        let (rest, fragment) = pop_fragment(rest);
        let (path, query   ) = pop_query   (rest);

        dispatch!(Level::new(), simd => {
            if !simd_is_freshly_split_special_not_file_path_literal(simd, path    .as_bytes()        ) {Err(InvalidUrlLiteral)?;}
            if !simd_is_maybe_special_query_literal                (simd, query   .map(str::as_bytes)) {Err(InvalidUrlLiteral)?;}
            if !simd_is_maybe_fragment_literal                     (simd, fragment.map(str::as_bytes)) {Err(InvalidUrlLiteral)?;}

            Ok(())
        })?;

        let (userinfo, host, port) = split_auth(auth);

        if !is_maybe_userinfo_literal(userinfo.map(str::as_bytes)) {Err(InvalidUrlLiteral)?;}

        let host_details = SpecialNotFileHostDetails::parse(host).map_err(|_| InvalidUrlLiteral)?;

        let port_num = match port {
            None => 0,
            Some(port_str) => {
                let port = Port::new(port_str).map_err(|_| InvalidUrlLiteral)?;

                if port.as_num() == scheme_details.default_port_num() || port.as_str() != port_str {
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

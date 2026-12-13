//! File.

use crate::prelude::*;

impl UrlDetails {
    /// Parse a file URL literal.
    #[inline(never)]
    pub(super) fn parse_file(value: &str, scheme_details: FileSchemeDetails, mut rest: &str) -> Result<Self, InvalidUrlLiteral> {
        let scheme_mark = rest.addr() - 1 - value.addr();

        rest = rest.strip_prefix("//").ok_or(InvalidUrlLiteral)?;

        let (rest, fragment) = pop_fragment    (rest);
        let (rest, query   ) = pop_query       (rest);
        let (host, path    ) = pop_special_path(rest);

        if !is_file_path_literal          (path    .as_bytes()        ) {Err(InvalidUrlLiteral)?;}
        if !is_maybe_special_query_literal(query   .map(str::as_bytes)) {Err(InvalidUrlLiteral)?;}
        if !is_maybe_fragment_literal     (fragment.map(str::as_bytes)) {Err(InvalidUrlLiteral)?;}

        let host_details = FileHostDetails::parse(host).map_err(|_| InvalidUrlLiteral)?;

        Ok(Self {
            scheme_mark   : scheme_mark as u32,
            username_after: None,
            host_start    :                              NonZero::new((host    .addr()     - value.addr()) as u32) ,
            port_mark     : None,
            path_start    :                                           (path    .addr()     - value.addr()) as u32  ,
            query_mark    : query   .and_then(|query   | NonZero::new((query   .addr() - 1 - value.addr()) as u32)),
            fragment_mark : fragment.and_then(|fragment| NonZero::new((fragment.addr() - 1 - value.addr()) as u32)),
            scheme        : scheme_details.into(),
            host          : Some(host_details.into()),
            port          : 0,
        })
    }
}


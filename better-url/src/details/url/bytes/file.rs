//! File.

use crate::prelude::*;

impl UrlDetails {
    /// Parse a file URL literal.
    #[inline(never)]
    pub(super) fn parse_file_bytes(value: &[u8], scheme_details: FileSchemeDetails, mut rest: &[u8]) -> Result<Self, InvalidUrlLiteral> {
        let scheme_mark = rest.addr() - 1 - value.addr();

        rest = rest.strip_prefix(b"//").ok_or(InvalidUrlLiteral)?;

        let (rest, fragment) = pop_fragment_bytes    (rest);
        let (rest, query   ) = pop_query_bytes       (rest);
        let (host, path    ) = pop_special_path_bytes(rest);

        if !is_file_path_literal(path) {Err(InvalidUrlLiteral)?;}

        dispatch!(Level::new(), simd => {
            if !simd_is_maybe_special_query_literal(simd, query   ) {Err(InvalidUrlLiteral)?;}
            if !simd_is_maybe_fragment_literal     (simd, fragment) {Err(InvalidUrlLiteral)?;}

            Ok(())
        })?;

        let host_details = FileHostDetails::parse_bytes(host).map_err(|_| InvalidUrlLiteral)?;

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


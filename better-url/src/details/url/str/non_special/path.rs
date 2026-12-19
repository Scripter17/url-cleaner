//! Non-special with segmented path.

use crate::prelude::*;

impl UrlDetails {
    /// Parse a non-special URL literal.
    #[inline(never)]
    pub(super) fn parse_non_special_path(value: &str, scheme_details: NonSpecialSchemeDetails, rest: &str) -> Result<Self, InvalidUrlLiteral> {
        let scheme_mark = rest.addr() - 1 - value.addr();

        let (rest, fragment) = pop_fragment(rest);
        let (path, query   ) = pop_query   (rest);

        let path = match path.as_bytes() {
            [b'/', b'.', b'/', ..] => &path[2..],
            _ => path
        };

        if !is_non_special_path_literal(path.as_bytes()) {Err(InvalidUrlLiteral)?;}

        dispatch!(Level::new(), simd => {
            if !simd_is_maybe_non_special_query_literal(simd, query   .map(str::as_bytes)) {Err(InvalidUrlLiteral)?;}
            if !simd_is_maybe_fragment_literal         (simd, fragment.map(str::as_bytes)) {Err(InvalidUrlLiteral)?;}

            Ok(())
        })?;

        Ok(Self {
            scheme_mark   : scheme_mark as u32,
            username_after: None,
            host_start    : None,
            port_mark     : None,
            path_start    :                                           (path    .addr()     - value.addr()) as u32  ,
            query_mark    : query   .and_then(|query   | NonZero::new((query   .addr() - 1 - value.addr()) as u32)),
            fragment_mark : fragment.and_then(|fragment| NonZero::new((fragment.addr() - 1 - value.addr()) as u32)),
            scheme        : scheme_details.into(),
            host          : None,
            port          : 0,
        })
    }
}


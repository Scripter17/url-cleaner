
//! Special-not-file URLs.

use crate::prelude::*;

impl BetterUrl {
    /// [`SchemeType::SpecialNotFile`].
    #[inline(never)]
    pub(super) fn new_special_not_file_bytes(scheme: Scheme<'_>, rest: &[u8]) -> Result<Self, InvalidUrl> {
        let rest = strip_leading_forward_and_back_slashes_bytes(rest);

        let (rest, fragment) = pop_fragment_bytes    (rest);
        let (rest, query   ) = pop_query_bytes       (rest);
        let (auth, path    ) = pop_special_path_bytes(rest);

        let (userinfo, host, port) = split_auth_bytes(auth);



        let userinfo = match userinfo {
            None | Some(b"") | Some(b":") => None,
            Some(x)                       => Some(Userinfo::new(x)),
        };

        let host = SpecialNotFileHost::new(host)?;

        let port = match port {
            None | Some(b"") => MaybePort(None),
            Some(port) => {
                let mut port = MaybePort::new(port)?;

                if port.as_num() == scheme.default_port_num() {
                    port = MaybePort(None);
                }

                port
            },
        };

        let path     = SpecialNotFilePath::new(path    );
        let query    = MaybeSpecialQuery ::new(query   );
        let fragment = MaybeFragment     ::new(fragment);


        let scheme_mark    = scheme.len();
        let username_after = userinfo.as_ref().map   (                 |x| scheme_mark + 3 + x.username_after());
        let host_start     = userinfo.as_ref().map_or(scheme_mark + 3, |x| scheme_mark + 4 + x.len()           );
        let port_mark      = port.is_some().then_some(host_start + host.len());
        let path_start     = host_start + host.len() + port.len().map_or(0, |x| x + 1);
        let path_after     = path_start + path.len();
        let query_mark     = query   .is_some().then_some(path_after                     );
        let fragment_mark  = fragment.is_some().then_some(path_after + query.search_len());

        let len = path_after + query.search_len() + fragment.hash_len();

        if len > u32::MAX as usize {
            Err(TooLong)?;
        }

        let mut serialization = String::with_capacity(len);

        unsafe {
            serialization.extend_unchecked([scheme.as_str(), "://"]);

            if let Some(userinfo) = userinfo {serialization.extend_unchecked([userinfo.as_str(), "@"]);}

            serialization.push_str_unchecked(host.as_str());

            if let Some(port) = port.as_str() {serialization.extend_unchecked([":", port]);}

            serialization.push_str_unchecked(path.as_str());

            if let Some(query   ) = query   .as_str() {serialization.extend_unchecked(["?", query   ])}
            if let Some(fragment) = fragment.as_str() {serialization.extend_unchecked(["#", fragment])}
        }

        debug_assert_eq!(serialization.len(), len);

        Ok(Self {
            serialization: unsafe {UrlString::new_unchecked(serialization)},
            details: UrlDetails {
                scheme_mark   : scheme_mark as u32,
                username_after: username_after.and_then(|x| NonZero::new(x as u32)),
                host_start    : NonZero::new(host_start as u32),
                port_mark     : port_mark.and_then(|x| NonZero::new(x as u32)),
                path_start    : path_start as u32,
                query_mark    : query_mark   .and_then(|x| NonZero::new(x as u32)),
                fragment_mark : fragment_mark.and_then(|x| NonZero::new(x as u32)),
                scheme: scheme.details(),
                host: Some(host.details().into()),
                port: port.as_num().unwrap_or_default(),
            }.into()
        })
    }
}

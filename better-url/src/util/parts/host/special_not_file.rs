//! [`SpecialNotFileHost`].

use std::fmt::Write;

use crate::prelude::*;

/// Make a [`SpecialNotFileHost`].
/// # Errors
/// If `value` is an invalid [`SpecialNotFileHost`], returns the error [`InvalidFileHost`].
pub fn make_special_not_file_host<'a>(value: Cow<'a, str>) -> Result<(bool, Cow<'a, str>, SpecialNotFileHostDetails), InvalidSpecialNotFileHost> {
    match value.as_bytes() {
        [b'[', ..] => {
            let (changed, value, ip) = make_ipv6_host(value)?;

            Ok((changed, value, ip.into()))
        },
        _ => {
            let (a, value       ) = try_percent_decode(value).map_err(|_| InvalidSpecialNotFileHost)?;
            let (b, value, class) = uts46_classify_map_normalize(value);

            if value.is_empty() {
                Err(InvalidSpecialNotFileHost)?
            }

            if class & 0b0001_0100 == 0b0001_0000 {
                Err(InvalidSpecialNotFileHost)?
            } else if class & 0b0000_0110 != 0b0000_0000 && make_cold(|| ends_in_a_number(&value)) {
                #[inline(never)]
                fn outline<'a>(a: bool, b: bool, value: Cow<'a, str>) -> Result<(bool, Cow<'a, str>, SpecialNotFileHostDetails), InvalidSpecialNotFileHost> {
                    let addr = parse_ipv4_addr(&value).ok_or(InvalidIpv4Host)?;

                    let mut normalizer = Normalizer::new(value);
                    write!(normalizer, "{addr}").expect("???");

                    let (c, value) = normalizer.done();

                    Ok((a || b || c, value, addr.into()))
                }

                outline(a, b, value)
            } else if class & 0b0001_0110 == 0b0000_0000 {
                let details = DomainHostDetails::parse_unchecked(&value);

                Ok((a || b, value, details.into()))
            } else {
                #[inline(never)]
                fn outline<'a>(a: bool, b: bool, value: Cow<'a, str>) -> Result<(bool, Cow<'a, str>, SpecialNotFileHostDetails), InvalidSpecialNotFileHost> {
                    let (raw, ascii) = uts46_domain_host_to_ascii(value, false)?;

                    let c = ascii.is_some();

                    let value = ascii.map_or(raw, Into::into);

                    if b && value.bytes().any(|b| FORBIDDEN_DOMAIN_HOST_LITERAL.contains(b)) {
                        Err(InvalidDomainHost)?;
                    }

                    let details = DomainHostDetails::parse_unchecked(&value);

                    Ok((a || b || c, value, details.into()))
                }

                outline(a, b, value)
            }
        }
    }
}

/// Make a [`SpecialNotFileHost`] from bytes.
/// # Errors
/// If `value` is an invalid [`SpecialNotFileHost`], returns the error [`InvalidFileHost`].
pub fn make_special_not_file_host_bytes<'a>(value: Cow<'a, [u8]>) -> Result<(bool, Cow<'a, str>, SpecialNotFileHostDetails), InvalidSpecialNotFileHost> {
    match &*value {
        [b'[', ..] => {
            let (changed, value, ip) = make_ipv6_host_bytes(value)?;

            Ok((changed, value, ip.into()))
        },
        _ => {
            let (a, value       ) = try_percent_decode_bytes(value).map_err(|_| InvalidSpecialNotFileHost)?;
            let (b, value, class) = uts46_classify_map_normalize(value);

            if class & 0b0001_0100 == 0b0001_0000 {
                Err(InvalidSpecialNotFileHost)?
            } else if class & 0b0000_0110 != 0b0000_0000 && make_cold(|| ends_in_a_number(&value)) {
                #[inline(never)]
                fn outline<'a>(a: bool, b: bool, value: Cow<'a, str>) -> Result<(bool, Cow<'a, str>, SpecialNotFileHostDetails), InvalidSpecialNotFileHost> {
                    let addr = parse_ipv4_addr(&value).ok_or(InvalidIpv4Host)?;

                    let mut normalizer = Normalizer::new(value);
                    write!(normalizer, "{addr}").expect("???");

                    let (c, value) = normalizer.done();

                    Ok((a || b || c, value, addr.into()))
                }

                outline(a, b, value)
            } else if class & 0b0001_0110 == 0b0000_0000 && !value.is_empty() {
                let details = DomainHostDetails::parse_unchecked(&value);

                Ok((a || b, value, details.into()))
            } else {
                #[inline(never)]
                fn outline<'a>(a: bool, b: bool, value: Cow<'a, str>) -> Result<(bool, Cow<'a, str>, SpecialNotFileHostDetails), InvalidSpecialNotFileHost> {
                    let (raw, ascii) = uts46_domain_host_to_ascii(value, false)?;

                    let c = ascii.is_some();

                    let value = ascii.map_or(raw, Into::into);

                    if value.bytes().any(|b| FORBIDDEN_DOMAIN_HOST_LITERAL.contains(b)) {
                        Err(InvalidDomainHost)?;
                    }

                    if value.is_empty() {
                        Err(InvalidDomainHost)?
                    }

                    let details = DomainHostDetails::parse_unchecked(&value);

                    Ok((a || b || c, value, details.into()))
                }

                outline(a, b, value)
            }
        }
    }
}


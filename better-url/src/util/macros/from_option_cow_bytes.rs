//! [`from_option_cow_bytes`].

/// Impls for types that impl [`From`] of `Option<Cow<'de, [u8]>>`
macro_rules! from_option_cow_bytes {
    ($($t:ident),*) => {
        $(
            #[cfg(feature = "serde")]
            impl<'de> Deserialize<'de> for $t<'de> {
                fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                    struct V;

                    impl<'de> Visitor<'de> for V {
                        type Value = $t<'de>;

                        fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                            formatter.write_str("a string or bytes")
                        }

                        fn visit_borrowed_str<E: serde::de::Error>(self, value: &'de str) -> Result<Self::Value, E> {
                            Ok(value.into())
                        }

                        fn visit_str<E: serde::de::Error>(self, value: &str) -> Result<Self::Value, E> {
                            Ok($t::from(value).into_owned())
                        }

                        fn visit_string<E: serde::de::Error>(self, value: String) -> Result<Self::Value, E> {
                            Ok(value.into())
                        }

                        fn visit_borrowed_bytes<E: serde::de::Error>(self, value: &'de [u8]) -> Result<Self::Value, E> {
                            Ok(value.into())
                        }

                        fn visit_bytes<E: serde::de::Error>(self, value: &[u8]) -> Result<Self::Value, E> {
                            Ok($t::from(value).into_owned())
                        }

                        fn visit_byte_buf<E: serde::de::Error>(self, value: Vec<u8>) -> Result<Self::Value, E>{
                            Ok(value.into())
                        }

                        fn visit_none<E: serde::de::Error>(self) -> Result<Self::Value, E> {
                            Ok(None::<String>.into())
                        }

                        fn visit_unit<E: serde::de::Error>(self) -> Result<Self::Value, E> {
                            Ok(None::<String>.into())
                        }
                    }

                    deserializer.deserialize_any(V)
                }
            }

            impl<'a> $t<'a> {
                /// Make a new [`Self`].
                pub fn new<T: Into<Self>>(value: T) -> Self {
                    value.into()
                }
            }



            impl<'a                > From<&'a [u8   ]         > for $t<'a     > {fn from(value: &'a [u8   ]         ) -> Self {Some(value).into()}}
            impl<'a, const N: usize> From<&'a [u8; N]         > for $t<'a     > {fn from(value: &'a [u8; N]         ) -> Self {Some(value).into()}}
            impl                     From<    Vec<u8>         > for $t<'static> {fn from(value:     Vec<u8>         ) -> Self {Some(value).into()}}
            impl<'a                > From<&'a Vec<u8>         > for $t<'a     > {fn from(value: &'a Vec<u8>         ) -> Self {Some(value).into()}}
            impl<'a                > From<    Cow<'a, [u8   ]>> for $t<'a     > {fn from(value:     Cow<'a, [u8   ]>) -> Self {Some(value).into()}}
            impl<'a                > From<&'a Cow<'_, [u8   ]>> for $t<'a     > {fn from(value: &'a Cow<'_, [u8   ]>) -> Self {Some(value).into()}}
            impl<'a, const N: usize> From<&'a Cow<'_, [u8; N]>> for $t<'a     > {fn from(value: &'a Cow<'_, [u8; N]>) -> Self {Some(value).into()}}

            impl<'a                > From<Option<&'a [u8   ]         >> for $t<'a     > {fn from(value: Option<&'a [u8   ]>         ) -> Self {value.map(    Cow::<[u8]>::Borrowed      ).into()}}
            impl<'a, const N: usize> From<Option<&'a [u8; N]         >> for $t<'a     > {fn from(value: Option<&'a [u8; N]>         ) -> Self {value.map(|x| Cow::<[u8]>::Borrowed(   x)).into()}}
            impl                     From<Option<    Vec<u8>         >> for $t<'static> {fn from(value: Option<Vec<u8>>             ) -> Self {value.map(    Cow::<[u8]>::Owned         ).into()}}
            impl<'a                > From<Option<&'a Vec<u8>         >> for $t<'a     > {fn from(value: Option<&'a Vec<u8>>         ) -> Self {value.map(|x| Cow::<[u8]>::Borrowed(   x)).into()}}
            impl<'a                > From<Option<&'a Cow<'_, [u8   ]>>> for $t<'a     > {fn from(value: Option<&'a Cow<'_, [u8   ]>>) -> Self {value.map(|x| Cow::<[u8]>::Borrowed(   x)).into()}}
            impl<'a, const N: usize> From<Option<&'a Cow<'_, [u8; N]>>> for $t<'a     > {fn from(value: Option<&'a Cow<'_, [u8; N]>>) -> Self {value.map(|x| Cow::<[u8]>::Borrowed(&**x)).into()}}

            impl<'a                > From<&'a Option<&[u8   ]        >> for $t<'a     > {fn from(value: &'a Option<&[u8   ]>        ) -> Self {value.as_deref().into()}}
            impl<'a, const N: usize> From<&'a Option<&[u8; N]        >> for $t<'a     > {fn from(value: &'a Option<&[u8; N]>        ) -> Self {value.as_deref().into()}}
            impl<'a                > From<&'a Option<Vec<u8>         >> for $t<'a     > {fn from(value: &'a Option<Vec<u8>>         ) -> Self {value.as_deref().into()}}
            impl<'a                > From<&'a Option<Cow<'_, [u8   ]>>> for $t<'a     > {fn from(value: &'a Option<Cow<'_, [u8   ]>>) -> Self {value.as_deref().into()}}
            impl<'a, const N: usize> From<&'a Option<Cow<'_, [u8; N]>>> for $t<'a     > {fn from(value: &'a Option<Cow<'_, [u8; N]>>) -> Self {value.as_deref().into()}}



            impl<'a> From<Option<Cow<'a, str>>> for $t<'a> {
                fn from(value: Option<Cow<'a, str>>) -> Self {
                    value.map(cow_str_to_bytes).into()
                }
            }

            impl<'a> From<    Cow<'a, str>> for $t<'a     > {fn from(value:     Cow<'a, str>) -> Self {Some(value).into()}}
            impl<'a> From<&'a str         > for $t<'a     > {fn from(value: &'a str         ) -> Self {Some(value).into()}}
            impl     From<    String      > for $t<'static> {fn from(value:     String      ) -> Self {Some(value).into()}}
            impl<'a> From<&'a String      > for $t<'a     > {fn from(value: &'a String      ) -> Self {Some(value).into()}}
            impl<'a> From<&'a Cow<'_, str>> for $t<'a     > {fn from(value: &'a Cow<'_, str>) -> Self {Some(value).into()}}

            impl<'a> From<Option<&'a str         >> for $t<'a     > {fn from(value: Option<&'a str         >) -> Self {value.map(    Cow::<str>::Borrowed   ).into()}}
            impl     From<Option<    String      >> for $t<'static> {fn from(value: Option<String          >) -> Self {value.map(    Cow::<str>::Owned      ).into()}}
            impl<'a> From<Option<&'a String      >> for $t<'a     > {fn from(value: Option<&'a String      >) -> Self {value.map(|x| Cow::<str>::Borrowed(x)).into()}}
            impl<'a> From<Option<&'a Cow<'_, str>>> for $t<'a     > {fn from(value: Option<&'a Cow<'_, str>>) -> Self {value.map(|x| Cow::<str>::Borrowed(x)).into()}}

            impl<'a> From<&'a Option<&str        >> for $t<'a     > {fn from(value: &'a Option<&str        >) -> Self {value.as_deref().into()}}
            impl<'a> From<&'a Option<String      >> for $t<'a     > {fn from(value: &'a Option<String      >) -> Self {value.as_deref().into()}}
            impl<'a> From<&'a Option<Cow<'_, str>>> for $t<'a     > {fn from(value: &'a Option<Cow<'_, str>>) -> Self {value.as_deref().into()}}

            impl FromStr for $t<'static> {
                type Err = std::convert::Infallible;

                fn from_str(s: &str) -> Result<Self, Self::Err> {
                    Ok(s.to_string().into())
                }
            }
        )*
    };
}

pub(crate) use from_option_cow_bytes;

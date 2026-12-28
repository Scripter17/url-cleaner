//! Query stuff.

use crate::prelude::*;

mod like;
mod fragment;
mod either;
mod special;
mod non_special;
mod part;

pub use like::*;
pub use fragment::*;
pub use either::*;
pub use special::*;
pub use non_special::*;
pub use part::*;

/// Filter map a query segment literal string into a query segment if and only if its name is `name`.
///
/// If the first byte of `segment` is not `%`, `=`, or the first byte of `name`, returns [`None`] without finding the `=` or decoding the name.
///
/// Used by the `find_iter` methods on the query types.
/// # Examples
/// ```
/// use std::borrow::Cow;
/// use better_url::prelude::*;
/// use better_url::util::*;
///
/// let query = SpecialQuery::new("a+b=c&def=ghi");
///
/// // Sound because it's only given inputs from [`SpecialQuery::iter_strs`].
/// let maker = |segment| unsafe {SpecialQuerySegment::new_unchecked(segment)};
///
/// // Needed to be generic over the 5 definite query types.
/// fn name_getter<'a>(segment: &'a SpecialQuerySegment<'_>) -> Cow<'a, [u8]> {
///     segment.name().decode()
/// }
///
/// // Doesn't need to find the `=` in `a+b=c` or decode `a+b` to `a b` because `a` is not `%`, `=`, or `d`.
/// assert_eq!(query.iter_strs().filter_map(|segment| filter_query_segment_by_name(segment.into(), maker, name_getter, b"def")).next().unwrap(), "def=ghi");
/// ```
#[inline]
pub fn filter_query_segment_by_name<'a, T, M: FnOnce(Cow<'a, str>) -> T, N: for<'b> FnOnce(&'b T) -> Cow<'b, [u8]>>(segment: Cow<'a, str>, maker: M, name_getter: N, name: &[u8]) -> Option<T> {
    match (segment.as_bytes(), name) {
        (&[x, ..], &[y, ..]) if x != b'%' && x != b'=' && x != y => None,
        _ => {
            let ret = maker(segment);

            (name_getter(&ret) == name).then_some(ret)
        }
    }
}

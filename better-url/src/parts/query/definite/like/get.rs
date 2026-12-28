//! Getters.

use crate::prelude::*;

impl<'a> QueryLike<'a> {
    /// Iterate over the segments as [`str`]s.
    pub fn iter_strs(&self) -> SplitAmpersands<'_> {
        SplitAmpersands(Some(self.as_str()))
    }

    /// The [`QueryLikeIter`].
    pub fn iter(&self) -> QueryLikeIter<'_> {
        self.into_iter()
    }

    /// A [`DoubleEndedIterator`] of the [`QueryLikeSegment`]s whose [`QueryLikeName::decode`] is `name`.
    pub fn find_iter<T: AsRef<[u8]>>(&self, name: T) -> impl DoubleEndedIterator<Item = QueryLikeSegment<'_>> {
        let maker = |segment| unsafe {QueryLikeSegment::new_unchecked(segment, self.r#type())};

        fn name_getter<'a>(segment: &'a QueryLikeSegment<'_>) -> Cow<'a, [u8]> {
            segment.name().decode()
        }

        self.iter_strs().filter_map(move |segment| filter_query_segment_by_name(segment.into(), maker, name_getter, name.as_ref()))
    }

    /// The `index`th [`QueryLikeSegment`].
    pub fn get(&self, index: isize) -> Option<QueryLikeSegment<'_>> {
        self.iter().neg_nth(index)
    }

    /// The `index`th [`QueryLikeSegment`] whose [`QueryLikeName::decode`] is `name`.
    pub fn find<T: AsRef<[u8]>>(&self, name: T, index: isize) -> Option<QueryLikeSegment<'_>> {
        self.find_iter(name).neg_nth(index)
    }
}

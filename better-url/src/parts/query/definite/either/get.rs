//! Getters.

use crate::prelude::*;

impl<'a> Query<'a> {
    /// Iterate over the segments as [`str`]s.
    pub fn iter_strs(&self) -> SplitAmpersands<'_> {
        SplitAmpersands(Some(self.as_str()))
    }

    /// The [`QueryIter`].
    pub fn iter(&self) -> QueryIter<'_> {
        self.into_iter()
    }

    /// A [`DoubleEndedIterator`] of the [`QuerySegment`]s whose [`QueryName::decode`] is `name`.
    pub fn find_iter<T: AsRef<[u8]>>(&self, name: T) -> impl DoubleEndedIterator<Item = QuerySegment<'_>> {
        let maker = |segment| unsafe {QuerySegment::new_unchecked(segment, self.r#type())};

        fn name_getter<'a>(segment: &'a QuerySegment<'_>) -> Cow<'a, [u8]> {
            segment.name().decode()
        }

        self.iter_strs().filter_map(move |segment| filter_query_segment_by_name(segment.into(), maker, name_getter, name.as_ref()))
    }

    /// The `index`th [`QuerySegment`].
    pub fn get(&self, index: isize) -> Option<QuerySegment<'_>> {
        self.iter().neg_nth(index)
    }

    /// The `index`th [`QuerySegment`] whose [`QueryName::decode`] is `name`.
    pub fn find<T: AsRef<[u8]>>(&self, name: T, index: isize) -> Option<QuerySegment<'_>> {
        self.find_iter(name).neg_nth(index)
    }
}

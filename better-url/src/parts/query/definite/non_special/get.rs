//! Getters.

use crate::prelude::*;

impl<'a> NonSpecialQuery<'a> {
    /// Iterate over the segments as [`str`]s.
    pub fn iter_strs(&self) -> SplitAmpersands<'_> {
        SplitAmpersands(Some(self.as_str()))
    }

    /// The [`NonSpecialQueryIter`].
    pub fn iter(&self) -> NonSpecialQueryIter<'_> {
        self.into_iter()
    }

    /// A [`DoubleEndedIterator`] of the [`NonSpecialQuerySegment`]s whose [`NonSpecialQueryName::decode`] is `name`.
    pub fn find_iter<T: AsRef<[u8]>>(&self, name: T) -> impl DoubleEndedIterator<Item = NonSpecialQuerySegment<'_>> {
        let maker = |segment| unsafe {NonSpecialQuerySegment::new_unchecked(segment)};

        fn name_getter<'a>(segment: &'a NonSpecialQuerySegment<'_>) -> Cow<'a, [u8]> {
            segment.name().decode()
        }

        self.iter_strs().filter_map(move |segment| filter_query_segment_by_name(segment.into(), maker, name_getter, name.as_ref()))
    }

    /// The `index`th [`NonSpecialQuerySegment`].
    pub fn get(&self, index: isize) -> Option<NonSpecialQuerySegment<'_>> {
        self.iter().neg_nth(index)
    }

    /// The `index`th [`NonSpecialQuerySegment`] whose [`NonSpecialQueryName::decode`] is `name`.
    pub fn find<T: AsRef<[u8]>>(&self, name: T, index: isize) -> Option<NonSpecialQuerySegment<'_>> {
        self.find_iter(name).neg_nth(index)
    }
}

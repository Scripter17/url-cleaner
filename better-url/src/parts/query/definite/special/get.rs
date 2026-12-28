//! Getters.

use crate::prelude::*;

impl<'a> SpecialQuery<'a> {
    /// Iterate over the segments as [`str`]s.
    pub fn iter_strs(&self) -> SplitAmpersands<'_> {
        SplitAmpersands(Some(self.as_str()))
    }

    /// The [`SpecialQueryIter`].
    pub fn iter(&self) -> SpecialQueryIter<'_> {
        self.into_iter()
    }

    /// A [`DoubleEndedIterator`] of the [`SpecialQuerySegment`]s whose [`SpecialQueryName::decode`] is `name`.
    pub fn find_iter<T: AsRef<[u8]>>(&self, name: T) -> impl DoubleEndedIterator<Item = SpecialQuerySegment<'_>> {
        let maker = |segment| unsafe {SpecialQuerySegment::new_unchecked(segment)};

        fn name_getter<'a>(segment: &'a SpecialQuerySegment<'_>) -> Cow<'a, [u8]> {
            segment.name().decode()
        }

        self.iter_strs().filter_map(move |segment| filter_query_segment_by_name(segment.into(), maker, name_getter, name.as_ref()))
    }

    /// The `index`th [`SpecialQuerySegment`].
    pub fn get(&self, index: isize) -> Option<SpecialQuerySegment<'_>> {
        self.iter().neg_nth(index)
    }

    /// The `index`th [`SpecialQuerySegment`] whose [`SpecialQueryName::decode`] is `name`.
    pub fn find<T: AsRef<[u8]>>(&self, name: T, index: isize) -> Option<SpecialQuerySegment<'_>> {
        self.find_iter(name).neg_nth(index)
    }
}

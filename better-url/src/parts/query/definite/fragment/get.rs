//! Getters.

use crate::prelude::*;

impl<'a> FragmentQuery<'a> {
    /// Iterate over the segments as [`str`]s.
    pub fn iter_strs(&self) -> SplitAmpersands<'_> {
        SplitAmpersands(Some(self.as_str()))
    }

    /// The [`FragmentQueryIter`].
    pub fn iter(&self) -> FragmentQueryIter<'_> {
        self.into_iter()
    }

    /// A [`DoubleEndedIterator`] of the [`FragmentQuerySegment`]s whose [`FragmentQueryName::decode`] is `name`.
    pub fn find_iter<T: AsRef<[u8]>>(&self, name: T) -> impl DoubleEndedIterator<Item = FragmentQuerySegment<'_>> {
        let maker = |segment| unsafe {FragmentQuerySegment::new_unchecked(segment)};

        fn name_getter<'a>(segment: &'a FragmentQuerySegment<'_>) -> Cow<'a, [u8]> {
            segment.name().decode()
        }

        self.iter_strs().filter_map(move |segment| filter_query_segment_by_name(segment.into(), maker, name_getter, name.as_ref()))
    }

    /// The `index`th [`FragmentQuerySegment`].
    pub fn get(&self, index: isize) -> Option<FragmentQuerySegment<'_>> {
        self.iter().neg_nth(index)
    }

    /// The `index`th [`FragmentQuerySegment`] whose [`FragmentQueryName::decode`] is `name`.
    pub fn find<T: AsRef<[u8]>>(&self, name: T, index: isize) -> Option<FragmentQuerySegment<'_>> {
        self.find_iter(name).neg_nth(index)
    }
}

//! Fragment.

use crate::prelude::*;

impl<'a> RefBetterUrl<'a> {
    /// The [`Range::start`] of the fragment.
    pub(crate) fn fragment_mark(&self) -> Option<usize> {
        Some(self.details.fragment_mark?.get() as usize + 1)
    }

    /// The [`Range::end`] of the fragment.
    pub(crate) fn fragment_after(&self) -> Option<usize> {
        match self.details.fragment_mark.is_some() {
            true  => Some(self.len()),
            false => None,
        }
    }

    /// The [`Range`] of the fragment.
    pub(crate) fn fragment_range(&self) -> Option<Range<usize>> {
        Some(self.fragment_mark()? .. self.fragment_after()?)
    }



    /// The fragment as a [`str`].
    pub fn fragment_str(&self) -> Option<&'a str> {
        Some(unsafe {self.serialization.get_unchecked(self.fragment_range()?)})
    }

    /// The [`MaybeFragment`].
    pub fn fragment(&self) -> MaybeFragment<'a> {
        unsafe {
            MaybeFragment::new_unchecked(self.fragment_str())
        }
    }

    /// The [`MaybeFragmentQuery`].
    pub fn fragment_query(&self) -> MaybeFragmentQuery<'a> {
        unsafe {
            MaybeFragmentQuery::new_unchecked(self.fragment_str())
        }
    }

    /// [`FragmentQueryIter`].
    pub fn fragment_query_segments(&self) -> FragmentQueryIter<'a> {
        unsafe {FragmentQueryIter::new_unchecked(SplitAmpersands(self.fragment_str()))}
    }

    /// The `index`th fragment [`FragmentQuerySegment`] named `name`.
    pub fn fragment_query_param(&self, name: &str, index: isize) -> Option<FragmentQuerySegment<'a>> {
        self.fragment_query_segments().filter(|s| s.name() == name).neg_nth(index)
    }
}


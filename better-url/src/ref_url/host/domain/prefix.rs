//! Prefix stuff.

use crate::prelude::*;

impl<'a> RefBetterUrl<'a> {
    /// If it has a domain prefix.
    pub fn has_domain_prefix(&self) -> bool {
        self.domain_details().is_some_and(DomainHostDetails::has_prefix)
    }



    /// The [`Range`] of the domain prefix.
    fn domain_prefix_thing(&self) -> Option<Range<usize>> {
        let hs = self.host_start()?;

        Some(hs .. self.domain_details()?.prefix_after()? + hs)
    }

    /// The domain prefix as a [`str`].
    pub fn domain_prefix_str(&self) -> Option<&'a str> {
        Some(unsafe {self.as_str().get_unchecked(self.domain_prefix_thing()?)})
    }

    /// The domain prefix as a [`DomainSegments`].
    pub fn domain_prefix(&self) -> Option<DomainSegments<'a>> {
        Some(unsafe {DomainSegments::new_unchecked(self.domain_prefix_str()?)})
    }



    /// The domain prefix segments as [`str`]s.
    pub fn domain_prefix_segment_strs(&self) -> Option<SplitDots<'a>> {
        Some(SplitDots(Some(self.domain_prefix_str()?)))
    }

    /// The domain prefix's [`DomainSegmentsIter`].
    pub fn domain_prefix_segments(&self) -> Option<DomainSegmentsIter<'a>> {
        Some(unsafe {DomainSegmentsIter::new_unchecked(self.domain_prefix_segment_strs()?)})
    }



    /// The `index`th domain prefix segment as a [`str`].
    pub fn domain_prefix_segment_str(&self, index: isize) -> Option<&'a str> {
        self.domain_prefix_segment_strs()?.neg_nth(index)
    }

    /// The `index`th domain prefix segment as a [`DomainSegment`].
    pub fn domain_prefix_segment(&self, index: isize) -> Option<DomainSegment<'a>> {
        self.domain_prefix_segments()?.neg_nth(index)
    }



    /// The range of domain prefix segments as a [`str`].
    pub fn domain_prefix_range_str<B: RangeBounds<isize>>(&self, range: B) -> Option<&'a str> {
        self.domain_prefix_segments()?.range_str(range)
    }

    /// The range of domain prefix segments as a [`DomainSegments`].
    pub fn domain_prefix_range<B: RangeBounds<isize>>(&self, range: B) -> Option<DomainSegments<'a>> {
        self.domain_prefix_segments()?.range(range)
    }
}

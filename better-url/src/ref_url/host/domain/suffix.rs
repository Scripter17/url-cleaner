//! Suffix stuff.

use crate::prelude::*;

impl<'a> RefBetterUrl<'a> {
    /// If it has a domain suffix.
    pub fn has_domain_suffix(&self) -> bool {
        self.domain_details().is_some()
    }



    /// The [`Range`] of the domain suffix.
    fn domain_suffix_thing(&self) -> Option<Range<usize>> {
        let hs = self.host_start    ()?;
        let ha = self.host_after    ()?;
        let dd = self.domain_details()?;

        Some(hs + dd.suffix_start() .. ha - dd.is_fqdn() as usize)
    }

    /// The domain suffix as a [`str`].
    pub fn domain_suffix_str(&self) -> Option<&'a str> {
        Some(unsafe {self.as_str().get_unchecked(self.domain_suffix_thing()?)})
    }

    /// The domain suffix as a [`DomainSegments`].
    pub fn domain_suffix(&self) -> Option<DomainSegments<'a>> {
        Some(unsafe {DomainSegments::new_unchecked(self.domain_suffix_str()?)})
    }



    /// The domain suffix segments as [`str`]s.
    pub fn domain_suffix_segment_strs(&self) -> Option<SplitDots<'a>> {
        Some(SplitDots(Some(self.domain_suffix_str()?)))
    }

    /// The domain suffix [`DomainSegmentsIter`].
    pub fn domain_suffix_segments(&self) -> Option<DomainSegmentsIter<'a>> {
        Some(unsafe {DomainSegmentsIter::new_unchecked(self.domain_suffix_segment_strs()?)})
    }



    /// The `index`th domain suffix segment as a [`str`].
    pub fn domain_suffix_segment_str(&self, index: isize) -> Option<&'a str> {
        self.domain_suffix_segment_strs()?.neg_nth(index)
    }

    /// The `index`th domain suffix segment as a [`DomainSegment`].
    pub fn domain_suffix_segment(&self, index: isize) -> Option<DomainSegment<'a>> {
        self.domain_suffix_segments()?.neg_nth(index)
    }



    /// The range of domain suffix segments as a [`str`].
    pub fn domain_suffix_range_str<B: RangeBounds<isize>>(&self, range: B) -> Option<&'a str> {
        self.domain_suffix_segments()?.range_str(range)
    }

    /// The range of domain suffix segments as a [`DomainSegments`].
    pub fn domain_suffix_range<B: RangeBounds<isize>>(&self, range: B) -> Option<DomainSegments<'a>> {
        self.domain_suffix_segments()?.range(range)
    }
}

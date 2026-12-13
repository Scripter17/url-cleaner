//! Origin stuff.

use crate::prelude::*;

impl<'a> RefBetterUrl<'a> {
    /// If it has a domain origin.
    pub fn has_domain_origin(&self) -> bool {
        self.domain_details().is_some_and(DomainHostDetails::has_middle)
    }



    /// The [`Range`] of the domain origin.
    fn domain_origin_thing(&self) -> Option<Range<usize>> {
        let hs = self.host_start    ()?;
        let ha = self.host_after    ()?;
        let dd = self.domain_details()?;

        Some(dd.middle_start()? + hs .. ha - dd.is_fqdn() as usize)
    }

    /// The domain origin as a [`str`].
    pub fn domain_origin_str(&self) -> Option<&'a str> {
        Some(unsafe {self.as_str().get_unchecked(self.domain_origin_thing()?)})
    }

    /// The domain origin as a [`DomainSegments`].
    pub fn domain_origin(&self) -> Option<DomainSegments<'a>> {
        Some(unsafe {DomainSegments::new_unchecked(self.domain_origin_str()?)})
    }



    /// The domain origin segments as [`str`]s.
    pub fn domain_origin_segment_strs(&self) -> Option<SplitDots<'a>> {
        Some(SplitDots(Some(self.domain_origin_str()?)))
    }

    /// The domain origin segments as [`DomainSegment`]s.
    pub fn domain_origin_segments(&self) -> Option<DomainSegmentsIter<'a>> {
        Some(unsafe {DomainSegmentsIter::new_unchecked(self.domain_origin_segment_strs()?)})
    }



    /// The `index`th domain origin segment as a [`str`].
    pub fn domain_origin_segment_str(&self, index: isize) -> Option<&'a str> {
        self.domain_origin_segment_strs()?.neg_nth(index)
    }

    /// The `index`th domain origin segment as a [`DomainSegment`].
    pub fn domain_origin_segment(&self, index: isize) -> Option<DomainSegment<'a>> {
        self.domain_origin_segments()?.neg_nth(index)
    }



    /// The range of the domain origin segments as a [`str`].
    pub fn domain_origin_range_str<B: RangeBounds<isize>>(&self, range: B) -> Option<&'a str> {
        self.domain_origin_segments()?.range_str(range)
    }

    /// The range of the domain origin segments as a [`DomainSegments`].
    pub fn domain_origin_range<B: RangeBounds<isize>>(&self, range: B) -> Option<DomainSegments<'a>> {
        self.domain_origin_segments()?.range(range)
    }
}

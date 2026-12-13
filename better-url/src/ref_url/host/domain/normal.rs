//! Normal stuff.

use crate::prelude::*;

impl<'a> RefBetterUrl<'a> {
    /// If it has a domain normal.
    pub fn has_domain_normal(&self) -> bool {
        self.domain_details().is_some()
    }



    /// The [`Range`] of the domain normal.
    fn domain_normal_thing(&self) -> Option<Range<usize>> {
        let hs = self.host_start    ()?;
        let ha = self.host_after    ()?;
        let dd = self.domain_details()?;

        Some(match dd.prefix_is_www() {
            false => hs                                      .. ha - dd.is_fqdn() as usize,
            true  => hs + (dd.data1 & (isize::MAX as usize)) .. ha - dd.is_fqdn() as usize,
        })
    }

    /// The domain normal as a [`str`].
    pub fn domain_normal_str(&self) -> Option<&'a str> {
        Some(unsafe {self.as_str().get_unchecked(self.domain_normal_thing()?)})
    }

    /// The domain normal as a [`DomainSegments`].
    pub fn domain_normal(&self) -> Option<DomainSegments<'a>> {
        Some(unsafe {DomainSegments::new_unchecked(self.domain_normal_str()?)})
    }



    /// The domain normal segments as [`str`]s.
    pub fn domain_normal_segment_strs(&self) -> Option<SplitDots<'a>> {
        Some(SplitDots(Some(self.domain_normal_str()?)))
    }

    /// The domain normal segments as [`DomainSegment`]s.
    pub fn domain_normal_segments(&self) -> Option<DomainSegmentsIter<'a>> {
        Some(unsafe {DomainSegmentsIter::new_unchecked(self.domain_normal_segment_strs()?)})
    }



    /// The `index`th domain normal segment as a [`str`].
    pub fn domain_normal_segment_str(&self, index: isize) -> Option<&'a str> {
        self.domain_normal_segment_strs()?.neg_nth(index)
    }

    /// The `index`th domain normal segment as a [`DomainSegment`].
    pub fn domain_normal_segment(&self, index: isize) -> Option<DomainSegment<'a>> {
        self.domain_normal_segments()?.neg_nth(index)
    }



    /// The range of the domain normal segments as a [`str`].
    pub fn domain_normal_range_str<B: RangeBounds<isize>>(&self, range: B) -> Option<&'a str> {
        self.domain_normal_segments()?.range_str(range)
    }

    /// The range of the domain normal segments as a [`DomainSegments`].
    pub fn domain_normal_range<B: RangeBounds<isize>>(&self, range: B) -> Option<DomainSegments<'a>> {
        self.domain_normal_segments()?.range(range)
    }
}

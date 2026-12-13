//! Labels stuff.

use crate::prelude::*;

impl<'a> RefBetterUrl<'a> {
    /// If it has a domain labels.
    pub fn has_domain_labels(&self) -> bool {
        self.domain_details().is_some()
    }



    /// The [`Range`] of the domain labels.
    fn domain_labels_thing(&self) -> Option<Range<usize>> {
        let hs = self.host_start    ()?;
        let ha = self.host_after    ()?;
        let dd = self.domain_details()?;

        Some(hs .. ha - dd.is_fqdn() as usize)
    }

    /// The domain labels as a [`str`].
    pub fn domain_labels_str(&self) -> Option<&'a str> {
        Some(unsafe {self.as_str().get_unchecked(self.domain_labels_thing()?)})
    }

    /// The domain labels as a [`DomainSegments`].
    pub fn domain_labels(&self) -> Option<DomainSegments<'a>> {
        Some(unsafe {DomainSegments::new_unchecked(self.domain_labels_str()?)})
    }



    /// The domain labels segments as [`str`]s.
    pub fn domain_labels_segment_strs(&self) -> Option<SplitDots<'a>> {
        Some(SplitDots(Some(self.domain_labels_str()?)))
    }

    /// The domain labels segments as a [`DomainSegmentsIter`].
    pub fn domain_labels_segments(&self) -> Option<DomainSegmentsIter<'a>> {
        Some(unsafe {DomainSegmentsIter::new_unchecked(self.domain_labels_segment_strs()?)})
    }



    /// The `index`th domain labels segment as a [`str`].
    pub fn domain_labels_segment_str(&self, index: isize) -> Option<&'a str> {
        self.domain_labels_segment_strs()?.neg_nth(index)
    }

    /// The `index`th domain labels segment as a [`DomainSegment`].
    pub fn domain_labels_segment(&self, index: isize) -> Option<DomainSegment<'a>> {
        self.domain_labels_segments()?.neg_nth(index)
    }



    /// The range of the domain labels segments as a [`str`].
    pub fn domain_labels_range_str<B: RangeBounds<isize>>(&self, range: B) -> Option<&'a str> {
        self.domain_labels_segments()?.range_str(range)
    }

    /// The range of the domain labels segments as a [`DomainSegments`].
    pub fn domain_labels_range<B: RangeBounds<isize>>(&self, range: B) -> Option<DomainSegments<'a>> {
        self.domain_labels_segments()?.range(range)
    }
}

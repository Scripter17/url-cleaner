//! [`DomainHost`] stuff.

use crate::prelude::*;

#[cfg(feature = "psl")]
mod prefix;
#[cfg(feature = "psl")]
mod middle;
#[cfg(feature = "psl")]
mod suffix;
mod fqddot;
mod labels;
#[cfg(feature = "psl")]
mod origin;
#[cfg(feature = "psl")]
mod normal;

impl<'a> RefBetterUrl<'a> {
    /// If it has a domain.
    pub fn has_domain(&self) -> bool {
        self.domain_details().is_some()
    }



    /// The domain host as a [`str`].
    pub fn domain_str(&self) -> Option<&'a str> {
        (self.details.host_type() == Some(HostType::Domain)).then_some(self.host_str()?)
    }

    /// Shorthand for [`Self::domain_labels_segment_strs`].
    pub fn domain_segment_strs(&self) -> Option<SplitDots<'a>> {
        self.domain_labels_segment_strs()
    }

    /// Shorthand for [`Self::domain_labels_segment_str`].
    pub fn domain_segment_str(&self, index: isize) -> Option<&'a str> {
        self.domain_labels_segment_str(index)
    }

    /// Shorthand for [`Self::domain_labels_range_str`].
    pub fn domain_range_str<B: RangeBounds<isize>>(&self, range: B) -> Option<&'a str> {
        self.domain_labels_range_str(range)
    }



    /// The [`DomainHost`].
    pub fn domain(&self) -> Option<DomainHost<'a>> {
        Some(unsafe {DomainHost::from_parts(self.host_str()?, self.domain_details()?)})
    }

    /// Shorthand for [`Self::domain_labels_segments`].
    pub fn domain_segments(&self) -> Option<DomainSegmentsIter<'a>> {
        self.domain_labels_segments()
    }

    /// Shorthand for [`Self::domain_labels_segment`].
    pub fn domain_segment(&self, index: isize) -> Option<DomainSegment<'a>> {
        self.domain_labels_segment(index)
    }

    /// Shorthand for [`Self::domain_labels_range`].
    pub fn domain_range<B: RangeBounds<isize>>(&self, range: B) -> Option<DomainSegments<'a>> {
        self.domain_labels_range(range)
    }
}

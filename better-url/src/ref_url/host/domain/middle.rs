//! Middle stuff.

use crate::prelude::*;

impl<'a> RefBetterUrl<'a> {
    /// If it has a domain middle.
    pub fn has_domain_middle(&self) -> bool {
        self.domain_details().is_some_and(DomainHostDetails::has_middle)
    }



    /// The [`Range`] of the domain middle.
    fn domain_middle_thing(&self) -> Option<Range<usize>> {
        let hs = self.host_start    ()?;
        let dd = self.domain_details()?;

        Some(dd.middle_start()? + hs .. dd.middle_after()? + hs)
    }

    /// The domain middle as a [`str`].
    pub fn domain_middle_str(&self) -> Option<&'a str> {
        Some(unsafe {self.as_str().get_unchecked(self.domain_middle_thing()?)})
    }

    /// The domain middle as a [`DomainSegment`].
    pub fn domain_middle(&self) -> Option<DomainSegment<'a>> {
        Some(unsafe {DomainSegment::new_unchecked(self.domain_middle_str()?)})
    }
}

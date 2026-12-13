//! [`Password`].

use crate::prelude::*;

impl<'a> RefBetterUrl<'a> {
    /// If it has a visible password.
    /// # Examples
    /// ```
    /// use better_url::prelude::*;
    ///
    /// assert!(!RefBetterUrl::new("https://example.com/"                  ).unwrap().has_visible_password());
    /// assert!(!RefBetterUrl::new("https://username@example.com/"         ).unwrap().has_visible_password());
    /// assert!( RefBetterUrl::new("https://:password@example.com/"        ).unwrap().has_visible_password());
    /// assert!( RefBetterUrl::new("https://username:password@example.com/").unwrap().has_visible_password());
    /// ```
    pub fn has_visible_password(&self) -> bool {
        self.details.username_after.zip(self.details.host_start).is_some_and(|(ua, hs)| ua.get() != hs.get() - 1)
    }

    /// The [`Range::start`] of the password.
    pub(crate) fn password_start(&self) -> Option<usize> {
        if self.has_visible_password() {
            Some(self.details.username_after?.get() as usize + 1)
        } else {
            None
        }
    }

    /// The [`Range::end`] of the password.
    pub(crate) fn password_after(&self) -> Option<usize> {
        if self.has_visible_password() {
            Some(self.details.host_start?.get() as usize - 1)
        } else {
            None
        }
    }

    /// The [`Range`] of the password.
    fn password_range(&self) -> Option<Range<usize>> {
        Some(self.password_start()? .. self.password_after()?)
    }

    /// The visible password as a [`str`].
    ///
    /// If the password is the empty string, and thus doesn't show in the URL, returns [`None`].
    ///
    /// Thus, any [`str`] returned is guaranteed to be a substring of the URL.
    pub fn visible_password_str(&self) -> Option<&'a str> {
        Some(unsafe {self.as_str().get_unchecked(self.password_range()?)})
    }

    /// The password as a [`str`].
    ///
    /// Please note that in the case of an empty password the returned `str` will not be a substring of the URL.
    ///
    /// If you need that property, see [`Self::visible_password_str`].
    pub fn password_str(&self) -> &'a str {
        self.visible_password_str().unwrap_or_default()
    }



    /// The visible [`Password`].
    ///
    /// See [`Self::visible_password_str`] for details.
    pub fn visible_password(&self) -> Option<Password<'a>> {
        Some(unsafe {
            Password::new_unchecked(self.visible_password_str()?)
        })
    }

    /// The [`Password`].
    ///
    /// See [`Self::password_str`] for details.
    pub fn password(&self) -> Password<'a> {
        unsafe {
            Password::new_unchecked(self.password_str())
        }
    }
}

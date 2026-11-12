//! Components.

use crate::prelude::*;

/** [`Condition::Extern`].                */ pub type ConditionExtern              =                         fn(&      TaskState             , Option<&     FunctionArgs>                              ) -> Result<bool                   , ConditionError         >;
/** [`Action::Extern`].                   */ pub type ActionExtern                 =                         fn(&mut   TaskState             , Option<&     FunctionArgs>                              ) -> Result<bool                   , ActionError            >;
/** [`StringMatcher::Extern`].            */ pub type StringMatcherExtern          =                         fn(&      TaskState             , Option<&     FunctionArgs>,      Option<&str>           ) -> Result<bool                   , StringMatcherError     >;
/** [`StringModification::Extern::temp`]. */ pub type StringModificationExternTemp = for<'job, 'long, 'temp> fn(&'temp TaskState<'job, 'long>, Option<&'job FunctionArgs>, &mut Option<Cow<'temp, str>>) -> Result<bool                   , StringModificationError>;
/** [`StringModification::Extern::long`]. */ pub type StringModificationExternLong = for<'job, 'long       > fn(&      TaskState<'job, 'long>, Option<&'job FunctionArgs>, &mut Option<Cow<'long, str>>) -> Result<bool                   , StringModificationError>;
/** [`StringSource::Extern::temp`].       */ pub type StringSourceExternTemp       = for<'job, 'long, 'temp> fn(&'temp TaskState<'job, 'long>, Option<&'job FunctionArgs>                              ) -> Result<Option<Cow<'temp, str>>, StringSourceError      >;
/** [`StringSource::Extern::long`].       */ pub type StringSourceExternLong       = for<'job, 'long       > fn(&      TaskState<'job, 'long>, Option<&'job FunctionArgs>                              ) -> Result<Option<Cow<'long, str>>, StringSourceError      >;

mod string_source       ; pub use string_source       ::*;
mod string_modification ; pub use string_modification ::*;
mod string_location     ; pub use string_location     ::*;
mod string_matcher      ; pub use string_matcher      ::*;
mod action              ; pub use action              ::*;
mod condition           ; pub use condition           ::*;
mod url_part            ; pub use url_part            ::*;
mod host_part           ; pub use host_part           ::*;
mod query_param_selector; pub use query_param_selector::*;

//! [`ActionError`].

use crate::prelude::*;

/// [`Action::apply`].
#[derive(Debug, Error)]
pub enum ActionError {
    /** [`ExplicitError`].           */                           #[error(transparent)] ExplicitError              (#[from] ExplicitError            ),
    /** [`TryElseError`].            */                           #[error(transparent)] TryElseError               (#[from] Box<TryElseError<Self>>  ),
    /** [`FirstNotErrorErrors`].     */                           #[error(transparent)] FirstNotErrorErrors        (#[from] FirstNotErrorErrors<Self>),

    /** [`InvalidUrl`].              */                           #[error(transparent)] InvalidUrl                 (#[from] InvalidUrl               ),
    /** [`InvalidJoin`].             */                           #[error(transparent)] InvalidJoin                (#[from] InvalidJoin              ),

    /** [`InvalidHost`].             */                           #[error(transparent)] InvalidHost                (#[from] InvalidHost              ),
    /** [`InvalidDomainSegment`].    */                           #[error(transparent)] InvalidDomainSegment       (#[from] InvalidDomainSegment     ),
    /** [`InvalidDomainSegments`].   */                           #[error(transparent)] InvalidDomainSegments      (#[from] InvalidDomainSegments    ),
    /** [`InvalidPort`].             */                           #[error(transparent)] InvalidPort                (#[from] InvalidPort              ),

    /** [`SetSchemeError`].          */                           #[error(transparent)] SetSchemeError             (#[from] SetSchemeError           ),
    /** [`SetUserinfoError`].        */                           #[error(transparent)] SetUserinfoError           (#[from] SetUserinfoError         ),
    /** [`SetUsernameError`].        */                           #[error(transparent)] SetUsernameError           (#[from] SetUsernameError         ),
    /** [`SetPasswordError`].        */                           #[error(transparent)] SetPasswordError           (#[from] SetPasswordError         ),
    /** [`SetHostError`].            */                           #[error(transparent)] SetHostError               (#[from] SetHostError             ),
    /** [`SetDomainError`].          */                           #[error(transparent)] SetDomainError             (#[from] SetDomainError           ),
    /** [`SetPortError`].            */                           #[error(transparent)] SetPortError               (#[from] SetPortError             ),
    /** [`SetPathError`].            */                           #[error(transparent)] SetPathError               (#[from] SetPathError             ),
    /** [`SetQueryError`].           */                           #[error(transparent)] SetQueryError              (#[from] SetQueryError            ),
    /** [`SetFragmentError`].        */                           #[error(transparent)] SetFragmentError           (#[from] SetFragmentError         ),

    /** [`ConditionError`].          */                           #[error(transparent)] ConditionError             (#[from] ConditionError           ),
    /** [`StringSourceError`].       */                           #[error(transparent)] StringSourceError          (#[from] StringSourceError        ),
    /** [`StringNotFound`].          */                           #[error(transparent)] StringNotFound             (#[from] StringNotFound           ),
    /** [`StringModificationError`]. */                           #[error(transparent)] StringModificationError    (#[from] StringModificationError  ),
    /** [`StringMatcherError`].      */                           #[error(transparent)] StringMatcherError         (#[from] StringMatcherError       ),
    /** [`StringLocationError`].     */                           #[error(transparent)] StringLocationError        (#[from] StringLocationError      ),

    /** [`PartitioningSourceError`]. */                           #[error(transparent)] PartitioningSourceError    (#[from] PartitioningSourceError  ),
    /** [`PartitioningNotFound`].    */                           #[error(transparent)] PartitioningNotFound       (#[from] PartitioningNotFound     ),
    /** [`ListSourceError`].         */                           #[error(transparent)] ListSourceError            (#[from] ListSourceError          ),
    /** [`ListNotFound`].            */                           #[error(transparent)] ListNotFound               (#[from] ListNotFound             ),
    /** [`SetSourceError`].          */                           #[error(transparent)] SetSourceError             (#[from] SetSourceError           ),
    /** [`SetNotFound`].             */                           #[error(transparent)] SetNotFound                (#[from] SetNotFound              ),

    /** [`QueryParamNotFound`].      */                           #[error(transparent)] QueryParamNotFound         (#[from] QueryParamNotFound       ),

    /** [`ReadFromCacheError`].      */ #[cfg(feature = "cache")] #[error(transparent)] ReadFromCacheError         (#[from] ReadFromCacheError       ),
    /** [`WriteToCacheError`].       */ #[cfg(feature = "cache")] #[error(transparent)] WriteToCacheError          (#[from] WriteToCacheError        ),

    /** [`FunctionNotFound`].        */                           #[error(transparent)] FunctionNotFound           (#[from] FunctionNotFound         ),
    /** [`NotInFunction`].           */                           #[error(transparent)] NotInFunction              (#[from] NotInFunction            ),
    /** [`FunctionArgNotFound`].     */                           #[error(transparent)] FunctionArgNotFound        (#[from] FunctionArgNotFound      ),

    /** [`ExternError`].             */                           #[error(transparent)] Extern                     (#[from] ExternError              ),
}

impl From<TryElseError<Self>> for ActionError {fn from(value: TryElseError<Self>) -> Self {Box::new(value).into()}}

//! [`StringSourceError`].

use crate::prelude::*;

/// [`StringSource::get_long`] / [`StringSource::get_temp`].
#[derive(Debug, Error)]
pub enum StringSourceError {
    /** [`ExplicitError`].           */                           #[error(transparent)] ExplicitError              (#[from] ExplicitError                ),
    /** [`AssertionError`].          */                           #[error(transparent)] AssertionError             (#[from] AssertionError               ),
    /** [`TryElseError`].            */                           #[error(transparent)] TryElseError               (#[from] Box<TryElseError<Self>>      ),
    /** [`FirstNotErrorErrors`].     */                           #[error(transparent)] FirstNotErrorErrors        (#[from] FirstNotErrorErrors<Self>    ),

    /** [`StringNotFound`].          */                           #[error(transparent)] StringNotFound             (#[from] StringNotFound               ),
    /** [`StringModificationError`]. */                           #[error(transparent)] StringModificationError    (#[from] StringModificationError      ),
    /** [`Box<StringMatcherError>`]. */                           #[error(transparent)] StringMatcherError         (#[from] Box<StringMatcherError>      ),
    /** [`PartitioningSourceError`]. */                           #[error(transparent)] PartitioningSourceError    (#[from] Box<PartitioningSourceError> ),
    /** [`RegexExpansionError`].     */                           #[error(transparent)] RegexExpansionError        (#[from] Box<RegexExpansionError>     ),

    /** [`PartitioningNotFound`]     */                           #[error(transparent)] PartitioningNotFound       (#[from] Box<PartitioningNotFound>    ),
    /** [`MapNotFound`]              */                           #[error(transparent)] MapNotFound                (#[from] Box<MapNotFound>             ),
    /** [`FlagSourceError`].         */                           #[error(transparent)] FlagSourceError            (#[from] Box<FlagSourceError>         ),
    /** [`VarSourceError`].          */                           #[error(transparent)] VarSourceError             (#[from] Box<VarSourceError>          ),
    /** [`MapSourceError`].          */                           #[error(transparent)] MapSourceError             (#[from] Box<MapSourceError>          ),
    /** [`regex::Error`].            */                           #[error(transparent)] RegexError                 (#[from] Box<regex::Error>            ),

    /** [`std::str::Utf8Error`].     */                           #[error(transparent)] Utf8Error                  (#[from] std::str::Utf8Error          ),

    /** [`NoHttpClient`].            */ #[cfg(feature = "http" )] #[error(transparent)] NoHttpClient               (#[from] NoHttpClient                 ),
    /** [`DoHttpRequestError`].      */ #[cfg(feature = "http" )] #[error(transparent)] DoHttpRequestError         (#[from] Box<DoHttpRequestError>      ),

    /** [`ReadFromCacheError`].      */ #[cfg(feature = "cache")] #[error(transparent)] ReadFromCacheError         (#[from] ReadFromCacheError           ),
    /** [`WriteToCacheError`].       */ #[cfg(feature = "cache")] #[error(transparent)] WriteToCacheError          (#[from] WriteToCacheError            ),

    /** [`FunctionNotFound`].        */                           #[error(transparent)] FunctionNotFound           (#[from] FunctionNotFound             ),
    /** [`NotInFunction`].           */                           #[error(transparent)] NotInFunction              (#[from] NotInFunction                ),
    /** [`FunctionArgNotFound`].     */                           #[error(transparent)] FunctionArgNotFound        (#[from] FunctionArgNotFound          ),

    /** [`ExternError`].             */                           #[error(transparent)] Extern                     (#[from] ExternError                  ),
}

impl From<TryElseError<Self>> for StringSourceError {fn from(value: TryElseError<Self>) -> Self {Box::new(value).into()}}

impl From<StringMatcherError     > for StringSourceError {fn from(value: StringMatcherError     ) -> Self {Box::new(value).into()}}
impl From<PartitioningSourceError> for StringSourceError {fn from(value: PartitioningSourceError) -> Self {Box::new(value).into()}}
impl From<RegexExpansionError    > for StringSourceError {fn from(value: RegexExpansionError    ) -> Self {Box::new(value).into()}}

impl From<PartitioningNotFound   > for StringSourceError {fn from(value: PartitioningNotFound   ) -> Self {Box::new(value).into()}}
impl From<MapNotFound            > for StringSourceError {fn from(value: MapNotFound            ) -> Self {Box::new(value).into()}}
impl From<FlagSourceError        > for StringSourceError {fn from(value: FlagSourceError        ) -> Self {Box::new(value).into()}}
impl From<VarSourceError         > for StringSourceError {fn from(value: VarSourceError         ) -> Self {Box::new(value).into()}}
impl From<MapSourceError         > for StringSourceError {fn from(value: MapSourceError         ) -> Self {Box::new(value).into()}}
impl From<regex::Error           > for StringSourceError {fn from(value: regex::Error           ) -> Self {Box::new(value).into()}}

#[cfg(feature = "http")] impl From<DoHttpRequestError> for StringSourceError {fn from(value: DoHttpRequestError) -> Self {Box::new(value).into()}}

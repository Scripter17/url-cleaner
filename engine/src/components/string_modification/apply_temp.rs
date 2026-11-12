//! [`StringModification::apply_temp`].

use base64::prelude::*;

use crate::prelude::*;

impl StringModification {
    /// Modified a string.
    /// # Errors
    /// See each variant of [`Self`] for when each variant returns an error.
    pub fn apply_temp<'job: 'long, 'long: 'temp, 'temp>(&'job self, ts: &'temp TaskState<'job, 'long>, args: Option<&'job FunctionArgs>, to: &mut Option<Cow<'temp, str>>) -> Result<bool, StringModificationError> {
        Ok(match self {
            // Debug/constants

            Self::None       => false,
            Self::Error(msg) => Err(ExplicitError(msg.clone()))?,

            // Error handling

            Self::IgnoreError(modification) => modification.apply_temp(ts, args, to).unwrap_or(true),
            Self::RevertAndIgnoreError(modification) => {
                let old_to = to.clone();

                match modification.apply_temp(ts, args, to) {
                    Ok(x) => x,
                    Err(_) => {
                        *to = old_to;
                        false
                    }
                }
            },
            Self::RevertError(modification) => {
                let old_to = to.clone();

                match modification.apply_temp(ts, args, to) {
                    Ok(x) => x,
                    Err(e) => {
                        *to = old_to;
                        Err(e)?
                    }
                }
            },
            Self::TryElse {r#try, r#else} => match r#try.apply_temp(ts, args, to) {
                Ok(x) => x,
                Err(try_error) => match r#else.apply_temp(ts, args, to) {
                    Ok(_) => true,
                    Err(else_error) => Err(TryElseError {try_error, else_error})?
                }
            },

            // Logic

            Self::All(modifications) => {
                let mut changed = false;

                for modification in modifications {
                    changed |= modification.apply_temp(ts, args, to)?;
                }

                changed
            },
            Self::FirstNotError(modifications) => {
                let mut errors = Vec::new();

                for modification in modifications {
                    match modification.apply_temp(ts, args, to) {
                        Ok (x) => return Ok(x || !errors.is_empty()),
                        Err(e) => errors.push(e),
                    }
                }

                Err(FirstNotErrorErrors(errors.into()))?
            },
            Self::IfSome(modification) => if to.is_some() {modification.apply_temp(ts, args, to)?} else {false},
            Self::IfMatches {matcher, then, r#else} => if matcher.check(ts, args, to.as_deref())? {then} else {r#else}.apply_temp(ts, args, to)?,

            Self::StringMap {value, map, r#else} => map.get(value.get_temp(ts, args)?.as_deref()).unwrap_or(r#else).apply_temp(ts, args, to)?,
            Self::PartMap   {part , map, r#else} => map.get(part .get     (&ts.url ) .as_deref()).unwrap_or(r#else).apply_temp(ts, args, to)?,



            Self::Set    (value) => {*to = value.get_temp(ts, args)?; true},
            Self::Append (value) => {to.as_mut().ok_or(SubjectIsNone)?.push_str  (   &value.get_some_temp(ts, args)??); true},
            Self::Prepend(value) => {to.as_mut().ok_or(SubjectIsNone)?.insert_str(0, &value.get_some_temp(ts, args)??); true},

            Self::Lowercase => {*to = Some(Cow::Owned(to.as_ref().ok_or(SubjectIsNone)?.to_lowercase())); true},
            Self::Uppercase => {*to = Some(Cow::Owned(to.as_ref().ok_or(SubjectIsNone)?.to_uppercase())); true},



            Self::StripPrefix       (x) => {let to = to.as_mut().ok_or(SubjectIsNone)?; if let Some(x) = to.strip_prefix(&*x.get_some_temp(ts, args)??) {to.retain_range(  to.len() - x.len()..); true} else {Err(StringModificationError::PrefixNotFound)?}},
            Self::StripSuffix       (x) => {let to = to.as_mut().ok_or(SubjectIsNone)?; if let Some(x) = to.strip_suffix(&*x.get_some_temp(ts, args)??) {to.retain_range(..x .len()            ); true} else {Err(StringModificationError::SuffixNotFound)?}},
            Self::TrimPrefix        (x) => {let to = to.as_mut().ok_or(SubjectIsNone)?; if let Some(x) = to.strip_prefix(&*x.get_some_temp(ts, args)??) {to.retain_range(  to.len() - x.len()..); true} else {false}},
            Self::TrimSuffix        (x) => {let to = to.as_mut().ok_or(SubjectIsNone)?; if let Some(x) = to.strip_suffix(&*x.get_some_temp(ts, args)??) {to.retain_range(..x .len()            ); true} else {false}},

            Self::StripBefore       (x) => {let to = to.as_mut().ok_or(SubjectIsNone)?; if let Some(i) = to. find_start (& x.get_some_temp(ts, args)??) {to.retain_range(  i..); true} else {Err(SubstringNotFound)?}},
            Self::StripAfter        (x) => {let to = to.as_mut().ok_or(SubjectIsNone)?; if let Some(i) = to. find_after (& x.get_some_temp(ts, args)??) {to.retain_range(..i  ); true} else {Err(SubstringNotFound)?}},
            Self::KeepBefore        (x) => {let to = to.as_mut().ok_or(SubjectIsNone)?; if let Some(i) = to. find_start (& x.get_some_temp(ts, args)??) {to.retain_range(..i  ); true} else {Err(SubstringNotFound)?}},
            Self::KeepAfter         (x) => {let to = to.as_mut().ok_or(SubjectIsNone)?; if let Some(i) = to. find_after (& x.get_some_temp(ts, args)??) {to.retain_range(  i..); true} else {Err(SubstringNotFound)?}},

            Self::StripBeforeLast   (x) => {let to = to.as_mut().ok_or(SubjectIsNone)?; if let Some(i) = to.rfind_start (& x.get_some_temp(ts, args)??) {to.retain_range(  i..); true} else {Err(SubstringNotFound)?}},
            Self::StripAfterLast    (x) => {let to = to.as_mut().ok_or(SubjectIsNone)?; if let Some(i) = to.rfind_after (& x.get_some_temp(ts, args)??) {to.retain_range(..i  ); true} else {Err(SubstringNotFound)?}},
            Self::KeepBeforeLast    (x) => {let to = to.as_mut().ok_or(SubjectIsNone)?; if let Some(i) = to.rfind_start (& x.get_some_temp(ts, args)??) {to.retain_range(..i  ); true} else {Err(SubstringNotFound)?}},
            Self::KeepAfterLast     (x) => {let to = to.as_mut().ok_or(SubjectIsNone)?; if let Some(i) = to.rfind_after (& x.get_some_temp(ts, args)??) {to.retain_range(  i..); true} else {Err(SubstringNotFound)?}},

            Self::TrimBefore        (x) => {let to = to.as_mut().ok_or(SubjectIsNone)?; if let Some(i) = to. find_start (& x.get_some_temp(ts, args)??) {to.retain_range(  i..); true} else {false}},
            Self::TrimAfter         (x) => {let to = to.as_mut().ok_or(SubjectIsNone)?; if let Some(i) = to. find_after (& x.get_some_temp(ts, args)??) {to.retain_range(..i  ); true} else {false}},
            Self::KeepTrimBefore    (x) => {let to = to.as_mut().ok_or(SubjectIsNone)?; if let Some(i) = to. find_start (& x.get_some_temp(ts, args)??) {to.retain_range(..i  ); true} else {false}},
            Self::KeepTrimAfter     (x) => {let to = to.as_mut().ok_or(SubjectIsNone)?; if let Some(i) = to. find_after (& x.get_some_temp(ts, args)??) {to.retain_range(  i..); true} else {false}},

            Self::TrimBeforeLast    (x) => {let to = to.as_mut().ok_or(SubjectIsNone)?; if let Some(i) = to.rfind_start (& x.get_some_temp(ts, args)??) {to.retain_range(  i..); true} else {false}},
            Self::TrimAfterLast     (x) => {let to = to.as_mut().ok_or(SubjectIsNone)?; if let Some(i) = to.rfind_after (& x.get_some_temp(ts, args)??) {to.retain_range(..i  ); true} else {false}},
            Self::KeepTrimBeforeLast(x) => {let to = to.as_mut().ok_or(SubjectIsNone)?; if let Some(i) = to.rfind_start (& x.get_some_temp(ts, args)??) {to.retain_range(..i  ); true} else {false}},
            Self::KeepTrimAfterLast (x) => {let to = to.as_mut().ok_or(SubjectIsNone)?; if let Some(i) = to.rfind_after (& x.get_some_temp(ts, args)??) {to.retain_range(  i..); true} else {false}},



            Self::Replacen   {find, replace, count} => {*to = Some(Cow::Owned(to.as_ref().ok_or(SubjectIsNone)?.replacen(&*find.get_some_temp(ts, args)??, &replace.get_some_temp(ts, args)??, *count))); true},
            Self::ReplaceAll {find, replace       } => {*to = Some(Cow::Owned(to.as_ref().ok_or(SubjectIsNone)?.replace (&*find.get_some_temp(ts, args)??, &replace.get_some_temp(ts, args)??        ))); true},



            Self::GetJsString  => {*to = Some(get_js_string(to.as_deref().ok_or(SubjectIsNone)?)?.into_owned().into()); true},
            Self::UnescapeHtml => {*to = Some(unescape_html(to.as_deref().ok_or(SubjectIsNone)?)?.into_owned().into()); true},
            Self::GetHtmlAttribute(name) => {
                *to = Some(
                    get_html_attribute(to.as_ref().ok_or(SubjectIsNone)?, &name.get_some_temp(ts, args)??)?
                    .ok_or(StringModificationError::HtmlAttributeNotFound)?
                    .ok_or(StringModificationError::HtmlAttributeHasNoValue)?
                    .into_owned()
                    .into()
                );
                true
            }



            Self::RegexFind(regex) => {
                let to = to.as_mut().ok_or(SubjectIsNone)?;
                to.retain_substr(regex.get()?.find(to).ok_or(StringModificationError::RegexMatchNotFound)?.as_str());
                true
            },
            Self::RegexExpansion {regex, expansion} => {
                *to = expansion.expand(ts, args, &regex.get()?.captures(to.as_ref().ok_or(SubjectIsNone)?).ok_or(StringModificationError::RegexMatchNotFound)?)?.map(|x| x.into_owned().into());
                true
            },
            Self::RegexReplaceOne {regex, replace} => {
                let to = to.as_mut().ok_or(SubjectIsNone)?;
                let temp = regex.get()?.replace(to, &replace.get_some_temp(ts, args)??);
                if !std::ptr::eq::<str>(&**to, &*temp) {
                    *to = temp.into_owned().into();
                    true
                } else {
                    false
                }
            },
            Self::RegexReplaceAll {regex, replace} => {
                let to = to.as_mut().ok_or(SubjectIsNone)?;
                let temp = regex.get()?.replace_all(to, &replace.get_some_temp(ts, args)??);
                if !std::ptr::eq::<str>(&**to, &*temp) {
                    *to = temp.into_owned().into();
                    true
                } else {
                    false
                }
            },
            Self::RegexReplacen {regex, replace, count} => {
                let to = to.as_mut().ok_or(SubjectIsNone)?;
                let temp = regex.get()?.replacen(to, *count, &replace.get_some_temp(ts, args)??);
                if !std::ptr::eq::<str>(&**to, &*temp) {
                    *to = temp.into_owned().into();
                    true
                } else {
                    false
                }
            },



            Self::JsonPointer(pointer) => {
                match serde_json::from_str::<serde_json::Value>(to.as_ref().ok_or(SubjectIsNone)?)?.pointer_mut(&pointer.get_some_temp(ts, args)??).ok_or(StringModificationError::JsonValueNotFound)?.take() {
                    serde_json::Value::String(s) => {*to = Some(s.into()); true},
                    _ => Err(StringModificationError::JsonPointeeIsNotAString)?
                }
            },


            Self::EncodeQueryPart      => if let Some(x) = to.take() {let (changed, x) =       encode_query_part(x); *to = Some(x); changed} else {false},
            Self::LossyDecodeQueryPart => if let Some(x) = to.take() {let (changed, x) = lossy_decode_query_part(x); *to = Some(x); changed} else {false},
            Self::LossyPercentDecode   => if let Some(x) = to.take() {let (changed, x) = lossy_percent_decode   (x); *to = Some(x); changed} else {false},



            Self::Base64Encode(config) => {
                let to = to.as_mut().ok_or(SubjectIsNone)?;
                *to = config.make().encode(to.as_bytes()).into();
                true
            },
            Self::Base64Decode(config) => {
                let to = to.as_mut().ok_or(SubjectIsNone)?;
                *to = String::from_utf8(config.make().decode(to.as_bytes())?).map_err(|e| e.utf8_error())?.into();
                true
            },

            Self::ExtractPart(part) => {*to = part.get(&BetterUrl::new(to.as_deref().ok_or(SubjectIsNone)?)?).map(|x| x.into_owned().into()); true},

            // Misc

            Self::Function   (call    ) => ts.job.cleaner.functions  .string_modifications.get(&call.name                      ).ok_or(FunctionNotFound   )?.apply_temp(ts, Some(&call.args), to)?,
            Self::FunctionArg(name    ) => args.ok_or(NotInFunction)?.string_modifications.get(&*name.get_some_temp(ts, args)??).ok_or(FunctionArgNotFound)?.apply_temp(ts, args            , to)?,
            Self::Extern     {temp, ..} => temp(ts, args, to)?,
        })
    }
}

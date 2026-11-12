//! [`VecMap`].

use crate::prelude::*;

/// A `Vec<(T, U)>` that [`Serialize`]s and [`Deserialize`]s like a [`FxHashMap`].
///
/// Used to reduce the sizes of [`Docs`] and its components by trading constant time lookup for stack size.
///
/// [`Self::contains_key`] and [`Self::get`] do still exist as helpers for [`Cleaner::assert_suitability`] but are never needed in normal use, so them being slow is fine.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Suitability)]
pub struct VecMap<T, U>(pub Vec<(T, U)>);

impl<T, U> IntoIterator for VecMap<T, U> {
    type IntoIter = <Vec<(T, U)> as IntoIterator>::IntoIter;
    type Item = (T, U);

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl<'a, T, U> IntoIterator for &'a VecMap<T, U> {
    type IntoIter = <&'a Vec<(T, U)> as IntoIterator>::IntoIter;
    type Item = &'a (T, U);

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

impl<T, U> VecMap<T, U> {
    /// If [`Self::0`] contains a tuple whose first value is `key`.
    pub fn contains_key<Q: PartialEq + ?Sized>(&self, key: &Q) -> bool where T: Borrow<Q> {
        self.iter().any(|(x, _)| x.borrow() == key)
    }

    /// The second field of the first tuple in [`Self::0`] with a first value of `key`.
    pub fn get<Q: PartialEq + ?Sized>(&self, key: &Q) -> Option<&U> where T: Borrow<Q> {
        self.iter().find_map(|(x, y)| (x.borrow() == key).then_some(y))
    }
}

impl<T, U> Default for VecMap<T, U> {
    fn default() -> Self {
        Self(Default::default())
    }
}

impl<T, U> Deref for VecMap<T, U> {
    type Target = Vec<(T, U)>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T, U> DerefMut for VecMap<T, U> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl<T: Serialize, U: Serialize> Serialize for VecMap<T, U> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut x = serializer.serialize_map(Some(self.len()))?;

        for (k, v) in self.iter() {
            x.serialize_entry(k, v)?;
        }

        x.end()
    }
}

impl<'de, T: Deserialize<'de>, U: Deserialize<'de>> Deserialize<'de> for VecMap<T, U> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct V<T, U>(std::marker::PhantomData<(T, U)>);

        impl<'de, T: Deserialize<'de>, U: Deserialize<'de>> Visitor<'de> for V<T, U> {
            type Value = VecMap<T, U>;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("A map")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut data: A) -> Result<Self::Value, A::Error> {
                let mut ret = Vec::new();

                while let Some(entry) = data.next_entry()? {
                    ret.push(entry);
                }

                Ok(VecMap(ret))
            }
        }

        deserializer.deserialize_map(V(Default::default()))
    }
}


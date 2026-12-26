//! [`Translations`]: the texts of a file, by key.
use super::*;

/// The texts of a locale in a file, by key. The [`Locale`] finds the files, and looks in all of them.
///
/// ```ron
/// { "menu.play": "Jouer", "menu.quit": "Quitter" }
/// ```
///
/// The keys `locale.*` say how the locale works: see [`LocaleFormat`].
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Translations {
    texts: BTreeMap<String, Arc<str>>,
}
impl Translations {
    pub fn iter(&self) -> impl Iterator<Item = (&str, &Arc<str>)> {
        self.texts.iter().map(|(key, text)| (key.as_str(), text))
    }
}

impl Load for Translations {}
impl Save for Translations {}

impl<K: Into<String>, V: Into<Arc<str>>> FromIterator<(K, V)> for Translations {
    fn from_iter<I: IntoIterator<Item = (K, V)>>(iter: I) -> Self {
        Self { texts: iter.into_iter().map(|(key, text)| (key.into(), text.into())).collect() }
    }
}
impl Length for Translations {
    fn len(&self) -> usize {
        self.texts.len()
    }
}
impl<'k> CollectionIndex<&'k str> for Translations {
    type Output = Arc<str>;
    type Ref<'a>
        = &'a Arc<str>
    where
        Self: 'a;
}
impl<'k> Get<&'k str> for Translations {
    fn get<'a>(&'a self, key: &'k str) -> Option<Self::Ref<'a>>
    where
        Self::Output: 'a,
    {
        self.texts.get(key)
    }
}
impl<K: Into<String>, V: Into<Arc<str>>> Insert<K, V> for Translations {
    fn insert(&mut self, key: K, text: V) -> Option<V> {
        self.texts.insert(key.into(), text.into());
        None
    }
}

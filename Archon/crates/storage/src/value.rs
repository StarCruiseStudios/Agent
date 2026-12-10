use std::collections::BTreeMap;

/// The value of one field.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// True or false.
    Bool(bool),
    /// A signed whole number.
    Integer(i64),
    /// A floating point number. A write holding NaN is refused.
    Real(f64),
    /// Text.
    Text(String),
    /// Uninterpreted bytes.
    Bytes(Vec<u8>),
}

/// The named fields of an item or relation. A field with no value is absent.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Fields(BTreeMap<String, Value>);

impl Fields {
    /// No fields.
    pub fn new() -> Self {
        Self::default()
    }

    /// These fields with `name` set to `value`, replacing any value it had.
    #[must_use]
    pub fn with(mut self, name: impl Into<String>, value: Value) -> Self {
        self.0.insert(name.into(), value);
        self
    }

    /// The value of the field `name`, if present.
    pub fn get(&self, name: &str) -> Option<&Value> {
        self.0.get(name)
    }

    /// Every field, ordered by name.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &Value)> {
        self.0.iter().map(|(name, value)| (name.as_str(), value))
    }
}

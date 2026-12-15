use std::collections::BTreeSet;

use serde_json::{Map, Value};

/// Reads the fields of a tool input for its typed detail and keeps what was not read: a field
/// the detail has no place for (a newer CLI's, say) or whose value is not of the type it shows.
pub(crate) struct InputFields<'a> {
    fields: &'a Map<String, Value>,
    unread: BTreeSet<String>,
}

impl<'a> InputFields<'a> {
    /// `None` when `input` is not an object: it has no fields to read.
    pub(crate) fn of(input: &'a Value) -> Option<Self> {
        let fields = input.as_object()?;
        Some(Self {
            fields,
            unread: fields.keys().cloned().collect(),
        })
    }

    pub(crate) fn has(&self, key: &str) -> bool {
        self.fields.contains_key(key)
    }

    pub(crate) fn text(&mut self, key: &str) -> Option<String> {
        self.read(key, |value| value.as_str().map(str::to_owned))
    }

    pub(crate) fn flag(&mut self, key: &str) -> Option<bool> {
        self.read(key, Value::as_bool)
    }

    /// The field's value as `parse` takes it; one it refuses stays unread.
    pub(crate) fn read<T>(
        &mut self,
        key: &str,
        parse: impl FnOnce(&Value) -> Option<T>,
    ) -> Option<T> {
        let value = parse(self.fields.get(key)?)?;
        self.unread.remove(key);
        Some(value)
    }

    /// The items of a list of objects; one `read_item` refuses is skipped and stays unread, as
    /// does each field it leaves.
    pub(crate) fn items<T>(
        &mut self,
        key: &str,
        read_item: impl Fn(&mut InputFields<'_>) -> Option<T>,
    ) -> Vec<T> {
        let Some(values) = self.fields.get(key).and_then(Value::as_array) else {
            return Vec::new();
        };
        self.unread.remove(key);
        let mut items = Vec::with_capacity(values.len());
        for (index, value) in values.iter().enumerate() {
            let read = InputFields::of(value)
                .and_then(|mut fields| read_item(&mut fields).map(|item| (item, fields.unread)));
            match read {
                Some((item, unread)) => {
                    items.push(item);
                    self.unread
                        .extend(unread.iter().map(|field| format!("{key}[{index}].{field}")));
                }
                None => {
                    self.unread.insert(format!("{key}[{index}]"));
                }
            }
        }
        items
    }

    /// The fields not read, by path (`timeout`, `questions[0].options[1].preview`), sorted.
    pub(crate) fn into_unread(self) -> Vec<String> {
        self.unread.into_iter().collect()
    }
}

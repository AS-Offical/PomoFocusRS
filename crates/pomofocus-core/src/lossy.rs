//! Tolerant JSON loading: a bad or missing field falls back to its default
//! instead of failing the whole document.

use serde::{de::DeserializeOwned, Serialize};
use serde_json::Value;

/// Parse `json` into `T`. Invalid JSON, or a non-object, gives `T::default()`.
/// Each field of an object is kept only if the result still deserialises, so one
/// wrongly typed field never discards the others.
pub fn from_json_lossy<T>(json: &str) -> T
where
    T: Default + Serialize + DeserializeOwned,
{
    let Ok(Value::Object(input)) = serde_json::from_str::<Value>(json) else {
        return T::default();
    };
    let Ok(Value::Object(mut merged)) = serde_json::to_value(T::default()) else {
        return T::default();
    };
    for (key, value) in input {
        let previous = merged.insert(key.clone(), value);
        if serde_json::from_value::<T>(Value::Object(merged.clone())).is_err() {
            match previous {
                Some(old) => {
                    merged.insert(key, old);
                }
                None => {
                    merged.remove(&key);
                }
            }
        }
    }
    serde_json::from_value(Value::Object(merged)).unwrap_or_default()
}

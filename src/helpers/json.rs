//! How the program writes JSON.
use serde_json::Value;

/// The `json!` of serde_json, but for its cost: that one writes all that a key of an object takes into the place where it stands, a hundred
/// bytes each time. Here each is a call.
macro_rules! json {
    (@ $it:ident) => {};
    (@ $it:ident $key:literal: null $(, $($more:tt)*)?) => { json!(@ $it $key => Ok(json!(null)), $($($more)*)?) };
    (@ $it:ident $key:literal: { $($in:tt)* } $(, $($more:tt)*)?) => { json!(@ $it $key => Ok(json!({ $($in)* })), $($($more)*)?) };
    (@ $it:ident $key:literal: [ $($in:tt)* ] $(, $($more:tt)*)?) => { json!(@ $it $key => Ok(json!([ $($in)* ])), $($($more)*)?) };
    (@ $it:ident $key:literal: $value:expr $(, $($more:tt)*)?) => { json!(@ $it $key => ::serde_json::to_value(&$value), $($($more)*)?) };
    (@ $it:ident $key:literal => $value:expr, $($more:tt)*) => { $crate::helpers::json::put(&mut $it, $key, $value); json!(@ $it $($more)*); };
    (null) => { ::serde_json::Value::Null };
    ({}) => { ::serde_json::Value::Object(::serde_json::Map::new()) };
    ({ $($all:tt)+ }) => {{ let mut it = ::serde_json::Map::new(); json!(@ it $($all)+); ::serde_json::Value::Object(it) }};
    ([ $($one:tt),* $(,)? ]) => { ::serde_json::Value::Array(vec![$(json!($one)),*]) };
    ([ $($one:expr),* $(,)? ]) => { ::serde_json::Value::Array(vec![$(json!($one)),*]) };
    ($one:expr) => { $crate::helpers::json::sure(::serde_json::to_value(&$one)) };
}
#[inline(never)]
pub fn put(it: &mut serde_json::Map<String, Value>, key: &str, value: serde_json::Result<Value>) {
    it.insert(key.into(), sure(value));
}
#[inline(never)]
pub fn sure(value: serde_json::Result<Value>) -> Value {
    value.unwrap()
}

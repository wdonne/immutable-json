use crate::{api::Value, array::Array, object::Object};
use iter_util::fold_result::FoldResultExt;

/**
Replaces JSON values recursively. If the replacement function produces an object or array,
then they will be recursed into as well.
```rust
# use immutable_json::api::Value;
# use immutable_json::error::Error;
# use immutable_json::replace::replace;
# use std::str::FromStr;
# fn main() -> Result<(), Error>{
let data_in = r#"
   {
       "string": "test",
       "int": 43,
       "float": 5.8,
       "boolean": true,
       "object": {"test": "test"},
       "array": [
           "test",
           1,
           "notest",
           false,
           {"test": "test"},
           [1]
       ]
   }"#;
   let data_out = r#"
      {
          "string": "test2",
          "int": 43,
          "float": 5.8,
          "boolean": true,
          "object": {"test": "test2"},
          "array": [
              "test2",
              1,
              "notest",
              false,
              {"test": "test2"},
              [1]
          ]
      }"#;

let v_in = Value::from_str(data_in)?;
let v_out = Value::from_str(data_out)?;

assert_eq!(v_out,
    replace(&v_in,
        |v: &Value| {
            v.as_string()
                .filter(|s| s == "test")
                .map(|s| Value::String("test2".to_string()))
        }));
#   Ok(())
# }
```
*/
pub fn replace<F>(value: &Value, f: F) -> Value
where
    F: Fn(&Value) -> Option<Value>,
{
    match value {
        Value::Array(a) => Value::Array(replace_array(a, f)),
        Value::Object(o) => Value::Object(replace_object(o, f)),
        _ => replace_value(value, &f).unwrap_or_else(|| value.clone()),
    }
}

pub fn replace_array<F>(array: &Array, f: F) -> Array
where
    F: Fn(&Value) -> Option<Value>,
{
    replace_array_changed(array, &f).unwrap_or_else(|| array.clone())
}

fn replace_array_changed<F>(array: &Array, f: &F) -> Option<Array>
where
    F: Fn(&Value) -> Option<Value>,
{
    let mut updated = false;
    let result = array.iter().enumerate().fold(array.clone(), |a, (i, v)| {
        replace_value(&v, f).map_or(a.clone(), |changed| {
            updated = true;
            a.set(i, &changed).unwrap_or_default()
        })
    });

    if updated { Some(result) } else { None }
}

fn replace_array_changed_with_key<F>(key: &str, array: &Array, f: &F) -> Option<Array>
where
    F: Fn(&str, &Value) -> Option<(String, Value)>,
{
    let mut updated = false;
    let result = array.iter().enumerate().fold(array.clone(), |a, (i, v)| {
        replace_value_with_key(key, &v, f).map_or(a.clone(), |(_, val)| {
            updated = true;
            a.set(i, &val).unwrap_or_default()
        })
    });

    if updated { Some(result) } else { None }
}

pub fn replace_array_with_key<F>(array: &Array, f: F) -> Array
where
    F: Fn(&str, &Value) -> Option<(String, Value)>,
{
    replace_array_with_key_internal("", array, &f)
}

fn replace_array_with_key_internal<F>(key: &str, array: &Array, f: F) -> Array
where
    F: Fn(&str, &Value) -> Option<(String, Value)>,
{
    replace_array_changed_with_key(key, array, &f).unwrap_or(array.clone())
}

fn replace_changed<F>(value: &Value, f: &F) -> Option<Value>
where
    F: Fn(&Value) -> Option<Value>,
{
    match value {
        Value::Array(a) => replace_array_changed(a, f).map(Value::Array),
        Value::Object(o) => replace_object_changed(o, f).map(Value::Object),
        _ => None,
    }
}

fn replace_changed_new<F>(value: &Value, f: &F) -> Option<Value>
where
    F: Fn(&Value) -> Option<Value>,
{
    Some(match value {
        Value::Array(a) => replace_array_changed(a, f).map_or_else(|| value.clone(), Value::Array),
        Value::Object(o) => {
            replace_object_changed(o, f).map_or_else(|| value.clone(), Value::Object)
        }
        _ => value.clone(),
    })
}

fn replace_changed_new_with_key<F>(key: &str, value: &Value, f: &F) -> Option<(String, Value)>
where
    F: Fn(&str, &Value) -> Option<(String, Value)>,
{
    Some((
        key.to_string(),
        match value {
            Value::Array(a) => replace_array_changed_with_key(key, a, f)
                .map_or_else(|| value.clone(), Value::Array),
            Value::Object(o) => {
                replace_object_changed_with_key(o, f).map_or_else(|| value.clone(), Value::Object)
            }
            _ => value.clone(),
        },
    ))
}

fn replace_changed_with_key<F>(key: &str, value: &Value, f: &F) -> Option<Value>
where
    F: Fn(&str, &Value) -> Option<(String, Value)>,
{
    match value {
        Value::Array(a) => replace_array_changed_with_key(key, a, f).map(Value::Array),
        Value::Object(o) => replace_object_changed_with_key(o, f).map(Value::Object),
        _ => None,
    }
}

pub fn replace_object<F>(object: &Object, f: F) -> Object
where
    F: Fn(&Value) -> Option<Value>,
{
    replace_object_changed(object, &f).unwrap_or_else(|| object.clone())
}

fn replace_object_changed<F>(object: &Object, f: &F) -> Option<Object>
where
    F: Fn(&Value) -> Option<Value>,
{
    let mut updated = false;
    let result = object.iter().fold(object.clone(), |o, (k, v)| {
        replace_value(&v, f).map_or(o.clone(), |changed| {
            updated = true;
            o.set(&k, &changed)
        })
    });

    if updated { Some(result) } else { None }
}

fn replace_object_changed_with_key<F>(object: &Object, f: &F) -> Option<Object>
where
    F: Fn(&str, &Value) -> Option<(String, Value)>,
{
    let mut updated = false;
    let result = object.iter().fold(object.clone(), |o, (k, v)| {
        replace_value_with_key(&k, &v, f).map_or(o.clone(), |(new_k, new_v)| {
            updated = true;
            o.remove(&k).set(&new_k, &new_v)
        })
    });

    if updated { Some(result) } else { None }
}

pub fn replace_object_with_key<F>(object: &Object, f: F) -> Object
where
    F: Fn(&str, &Value) -> Option<(String, Value)>,
{
    replace_object_changed_with_key(object, &f).unwrap_or(object.clone())
}

fn replace_value<F>(value: &Value, f: &F) -> Option<Value>
where
    F: Fn(&Value) -> Option<Value>,
{
    f(value).map_or_else(
        || replace_changed(value, f),
        |new_v| replace_changed_new(&new_v, f),
    )
}

fn replace_value_with_key<F>(key: &str, value: &Value, f: &F) -> Option<(String, Value)>
where
    F: Fn(&str, &Value) -> Option<(String, Value)>,
{
    f(key, value).map_or_else(
        || replace_changed_with_key(key, value, f).map(|v| (key.to_string(), v)),
        |(new_k, new_v)| replace_changed_new_with_key(&new_k, &new_v, f),
    )
}

/**
Replaces JSON key/value combinations recursively. If the replacement function produces an object or array,
then they will be recursed into as well.
```rust
# use immutable_json::api::Value;
# use immutable_json::error::Error;
# use immutable_json::replace::replace_with_key;
# use std::str::FromStr;
# fn main() -> Result<(), Error>{
let data_in = r#"
   {
       "string": "test",
       "int": 43,
       "float": 5.8,
       "boolean": true,
       "object": {"test": "test"},
       "array": [
           "test",
           1,
           "notest",
           false,
           {"test": "test"},
           [1]
       ]
   }"#;
   let data_out = r#"
      {
          "string": "test",
          "int": 43,
          "float": 5.8,
          "boolean": true,
          "object": {"test2": "test2"},
          "array": [
              "test",
              1,
              "notest",
              false,
              {"test2": "test2"},
              [1]
          ]
      }"#;

let v_in = Value::from_str(data_in)?;
let v_out = Value::from_str(data_out)?;

assert_eq!(v_out,
    replace_with_key(&v_in,
        |k: &str, v: &Value| {
            v.as_string()
                .filter(|s| k == "test" && s == "test")
                .map(|s| ("test2".to_string(), Value::String("test2".to_string())))
        }));
#   Ok(())
# }
```
*/
pub fn replace_with_key<F>(value: &Value, f: F) -> Value
where
    F: Fn(&str, &Value) -> Option<(String, Value)>,
{
    match value {
        Value::Array(a) => Value::Array(replace_array_with_key_internal("", a, f)),
        Value::Object(o) => Value::Object(replace_object_with_key(o, f)),
        _ => value.clone(),
    }
}

/**
Replaces JSON values recursively. If the replacement function produces an object or array,
then they will be recursed into as well.
```rust
# use anyhow::Error;
# use immutable_json::api::Value;
# use immutable_json::replace::try_replace;
# use std::str::FromStr;
# fn main() -> Result<(), Error>{
let data_in = r#"
   {
       "string": "test",
       "int": 43,
       "float": 5.8,
       "boolean": true,
       "object": {"test": "test"},
       "array": [
           "test",
           1,
           "notest",
           false,
           {"test": "test"},
           [1]
       ]
   }"#;
   let data_out = r#"
      {
          "string": "test2",
          "int": 43,
          "float": 5.8,
          "boolean": true,
          "object": {"test": "test2"},
          "array": [
              "test2",
              1,
              "notest",
              false,
              {"test": "test2"},
              [1]
          ]
      }"#;

let v_in = Value::from_str(data_in)?;
let v_out = Value::from_str(data_out)?;

assert_eq!(v_out,
    try_replace(&v_in,
        |v: &Value| {
            Ok::<Option<Value>, Error>(v.as_string()
                .filter(|s| s == "test")
                .map(|s| Value::String("test2".to_string())))
        })?);
assert!(try_replace(&v_in, |v: &Value| Err(Error::msg("error"))).is_err());
#   Ok(())
# }
```
*/
pub fn try_replace<F, E>(value: &Value, f: F) -> Result<Value, E>
where
    F: Fn(&Value) -> Result<Option<Value>, E>,
{
    Ok(match value {
        Value::Array(a) => Value::Array(try_replace_array(a, f)?),
        Value::Object(o) => Value::Object(try_replace_object(o, f)?),
        _ => try_replace_value(value, &f)?.unwrap_or_else(|| value.clone()),
    })
}

pub fn try_replace_array<F, E>(array: &Array, f: F) -> Result<Array, E>
where
    F: Fn(&Value) -> Result<Option<Value>, E>,
{
    Ok(try_replace_array_changed(array, &f)?.unwrap_or_else(|| array.clone()))
}

fn try_replace_array_changed<F, E>(array: &Array, f: &F) -> Result<Option<Array>, E>
where
    F: Fn(&Value) -> Result<Option<Value>, E>,
{
    let mut updated = false;
    let result = array
        .iter()
        .enumerate()
        .map(|(i, v)| {
            try_replace_value(&v, f).map(|changed| {
                updated = true;
                (i, changed)
            })
        })
        .fold_result(array.clone(), |a, (i, changed)| {
            changed.map_or_else(|| a.clone(), |c| a.set(i, &c).unwrap_or_default())
        })?;

    Ok(if updated { Some(result) } else { None })
}

fn try_replace_array_changed_with_key<F, E>(
    key: &str,
    array: &Array,
    f: &F,
) -> Result<Option<Array>, E>
where
    F: Fn(&str, &Value) -> Result<Option<(String, Value)>, E>,
{
    let mut updated = false;
    let result = array
        .iter()
        .enumerate()
        .map(|(i, v)| {
            try_replace_value_with_key(key, &v, f).map(|changed| {
                updated = true;
                (i, changed.map(|(_, val)| val)) // The key cannot be changed in an array
            })
        })
        .fold_result(array.clone(), |a, (i, changed)| {
            changed.map_or_else(|| a.clone(), |c| a.set(i, &c).unwrap_or_default())
        })?;

    Ok(if updated { Some(result) } else { None })
}

pub fn try_replace_array_with_key<F, E>(array: &Array, f: F) -> Result<Array, E>
where
    F: Fn(&str, &Value) -> Result<Option<(String, Value)>, E>,
{
    try_replace_array_with_key_internal("", array, f)
}

fn try_replace_array_with_key_internal<F, E>(key: &str, array: &Array, f: F) -> Result<Array, E>
where
    F: Fn(&str, &Value) -> Result<Option<(String, Value)>, E>,
{
    Ok(try_replace_array_changed_with_key(key, array, &f)?.unwrap_or(array.clone()))
}

fn try_replace_changed<F, E>(value: &Value, f: &F) -> Result<Option<Value>, E>
where
    F: Fn(&Value) -> Result<Option<Value>, E>,
{
    Ok(match value {
        Value::Array(a) => try_replace_array_changed(a, f)?.map(Value::Array),
        Value::Object(o) => try_replace_object_changed(o, f)?.map(Value::Object),
        _ => None,
    })
}

fn try_replace_changed_new<F, E>(value: &Value, f: &F) -> Result<Option<Value>, E>
where
    F: Fn(&Value) -> Result<Option<Value>, E>,
{
    Ok(Some(match value {
        Value::Array(a) => {
            try_replace_array_changed(a, f)?.map_or_else(|| value.clone(), Value::Array)
        }
        Value::Object(o) => {
            try_replace_object_changed(o, f)?.map_or_else(|| value.clone(), Value::Object)
        }
        _ => value.clone(),
    }))
}

fn try_replace_changed_new_with_key<F, E>(
    key: &str,
    value: &Value,
    f: &F,
) -> Result<Option<(String, Value)>, E>
where
    F: Fn(&str, &Value) -> Result<Option<(String, Value)>, E>,
{
    Ok(Some((
        key.to_string(),
        match value {
            Value::Array(a) => try_replace_array_changed_with_key(key, a, f)?
                .map_or_else(|| value.clone(), Value::Array),
            Value::Object(o) => try_replace_object_changed_with_key(o, f)?
                .map_or_else(|| value.clone(), Value::Object),
            _ => value.clone(),
        },
    )))
}

fn try_replace_changed_with_key<F, E>(key: &str, value: &Value, f: &F) -> Result<Option<Value>, E>
where
    F: Fn(&str, &Value) -> Result<Option<(String, Value)>, E>,
{
    Ok(match value {
        Value::Array(a) => try_replace_array_changed_with_key(key, a, f)?.map(Value::Array),
        Value::Object(o) => try_replace_object_changed_with_key(o, f)?.map(Value::Object),
        _ => None,
    })
}

pub fn try_replace_object<F, E>(object: &Object, f: F) -> Result<Object, E>
where
    F: Fn(&Value) -> Result<Option<Value>, E>,
{
    Ok(try_replace_object_changed(object, &f)?.unwrap_or_else(|| object.clone()))
}

fn try_replace_object_changed<F, E>(object: &Object, f: &F) -> Result<Option<Object>, E>
where
    F: Fn(&Value) -> Result<Option<Value>, E>,
{
    let mut updated = false;
    let result = object
        .iter()
        .map(|(k, v)| {
            try_replace_value(&v, f).map(|changed| {
                updated = true;
                (k, changed)
            })
        })
        .fold_result(object.clone(), |o, (key, changed)| {
            changed.map_or_else(|| o.clone(), |changed| o.set(&key, &changed))
        })?;

    Ok(if updated { Some(result) } else { None })
}

fn try_replace_object_changed_with_key<F, E>(object: &Object, f: &F) -> Result<Option<Object>, E>
where
    F: Fn(&str, &Value) -> Result<Option<(String, Value)>, E>,
{
    let mut updated = false;
    let result = object
        .iter()
        .map(|(k, v)| {
            try_replace_value_with_key(&k, &v, f).map(|changed| {
                updated = true;
                (k, changed)
            })
        })
        .fold_result(object.clone(), |o, (old_key, changed)| {
            changed.map_or_else(
                || o.clone(),
                |(new_k, new_v)| o.remove(&old_key).set(&new_k, &new_v),
            )
        })?;

    Ok(if updated { Some(result) } else { None })
}

pub fn try_replace_object_with_key<F, E>(object: &Object, f: F) -> Result<Object, E>
where
    F: Fn(&str, &Value) -> Result<Option<(String, Value)>, E>,
{
    Ok(try_replace_object_changed_with_key(object, &f)?.unwrap_or(object.clone()))
}

fn try_replace_value<F, E>(value: &Value, f: &F) -> Result<Option<Value>, E>
where
    F: Fn(&Value) -> Result<Option<Value>, E>,
{
    f(value)?.map_or_else(
        || try_replace_changed(value, f),
        |new_v| try_replace_changed_new(&new_v, f),
    )
}

fn try_replace_value_with_key<F, E>(
    key: &str,
    value: &Value,
    f: &F,
) -> Result<Option<(String, Value)>, E>
where
    F: Fn(&str, &Value) -> Result<Option<(String, Value)>, E>,
{
    Ok(match f(key, value)? {
        Some((k, v)) => try_replace_changed_new_with_key(&k, &v, f)?,
        None => try_replace_changed_with_key(key, value, f)?.map(|v| (key.to_string(), v)),
    })
}

/**
Replaces JSON key/value combinations recursively. If the replacement function produces an object or array,
then they will be recursed into as well.
```rust
# use anyhow::Error;
# use immutable_json::api::Value;
# use immutable_json::replace::try_replace_with_key;
# use std::str::FromStr;
# fn main() -> Result<(), Error>{
let data_in = r#"
   {
       "string": "test",
       "int": 43,
       "float": 5.8,
       "boolean": true,
       "object": {"test": "test"},
       "array": [
           "test",
           1,
           "notest",
           false,
           {"test": "test"},
           [1]
       ]
   }"#;
   let data_out = r#"
      {
          "string": "test",
          "int": 43,
          "float": 5.8,
          "boolean": true,
          "object": {"test2": "test2"},
          "array": [
              "test",
              1,
              "notest",
              false,
              {"test2": "test2"},
              [1]
          ]
      }"#;

let v_in = Value::from_str(data_in)?;
let v_out = Value::from_str(data_out)?;

assert_eq!(v_out,
    try_replace_with_key(&v_in,
        |k: &str, v: &Value| {
            Ok::<Option<(String, Value)>, Error>(v.as_string()
                .filter(|s| k == "test" && s == "test")
                .map(|s| ("test2".to_string(), Value::String("test2".to_string()))))
        })?);
assert!(try_replace_with_key(&v_in, |k: &str, v: &Value| Err(Error::msg("error"))).is_err());
#   Ok(())
# }
```
*/
pub fn try_replace_with_key<F, E>(value: &Value, f: F) -> Result<Value, E>
where
    F: Fn(&str, &Value) -> Result<Option<(String, Value)>, E>,
{
    Ok(match value {
        Value::Array(a) => Value::Array(try_replace_array_with_key_internal("", a, f)?),
        Value::Object(o) => Value::Object(try_replace_object_with_key(o, f)?),
        _ => value.clone(),
    })
}

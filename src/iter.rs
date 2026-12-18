use crate::{api::Value, array::Array, object::Object, pointer::JsonPointer};
use imbl::{Vector, vector};
use imbl_util::vector::VectorExtOrd;

#[derive(Clone, Debug)]
struct ArrayIterator {
    array: Array,
    position: usize,
}

#[derive(Clone, Debug)]
enum IterEntry {
    Array(ArrayIterator),
    Object(ObjectIterator),
    One(Value),
}

#[derive(Clone, Debug)]
struct ObjectIterator {
    fields: Vector<String>,
    object: Object,
    position: usize,
}

#[derive(Debug)]
pub struct ValueIter {
    pointer: JsonPointer,
    stack: Vector<IterEntry>,
}

impl Iterator for ArrayIterator {
    type Item = (usize, Value);

    fn next(&mut self) -> Option<Self::Item> {
        if self.position >= self.array.len() {
            None
        } else {
            let result = self
                .array
                .get(self.position)
                .ok()
                .map(|v| (self.position, v));

            self.position += 1;
            result
        }
    }
}

impl ArrayIterator {
    fn new(array: &Array) -> Self {
        Self {
            array: array.clone(),
            position: 0,
        }
    }
}

impl Iterator for ObjectIterator {
    type Item = (String, Value);

    fn next(&mut self) -> Option<Self::Item> {
        if self.position >= self.fields.len() {
            None
        } else {
            let field = self.fields.get(self.position);
            let result = field.and_then(|s| self.object.get(s));

            self.position += 1;
            field.and_then(|f| result.map(|v| (f.clone(), v.clone())))
        }
    }
}

impl ObjectIterator {
    fn new(object: &Object) -> Self {
        let f: Vector<String> = object.iter().map(|(k, _)| k).collect();

        Self {
            fields: f.sort_self(),
            object: object.clone(),
            position: 0,
        }
    }
}

impl IntoIterator for Value {
    type Item = (JsonPointer, Value);
    type IntoIter = ValueIter;

    /// Iterates over the value recursively in document order.
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl Value {
    /**
    Returns an iterator over the value, which navigates recursively in document order.
    ```rust
    # use immutable_json::api::{Number, Value};
    # use immutable_json::array::Array;
    # use immutable_json::object::Object;
    # use immutable_json::error::Error;
    # use std::str::FromStr;
    # fn main() -> Result<(), Error> {
    let array = r#"
       [
         0,
         1,
         [],
         {},
         {
             "f1": 2,
             "f2": 3
         }
       ]"#;
    let object = r#"
       {
           "f1": 0,
           "f2": 1,
           "object": {
               "f1": 2,
               "f2": 3,
               "f3": [
                   4,
                   5
               ]
           },
           "array": [],
           "object2": {}
       }"#;
    let array_values: Vec<(String, i128)> =
        Value::from_str(array)?
            .iter()
            .filter_map(|(pointer, value)| value.as_integer().map(|i| (pointer.to_string(), i)))
            .collect();
    let object_values: Vec<(String, i128)> =
        Value::from_str(object)?
            .iter()
            .filter_map(|(pointer, value)| value.as_integer().map(|i| (pointer.to_string(), i)))
            .collect();
    let one_value: Vec<(String, i128)> =
        Value::Number(Number::Integer(0))
            .iter()
            .filter_map(|(pointer, value)| value.as_integer().map(|i| (pointer.to_string(), i)))
            .collect();

    assert_eq!(
        vec!(
            ("/0".to_string(), 0),
            ("/1".to_string(), 1),
            ("/4/f1".to_string(), 2),
            ("/4/f2".to_string(), 3)
        ),
        array_values
    );
    assert_eq!(
        vec!(
            ("/f1".to_string(), 0),
            ("/f2".to_string(), 1),
            ("/object/f1".to_string(), 2),
            ("/object/f2".to_string(), 3),
            ("/object/f3/0".to_string(), 4),
            ("/object/f3/1".to_string(), 5)
        ),
        object_values
    );
    assert_eq!(vec!(("/".to_string(), 0)), one_value);
    #   Ok(())
    # }
    ```
    */
    pub fn iter(&self) -> ValueIter {
        ValueIter::new(self)
    }
}

impl Iterator for ValueIter {
    type Item = (JsonPointer, Value);

    fn next(&mut self) -> Option<Self::Item> {
        let new_value = self.next_value();
        self.next_step(new_value)
    }
}

impl ValueIter {
    pub(crate) fn new(value: &Value) -> Self {
        Self {
            pointer: JsonPointer::new(),
            stack: vector!(match value {
                Value::Array(a) => IterEntry::Array(ArrayIterator::new(a)),
                Value::Object(o) => IterEntry::Object(ObjectIterator::new(o)),
                _ => IterEntry::One(value.clone()),
            }),
        }
    }

    fn next_step(
        &mut self,
        new_value: Option<(JsonPointer, Value)>,
    ) -> Option<(JsonPointer, Value)> {
        match new_value {
            Some(t) => match t.1.clone() {
                Value::Array(a) => {
                    self.stack
                        .push_back(IterEntry::Array(ArrayIterator::new(&a)));
                    self.pointer = t.0.clone();
                    Some(t.clone())
                }
                Value::Object(o) => {
                    self.stack
                        .push_back(IterEntry::Object(ObjectIterator::new(&o)));
                    self.pointer = t.0.clone();
                    Some(t.clone())
                }
                _ => {
                    if let Some(IterEntry::One(_)) = self.stack.last() {
                        self.stack.pop_back();
                    }

                    Some(t.clone())
                }
            },
            None => {
                self.pop();

                if self.stack.is_empty() {
                    None
                } else {
                    self.next()
                }
            }
        }
    }

    fn next_value(&mut self) -> Option<(JsonPointer, Value)> {
        if self.stack.is_empty() {
            None
        } else {
            match self.stack.get_mut(self.stack.len() - 1) {
                Some(e) => match e {
                    IterEntry::Array(i) => i
                        .next()
                        .map(|(p, v)| (self.pointer.child(&p.to_string()), v.clone())),
                    IterEntry::Object(i) => i.next().map(|(k, v)| (self.pointer.child(&k), v)),
                    IterEntry::One(v) => Some((self.pointer.clone(), v.clone())),
                },
                None => None,
            }
        }
    }

    fn pop(&mut self) {
        self.pointer = self.pointer.parent();
        self.stack.pop_back();
    }
}

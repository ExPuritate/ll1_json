use std::{collections::HashMap, str::FromStr};

use crate::NodeType;

#[derive(Clone, Debug)]
pub enum JsonValueError {
    NoJsonValue,
    IncompleteKeyValue,
    PropertyNotInObject,
    KeyIsNotString,
    FailedToParseInt,
    FailedToDescape(descape::InvalidEscape),
}

type Map = HashMap<String, Value>;

#[derive(Clone, Debug)]
pub enum Value {
    Null,
    Bool(bool),
    Number(JsonNumber),
    String(String),
    Array(Vec<Value>),
    Object(Map),
}

impl FromStr for Value {
    type Err = crate::JsonError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut parser = crate::JsonParser::new(s);
        let node = parser.parse()?;
        Value::from_node_type(node).map_err(crate::JsonError::ValueError)
    }
}

impl Value {
    pub fn from_node_type(node: NodeType) -> Result<Self, JsonValueError> {
        match node.value {
            crate::NodeValue::Json(mut node_types) => {
                let Some(node) = node_types.pop() else {
                    return Err(JsonValueError::NoJsonValue);
                };
                debug_assert!(node_types.is_empty());
                Self::from_node_type(node)
            }
            crate::NodeValue::KVBuilder(..) => Err(JsonValueError::IncompleteKeyValue),
            crate::NodeValue::Property { .. } => Err(JsonValueError::PropertyNotInObject),
            crate::NodeValue::Object(nodes) => {
                let mut map = Map::new();
                for node in nodes {
                    let (key, value) = node.value.unwrap_property();
                    let Value::String(key) = Self::from_node_type(key)? else {
                        return Err(JsonValueError::KeyIsNotString);
                    };
                    let value = Self::from_node_type(value)?;
                    map.insert(key, value);
                }
                Ok(Value::Object(map))
            }
            crate::NodeValue::Array(nodes) => {
                let mut array = Vec::new();
                for node in nodes {
                    array.push(Self::from_node_type(node)?);
                }
                Ok(Value::Array(array))
            }
            crate::NodeValue::String(s) => {
                let s = descape::UnescapeExt::to_unescaped(s)
                    .map_err(JsonValueError::FailedToDescape)?
                    .into_owned();
                Ok(Self::String(s))
            }
            crate::NodeValue::Number(num) => JsonNumber::from_str(num).map(Value::Number),
            crate::NodeValue::Boolean(b) => Ok(Self::Bool(b)),
            crate::NodeValue::Null => Ok(Self::Null),
        }
    }
}

/// Copied from [serde_json](https://github.com/serde-rs/json/blob/master/src/value/mod.rs)
impl Value {
    /// Returns true if the `Value` is an Object. Returns false otherwise.
    ///
    /// For any Value on which `is_object` returns true, `as_object` and
    /// `as_object_mut` are guaranteed to return the map representation of the
    /// object.
    pub fn is_object(&self) -> bool {
        self.as_object().is_some()
    }

    /// If the `Value` is an Object, returns the associated Map. Returns None
    /// otherwise.
    pub fn as_object(&self) -> Option<&Map> {
        match self {
            Value::Object(map) => Some(map),
            _ => None,
        }
    }

    /// If the `Value` is an Object, returns the associated mutable Map.
    /// Returns None otherwise.
    pub fn as_object_mut(&mut self) -> Option<&mut Map> {
        match self {
            Value::Object(map) => Some(map),
            _ => None,
        }
    }

    /// Returns true if the `Value` is an Array. Returns false otherwise.
    ///
    /// For any Value on which `is_array` returns true, `as_array` and
    /// `as_array_mut` are guaranteed to return the vector representing the
    /// array.
    pub fn is_array(&self) -> bool {
        self.as_array().is_some()
    }

    /// If the `Value` is an Array, returns the associated vector. Returns None
    /// otherwise.
    pub fn as_array(&self) -> Option<&Vec<Value>> {
        match self {
            Value::Array(array) => Some(array),
            _ => None,
        }
    }

    /// If the `Value` is an Array, returns the associated mutable vector.
    /// Returns None otherwise.
    pub fn as_array_mut(&mut self) -> Option<&mut Vec<Value>> {
        match self {
            Value::Array(list) => Some(list),
            _ => None,
        }
    }

    /// Returns true if the `Value` is a String. Returns false otherwise.
    ///
    /// For any Value on which `is_string` returns true, `as_str` is guaranteed
    /// to return the string slice.
    pub fn is_string(&self) -> bool {
        self.as_str().is_some()
    }

    /// If the `Value` is a String, returns the associated str. Returns None
    /// otherwise.
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::String(s) => Some(s),
            _ => None,
        }
    }

    /// Returns true if the `Value` is a Number. Returns false otherwise.
    pub fn is_number(&self) -> bool {
        match *self {
            Value::Number(_) => true,
            _ => false,
        }
    }

    /// If the `Value` is a Number, returns the associated [`Number`]. Returns
    /// None otherwise.
    pub fn as_number(&self) -> Option<&JsonNumber> {
        match self {
            Value::Number(number) => Some(number),
            _ => None,
        }
    }

    /// Returns true if the `Value` is a Boolean. Returns false otherwise.
    ///
    /// For any Value on which `is_boolean` returns true, `as_bool` is
    /// guaranteed to return the boolean value.
    pub fn is_boolean(&self) -> bool {
        self.as_bool().is_some()
    }

    /// If the `Value` is a Boolean, returns the associated bool. Returns None
    /// otherwise.
    pub fn as_bool(&self) -> Option<bool> {
        match *self {
            Value::Bool(b) => Some(b),
            _ => None,
        }
    }

    /// Returns true if the `Value` is a Null. Returns false otherwise.
    ///
    /// For any Value on which `is_null` returns true, `as_null` is guaranteed
    /// to return `Some(())`.
    pub fn is_null(&self) -> bool {
        self.as_null().is_some()
    }

    /// If the `Value` is a Null, returns (). Returns None otherwise.
    pub fn as_null(&self) -> Option<()> {
        match *self {
            Value::Null => Some(()),
            _ => None,
        }
    }

    /// Takes the value out of the `Value`, leaving a `Null` in its place.
    pub fn take(&mut self) -> Value {
        std::mem::replace(self, Value::Null)
    }
}

#[derive(Clone, Copy, Debug)]
pub enum JsonNumber {
    Int(u64),
    NegInt(u64),
    Float(f64),
}

impl FromStr for JsonNumber {
    type Err = JsonValueError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        fn inner(s: &str, is_negative: bool) -> Option<JsonNumber> {
            if s.starts_with('-') {
                return inner(&s[1..], !is_negative);
            }
            if s.contains(['e', 'E', '.']) {
                let f = f64::from_str(s).ok()?;
                if is_negative {
                    Some(JsonNumber::Float(-f))
                } else {
                    Some(JsonNumber::Float(f))
                }
            } else {
                let content = u64::from_str(s).ok()?;
                if is_negative {
                    Some(JsonNumber::NegInt(content))
                } else {
                    Some(JsonNumber::Int(content))
                }
            }
        }
        inner(s, false).ok_or(JsonValueError::FailedToParseInt)
    }
}

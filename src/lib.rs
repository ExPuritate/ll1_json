/*!
json -> val .

val ->
string |
number |
bool |
null |
obj |
array .

string -> '"' text '"' | "'" text "'" .

text -> TEXT .

number -> NUM .

bool -> "true" | "false" .

null -> NULL .

obj -> "{" kv "}" .

kv -> string ":" val morekv | .

morekv -> "," kv | .

array -> "[" items "]" .

items -> val moreval | .

moreval -> "," items | .
*/

#![feature(test)]
#![feature(ascii_char)]
#![feature(box_into_inner)]

use core::ascii;
use std::{iter::Peekable, str::CharIndices};

#[cfg(test)]
extern crate test;

#[cfg(test)]
mod tests;

mod value;
pub use value::*;

#[derive(Clone, Copy, Debug)]
pub enum NodeTypeId {
    Json,
    String,
    Number,
}

#[derive(Clone, Debug)]
pub struct NodeType<'a> {
    pub value: NodeValue<'a>,
    pub start: usize,
    pub end: usize,
}

impl<'a> NodeType<'a> {
    pub fn try_push_child(&mut self, child: NodeType<'a>) {
        match &mut self.value {
            NodeValue::Json(nodes) => {
                nodes.push(child);
            }
            NodeValue::KVBuilder(to_build, k, v) => match to_build {
                BuildKeyOrValue::Key => {
                    *k = Some(Box::new(child));
                }
                BuildKeyOrValue::Value => {
                    *v = Some(Box::new(child));
                }
            },
            NodeValue::Property { .. } => (),
            NodeValue::Object(nodes) => {
                nodes.push(child);
            }
            NodeValue::Array(arr) => {
                arr.push(child);
            }
            NodeValue::String(_) => (),
            NodeValue::Number(_) => (),
            NodeValue::Boolean(_) => (),
            NodeValue::Null => (),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum BuildKeyOrValue {
    Key,
    Value,
}

#[derive(Clone, Debug)]
pub enum NodeValue<'a> {
    Json(Vec<NodeType<'a>>),
    KVBuilder(
        BuildKeyOrValue,
        Option<Box<NodeType<'a>>>,
        Option<Box<NodeType<'a>>>,
    ),
    Property {
        key: Box<NodeType<'a>>,
        value: Box<NodeType<'a>>,
    },
    Object(Vec<NodeType<'a>>),
    Array(Vec<NodeType<'a>>),
    String(&'a str),
    Number(&'a str),
    Boolean(bool),
    Null,
}

impl<'a> NodeValue<'a> {
    pub fn try_string(self) -> Option<&'a str> {
        match self {
            NodeValue::String(s) => Some(s),
            _ => None,
        }
    }
    pub fn unwrap_property(self) -> (NodeType<'a>, NodeType<'a>) {
        match self {
            Self::Property { key, value } => (Box::into_inner(key), Box::into_inner(value)),
            _ => panic!("Not a property"),
        }
    }
    pub fn get_kv_builder_key(&mut self) -> Option<Box<NodeType<'a>>> {
        match self {
            Self::KVBuilder(to_build, key, _) => {
                *to_build = BuildKeyOrValue::Value;
                key.take()
            }
            _ => None,
        }
    }
    pub fn get_kv_builder_value(&mut self) -> Option<Box<NodeType<'a>>> {
        match self {
            Self::KVBuilder(_, _, val) => val.take(),
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
pub enum JsonError {
    UnexpectedEOF,
    UnknownChar(char),
    InvalidString(char),
    InvalidBooleanTrue(char),
    InvalidBooleanFalse(char),
    InvalidNull(char),
    InvalidObject(char),
    InvalidKv(char),
    InvalidArray(char),
    ValueError(JsonValueError),
}

pub struct JsonParser<'a> {
    raw: Peekable<CharIndices<'a>>,
    s: &'a str,
}

impl<'a> JsonParser<'a> {
    pub fn pos(&mut self) -> usize {
        self.raw.peek().map(|x| x.0).unwrap_or(self.s.len())
    }
    fn peek(&mut self) -> Option<char> {
        self.raw.peek().map(|x| x.1)
    }
    fn next(&mut self) {
        self.raw.next();
    }
    fn skip_whitespace(&mut self) {
        while self.peek().is_some_and(char::is_whitespace) {
            self.next();
        }
    }
    pub fn new(to_parse: &'a str) -> Self {
        Self {
            raw: to_parse.char_indices().peekable(),
            s: to_parse,
        }
    }
    pub fn parse<'b: 'a>(&'b mut self) -> Result<NodeType<'a>, JsonError> {
        self.skip_whitespace();
        self.json()
    }

    fn json(&mut self) -> Result<NodeType<'a>, JsonError> {
        let start = self.pos();
        let mut json = NodeType {
            value: NodeValue::Json(vec![]),
            start,
            end: 0,
        };
        self.val(&mut json)?;
        json.end = self.pos();
        Ok(json)
    }

    fn val(&mut self, parent: &mut NodeType<'a>) -> Result<(), JsonError> {
        match self.peek().ok_or(JsonError::UnexpectedEOF)? {
            '"' | '\'' => self.string(parent),
            x if Self::is_number(x) => self.number(parent),
            't' | 'f' => self.boolean(parent),
            'n' => self.null(parent),
            '{' => self.obj(parent),
            '[' => self.array(parent),

            x => Err(JsonError::UnknownChar(x)),
        }
    }

    fn string(&mut self, parent: &mut NodeType<'a>) -> Result<(), JsonError> {
        self.skip_whitespace();
        let start = self.pos();
        let quote = self.peek().unwrap();
        self.next();

        let text = self.text(quote)?;

        if let Some(peek) = self.peek() {
            if peek == quote {
                self.next();
                let end = self.pos();
                let str = NodeType {
                    value: NodeValue::String(text),
                    start,
                    end,
                };
                parent.try_push_child(str);
                Ok(())
            } else {
                Err(JsonError::InvalidString(peek))
            }
        } else {
            Err(JsonError::UnexpectedEOF)
        }
    }

    fn text(&mut self, quote: char) -> Result<&'a str, JsonError> {
        let start = self.pos();
        let mut has_slash = false;
        while let Some(peeked) = self.peek() {
            if has_slash {
                has_slash = false;
                self.next();
                continue;
            }
            if peeked == '\\' {
                has_slash = true;
                self.next();
                continue;
            }
            if peeked == quote {
                break;
            }
            self.next();
        }
        let end = self.pos();
        Ok(&self.s[start..end])
    }

    fn number(&mut self, parent: &mut NodeType<'a>) -> Result<(), JsonError> {
        self.skip_whitespace();
        let start = self.pos();
        while let Some(peeked) = self.peek() {
            if !Self::is_number(peeked) {
                break;
            }
            self.next();
        }
        let end = self.pos();
        let number = NodeType {
            value: NodeValue::Number(&self.s[start..end]),
            start,
            end,
        };
        parent.try_push_child(number);
        Ok(())
    }

    fn is_number(ch: char) -> bool {
        ch.is_ascii_digit() || ch.eq_ignore_ascii_case(&'e') || ch == '.' || ch == '-'
    }

    fn boolean(&mut self, parent: &mut NodeType<'a>) -> Result<(), JsonError> {
        self.skip_whitespace();
        let start = self.pos();
        let value;
        // true
        match self.peek().unwrap() {
            't' => {
                self.next();
                let mut c = self.peek().ok_or(JsonError::UnexpectedEOF)?;
                if c == 'r' {
                    self.next();
                } else {
                    return Err(JsonError::InvalidBooleanTrue(c));
                }
                c = self.peek().ok_or(JsonError::UnexpectedEOF)?;
                if c == 'u' {
                    self.next();
                } else {
                    return Err(JsonError::InvalidBooleanTrue(c));
                }
                c = self.peek().ok_or(JsonError::UnexpectedEOF)?;
                if c == 'e' {
                    self.next();
                } else {
                    return Err(JsonError::InvalidBooleanTrue(c));
                }
                value = true;
            }
            'f' => {
                self.next();
                let mut c = self.peek().ok_or(JsonError::UnexpectedEOF)?;
                if c == 'a' {
                    self.next();
                } else {
                    return Err(JsonError::InvalidBooleanFalse(c));
                }
                c = self.peek().ok_or(JsonError::UnexpectedEOF)?;
                if c == 'l' {
                    self.next();
                } else {
                    return Err(JsonError::InvalidBooleanFalse(c));
                }
                c = self.peek().ok_or(JsonError::UnexpectedEOF)?;
                if c == 's' {
                    self.next();
                } else {
                    return Err(JsonError::InvalidBooleanFalse(c));
                }
                c = self.peek().ok_or(JsonError::UnexpectedEOF)?;
                if c == 'e' {
                    self.next();
                } else {
                    return Err(JsonError::InvalidBooleanFalse(c));
                }
                value = false;
            }
            x => {
                return Err(JsonError::UnknownChar(x));
            }
        }
        let end = self.pos();
        let boolean = NodeType {
            value: NodeValue::Boolean(value),
            start,
            end,
        };
        parent.try_push_child(boolean);
        Ok(())
    }

    fn null(&mut self, parent: &mut NodeType<'a>) -> Result<(), JsonError> {
        self.skip_whitespace();
        let start = self.pos();
        const TO_MATCH: &[ascii::Char] = unsafe { "null".as_ascii_unchecked() };
        for to_match in TO_MATCH {
            let got = self.peek().ok_or(JsonError::UnexpectedEOF)?;
            if !got.as_ascii().is_some_and(|ref x| x == to_match) {
                return Err(JsonError::InvalidNull(got));
            }
            self.next();
        }
        let end = self.pos();
        let null_type = NodeType {
            value: NodeValue::Null,
            start,
            end,
        };
        parent.try_push_child(null_type);
        Ok(())
    }

    fn obj(&mut self, parent: &mut NodeType<'a>) -> Result<(), JsonError> {
        self.skip_whitespace();
        let start = self.pos();
        self.next();
        let mut obj = NodeType {
            value: NodeValue::Object(Vec::new()),
            start,
            end: 0,
        };
        self.kv(&mut obj)?;
        let peek = self.peek().ok_or(JsonError::UnexpectedEOF)?;
        if peek == '}' {
            self.next();
            obj.end = self.pos();
            parent.try_push_child(obj);
            Ok(())
        } else {
            Err(JsonError::InvalidObject(peek))
        }
    }

    fn kv(&mut self, parent: &mut NodeType<'a>) -> Result<(), JsonError> {
        self.skip_whitespace();
        if self.peek().is_some_and(|x| x == '}') {
            return Ok(());
        }
        let start = self.pos();
        let mut kv = NodeType {
            value: NodeValue::KVBuilder(BuildKeyOrValue::Key, None, None),
            start,
            end: 0,
        };

        self.string(&mut kv)?;
        let key = kv
            .value
            .get_kv_builder_key()
            .ok_or(JsonError::InvalidKv(char::REPLACEMENT_CHARACTER))?;

        self.skip_whitespace();
        {
            let peek = self.peek().ok_or(JsonError::UnexpectedEOF)?;
            if peek == ':' {
                self.next();
            } else {
                return Err(JsonError::InvalidKv(peek));
            }
        }
        self.skip_whitespace();

        self.val(&mut kv)?;
        self.morekv(parent)?;
        let value = kv
            .value
            .get_kv_builder_value()
            .ok_or(JsonError::InvalidKv(char::REPLACEMENT_CHARACTER))?;

        let end = self.pos();
        let property = NodeType {
            value: NodeValue::Property { key, value },
            start,
            end,
        };
        parent.try_push_child(property);
        Ok(())
    }

    fn morekv(&mut self, parent: &mut NodeType<'a>) -> Result<(), JsonError> {
        self.skip_whitespace();
        if self.peek().is_some_and(|x| x == ',') {
            self.next();
            self.kv(parent)
        } else {
            Ok(())
        }
    }

    fn array(&mut self, parent: &mut NodeType<'a>) -> Result<(), JsonError> {
        self.skip_whitespace();
        let start = self.pos();
        self.next();
        let mut array = NodeType {
            value: NodeValue::Array(Vec::new()),
            start,
            end: 0,
        };
        self.items(&mut array)?;

        let peek = self.peek().ok_or(JsonError::UnexpectedEOF)?;
        if peek == ']' {
            self.next();
            array.end = self.pos();
            parent.try_push_child(array);
            Ok(())
        } else {
            Err(JsonError::InvalidArray(peek))
        }
    }

    fn items(&mut self, parent: &mut NodeType<'a>) -> Result<(), JsonError> {
        self.skip_whitespace();
        if self.peek().is_some_and(|x| x == ']') {
            return Ok(());
        }
        self.val(parent)?;
        self.moreval(parent)
    }

    fn moreval(&mut self, parent: &mut NodeType<'a>) -> Result<(), JsonError> {
        self.skip_whitespace();
        if self.peek().is_some_and(|x| x == ',') {
            self.next();
            self.items(parent)
        } else {
            Ok(())
        }
    }
}

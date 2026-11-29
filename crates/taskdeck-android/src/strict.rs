//! Strict JSON (README §5.3, BRIDGE-GEN-004): RFC 8259 with duplicate keys,
//! floating-point numbers and trailing data refused, nesting bounded. Unknown
//! members are refused by each caller, which knows its table ([`Obj`]).

use std::fmt;

use serde::de::{self, DeserializeSeed, Deserializer, MapAccess, SeqAccess, Visitor};
use serde_json::{Map, Number, Value};

/// The deepest nesting any bridge input needs (the zone's pairs are 3 deep).
const DEPTH: u32 = 32;

/// Parses `text` strictly; `None` on any refusal.
pub(crate) fn parse(text: &str) -> Option<Value> {
    let mut de = serde_json::Deserializer::from_str(text);
    let v = Strict { depth: DEPTH }.deserialize(&mut de).ok()?;
    de.end().ok()?;
    Some(v)
}

struct Strict {
    depth: u32,
}

impl<'de> DeserializeSeed<'de> for Strict {
    type Value = Value;
    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<Value, D::Error> {
        d.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for Strict {
    type Value = Value;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("strict JSON")
    }
    fn visit_bool<E: de::Error>(self, v: bool) -> Result<Value, E> {
        Ok(Value::Bool(v))
    }
    fn visit_i64<E: de::Error>(self, v: i64) -> Result<Value, E> {
        Ok(Value::Number(Number::from(v)))
    }
    fn visit_u64<E: de::Error>(self, v: u64) -> Result<Value, E> {
        Ok(Value::Number(Number::from(v)))
    }
    fn visit_f64<E: de::Error>(self, _: f64) -> Result<Value, E> {
        Err(E::custom("a float"))
    }
    fn visit_str<E: de::Error>(self, v: &str) -> Result<Value, E> {
        Ok(Value::String(v.to_string()))
    }
    fn visit_string<E: de::Error>(self, v: String) -> Result<Value, E> {
        Ok(Value::String(v))
    }
    fn visit_unit<E: de::Error>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }
    fn visit_none<E: de::Error>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }
    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Value, A::Error> {
        let depth = self.depth.checked_sub(1).ok_or_else(|| de::Error::custom("too deep"))?;
        let mut out = Vec::new();
        while let Some(v) = seq.next_element_seed(Strict { depth })? {
            out.push(v);
        }
        Ok(Value::Array(out))
    }
    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Value, A::Error> {
        let depth = self.depth.checked_sub(1).ok_or_else(|| de::Error::custom("too deep"))?;
        let mut out = Map::new();
        while let Some(k) = map.next_key::<String>()? {
            if out.contains_key(&k) {
                return Err(de::Error::custom("a duplicate key"));
            }
            let v = map.next_value_seed(Strict { depth })?;
            out.insert(k, v);
        }
        Ok(Value::Object(out))
    }
}

/// A JSON object read against its table: every member taken by name, and
/// [`Obj::done`] refusing any member left (BRIDGE-GEN-004).
pub(crate) struct Obj {
    map: Map<String, Value>,
}

impl Obj {
    /// The object, or `None` when `v` is not one.
    pub(crate) fn new(v: Value) -> Option<Obj> {
        match v {
            Value::Object(map) => Some(Obj { map }),
            _ => None,
        }
    }

    /// Takes a member.
    pub(crate) fn take(&mut self, key: &str) -> Option<Value> {
        self.map.remove(key)
    }

    /// A required string.
    pub(crate) fn str(&mut self, key: &str) -> Option<String> {
        match self.take(key)? {
            Value::String(s) => Some(s),
            _ => None,
        }
    }

    /// A required integer in `lo..=hi`.
    pub(crate) fn int(&mut self, key: &str, lo: i64, hi: i64) -> Option<i64> {
        int_in(&self.take(key)?, lo, hi)
    }

    /// A required boolean.
    pub(crate) fn bool(&mut self, key: &str) -> Option<bool> {
        self.take(key)?.as_bool()
    }

    /// `Some(())` when no member is left.
    pub(crate) fn done(self) -> Option<()> {
        self.map.is_empty().then_some(())
    }
}

/// The largest integer that reaches the page (README §5.3).
pub(crate) const MAX_SAFE: i64 = (1 << 53) - 1;

/// An integer in `lo..=hi`; a float was already refused by [`parse`].
pub(crate) fn int_in(v: &Value, lo: i64, hi: i64) -> Option<i64> {
    let n = v.as_i64()?;
    (lo..=hi).contains(&n).then_some(n)
}

#[cfg(test)]
mod tests {
    use super::*;

    // BRIDGE-GEN-004: README §5.3's strict rules.
    #[test]
    fn strict_refuses_what_readme_5_3_refuses() {
        assert!(parse(r#"{"a":1}"#).is_some());
        assert!(parse(r#"{"a":1,"a":2}"#).is_none(), "duplicate key");
        assert!(parse(r#"{"a":1.0}"#).is_none(), "float");
        assert!(parse(r#"{"a":1e3}"#).is_none(), "exponent");
        assert!(parse(r#"{"a":1} x"#).is_none(), "trailing data");
        assert!(parse(r#"{"a":1}{}"#).is_none(), "two values");
        assert!(parse(&format!("{}{}", "[".repeat(40), "]".repeat(40))).is_none(), "too deep");
        assert!(parse(r#"{"a":[1,{"b":null}]}"#).is_some());
    }

    #[test]
    fn obj_refuses_unknown_members() {
        let mut o = Obj::new(parse(r#"{"a":1,"b":2}"#).unwrap()).unwrap();
        assert_eq!(o.int("a", 0, 5), Some(1));
        assert!(o.done().is_none());
    }
}

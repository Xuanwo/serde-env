use std::collections::BTreeSet;

use crate::error::Error;
use crate::value::Node;
use serde::de::{DeserializeSeed, IntoDeserializer, SeqAccess, Visitor};
use serde::{de, forward_to_deserialize_any};

/// Deserialize into struct via env.
///
/// # Examples
///
/// ```
/// use serde::Deserialize;
/// use serde_env::from_env;
///
/// #[derive(Debug, Deserialize)]
/// struct Test {
///     #[cfg(windows)]
///     #[serde(rename = "userprofile")]
///     home: String,
///     #[cfg(not(windows))]
///     home: String,
///     #[serde(rename = "path")]
///     path_renamed: String,
/// }
///
/// let t: Test = from_env().expect("deserialize from env");
/// println!("{:?}", t);
/// ```
pub fn from_env<T>() -> Result<T, Error>
where
    T: de::DeserializeOwned,
{
    T::deserialize(Deserializer::new(Node::from_env()))
}
/// Deserialize into struct via env with a prefix.
///
/// # Examples
///
/// ```
/// use serde::Deserialize;
/// use serde_env::from_env_with_prefix;
///
/// #[derive(Debug, Deserialize, PartialEq)]
/// struct Test {
///     home: String,
///     path: String,
/// }
/// temp_env::with_vars(
///     [
///         ("TEST_ENV_HOME", Some("/test")),
///         ("TEST_ENV_PATH", Some("foo:bar")),
///     ],
///     || {
///         let t: Test = from_env_with_prefix("TEST_ENV").expect("deserialize from env");
///
///         let result = Test {
///             home: "/test".to_string(),
///             path: "foo:bar".to_string(),
///         };
///         assert_eq!(t, result);
///     },
/// );
/// ```
pub fn from_env_with_prefix<T>(prefix: &str) -> Result<T, Error>
where
    T: de::DeserializeOwned,
{
    T::deserialize(Deserializer::new(Node::from_env_with_prefix(prefix)))
}

/// Deserialize into struct via an iterable of `(AsRef<str>, AsRef<str>)`
/// representing keys and values.
///
/// # Examples
///
/// ```
/// use serde::Deserialize;
/// use serde_env::from_iter;
///
/// #[derive(Debug, Deserialize, PartialEq)]
/// struct Test {
///     home: String,
///     path: String,
/// }
/// let vars = [
///     ("HOME", "/test"),
///     ("PATH", "foo:bar"),
/// ];
///
/// let actual: Test = from_iter(vars).expect("deserialize from iter");
///
/// let expected = Test {
///     home: "/test".to_string(),
///     path: "foo:bar".to_string(),
/// };
///
/// assert_eq!(actual, expected);
/// ```
pub fn from_iter<Iter, S, T>(iter: Iter) -> Result<T, Error>
where
    Iter: IntoIterator<Item = (S, S)>,
    S: AsRef<str>,
    T: de::DeserializeOwned,
{
    T::deserialize(Deserializer::new(Node::from_iter(iter)))
}

/// Deserialize into struct via an iterable of `(AsRef<str>, AsRef<str>)`
/// representing keys and values, with a prefix.
///
/// # Examples
///
/// ```
/// use serde::Deserialize;
/// use serde_env::from_iter_with_prefix;
///
/// #[derive(Debug, Deserialize, PartialEq)]
/// struct Test {
///     home: String,
///     path: String,
/// }
/// let vars = ([
///     ("TEST_ENV_HOME", "/test"),
///     ("TEST_ENV_PATH", "foo:bar"),
/// ]);
///
/// let actual: Test = from_iter_with_prefix(vars, "TEST_ENV").expect("deserialize from iter");
///
/// let expected = Test {
///     home: "/test".to_string(),
///     path: "foo:bar".to_string(),
/// };
///
/// assert_eq!(actual, expected);
/// ```
pub fn from_iter_with_prefix<Iter, S, T>(iter: Iter, prefix: &str) -> Result<T, Error>
where
    Iter: IntoIterator<Item = (S, S)>,
    S: AsRef<str>,
    T: de::DeserializeOwned,
{
    T::deserialize(Deserializer::new(Node::from_iter_with_prefix(iter, prefix)))
}

/// Deserialize into struct via env, presenting structural nodes as maps.
///
/// Same as [`from_env`], but a node with an empty value and child keys (the
/// env root, or a nested group of env vars) deserializes as a map of its
/// direct children instead of the empty string. This is required for
/// internally tagged enums (`#[serde(tag = "...")]`), whose derive buffers
/// the whole value before the variant is known (serde-rs/serde#2187).
///
/// The direct-children rule applies only where serde buffers through
/// `deserialize_any` — the tag, variant fields and nested payloads of an
/// internally tagged enum. Fields typed as explicit maps
/// (`HashMap`/`BTreeMap`) keep the released flattened path keys, so a map of
/// internally tagged enums fails there (wrapping the enum in a plain struct
/// does not help); a map nested inside an already-buffered internally
/// tagged payload works, because only its direct children reach it.
///
/// Key matching is exact on lower-cased, underscore-split env keys: the tag
/// attribute, payload fields, renames and aliases must be single-segment
/// (`#[serde(tag = "kind")]` matches `KIND`, `#[serde(tag = "job_kind")]`
/// does not match `JOB_KIND`). Variant names and renames/aliases match the
/// tag's env value exactly instead: values are not split at underscores, so
/// `KIND=Run_Shell` matches `#[serde(rename = "Run_Shell")]`, and matching
/// is case-sensitive.
///
/// # Examples
///
/// ```
/// use serde::Deserialize;
/// use serde_env::from_env_nested;
///
/// #[derive(Debug, PartialEq, Deserialize)]
/// #[serde(tag = "kind")]
/// enum Command {
///     Echo { text: String },
/// }
///
/// temp_env::with_vars(
///     [("KIND", Some("Echo")), ("TEXT", Some("hello"))],
///     || {
///         let cmd: Command = from_env_nested().expect("deserialize from env");
///         assert_eq!(cmd, Command::Echo { text: "hello".to_string() });
///     },
/// );
/// ```
pub fn from_env_nested<T>() -> Result<T, Error>
where
    T: de::DeserializeOwned,
{
    T::deserialize(Deserializer::nested(Node::from_env()))
}

/// Deserialize into struct via env with a prefix, presenting structural
/// nodes as maps. See [`from_env_nested`].
pub fn from_env_nested_with_prefix<T>(prefix: &str) -> Result<T, Error>
where
    T: de::DeserializeOwned,
{
    T::deserialize(Deserializer::nested(Node::from_env_with_prefix(prefix)))
}

/// Deserialize into struct via an iterable of `(AsRef<str>, AsRef<str>)`
/// representing keys and values, presenting structural nodes as maps. See
/// [`from_env_nested`].
pub fn from_iter_nested<Iter, S, T>(iter: Iter) -> Result<T, Error>
where
    Iter: IntoIterator<Item = (S, S)>,
    S: AsRef<str>,
    T: de::DeserializeOwned,
{
    T::deserialize(Deserializer::nested(Node::from_iter(iter)))
}

/// Deserialize into struct via an iterable of `(AsRef<str>, AsRef<str>)`
/// representing keys and values, with a prefix, presenting structural nodes
/// as maps. See [`from_env_nested`].
pub fn from_iter_nested_with_prefix<Iter, S, T>(iter: Iter, prefix: &str) -> Result<T, Error>
where
    Iter: IntoIterator<Item = (S, S)>,
    S: AsRef<str>,
    T: de::DeserializeOwned,
{
    T::deserialize(Deserializer::nested(Node::from_iter_with_prefix(
        iter, prefix,
    )))
}

/// How a node with an empty value but child keys (a structural node) is
/// presented by [`Deserializer`].
///
/// The released behavior (`String`) presents structural nodes as their empty
/// string value: untagged enums observe `Text("")` today, and this must not
/// change silently. Internally tagged enums (`#[serde(tag = "...")]`) need
/// such nodes as maps of their direct children, because serde buffers the
/// whole value into an untyped `Content` before the variant is known
/// (serde-rs/serde#2187). No shared `deserialize_any` implementation can
/// satisfy both contracts at once: the buffering visitor serde uses for the
/// fields of an internally tagged enum is the same `ContentVisitor` that
/// untagged enums use, and serde's `Visitor` methods consume the visitor, so
/// the caller can not be probed. The nested-mode entry points
/// ([`from_env_nested`] and friends) therefore opt in per call site; the
/// default entry points keep the released behavior exactly.
///
/// The direct-children rule applies only to `deserialize_any`, i.e. serde's
/// buffering of internally tagged enum values. `deserialize_map` (explicit
/// `HashMap`/`BTreeMap` fields) keeps the released flattened path keys in
/// both modes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum StructuralNode {
    String,
    Map,
}

struct Deserializer {
    node: Node,
    structural: StructuralNode,
}

impl Deserializer {
    fn new(node: Node) -> Self {
        Self {
            node,
            structural: StructuralNode::String,
        }
    }

    fn nested(node: Node) -> Self {
        Self {
            node,
            structural: StructuralNode::Map,
        }
    }
}

impl<'de> de::Deserializer<'de> for Deserializer {
    type Error = Error;

    fn deserialize_any<V>(self, vis: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        let v = self.node.value();
        // A structural node has an empty value and child keys: the env root,
        // or a nested group of env vars.
        if v.is_empty() && !self.node.is_empty() {
            if self.structural == StructuralNode::Map {
                // Nested mode, requested via the `*_nested` entry points so
                // the released string behavior stays the default. Only the
                // direct children belong to this level; deeper paths live in
                // the buffered value of each child, which keeps
                // `deny_unknown_fields` happy and avoids duplicating leaves
                // at every ancestor.
                vis.visit_map(MapAccessor::new(
                    self.node.children_keys(),
                    self.node,
                    StructuralNode::Map,
                ))
            } else {
                vis.visit_str(v)
            }
        } else {
            vis.visit_str(v)
        }
    }

    fn deserialize_bool<V>(self, vis: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        vis.visit_bool(self.node.value().parse().map_err(Error::new)?)
    }

    fn deserialize_i8<V>(self, vis: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        vis.visit_i8(self.node.value().parse().map_err(Error::new)?)
    }

    fn deserialize_i16<V>(self, vis: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        vis.visit_i16(self.node.value().parse().map_err(Error::new)?)
    }

    fn deserialize_i32<V>(self, vis: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        vis.visit_i32(self.node.value().parse().map_err(Error::new)?)
    }

    fn deserialize_i64<V>(self, vis: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        vis.visit_i64(self.node.value().parse().map_err(Error::new)?)
    }

    fn deserialize_u8<V>(self, vis: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        vis.visit_u8(self.node.value().parse().map_err(Error::new)?)
    }

    fn deserialize_u16<V>(self, vis: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        vis.visit_u16(self.node.value().parse().map_err(Error::new)?)
    }

    forward_to_deserialize_any! {
        unit unit_struct
        tuple_struct ignored_any
    }

    fn deserialize_u32<V>(self, vis: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        vis.visit_u32(self.node.value().parse().map_err(Error::new)?)
    }

    fn deserialize_u64<V>(self, vis: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        vis.visit_u64(self.node.value().parse().map_err(Error::new)?)
    }

    fn deserialize_f32<V>(self, vis: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        vis.visit_f32(self.node.value().parse().map_err(Error::new)?)
    }

    fn deserialize_f64<V>(self, vis: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        vis.visit_f64(self.node.value().parse().map_err(Error::new)?)
    }

    fn deserialize_char<V>(self, vis: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        vis.visit_char(self.node.value().parse().map_err(Error::new)?)
    }

    fn deserialize_str<V>(self, vis: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        vis.visit_str(self.node.value())
    }

    fn deserialize_string<V>(self, vis: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        vis.visit_string(self.node.into_value())
    }

    fn deserialize_bytes<V>(self, vis: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        vis.visit_bytes(self.node.value().as_bytes())
    }

    fn deserialize_byte_buf<V>(self, vis: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        vis.visit_byte_buf(self.node.into_value().into_bytes())
    }

    fn deserialize_option<V>(self, vis: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        if self.node.is_empty() {
            vis.visit_none()
        } else {
            vis.visit_some(Deserializer {
                node: self.node,
                structural: self.structural,
            })
        }
    }

    fn deserialize_newtype_struct<V>(
        self,
        _name: &'static str,
        vis: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        vis.visit_newtype_struct(Deserializer {
            node: self.node,
            structural: self.structural,
        })
    }

    fn deserialize_seq<V>(self, vis: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        let elements = self
            .node
            .value()
            .split(',')
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
            .collect();

        vis.visit_seq(SeqAccessor::new(elements))
    }

    fn deserialize_tuple<V>(self, _len: usize, vis: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        let elements = self
            .node
            .value()
            .split(',')
            .map(|v| v.trim().to_string())
            .collect();

        vis.visit_seq(SeqAccessor::new(elements))
    }

    fn deserialize_map<V>(self, vis: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        // Keys keep the released flattened paths (every `_`-joined ancestor
        // shows up as a map entry); the direct-children rule of the nested
        // mode applies only to deserialize_any buffering.
        let keys = self.node.flatten("");
        vis.visit_map(MapAccessor::new(keys, self.node, self.structural))
    }

    fn deserialize_struct<V>(
        self,
        _name: &'static str,
        fields: &'static [&'static str],
        vis: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        let keys = fields.iter().map(|v| v.to_string()).collect();

        vis.visit_map(MapAccessor::new(keys, self.node, self.structural))
    }

    fn deserialize_identifier<V>(self, vis: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        self.deserialize_string(vis)
    }

    fn deserialize_enum<V>(
        self,
        _name: &'static str,
        variants: &'static [&'static str],
        vis: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        let keys = variants.iter().map(|v| v.to_string()).collect();

        vis.visit_enum(EnumAccessor::new(keys, self.node, self.structural))
    }
}

/// KeyDeserializer is used to deserialize key of a map/enum/struct.
///
/// It's similar to `StringDeserializer`, but only used for key deserialization in serde-env where:
///
/// - Key is case insensitive: `PATH`, `Path`, `path`, `PatH` all map to the same key.
/// - Key is prefix based: Key could be adapted based on the deserialize target itself.
struct KeyDeserializer {
    key: String,
}

impl KeyDeserializer {
    fn new(key: String) -> Self {
        Self { key }
    }
}

impl<'de> de::Deserializer<'de> for KeyDeserializer {
    type Error = Error;

    fn deserialize_any<V>(self, vis: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        vis.visit_str(&self.key)
    }

    fn deserialize_str<V>(self, vis: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        vis.visit_str(&self.key)
    }

    fn deserialize_string<V>(self, vis: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        vis.visit_string(self.key)
    }

    fn deserialize_enum<V>(
        self,
        _name: &'static str,
        variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        for v in variants {
            // Return the enum variant if it matches the key.
            if self.key.eq_ignore_ascii_case(v) {
                return visitor.visit_enum(v.into_deserializer());
            }
        }
        Err(de::Error::unknown_variant(&self.key, variants))
    }

    forward_to_deserialize_any! {
        bool i8 i16 i32 i64 u8 u16 u32 u64 f32 f64 char bytes byte_buf
        option unit unit_struct newtype_struct seq tuple
        tuple_struct map struct identifier ignored_any
    }
}

struct SeqAccessor {
    elements: std::vec::IntoIter<String>,
}

impl SeqAccessor {
    fn new(keys: Vec<String>) -> Self {
        Self {
            elements: keys.into_iter(),
        }
    }
}

impl<'de> SeqAccess<'de> for SeqAccessor {
    type Error = Error;

    fn next_element_seed<T>(&mut self, seed: T) -> Result<Option<T::Value>, Self::Error>
    where
        T: DeserializeSeed<'de>,
    {
        match self.elements.next() {
            None => Ok(None),
            Some(v) => Ok(Some(seed.deserialize(Deserializer::new(Node::new(v)))?)),
        }
    }
}

struct MapAccessor {
    last_value: Option<Node>,
    keys: std::collections::btree_set::IntoIter<String>,
    node: Node,
    structural: StructuralNode,
}

impl MapAccessor {
    fn new(keys: BTreeSet<String>, node: Node, structural: StructuralNode) -> Self {
        Self {
            last_value: None,
            keys: keys.into_iter(),
            node,
            structural,
        }
    }
}

impl<'de> de::MapAccess<'de> for MapAccessor {
    type Error = Error;

    fn next_key_seed<K>(&mut self, seed: K) -> Result<Option<K::Value>, Self::Error>
    where
        K: DeserializeSeed<'de>,
    {
        debug_assert!(
            self.last_value.is_none(),
            "value for the last entry is not deserialized"
        );

        loop {
            let key = match self.keys.next() {
                None => return Ok(None),
                Some(v) => v,
            };

            match self.node.get(&key) {
                // If key is not found inside node, skip it and continue.
                None => continue,
                Some(v) => {
                    self.last_value = Some(v.clone());
                    return Ok(Some(seed.deserialize(KeyDeserializer::new(key))?));
                }
            }
        }
    }

    fn next_value_seed<V>(&mut self, seed: V) -> Result<V::Value, Self::Error>
    where
        V: DeserializeSeed<'de>,
    {
        let value = self
            .last_value
            .take()
            .expect("value for current entry is missing");

        seed.deserialize(Deserializer {
            node: value,
            structural: self.structural,
        })
    }
}

struct EnumAccessor {
    keys: std::vec::IntoIter<String>,
    node: Node,
    structural: StructuralNode,
}

impl EnumAccessor {
    fn new(keys: Vec<String>, node: Node, structural: StructuralNode) -> Self {
        Self {
            keys: keys.into_iter(),
            node,
            structural,
        }
    }
}

impl<'de> de::EnumAccess<'de> for EnumAccessor {
    type Error = Error;
    type Variant = VariantAccessor;

    fn variant_seed<V>(mut self, seed: V) -> Result<(V::Value, Self::Variant), Self::Error>
    where
        V: DeserializeSeed<'de>,
    {
        let key = self
            .keys
            .find(|key| self.node.value() == key)
            .ok_or_else(|| de::Error::custom("no variant found"))?;

        let variant = VariantAccessor::new(self.node, self.structural);
        Ok((seed.deserialize(key.into_deserializer())?, variant))
    }
}

struct VariantAccessor {
    node: Node,
    structural: StructuralNode,
}

impl VariantAccessor {
    fn new(node: Node, structural: StructuralNode) -> Self {
        Self { node, structural }
    }
}

impl<'de> de::VariantAccess<'de> for VariantAccessor {
    type Error = Error;

    fn unit_variant(self) -> Result<(), Self::Error> {
        if self.node.has_children() {
            return Err(de::Error::custom("variant is not unit"));
        }
        Ok(())
    }
    fn newtype_variant_seed<T>(self, seed: T) -> Result<T::Value, Self::Error>
    where
        T: DeserializeSeed<'de>,
    {
        seed.deserialize(Deserializer {
            node: self.node,
            structural: self.structural,
        })
    }
    fn tuple_variant<V>(self, _len: usize, _visitor: V) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        Err(de::Error::custom("tuple variant is not supported"))
    }
    fn struct_variant<V>(
        self,
        fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error>
    where
        V: Visitor<'de>,
    {
        let keys = fields.iter().map(|v| v.to_string()).collect();

        visitor.visit_map(MapAccessor::new(keys, self.node, self.structural))
    }
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use std::collections::HashMap;

    use super::*;

    #[derive(Deserialize, Default, PartialEq, Debug)]
    #[serde(default)]
    struct TestStruct {
        a: i64,
        b: bool,
        c: String,
        d: EmbedStruct,
    }

    #[derive(Deserialize, Default, PartialEq, Debug)]
    #[serde(default)]
    struct EmbedStruct {
        aa: f32,
        bb: String,
    }

    #[test]
    fn test_from_env() {
        temp_env::with_vars(
            vec![
                ("A", Some("123")),
                ("B", Some("true")),
                ("C", Some("Hello, test")),
                ("D_AA", Some("1.2")),
                ("D_BB", Some("Hello, embed")),
            ],
            || {
                let t: TestStruct = from_env().expect("must success");
                assert_eq!(
                    t,
                    TestStruct {
                        a: 123,
                        b: true,
                        c: "Hello, test".to_string(),
                        d: EmbedStruct {
                            aa: 1.2,
                            bb: "Hello, embed".to_string()
                        }
                    }
                )
            },
        )
    }

    /// This test is ported from [softprops/envy](https://github.com/softprops/envy/blob/801d81e7c3e443470e110bf4e34460acba113476/src/lib.rs#L410)
    #[derive(Deserialize, Debug, PartialEq, Eq)]
    struct Foo {
        bar: String,
        baz: bool,
        zoom: Option<u16>,
        doom: Vec<u64>,
        boom: Vec<String>,
        #[serde(default = "default_kaboom")]
        kaboom: u16,
        #[serde(default)]
        debug_mode: bool,
        provided: Option<String>,
        newtype: CustomNewType,
        boom_zoom: bool,
        #[serde(default = "default_bool")]
        mode_xx: bool,
    }

    fn default_bool() -> bool {
        true
    }

    fn default_kaboom() -> u16 {
        8080
    }

    #[derive(Deserialize, Debug, PartialEq, Eq, Default)]
    struct CustomNewType(u32);

    #[test]
    fn test_ported_from_envy() {
        temp_env::with_vars(
            vec![
                ("BAR", Some("test")),
                ("BAZ", Some("true")),
                ("DOOM", Some("1, 2, 3 ")),
                // Empty string should result in empty vector.
                ("BOOM", Some("")),
                ("SIZE", Some("small")),
                ("PROVIDED", Some("test")),
                ("NEWTYPE", Some("42")),
                ("boom_zoom", Some("true")),
                ("mode_xx", Some("false")),
            ],
            || {
                let actual: Foo = from_env().expect("must success");
                assert_eq!(
                    actual,
                    Foo {
                        bar: String::from("test"),
                        baz: true,
                        zoom: None,
                        doom: vec![1, 2, 3],
                        boom: vec![],
                        kaboom: 8080,
                        debug_mode: false,
                        provided: Some(String::from("test")),
                        newtype: CustomNewType(42),
                        boom_zoom: true,
                        mode_xx: false
                    }
                )
            },
        )
    }

    #[derive(Deserialize, PartialEq, Debug)]
    struct TestStructAlias {
        #[serde(alias = "meta_log_level")]
        log_level: String,
    }

    #[test]
    fn test_from_env_alias() {
        temp_env::with_vars(vec![("meta_log_level", Some("DEBUG"))], || {
            let t: TestStructAlias = from_env().expect("must success");
            assert_eq!(
                t,
                TestStructAlias {
                    log_level: "DEBUG".to_string()
                }
            )
        })
    }

    #[derive(Deserialize, PartialEq, Debug)]
    struct TestStructFlat {
        meta_log_level: String,
    }

    #[test]
    fn test_from_env_flat() {
        temp_env::with_vars(vec![("meta_log_level", Some("DEBUG"))], || {
            let t: TestStructFlat = from_env().expect("must success");
            assert_eq!(
                t,
                TestStructFlat {
                    meta_log_level: "DEBUG".to_string()
                }
            )
        })
    }

    #[test]
    fn test_from_env_flat_upper() {
        temp_env::with_vars(vec![("META_LOG_LEVEL", Some("DEBUG"))], || {
            let t: TestStructFlat = from_env().expect("must success");
            assert_eq!(
                t,
                TestStructFlat {
                    meta_log_level: "DEBUG".to_string()
                }
            )
        })
    }

    #[derive(Deserialize, PartialEq, Debug)]
    struct TestStructFlatWithDefault {
        meta_log_level: String,
    }

    impl Default for TestStructFlatWithDefault {
        fn default() -> Self {
            Self {
                meta_log_level: "INFO".to_string(),
            }
        }
    }

    #[test]
    fn test_from_env_flat_with_default() {
        temp_env::with_vars(vec![("meta_log_level", Some("DEBUG"))], || {
            let t: TestStructFlatWithDefault = from_env().expect("must success");
            assert_eq!(
                t,
                TestStructFlatWithDefault {
                    meta_log_level: "DEBUG".to_string()
                }
            )
        })
    }

    #[test]
    fn test_from_env_flat_upper_with_default() {
        temp_env::with_vars(vec![("META_LOG_LEVEL", Some("DEBUG"))], || {
            let t: TestStructFlatWithDefault = from_env().expect("must success");
            assert_eq!(
                t,
                TestStructFlatWithDefault {
                    meta_log_level: "DEBUG".to_string()
                }
            )
        })
    }

    #[test]
    fn test_from_env_as_map() {
        temp_env::with_vars(vec![("METASRV_LOG_LEVEL", Some("DEBUG"))], || {
            let t: HashMap<String, String> = from_env().expect("must success");
            assert_eq!(t["metasrv_log_level"], "DEBUG".to_string())
        })
    }

    #[derive(Deserialize, PartialEq, Debug)]
    struct EnumNewtype {
        bar: String,
    }

    #[derive(Deserialize, PartialEq, Debug)]
    struct ExternallyEnumStruct {
        foo: ExternallyEnum,
    }

    #[derive(Deserialize, PartialEq, Debug)]
    enum ExternallyEnum {
        X,
        Y(EnumNewtype),
        Z { a: i32 },
    }

    #[test]
    fn test_from_env_externally_enum() {
        temp_env::with_vars(vec![("FOO", Some("X"))], || {
            let t: ExternallyEnumStruct = from_env().expect("must success");
            assert_eq!(t.foo, ExternallyEnum::X)
        });

        temp_env::with_vars(vec![("FOO", Some("Y")), ("FOO_BAR", Some("xxx"))], || {
            let t: ExternallyEnumStruct = from_env().expect("must success");
            assert_eq!(
                t.foo,
                ExternallyEnum::Y(EnumNewtype {
                    bar: "xxx".to_string()
                })
            )
        });

        temp_env::with_vars(vec![("FOO", Some("Z")), ("FOO_A", Some("1"))], || {
            let t: ExternallyEnumStruct = from_env().expect("must success");
            assert_eq!(t.foo, ExternallyEnum::Z { a: 1 })
        });
    }

    #[derive(Deserialize, PartialEq, Debug)]
    struct TriggerDeserializeAny {
        foo: TriggerDeserializeAnyEnum,
    }

    #[serde_with::serde_as]
    #[derive(Deserialize, PartialEq, Debug)]
    #[serde(untagged)]
    enum TriggerDeserializeAnyEnum {
        Json(#[serde_as(as = "serde_with::json::JsonString")] Vec<String>),
        CommaSeparated(
            #[serde_as(
                deserialize_as = "serde_with::StringWithSeparator<serde_with::formats::CommaSeparator, String>"
            )]
            Vec<String>,
        ),
        NonJSON(Vec<String>),
    }

    #[test]
    fn test_from_env_deserialize_any() {
        temp_env::with_vars(vec![("FOO", Some("X"))], || {
            let t: TriggerDeserializeAny = from_env().expect("must success");
            assert_eq!(
                t.foo,
                TriggerDeserializeAnyEnum::CommaSeparated(vec!["X".to_string()])
            )
        });

        temp_env::with_vars(vec![("FOO", Some("X,Y"))], || {
            let t: TriggerDeserializeAny = from_env().expect("must success");
            assert_eq!(
                t.foo,
                TriggerDeserializeAnyEnum::CommaSeparated(vec!["X".to_string(), "Y".to_string()])
            )
        });

        // Numeric-looking text must stay a string, otherwise the separator
        // list would silently change the value or fail to deserialize.
        temp_env::with_vars(vec![("FOO", Some("00123"))], || {
            let t: TriggerDeserializeAny = from_env().expect("must success");
            assert_eq!(
                t.foo,
                TriggerDeserializeAnyEnum::CommaSeparated(vec!["00123".to_string()])
            )
        });

        temp_env::with_vars(vec![("FOO", Some("[\"X\",\"Y\"]"))], || {
            let t: TriggerDeserializeAny = from_env().expect("must success");
            assert_eq!(
                t.foo,
                TriggerDeserializeAnyEnum::Json(vec!["X".to_string(), "Y".to_string()])
            )
        });
    }

    #[derive(Deserialize, PartialEq, Debug)]
    #[serde(untagged)]
    enum UntaggedValue {
        Text(String),
        Number(u16),
    }

    #[derive(Deserialize, PartialEq, Debug)]
    struct UntaggedStringStruct {
        value: UntaggedValue,
    }

    // Numeric-looking strings must stay strings for untagged enums too; a
    // leading zero would otherwise change the value silently.
    #[test]
    fn test_from_env_untagged_string_keeps_leading_zeros() {
        temp_env::with_vars(vec![("VALUE", Some("00123"))], || {
            let t: UntaggedStringStruct = from_env().expect("must success");
            assert_eq!(t.value, UntaggedValue::Text("00123".to_string()))
        });
    }

    #[derive(Deserialize, PartialEq, Debug)]
    struct InternallyEnumStruct {
        foo: InternallyEnum,
    }

    #[derive(Deserialize, PartialEq, Debug)]
    #[serde(tag = "type")]
    enum InternallyEnum {
        X,
        Y(EnumNewtype),
        Z { a: i32 },
    }

    #[test]
    fn test_from_env_internally_enum() {
        temp_env::with_vars(vec![("FOO_TYPE", Some("X"))], || {
            let t: InternallyEnumStruct = from_env_nested().expect("must success");
            assert_eq!(t.foo, InternallyEnum::X)
        });

        temp_env::with_vars(
            vec![("FOO_TYPE", Some("Y")), ("FOO_BAR", Some("xxx"))],
            || {
                let t: InternallyEnumStruct = from_env_nested().expect("must success");
                assert_eq!(
                    t.foo,
                    InternallyEnum::Y(EnumNewtype {
                        bar: "xxx".to_string()
                    })
                )
            },
        );
    }

    // String payloads keep their exact text, including numeric-looking
    // values.
    #[test]
    fn test_from_env_internally_enum_string_payload_keeps_text() {
        temp_env::with_vars(
            vec![("FOO_TYPE", Some("Y")), ("FOO_BAR", Some("00123"))],
            || {
                let t: InternallyEnumStruct = from_env_nested().expect("must success");
                assert_eq!(
                    t.foo,
                    InternallyEnum::Y(EnumNewtype {
                        bar: "00123".to_string()
                    })
                )
            },
        );
    }

    // Unit variants ignore unrelated env vars, even numerically-looking ones.
    #[test]
    fn test_from_env_internally_enum_unit_ignores_unrelated_vars() {
        temp_env::with_vars(
            vec![
                ("FOO_TYPE", Some("X")),
                (
                    "FOO_UNRELATED",
                    Some("340282366920938463463374607431768211455"),
                ),
            ],
            || {
                let t: InternallyEnumStruct = from_env_nested().expect("must success");
                assert_eq!(t.foo, InternallyEnum::X)
            },
        );
    }

    #[derive(Deserialize, PartialEq, Debug)]
    #[serde(tag = "kind")]
    enum TypedInternallyEnum {
        Boolean { value: bool },
        Float { value: f64 },
        Integer { value: i32 },
        List { value: Vec<u32> },
    }

    // Serde buffers the whole value of an internally tagged enum into an
    // untyped `Content` before the variant is known (serde-rs/serde#2187),
    // so typed payload fields can only ever see the env value as a string.
    // This is the same limitation untagged enums already have today; users
    // who need typed payloads must implement `Deserialize` for the enum
    // manually to hit `visit_map` with the concrete field types.
    #[test]
    fn test_from_env_internally_enum_typed_payload_limitation() {
        let cases = [
            (("KIND", "Boolean"), ("VALUE", "true")),
            (("KIND", "Float"), ("VALUE", "1e100")),
            (("KIND", "Integer"), ("VALUE", "1")),
            (("KIND", "List"), ("VALUE", "1, 2")),
        ];

        for (kind, value) in cases {
            let err: Error =
                from_iter_nested::<_, _, TypedInternallyEnum>([kind, value]).unwrap_err();
            assert!(
                err.to_string().contains("invalid type: string"),
                "unexpected error: {err}"
            );
        }
    }

    #[derive(Deserialize, PartialEq, Debug)]
    struct NestedPayload {
        name: String,
    }

    #[derive(Deserialize, PartialEq, Debug)]
    #[serde(tag = "kind", deny_unknown_fields)]
    enum StrictConfig {
        Nested { group: NestedPayload },
    }

    // Nested payloads come from the direct children of their key, so no
    // synthetic flattened aliases reach `deny_unknown_fields`.
    #[test]
    fn test_from_env_internally_enum_nested_payload() {
        let config: StrictConfig =
            from_iter_nested([("KIND", "Nested"), ("GROUP_NAME", "leaf")]).unwrap();
        assert_eq!(
            config,
            StrictConfig::Nested {
                group: NestedPayload {
                    name: "leaf".into()
                }
            }
        );
    }

    #[serde_with::serde_as]
    #[derive(Deserialize, PartialEq, Debug)]
    #[serde(tag = "kind")]
    enum AdaptedConfig {
        Text {
            text: String,
        },
        Integer {
            #[serde_as(as = "serde_with::DisplayFromStr")]
            value: u16,
        },
        List {
            #[serde_as(
                as = "serde_with::StringWithSeparator<serde_with::formats::CommaSeparator, u16>"
            )]
            value: Vec<u16>,
        },
    }

    // Typed payloads need field-level adapters: buffered values only ever
    // reach the variant as strings, so `bool`/`int`/`float`/`seq` fields
    // without an adapter fail with `invalid type: string`.
    #[test]
    fn test_from_env_internally_enum_field_adapters() {
        assert_eq!(
            from_iter_nested::<_, _, AdaptedConfig>([("KIND", "Integer"), ("VALUE", "00123")])
                .unwrap(),
            AdaptedConfig::Integer { value: 123 }
        );
        assert_eq!(
            from_iter_nested_with_prefix::<_, _, AdaptedConfig>(
                [("APP_KIND", "List"), ("APP_VALUE", "1,2")],
                "APP"
            )
            .unwrap(),
            AdaptedConfig::List { value: vec![1, 2] }
        );
        assert_eq!(
            from_iter_nested::<_, _, AdaptedConfig>([("KIND", "Text"), ("TEXT", "00123")]).unwrap(),
            AdaptedConfig::Text {
                text: "00123".into()
            }
        );
    }

    #[derive(Deserialize, PartialEq, Debug)]
    #[serde(tag = "kind")]
    enum MapConfig {
        Map {
            values: std::collections::BTreeMap<String, String>,
        },
    }

    // Each level of the buffered map sees only its direct children, so one
    // input key shows up exactly once and ancestors do not replicate leaves.
    #[test]
    fn test_from_env_internally_enum_map_no_duplicates() {
        let config: MapConfig =
            from_iter_nested([("KIND", "Map"), ("VALUES_A", "1"), ("VALUES_B", "2")]).unwrap();
        assert_eq!(
            config,
            MapConfig::Map {
                values: std::collections::BTreeMap::from([
                    ("a".to_string(), "1".to_string()),
                    ("b".to_string(), "2".to_string()),
                ])
            }
        );
    }

    #[derive(Deserialize, PartialEq, Debug)]
    struct UntaggedChoiceStruct {
        choice: UntaggedChoice,
    }

    #[derive(Deserialize, PartialEq, Debug)]
    #[serde(untagged)]
    enum UntaggedChoice {
        Text(String),
        Object(NestedPayload),
    }

    // The released entry points keep presenting structural nodes as the
    // empty string: untagged enums keep their `Text("")` variant. The
    // nested entry points present them as maps, which is the opt-in needed
    // by internally tagged enums.
    #[test]
    fn test_untagged_structural_selection_opt_in() {
        let released: UntaggedChoiceStruct = from_iter([("CHOICE_NAME", "leaf")]).unwrap();
        assert_eq!(released.choice, UntaggedChoice::Text(String::new()));

        let nested: UntaggedChoiceStruct = from_iter_nested([("CHOICE_NAME", "leaf")]).unwrap();
        assert_eq!(
            nested.choice,
            UntaggedChoice::Object(NestedPayload {
                name: "leaf".into()
            })
        );
    }

    #[derive(Deserialize, PartialEq, Debug)]
    #[serde(untagged)]
    enum UntaggedTree {
        Text(String),
        Map(std::collections::BTreeMap<String, UntaggedTree>),
    }

    fn count_leaf(prefix: &str, tree: &UntaggedTree) -> usize {
        match tree {
            UntaggedTree::Text(text) => usize::from(text == "leaf"),
            UntaggedTree::Map(entries) => entries
                .iter()
                .map(|(key, value)| count_leaf(&format!("{prefix}.{key}"), value))
                .sum(),
        }
    }

    // One input key has exactly one logical value in nested mode: direct
    // children only, no replicated leaves at ancestor levels.
    #[test]
    fn test_nested_mode_one_input_key_one_value() {
        let tree: UntaggedTree = from_iter_nested([("APP_GROUP_NAME", "leaf")]).unwrap();
        assert_eq!(count_leaf("", &tree), 1, "{tree:?}");
    }

    #[derive(Deserialize, PartialEq, Debug)]
    #[serde(tag = "kind")]
    enum Job {
        #[serde(alias = "Other")]
        Shell {
            #[serde(alias = "text")]
            command: String,
        },
    }

    // Aliases are single-segment sibling env keys; duplicate input keys for
    // the same canonical field report a duplicate-field error, and later
    // non-empty values win for case variants of one key.
    #[test]
    fn test_nested_mode_aliases() {
        let job: Job = from_iter_nested_with_prefix(
            [
                ("APP_KIND", "Other"),
                ("OTHER_COMMAND", "excluded"),
                ("app_COMMAND", "excluded"),
                ("APP_TEXT", "old"),
                ("APP_text", "00123"),
                ("APP_TEXT", ""),
            ],
            "APP",
        )
        .unwrap();
        assert_eq!(
            job,
            Job::Shell {
                command: "00123".into()
            }
        );

        let err: Error = from_iter_nested::<_, _, Job>([
            ("KIND", "Shell"),
            ("COMMAND", "first"),
            ("TEXT", "second"),
        ])
        .unwrap_err();
        assert_eq!(err.to_string(), "duplicate field `command`");
    }

    #[derive(Deserialize, PartialEq, Debug)]
    #[serde(tag = "job_kind")]
    enum UnderscoreTag {
        Shell,
    }

    #[derive(Deserialize, PartialEq, Debug)]
    #[serde(tag = "kind")]
    enum UnderscorePayload {
        Shell { command_name: String },
    }

    // Underscores split env keys into tree segments, so the tag and payload
    // field names at the enum's node must be single-segment.
    #[test]
    fn test_nested_mode_key_segments() {
        let err: Error =
            from_iter_nested::<_, _, UnderscoreTag>([("JOB_KIND", "Shell")]).unwrap_err();
        assert!(err.to_string().contains("missing field `job_kind`"));

        let err: Error = from_iter_nested::<_, _, UnderscorePayload>([
            ("KIND", "Shell"),
            ("COMMAND_NAME", "echo"),
        ])
        .unwrap_err();
        assert!(err.to_string().contains("missing field `command_name`"));
    }

    #[derive(Deserialize, PartialEq, Debug)]
    struct JobBuild {
        jobs: std::collections::BTreeMap<String, Job>,
    }

    // Explicit map fields keep the released flattened path keys in both
    // modes: the same input leaf shows up at every `_`-joined ancestor.
    #[test]
    fn test_explicit_map_keeps_flattened_paths() {
        let map: std::collections::BTreeMap<String, UntaggedTree> =
            from_iter_nested([("APP_GROUP_NAME", "leaf")]).unwrap();
        assert_eq!(map.len(), 3);
        assert!(map.contains_key("app"));
        assert!(map.contains_key("app_group"));
        assert!(map.contains_key("app_group_name"));
    }

    // Internally tagged enums cannot be values of an explicit map: the
    // flattened synthetic keys reach `deserialize_any` with leaf strings
    // instead of the tag+fields map.
    #[test]
    fn test_explicit_map_of_tagged_enums_unsupported() {
        let err: Error = from_iter_nested::<_, _, JobBuild>([
            ("JOBS_BUILD_KIND", "Shell"),
            ("JOBS_BUILD_COMMAND", "echo"),
        ])
        .unwrap_err();
        assert!(err.to_string().contains("invalid type: string"));
    }

    #[derive(Deserialize, PartialEq, Debug, Eq)]
    struct DoubleOptionOuter {
        inner: Option<DoubleOptionInner>,
    }

    #[derive(Deserialize, PartialEq, Debug, Eq)]
    struct DoubleOptionInner {
        val: Option<u8>,
    }

    #[test]
    fn double_option() {
        temp_env::with_var("INNER_VAL", Some("2"), || {
            let t: DoubleOptionOuter = from_env().expect("must success");
            assert_eq!(
                t,
                DoubleOptionOuter {
                    inner: Some(DoubleOptionInner { val: Some(2) })
                }
            )
        })
    }

    #[test]
    fn inner_mapping_with_enum_keys() {
        #[derive(Debug, Deserialize, Eq, Hash, PartialEq)]
        enum MappingKey {
            Option1,
            Option2,
        }
        #[derive(Debug, Deserialize, Eq, PartialEq)]
        struct Mapping {
            val: HashMap<MappingKey, String>,
        }

        let env = vec![("VAL_OPTION1", "FOO"), ("VAL_OPTION2", "BAR")];
        let t: Mapping = from_iter(env).expect("must succeed");
        assert_eq!(
            t,
            Mapping {
                val: HashMap::from_iter(vec![
                    (MappingKey::Option1, "FOO".to_string()),
                    (MappingKey::Option2, "BAR".to_string())
                ])
            }
        );
    }

    #[test]
    fn enum_with_unused_envs() {
        temp_env::with_vars(vec![("FOO", Some("X")), ("FOO_Z_A", Some("20"))], || {
            let t: ExternallyEnumStruct = from_env().expect("must success");
            assert_eq!(t.foo, ExternallyEnum::X)
        });

        temp_env::with_vars(
            vec![
                ("FOO", Some("Y")),
                ("FOO_A", Some("20")),
                ("FOO_BAR", Some("test")),
            ],
            || {
                let t: ExternallyEnumStruct = from_env().expect("must success");
                assert_eq!(
                    t.foo,
                    ExternallyEnum::Y(EnumNewtype {
                        bar: "test".to_string()
                    })
                )
            },
        );
    }

    // TODO: not supported yet, refer to https://github.com/Xuanwo/serde-env/issues/49
    //
    // #[test]
    // fn double_inner_mapping_with_enum_keys() {
    //     #[derive(Debug, Deserialize, Eq, Hash, PartialEq)]
    //     #[serde(rename_all = "lowercase")]
    //     enum MappingKey {
    //         Option1,
    //         Option2,
    //     }
    //
    //     #[derive(Debug, Deserialize, Eq, Hash, PartialEq)]
    //     #[serde(rename_all = "lowercase")]
    //     enum MappingKey2 {
    //         Inner1,
    //         Inner2,
    //     }
    //
    //     #[derive(Debug, Deserialize, Eq, PartialEq)]
    //     struct Mapping {
    //         val: HashMap<MappingKey, HashMap<MappingKey2, String>>,
    //     }
    //
    //     let env = vec![("VAL_OPTION1_INNER2", "FOO"), ("VAL_OPTION2_INNER1", "BAR")];
    //     let t: Mapping = from_iter(env).expect("must succeed");
    //     assert_eq!(
    //         t,
    //         Mapping {
    //             val: HashMap::from_iter(vec![
    //                 (
    //                     MappingKey::Option1,
    //                     HashMap::from_iter(vec![(MappingKey2::Inner2, "FOO".to_string())])
    //                 ),
    //                 (
    //                     MappingKey::Option2,
    //                     HashMap::from_iter(vec![(MappingKey2::Inner1, "BAR".to_string())])
    //                 ),
    //             ])
    //         }
    //     );
    // }
}

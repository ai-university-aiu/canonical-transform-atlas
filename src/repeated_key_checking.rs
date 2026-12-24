// Import the serde visitor tools - Purpose: Build a reader that sees every mapping key as the parser delivers it
use serde::de::{Deserialize, Deserializer, EnumAccess, Error, MapAccess, SeqAccess, VariantAccess, Visitor};
// Import the generic YAML value types - Purpose: Hold keys so that equal parsed scalars compare equal
use serde_yaml_ng::value::{Tag, TaggedValue};
// Import the generic value and mapping types - Purpose: Build the checked document
use serde_yaml_ng::{Mapping, Value};
// Import the hash set - Purpose: Remember the keys of one mapping in constant time
use std::collections::HashSet;
// Import the formatter type - Purpose: Let the visitor describe what it expects
use std::fmt;

// Define a structure called CheckedValue - Purpose: Wrap a value built by the strict reader so serde can construct it with our own visitor
pub struct CheckedValue(pub Value);

// Define a structure called CheckedVisitor - Purpose: Carry the visitor that refuses repeated keys
struct CheckedVisitor;

// Define a function called repeated_key_checking_describe taking a key - Purpose: Name a repeated key as it was parsed without printing anything else of the file
fn repeated_key_checking_describe(key: &Value) -> String {
    // Conditional block: Choose the text by the kind of key - Purpose: Print scalars as written and say plainly when a key is a list or mapping
    match key {
        // Match a text key - Purpose: Print the text itself
        Value::String(text) => text.clone(),
        // Match a number key - Purpose: Print the number
        Value::Number(number) => number.to_string(),
        // Match a true-or-false key - Purpose: Print the word
        Value::Bool(flag) => flag.to_string(),
        // Match an empty key - Purpose: Print the word null
        Value::Null => "null".to_string(),
        // Match any other kind - Purpose: Avoid printing document content
        _ => "a key that is a list or a mapping".to_string(),
    }
}

// Describe the visitor behaviour - Purpose: Build a generic value while refusing repeated mapping keys
impl<'de> Visitor<'de> for CheckedVisitor {
    // Declare the produced type - Purpose: Hand back a wrapped generic value
    type Value = CheckedValue;

    // Define the expectation text - Purpose: Satisfy the trait with a plain description
    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        // Write the description - Purpose: Say that any YAML value is welcome
        formatter.write_str("any YAML value")
    }

    // Define the boolean case - Purpose: Keep true and false values
    fn visit_bool<E: Error>(self, flag: bool) -> Result<CheckedValue, E> {
        // Return the wrapped value to the calling function - Purpose: Pass it on
        Ok(CheckedValue(Value::Bool(flag)))
    }

    // Define the signed integer case - Purpose: Keep whole numbers
    fn visit_i64<E: Error>(self, number: i64) -> Result<CheckedValue, E> {
        // Return the wrapped value to the calling function - Purpose: Pass it on
        Ok(CheckedValue(Value::Number(number.into())))
    }

    // Define the unsigned integer case - Purpose: Keep large whole numbers
    fn visit_u64<E: Error>(self, number: u64) -> Result<CheckedValue, E> {
        // Return the wrapped value to the calling function - Purpose: Pass it on
        Ok(CheckedValue(Value::Number(number.into())))
    }

    // Define the decimal case - Purpose: Keep decimal numbers
    fn visit_f64<E: Error>(self, number: f64) -> Result<CheckedValue, E> {
        // Return the wrapped value to the calling function - Purpose: Pass it on
        Ok(CheckedValue(Value::Number(number.into())))
    }

    // Define the text case - Purpose: Keep text values and text keys
    fn visit_str<E: Error>(self, text: &str) -> Result<CheckedValue, E> {
        // Return the wrapped value to the calling function - Purpose: Pass it on
        Ok(CheckedValue(Value::String(text.to_string())))
    }

    // Define the empty case - Purpose: Keep null values
    fn visit_unit<E: Error>(self) -> Result<CheckedValue, E> {
        // Return the wrapped value to the calling function - Purpose: Pass it on
        Ok(CheckedValue(Value::Null))
    }

    // Define the list case - Purpose: Check every mapping inside every list
    fn visit_seq<A: SeqAccess<'de>>(self, mut access: A) -> Result<CheckedValue, A::Error> {
        // Create an empty list of values - Purpose: Collect the items
        let mut items = Vec::new();
        // Loop block: While there is another item, perform the following steps - Purpose: Visit each item so nested mappings are checked
        while let Some(item) = access.next_element::<CheckedValue>()? {
            // Add the item to the list - Purpose: Keep the document shape
            items.push(item.0);
        }
        // Return the wrapped list to the calling function - Purpose: Pass it on
        Ok(CheckedValue(Value::Sequence(items)))
    }

    // Define the mapping case - Purpose: Refuse a key that appears twice in one mapping
    fn visit_map<A: MapAccess<'de>>(self, mut access: A) -> Result<CheckedValue, A::Error> {
        // Create an empty mapping and an empty set of seen keys - Purpose: Detect repeats within this mapping only
        let (mut mapping, mut seen) = (Mapping::new(), HashSet::new());
        // Loop block: While there is another key, perform the following steps - Purpose: Visit every pair
        while let Some(key) = access.next_key::<CheckedValue>()? {
            // Read the value that belongs to the key - Purpose: Check mappings nested in the value
            let value = access.next_value::<CheckedValue>()?;
            // Conditional block: If the key was already seen in this mapping, then perform the following actions - Purpose: Refuse the document and name the key
            if !seen.insert(key.0.clone()) {
                // Return the error to the calling function - Purpose: The library adds the line and column when it knows them
                return Err(A::Error::custom(format!("repeated key: {}", repeated_key_checking_describe(&key.0))));
            }
            // Store the pair - Purpose: Keep the document shape
            mapping.insert(key.0, value.0);
        }
        // Return the wrapped mapping to the calling function - Purpose: Pass it on
        Ok(CheckedValue(Value::Mapping(mapping)))
    }

    // Define the tagged value case - Purpose: Check mappings below a YAML tag instead of failing on the tag
    fn visit_enum<A: EnumAccess<'de>>(self, access: A) -> Result<CheckedValue, A::Error> {
        // Read the tag name and the access to the tagged value - Purpose: Reach the value under the tag
        let (tag, variant): (String, A::Variant) = access.variant()?;
        // Read the tagged value with the same checks - Purpose: Check nested mappings
        let inner: CheckedValue = variant.newtype_variant()?;
        // Return the wrapped tagged value to the calling function - Purpose: Pass it on
        Ok(CheckedValue(Value::Tagged(Box::new(TaggedValue { tag: Tag::new(tag), value: inner.0 }))))
    }
}

// Describe how a checked value is read - Purpose: Let serde construct it from any YAML document
impl<'de> Deserialize<'de> for CheckedValue {
    // Define the read function - Purpose: Ask the deserializer for any value and use the strict visitor
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        // Return the result of reading any value to the calling function - Purpose: Hand control to the visitor
        deserializer.deserialize_any(CheckedVisitor)
    }
}

// Define a function called repeated_key_checking_find taking text - Purpose: Return the refusal text when any mapping at any level repeats a key
pub fn repeated_key_checking_find(text: &str) -> Option<String> {
    // Read the text with the strict reader and keep only a failure - Purpose: Report the repeat with the library position
    serde_yaml_ng::from_str::<CheckedValue>(text).err().map(|failure| failure.to_string()).filter(|message| message.contains("repeated key: "))
}

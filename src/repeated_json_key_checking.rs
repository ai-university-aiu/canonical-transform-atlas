// Import the serde visitor tools - Purpose: See every object key as the JSON reader delivers it
use serde::de::{Deserialize, Deserializer, Error, MapAccess, SeqAccess, Visitor};
// Import the hash set - Purpose: Remember the keys of one object in constant time
use std::collections::HashSet;
// Import the formatter type - Purpose: Let the visitor describe what it expects
use std::fmt;

// Define a constant called MAXIMUM_KEY_CHARACTERS - Purpose: Never print more than a short piece of a very long key
const MAXIMUM_KEY_CHARACTERS: usize = 80;
// Define a constant called REFUSAL_PREFIX - Purpose: Tell a repeated key refusal apart from an ordinary syntax error
const REFUSAL_PREFIX: &str = "repeated key: ";

// Define a structure called CheckedDocument - Purpose: Stand for any JSON value whose objects are checked and whose content is thrown away
struct CheckedDocument;

// Define a structure called CheckedVisitor - Purpose: Carry the visitor that refuses repeated keys
struct CheckedVisitor;

// Describe the visitor behaviour - Purpose: Walk a whole document while refusing a key that appears twice in one object
impl<'de> Visitor<'de> for CheckedVisitor {
    // Declare the produced type - Purpose: Hand back a marker because values are discarded
    type Value = CheckedDocument;

    // Define the expectation text - Purpose: Satisfy the trait with a plain description
    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        // Write the description - Purpose: Say that any JSON value is welcome
        formatter.write_str("any JSON value")
    }

    // Define the boolean case - Purpose: Accept true and false
    fn visit_bool<E: Error>(self, _flag: bool) -> Result<CheckedDocument, E> {
        // Return the marker to the calling function - Purpose: Pass it on
        Ok(CheckedDocument)
    }

    // Define the signed integer case - Purpose: Accept whole numbers
    fn visit_i64<E: Error>(self, _number: i64) -> Result<CheckedDocument, E> {
        // Return the marker to the calling function - Purpose: Pass it on
        Ok(CheckedDocument)
    }

    // Define the unsigned integer case - Purpose: Accept large whole numbers
    fn visit_u64<E: Error>(self, _number: u64) -> Result<CheckedDocument, E> {
        // Return the marker to the calling function - Purpose: Pass it on
        Ok(CheckedDocument)
    }

    // Define the decimal case - Purpose: Accept decimal numbers
    fn visit_f64<E: Error>(self, _number: f64) -> Result<CheckedDocument, E> {
        // Return the marker to the calling function - Purpose: Pass it on
        Ok(CheckedDocument)
    }

    // Define the text case - Purpose: Accept text values
    fn visit_str<E: Error>(self, _text: &str) -> Result<CheckedDocument, E> {
        // Return the marker to the calling function - Purpose: Pass it on
        Ok(CheckedDocument)
    }

    // Define the empty case - Purpose: Accept null values
    fn visit_unit<E: Error>(self) -> Result<CheckedDocument, E> {
        // Return the marker to the calling function - Purpose: Pass it on
        Ok(CheckedDocument)
    }

    // Define the list case - Purpose: Check every object inside every list
    fn visit_seq<A: SeqAccess<'de>>(self, mut access: A) -> Result<CheckedDocument, A::Error> {
        // Loop block: While there is another item, perform the following steps - Purpose: Visit each item so nested objects are checked
        while access.next_element::<CheckedDocument>()?.is_some() {}
        // Return the marker to the calling function - Purpose: Pass it on
        Ok(CheckedDocument)
    }

    // Define the object case - Purpose: Refuse a key that appears twice in one object
    fn visit_map<A: MapAccess<'de>>(self, mut access: A) -> Result<CheckedDocument, A::Error> {
        // Create an empty set of seen keys - Purpose: Detect repeats within this object only
        let mut seen: HashSet<String> = HashSet::new();
        // Loop block: While there is another key, perform the following steps - Purpose: Visit every pair
        while let Some(key) = access.next_key::<String>()? {
            // Conditional block: If the key was already seen in this object, then perform the following actions - Purpose: Refuse the document and name the key
            if !seen.insert(key.clone()) {
                // Shorten the key for display - Purpose: Never print more than the key, and not even all of a huge key
                let shown: String = key.chars().take(MAXIMUM_KEY_CHARACTERS).collect();
                // Return the error to the calling function - Purpose: The library adds the line and column
                return Err(A::Error::custom(format!("{}{}", REFUSAL_PREFIX, shown)));
            }
            // Read and check the value of the key - Purpose: Check objects nested in the value
            access.next_value::<CheckedDocument>()?;
        }
        // Return the marker to the calling function - Purpose: Pass it on
        Ok(CheckedDocument)
    }
}

// Describe how a checked document is read - Purpose: Let serde construct it from any JSON document
impl<'de> Deserialize<'de> for CheckedDocument {
    // Define the read function - Purpose: Ask the deserializer for any value and use the strict visitor
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        // Return the result of reading any value to the calling function - Purpose: Hand control to the visitor
        deserializer.deserialize_any(CheckedVisitor)
    }
}

// Define a function called repeated_json_key_checking_find taking bytes - Purpose: Return the refusal text when any object at any level repeats a key, and nothing for every other document so that the existing parser reports its own errors
pub fn repeated_json_key_checking_find(bytes: &[u8]) -> Option<String> {
    // Create a reader over the bytes - Purpose: Walk the document with the same library the tool already uses
    let mut reader = serde_json::Deserializer::from_slice(bytes);
    // Walk the first value, then require the end of the input - Purpose: Match what the parser does, so a repeat before trailing garbage is still found
    let outcome = CheckedDocument::deserialize(&mut reader).map(|_| ());
    // Keep only the repeated key failure - Purpose: Pass malformed, too deep, and schema-invalid text through untouched
    outcome.err().map(|failure| failure.to_string()).filter(|message| message.starts_with(REFUSAL_PREFIX))
}

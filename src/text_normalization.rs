// Define a constant called FILLER_WORDS listing common words that carry no meaning for matching - Purpose: Keep matching focused on meaningful words
const FILLER_WORDS: &[&str] = &["a", "an", "the", "of", "and", "or", "to", "in", "on", "for", "with", "is", "are", "was", "were", "we", "our", "it", "its", "that", "this", "by", "as", "at", "be", "from", "then", "over", "whatever", "when", "which", "each", "all", "any"];

// Define a function called text_normalization_stem taking a word - Purpose: Apply the simple plural rule so that values and value match
pub fn text_normalization_stem(word: &str) -> String {
    // Conditional block: If the word is longer than three letters and ends with a single s, then perform the following actions - Purpose: Strip the plural ending only from words where it is safe
    if word.chars().count() > 3 && word.ends_with('s') && !word.ends_with("ss") {
        // Return the word without its final letter to the calling function - Purpose: Make singular and plural forms equal
        return word[..word.len() - 1].to_string();
    }
    // Return the word unchanged to the calling function - Purpose: Leave short words and words ending in ss alone
    word.to_string()
}

// Define a function called text_normalization_split_into_terms taking a text - Purpose: Turn free text into a list of distinct lowercase meaningful words in first-seen order
pub fn text_normalization_split_into_terms(text: &str) -> Vec<String> {
    // Create a list variable called terms with initial value empty list - Purpose: Collect the distinct words
    let mut terms: Vec<String> = Vec::new();
    // Create a text variable called cleaned with letters and digits kept, lowercased, and everything else turned into spaces - Purpose: Treat punctuation and underscores as word breaks, keeping accented letters
    let cleaned: String = text.chars().map(|letter| if letter.is_alphanumeric() { letter } else { ' ' }).collect::<String>().to_lowercase();
    // Loop block: For each word in the cleaned text split at spaces, repeat the following steps - Purpose: Examine every word once
    for word in cleaned.split_whitespace() {
        // Conditional block: If the word is a filler word, then perform the following actions - Purpose: Drop words that carry no meaning
        if FILLER_WORDS.contains(&word) {
            // Skip to the next iteration of the loop - Purpose: Ignore the filler word
            continue;
        }
        // Create a text variable called stemmed with the plural rule applied - Purpose: Match singular and plural forms
        let stemmed = text_normalization_stem(word);
        // Conditional block: If the stemmed word is not already in terms, then perform the following actions - Purpose: Keep each term once
        if !terms.contains(&stemmed) {
            // Add the stemmed word to the end of terms - Purpose: Record the new term
            terms.push(stemmed);
        }
    }
    // Return terms to the calling function - Purpose: Give matching its word list
    terms
}

// Define a function called text_normalization_collapse taking a text - Purpose: Build a lowercase, single-spaced key for finding duplicate sentences
pub fn text_normalization_collapse(text: &str) -> String {
    // Return the lowercase words joined by single spaces to the calling function - Purpose: Make duplicate detection ignore case and spacing
    text.to_lowercase().split_whitespace().collect::<Vec<&str>>().join(" ")
}

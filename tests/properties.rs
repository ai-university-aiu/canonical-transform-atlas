// Import the atlas loader - Purpose: Load the starter atlas for property checks
use canonical_transform_atlas::atlas_loading::atlas_loading_load_atlas;
// Import the date functions - Purpose: Check the date round trip
use canonical_transform_atlas::date_arithmetic::{date_arithmetic_format, date_arithmetic_parse};
// Import the matching functions - Purpose: Check determinism and score bounds
use canonical_transform_atlas::pattern_matching::{pattern_matching_match_description, pattern_matching_score_entry, MatchOptions};
// Import the storage adapter - Purpose: Load from the local folder
use canonical_transform_atlas::storage_adapter::LocalStorage;
// Import the term splitter - Purpose: Check term properties
use canonical_transform_atlas::text_normalization::text_normalization_split_into_terms;
// Import the property testing tools - Purpose: Generate many random inputs
use proptest::prelude::*;

// Define a constant called WORDS - Purpose: Give the generators a vocabulary that overlaps the starter atlas
const WORDS: [&str; 16] = ["fill", "missing", "values", "scale", "image", "audio", "video", "token", "vocabulary", "resize", "average", "category", "frame", "xyzzy", "the", "of"];

// Define a function called description_strategy - Purpose: Generate random descriptions from the vocabulary
fn description_strategy() -> impl Strategy<Value = String> {
    // Return a strategy producing up to twelve words joined by spaces to the calling function - Purpose: Cover empty, short, and long descriptions
    proptest::collection::vec(proptest::sample::select(WORDS.to_vec()), 0..12).prop_map(|words| words.join(" "))
}

// Declare the property tests - Purpose: Run each property over many random inputs
proptest! {
    // Mark the next function as a test - Purpose: Let the test harness discover and run it
    #[test]
    // Define a property called scores_stay_between_zero_and_one_thousand - Purpose: Prove the score range
    fn scores_stay_between_zero_and_one_thousand(description in description_strategy()) {
        // Load the starter atlas - Purpose: Provide entries to score
        let atlas = atlas_loading_load_atlas(&LocalStorage, "starter_atlas").unwrap();
        // Split the description - Purpose: Prepare terms
        let terms = text_normalization_split_into_terms(&description);
        // Loop block: For each entry, repeat the following steps - Purpose: Check every score
        for entry in &atlas.entries {
            // Compute the score - Purpose: Check its range
            let score = pattern_matching_score_entry(entry, &terms).score;
            // Assert the range - Purpose: Prove the property
            prop_assert!((0..=1000).contains(&score));
        }
    }

    // Mark the next function as a test - Purpose: Let the test harness discover and run it
    #[test]
    // Define a property called the_order_of_entries_never_changes_the_answer - Purpose: Prove independence from file order
    fn the_order_of_entries_never_changes_the_answer(description in description_strategy(), shift in 0usize..20) {
        // Load the starter atlas twice - Purpose: Compare an original and a reordered copy
        let mut atlas = atlas_loading_load_atlas(&LocalStorage, "starter_atlas").unwrap();
        // Load the original answer - Purpose: Record the baseline
        let options = MatchOptions { threshold: 100, ambiguity_margin: 40, limit: 5 };
        // Compute the baseline answer - Purpose: Compare later
        let baseline = pattern_matching_match_description(&atlas, &description, &options);
        // Rotate and reverse the entries - Purpose: Change the order
        atlas.entries.rotate_left(shift);
        // Reverse the entries - Purpose: Change the order further
        atlas.entries.reverse();
        // Assert the answer is unchanged - Purpose: Prove the property
        prop_assert_eq!(baseline, pattern_matching_match_description(&atlas, &description, &options));
    }

    // Mark the next function as a test - Purpose: Let the test harness discover and run it
    #[test]
    // Define a property called the_same_input_always_gives_the_same_output - Purpose: Prove determinism
    fn the_same_input_always_gives_the_same_output(description in description_strategy()) {
        // Load the starter atlas - Purpose: Provide entries
        let atlas = atlas_loading_load_atlas(&LocalStorage, "starter_atlas").unwrap();
        // Create the options - Purpose: Fix the settings
        let options = MatchOptions { threshold: 100, ambiguity_margin: 40, limit: 3 };
        // Assert two runs are equal - Purpose: Prove the property
        prop_assert_eq!(pattern_matching_match_description(&atlas, &description, &options), pattern_matching_match_description(&atlas, &description, &options));
    }

    // Mark the next function as a test - Purpose: Let the test harness discover and run it
    #[test]
    // Define a property called terms_are_distinct_and_lowercase - Purpose: Prove the shape of the term list for any text
    fn terms_are_distinct_and_lowercase(text in ".{0,80}") {
        // Split the text - Purpose: Get the terms
        let terms = text_normalization_split_into_terms(&text);
        // Assert that no term repeats and none contains uppercase or spaces - Purpose: Prove the property
        prop_assert!(terms.iter().enumerate().all(|(index, term)| !terms[..index].contains(term) && !term.contains(' ') && term == &term.to_lowercase()));
    }

    // Mark the next function as a test - Purpose: Let the test harness discover and run it
    #[test]
    // Define a property called dates_round_trip - Purpose: Prove that formatting and parsing agree for any day
    fn dates_round_trip(days in -200_000i64..200_000) {
        // Assert the round trip - Purpose: Prove the property
        prop_assert_eq!(date_arithmetic_parse(&date_arithmetic_format(days)), Some(days));
    }
}

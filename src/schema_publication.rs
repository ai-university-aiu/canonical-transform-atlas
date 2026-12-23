// Define a constant called SCHEMAS pairing each schema name with its published text - Purpose: Embed the JSON schemas in the program so it needs no files at run time
const SCHEMAS: [(&str, &str); 13] = [
    // Pair the name atlas_bundle with its schema file - Purpose: Publish the schema for the atlas bundle document
    ("atlas_bundle", include_str!("../schemas/atlas_bundle.json")),
    // Pair the name bundle_result with its schema file - Purpose: Publish the schema for the bundle result document
    ("bundle_result", include_str!("../schemas/bundle_result.json")),
    // Pair the name checklist_document with its schema file - Purpose: Publish the schema for the checklist document document
    ("checklist_document", include_str!("../schemas/checklist_document.json")),
    // Pair the name error_envelope with its schema file - Purpose: Publish the schema for the error envelope document
    ("error_envelope", include_str!("../schemas/error_envelope.json")),
    // Pair the name match_result with its schema file - Purpose: Publish the schema for the match result document
    ("match_result", include_str!("../schemas/match_result.json")),
    // Pair the name ownership_map with its schema file - Purpose: Publish the schema for the ownership map document
    ("ownership_map", include_str!("../schemas/ownership_map.json")),
    // Pair the name project_manifest with its schema file - Purpose: Publish the schema for the project manifest document
    ("project_manifest", include_str!("../schemas/project_manifest.json")),
    // Pair the name schema_list with its schema file - Purpose: Publish the schema for the schema list document
    ("schema_list", include_str!("../schemas/schema_list.json")),
    // Pair the name search_result with its schema file - Purpose: Publish the schema for the search result document
    ("search_result", include_str!("../schemas/search_result.json")),
    // Pair the name show_result with its schema file - Purpose: Publish the schema for the show result document
    ("show_result", include_str!("../schemas/show_result.json")),
    // Pair the name site_result with its schema file - Purpose: Publish the schema for the site result document
    ("site_result", include_str!("../schemas/site_result.json")),
    // Pair the name validation_report with its schema file - Purpose: Publish the schema for the validation report document
    ("validation_report", include_str!("../schemas/validation_report.json")),
    // Pair the name verification_report with its schema file - Purpose: Publish the schema for the verification report document
    ("verification_report", include_str!("../schemas/verification_report.json")),
];

// Define a function called schema_publication_names - Purpose: List the names of every published schema in sorted order
pub fn schema_publication_names() -> Vec<String> {
    // Return the names to the calling function - Purpose: Let the schemas command list them
    SCHEMAS.iter().map(|(name, _)| name.to_string()).collect()
}

// Define a function called schema_publication_get taking a schema name - Purpose: Fetch the text of one published schema
pub fn schema_publication_get(name: &str) -> Option<&'static str> {
    // Return the schema text when the name is known to the calling function - Purpose: Answer the schemas command
    SCHEMAS.iter().find(|(known, _)| *known == name).map(|(_, text)| *text)
}

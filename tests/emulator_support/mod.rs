// Import the base64 engine trait - Purpose: Decode the published development key and encode the signature
use base64::Engine;
// Import the message authentication type - Purpose: Sign Azure requests the way the Azure service expects
use hmac::{Hmac, Mac};
// Import the hash type - Purpose: Provide the hash that the signature uses
use sha2::Sha256;
// Import the network and input-output helpers - Purpose: Speak plain http to the emulators with no extra client crate
use std::io::{Read, Write};
// Import the network types - Purpose: Open connections and run the byte-counting relay
use std::net::{TcpListener, TcpStream};
// Import the counter types - Purpose: Share the relay byte count between threads
use std::sync::atomic::{AtomicU64, Ordering};
// Import the shared pointer and once type - Purpose: Share the counter and set the environment once
use std::sync::{Arc, Once};

// Define a constant called AZURE_KEY - Purpose: Hold the well-known public development key that Microsoft publishes for the Azurite emulator, which protects nothing real
const AZURE_KEY: &str = "Eby8vdM02xNOcqFlqUwJPLlmEtlCDXJ1OUzFT50uSRZ6IFsuFq2UVErCz4I6tq/K1SZFPTOtr/KBHBeksoGMGw==";

// Describe the derived traits of Platform - Purpose: Let tests copy and compare platform choices
#[derive(Clone, Copy, Debug, PartialEq)]
// Define an enumeration called Platform - Purpose: Name the three emulated cloud platforms
pub enum Platform {
    // Define the Google variant - Purpose: Stand for fake-gcs-server
    Google,
    // Define the Amazon variant - Purpose: Stand for moto
    Amazon,
    // Define the Azure variant - Purpose: Stand for Azurite
    Azure,
}

// Define a function called emulators_wanted - Purpose: Say whether the owner asked for emulator tests so plain cargo test stays hermetic
pub fn emulators_wanted(test_name: &str) -> bool {
    // Read the switch - Purpose: Decide once per test
    let wanted = std::env::var("EMULATOR_TESTS").map(|value| value == "1").unwrap_or(false);
    // Conditional block: If the switch is off, then perform the following actions - Purpose: Print a note so a skipped run is visible
    if !wanted {
        // Print the skip note - Purpose: Never let a skip look like a pass
        println!("SKIPPED {}: set EMULATOR_TESTS=1 to run against the local emulators", test_name);
    }
    // Return the answer to the calling function - Purpose: Let the test return early
    wanted
}

// Define a function called platform_endpoint taking a platform - Purpose: Give the host and port where its emulator listens
pub fn platform_endpoint(platform: Platform) -> &'static str {
    // Conditional block: Choose by platform - Purpose: Keep the three addresses in one place
    match platform {
        // Match Google - Purpose: fake-gcs-server port
        Platform::Google => "127.0.0.1:4443",
        // Match Amazon - Purpose: moto port
        Platform::Amazon => "127.0.0.1:5001",
        // Match Azure - Purpose: Azurite blob port
        Platform::Azure => "127.0.0.1:10000",
    }
}

// Define a function called platform_environment taking a platform and an endpoint - Purpose: List the standard environment variables that point the adapter at an endpoint
pub fn platform_environment(platform: Platform, endpoint: &str) -> Vec<(String, String)> {
    // Build the list of pairs - Purpose: Use each platform's own documented variable names
    let pairs: Vec<(&str, String)> = match platform {
        // Match Google - Purpose: Use the standard emulator convention
        Platform::Google => vec![("STORAGE_EMULATOR_HOST", endpoint.to_string())],
        // Match Amazon - Purpose: Use dummy keys, the endpoint, and plain http
        Platform::Amazon => vec![("AWS_ENDPOINT", format!("http://{}", endpoint)), ("AWS_ALLOW_HTTP", "true".into()), ("AWS_ACCESS_KEY_ID", "emulator".into()), ("AWS_SECRET_ACCESS_KEY", "emulator".into()), ("AWS_REGION", "us-east-1".into())],
        // Match Azure - Purpose: Use the emulator switch and the blob endpoint
        Platform::Azure => vec![("AZURE_STORAGE_USE_EMULATOR", "true".into()), ("AZURITE_BLOB_STORAGE_URL", format!("http://{}", endpoint))],
    };
    // Return owned pairs to the calling function - Purpose: Let callers set them on a process or a child process
    pairs.into_iter().map(|(name, value)| (name.to_string(), value)).collect()
}

// Define a function called configure_environment - Purpose: Point this test process at the emulators exactly once
pub fn configure_environment() {
    // Create the once guard - Purpose: Avoid racing writes to the process environment
    static ONCE: Once = Once::new();
    // Run the setup one time - Purpose: Every test shares the same settings
    ONCE.call_once(|| {
        // Loop block: For each platform, repeat the following steps - Purpose: Set all three sets of variables
        for platform in [Platform::Google, Platform::Amazon, Platform::Azure] {
            // Loop block: For each variable, repeat the following steps - Purpose: Apply it
            for (name, value) in platform_environment(platform, platform_endpoint(platform)) {
                // Set the variable - Purpose: Let the adapters find the emulator through the standard names
                std::env::set_var(name, value);
            }
        }
    });
}

// Define a function called http_request taking an endpoint, a method, a path, headers, and a body - Purpose: Send one plain http request and return the status code
pub fn http_request(endpoint: &str, method: &str, path: &str, headers: &[(String, String)], body: &[u8]) -> u16 {
    // Open the connection - Purpose: Reach the emulator on this computer only
    let mut stream = TcpStream::connect(endpoint).expect("the emulator must be reachable");
    // Build the request head - Purpose: Close the connection after one answer so reading ends
    let mut head = format!("{} {} HTTP/1.1\r\nHost: {}\r\nContent-Length: {}\r\nConnection: close\r\n", method, path, endpoint, body.len());
    // Loop block: For each header, repeat the following steps - Purpose: Add it to the head
    for (name, value) in headers {
        // Append the header line - Purpose: Carry the type, date, and signature
        head.push_str(&format!("{}: {}\r\n", name, value));
    }
    // Send the head and body - Purpose: Make the request
    stream.write_all(format!("{}\r\n", head).as_bytes()).and_then(|_| stream.write_all(body)).expect("the request must be sent");
    // Read the whole answer - Purpose: Find the status line
    let mut answer = Vec::new();
    // Read until the emulator closes - Purpose: Collect the answer
    let _ = stream.read_to_end(&mut answer);
    // Return the status code to the calling function - Purpose: Let callers check success
    String::from_utf8_lossy(&answer).split_whitespace().nth(1).and_then(|code| code.parse().ok()).unwrap_or(0)
}

// Define a function called civil_date_text taking seconds - Purpose: Write the current time the way the Azure service expects in a header
fn civil_date_text(seconds: u64) -> String {
    // Split the seconds into days and the rest - Purpose: Compute the calendar fields by hand
    let (days, rest) = ((seconds / 86_400) as i64, seconds % 86_400);
    // Shift the day count to the start of a four-hundred-year era - Purpose: Use the standard civil-from-days method
    let shifted = days + 719_468;
    // Find the era - Purpose: Continue the method
    let era = shifted.div_euclid(146_097);
    // Find the day within the era - Purpose: Continue the method
    let day_of_era = shifted.rem_euclid(146_097);
    // Find the year within the era - Purpose: Continue the method
    let year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    // Find the day within the year starting in March - Purpose: Continue the method
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    // Find the month counted from March - Purpose: Continue the method
    let month_part = (5 * day_of_year + 2) / 153;
    // Find the day of the month - Purpose: Finish the day
    let day = day_of_year - (153 * month_part + 2) / 5 + 1;
    // Find the calendar month - Purpose: Finish the month
    let month = if month_part < 10 { month_part + 3 } else { month_part - 9 };
    // Find the calendar year - Purpose: Finish the year
    let year = year_of_era + era * 400 + if month <= 2 { 1 } else { 0 };
    // Name the weekday and the month - Purpose: The header needs words
    let (weekday, month_name) = (["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"][(days.rem_euclid(7)) as usize], ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"][(month - 1) as usize]);
    // Return the header text to the calling function - Purpose: Give the signed request its date
    format!("{}, {:02} {} {} {:02}:{:02}:{:02} GMT", weekday, day, month_name, year, rest / 3600, rest % 3600 / 60, rest % 60)
}

// Define a function called azure_container_request taking an endpoint, a method, and a container - Purpose: Create or delete an Azure container with the published development key signature
fn azure_container_request(method: &str, container: &str) -> u16 {
    // Read the clock - Purpose: The signature needs the current time
    let seconds = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
    // Format the date - Purpose: Fill the date header
    let date = civil_date_text(seconds);
    // Build the text that gets signed - Purpose: Follow the Shared Key rules, where the emulator path repeats the account name
    let to_sign = format!("{}\n\n\n\n\n\n\n\n\n\n\n\nx-ms-date:{}\nx-ms-version:2021-08-06\n/devstoreaccount1/devstoreaccount1/{}\nrestype:container", method, date, container);
    // Decode the published key - Purpose: Use it as the signing key
    let key = base64::engine::general_purpose::STANDARD.decode(AZURE_KEY).unwrap();
    // Create the signer - Purpose: Compute the signature
    let mut signer = Hmac::<Sha256>::new_from_slice(&key).unwrap();
    // Feed the text - Purpose: Sign it
    signer.update(to_sign.as_bytes());
    // Encode the signature - Purpose: Fit it in a header
    let signature = base64::engine::general_purpose::STANDARD.encode(signer.finalize().into_bytes());
    // Build the headers - Purpose: Carry date, version, and signature
    let headers = vec![("x-ms-date".to_string(), date), ("x-ms-version".to_string(), "2021-08-06".to_string()), ("Authorization".to_string(), format!("SharedKey devstoreaccount1:{}", signature))];
    // Send the request - Purpose: Create or delete the container
    http_request(platform_endpoint(Platform::Azure), method, &format!("/devstoreaccount1/{}?restype=container", container), &headers, b"")
}

// Define a function called percent_encode taking text - Purpose: Escape an object name so it fits in one web address segment
fn percent_encode(text: &str) -> String {
    // Escape every byte that is not a plain letter, digit, or dash, dot, or underscore - Purpose: Keep slashes inside names from splitting the address
    text.bytes().map(|byte| if byte.is_ascii_alphanumeric() || b"-._".contains(&byte) { (byte as char).to_string() } else { format!("%{:02X}", byte) }).collect()
}

// Define a function called container_name taking a platform and a label - Purpose: Make a unique container name that starts with the tool directory name
pub fn container_name(platform: Platform, label: &str) -> String {
    // Build the name from the process number so parallel builders never collide - Purpose: Unique names between builders and runs
    let name = format!("canonical_transform_atlas_{}_{}", label, std::process::id());
    // Conditional block: Amazon and Azure forbid underscores - Purpose: Use hyphens where the platform rules demand them
    if platform == Platform::Google { name } else { name.replace('_', "-") }
}

// Define a function called raw_container_request taking a platform, a method, and a container - Purpose: Create or delete a container directly on its emulator
fn raw_container_request(platform: Platform, method: &str, container: &str) -> u16 {
    // Conditional block: Choose by platform - Purpose: Each emulator has its own container interface
    match (platform, method) {
        // Match Google create - Purpose: Use the JSON interface
        (Platform::Google, "PUT") => http_request(platform_endpoint(platform), "POST", "/storage/v1/b?project=emulator", &[("Content-Type".to_string(), "application/json".to_string())], format!("{{\"name\":\"{}\"}}", container).as_bytes()),
        // Match Google delete - Purpose: Use the JSON interface
        (Platform::Google, _) => http_request(platform_endpoint(platform), "DELETE", &format!("/storage/v1/b/{}", container), &[], b""),
        // Match Amazon - Purpose: Use the plain bucket path
        (Platform::Amazon, _) => http_request(platform_endpoint(platform), method, &format!("/{}", container), &[], b""),
        // Match Azure - Purpose: Use the signed container request
        (Platform::Azure, _) => azure_container_request(method, container),
    }
}

// Define a structure called Container - Purpose: Own one temporary container and delete it and its objects when dropped, even after a failed test
pub struct Container {
    // Define the field platform - Purpose: Know which emulator holds it
    pub platform: Platform,
    // Define the field name - Purpose: Know what to delete
    pub name: String,
}

// Define a function called container_create taking a platform and a label - Purpose: Create a fresh container and return its guard
pub fn container_create(platform: Platform, label: &str) -> Container {
    // Pick the unique name - Purpose: Avoid other builders
    let name = container_name(platform, label);
    // Create it - Purpose: Make a place to test in
    let status = raw_container_request(platform, "PUT", &name);
    // Assert success - Purpose: Fail loudly when the emulator refuses
    assert!(status == 200 || status == 201, "creating {:?} returned {}", name, status);
    // Return the guard to the calling function - Purpose: Clean up on drop
    Container { platform, name }
}

// Describe the drop behavior of Container - Purpose: Delete what the test created
impl Drop for Container {
    // Define the drop function - Purpose: Remove every object and then the container
    fn drop(&mut self) {
        // Conditional block: Google and Amazon need the objects removed first - Purpose: Their containers must be empty before deletion
        if self.platform != Platform::Azure {
            // Open a storage adapter on the container root - Purpose: List its objects with the same adapter the tests use
            let scheme = if self.platform == Platform::Google { "gs" } else { "s3" };
            // Build the root address - Purpose: Name the container
            let root = format!("{}://{}", scheme, self.name);
            // Conditional block: If the adapter lists objects, then perform the following actions - Purpose: Delete each one
            if let Ok(adapter) = canonical_transform_atlas::location_resolution::location_resolution_choose_storage(&root) {
                // Loop block: For each object, repeat the following steps - Purpose: Empty the container
                for address in adapter.list_files(&root).unwrap_or_default() {
                    // Cut the object name out of the address - Purpose: Name the object to delete
                    let key = address.trim_start_matches(&format!("{}/", root)).to_string();
                    // Conditional block: Amazon needs a signed delete - Purpose: The look-alike refuses anonymous deletes of signed uploads
                    if self.platform == Platform::Amazon {
                        // Delete through the store client - Purpose: Reuse the standard environment variables for signing
                        delete_amazon_object(&self.name, &key);
                    // Conditional block: Otherwise, perform the following actions - Purpose: Google takes unsigned requests
                    } else {
                        // Delete through the JSON interface - Purpose: The Google look-alike takes unsigned requests
                        http_request(platform_endpoint(self.platform), "DELETE", &format!("/storage/v1/b/{}/o/{}", self.name, percent_encode(&key)), &[], b"");
                    }
                }
            }
        }
        // Delete the container - Purpose: Leave nothing behind
        raw_container_request(self.platform, "DELETE", &self.name);
    }
}

// Define a function called container_base taking a container and a folder - Purpose: Build the address in the form the tool accepts for that platform
pub fn container_base(container: &Container, folder: &str) -> String {
    // Conditional block: Choose by platform - Purpose: Use each platform's address form
    match container.platform {
        // Match Google - Purpose: gs form
        Platform::Google => format!("gs://{}/{}", container.name, folder),
        // Match Amazon - Purpose: s3 form
        Platform::Amazon => format!("s3://{}/{}", container.name, folder),
        // Match Azure - Purpose: abfss form with the development account
        Platform::Azure => format!("abfss://{}@devstoreaccount1.dfs.core.windows.net/{}", container.name, folder),
    }
}

// Define a function called start_counting_relay taking a target - Purpose: Start a local relay that forwards to an emulator and counts the bytes coming back
pub fn start_counting_relay(target: &'static str) -> (String, Arc<AtomicU64>) {
    // Listen on any free local port - Purpose: Avoid clashing with other builders
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    // Remember the address - Purpose: Tell the caller where to point the program
    let address = listener.local_addr().unwrap().to_string();
    // Create the shared counter - Purpose: Total the bytes sent back to the program
    let counter = Arc::new(AtomicU64::new(0));
    // Clone the counter for the thread - Purpose: Share it
    let shared = counter.clone();
    // Clone the address for the thread - Purpose: Let it rewrite the Host header
    let address_for_thread = address.clone();
    // Start the accepting thread - Purpose: Serve connections in the background
    std::thread::spawn(move || {
        // Loop block: For each connection, repeat the following steps - Purpose: Relay it
        for incoming in listener.incoming().flatten() {
            // Connect to the emulator - Purpose: Forward the request
            let outgoing = TcpStream::connect(target).unwrap();
            // Clone both sockets - Purpose: One thread per direction
            let (mut from_client, mut to_client, mut from_server, mut to_server) = (incoming.try_clone().unwrap(), incoming, outgoing.try_clone().unwrap(), outgoing);
            // Remember the relay's own address as bytes - Purpose: Rewrite the Host header so look-alikes that route by host name accept the request
            let local_name = address_for_thread.clone().into_bytes();
            // Start the request direction - Purpose: Forward the program's bytes with the Host header rewritten
            std::thread::spawn(move || { let mut buffer = [0u8; 65_536]; while let Ok(read) = from_client.read(&mut buffer) { if read == 0 || to_server.write_all(&replace_bytes(&buffer[..read], &local_name, target.as_bytes())).is_err() { break; } } });
            // Clone the counter - Purpose: Count in the response direction
            let count = shared.clone();
            // Start the response direction - Purpose: Forward and count the emulator's bytes
            std::thread::spawn(move || { let mut buffer = [0u8; 65_536]; while let Ok(read) = from_server.read(&mut buffer) { if read == 0 || to_client.write_all(&buffer[..read]).is_err() { break; } count.fetch_add(read as u64, Ordering::SeqCst); } });
        }
    });
    // Return the address and counter to the calling function - Purpose: Let the test run the program and read the count
    (address, counter)
}

// Compile the real deleter only with the Amazon feature - Purpose: Keep the helper free of unused crates
#[cfg(feature = "amazon_web_services")]
// Define a function called delete_amazon_object taking a bucket and a key - Purpose: Delete one object from the Amazon look-alike with a signed request
fn delete_amazon_object(bucket: &str, key: &str) {
    // Build the store from the standard environment variables - Purpose: Sign the request with the dummy keys
    let store = object_store::aws::AmazonS3Builder::from_env().with_bucket_name(bucket).build().unwrap();
    // Build a small runtime - Purpose: Drive the asynchronous client
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
    // Delete the object - Purpose: Empty the bucket
    let _ = runtime.block_on(object_store::ObjectStoreExt::delete(&store, &object_store::path::Path::from(key)));
}

// Compile the empty deleter without the Amazon feature - Purpose: Keep the helper module compiling with other features
#[cfg(not(feature = "amazon_web_services"))]
// Define a function called delete_amazon_object that does nothing - Purpose: Satisfy the caller when no Amazon adapter exists
fn delete_amazon_object(_bucket: &str, _key: &str) {}

// Define a function called seed taking a container, an adapter, an address, and bytes - Purpose: Put an object into the emulator the way each emulator supports
pub fn seed(container: &Container, cloud: &dyn canonical_transform_atlas::storage_adapter::StorageAdapter, address: &str, bytes: &[u8]) {
    // Conditional block: If the emulator is the Google look-alike, then perform the following actions - Purpose: It does not implement the upload interface that the adapter uses, so use its own JSON upload interface
    if container.platform == Platform::Google {
        // Cut the object name out of the address - Purpose: Name the object
        let key = address.trim_start_matches(&format!("gs://{}/", container.name)).to_string();
        // Upload through the JSON interface - Purpose: Seed the object
        let status = http_request(platform_endpoint(container.platform), "POST", &format!("/upload/storage/v1/b/{}/o?uploadType=media&name={}", container.name, percent_encode(&key)), &[("Content-Type".to_string(), "application/octet-stream".to_string())], bytes);
        // Assert success - Purpose: Fail loudly on a seeding problem
        assert_eq!(status, 200, "seeding {}", address);
    // Conditional block: Otherwise, perform the following actions - Purpose: Amazon and Azure accept the adapter's own upload
    } else {
        // Upload through the adapter - Purpose: Exercise the real write path
        cloud.write_file(address, bytes).unwrap();
    }
}

// Define a function called replace_bytes taking bytes, a pattern, and a replacement - Purpose: Swap every copy of a pattern inside a byte buffer
fn replace_bytes(bytes: &[u8], pattern: &[u8], replacement: &[u8]) -> Vec<u8> {
    // Create the output list - Purpose: Collect the rewritten bytes
    let mut output = Vec::with_capacity(bytes.len());
    // Create the position counter - Purpose: Walk the input
    let mut position = 0;
    // Loop block: While input remains, repeat the following steps - Purpose: Copy or replace piece by piece
    while position < bytes.len() {
        // Conditional block: If the pattern starts here, then perform the following actions - Purpose: Write the replacement instead
        if bytes[position..].starts_with(pattern) {
            // Write the replacement - Purpose: Fix the Host header
            output.extend_from_slice(replacement);
            // Skip the pattern - Purpose: Continue after it
            position += pattern.len();
        // Conditional block: Otherwise, perform the following actions - Purpose: Copy the byte unchanged
        } else {
            // Copy one byte - Purpose: Keep the rest as it was
            output.push(bytes[position]);
            // Step forward - Purpose: Move on
            position += 1;
        }
    }
    // Return the output to the calling function - Purpose: Give the rewritten bytes
    output
}

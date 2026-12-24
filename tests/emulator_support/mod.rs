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
    // Define the Google testbench variant - Purpose: Stand for Google's own storage-testbench, which accepts the adapter's XML-style upload
    GoogleTestbench,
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

// Define a function called is_google taking a platform - Purpose: Say whether a platform is one of the two Google look-alikes so shared Google rules are written once
pub fn is_google(platform: Platform) -> bool {
    // Return the answer to the calling function - Purpose: Group both Google look-alikes
    platform == Platform::Google || platform == Platform::GoogleTestbench
}

// Define a function called testbench_host - Purpose: Give the address of storage-testbench from GOOGLE_TESTBENCH_HOST, defaulting to this computer on port 9000
pub fn testbench_host() -> &'static str {
    // Create the one-time holder - Purpose: Leak a single string so the address can live for the whole test run
    static HOST: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    // Read the variable or use the default - Purpose: Never name a real endpoint
    HOST.get_or_init(|| std::env::var("GOOGLE_TESTBENCH_HOST").ok().filter(|host| !host.is_empty()).unwrap_or_else(|| "127.0.0.1:9000".to_string())).as_str()
}

// Define a function called testbench_answers - Purpose: Say whether storage-testbench is listening so its tests can skip with a note instead of failing
pub fn testbench_answers() -> bool {
    // Try to open a connection - Purpose: Detect a missing emulator
    let answered = std::net::TcpStream::connect_timeout(&testbench_host().parse().unwrap_or_else(|_| "127.0.0.1:9000".parse().unwrap()), std::time::Duration::from_secs(2)).is_ok();
    // Conditional block: If nothing answered, then perform the following actions - Purpose: Make the skip visible
    if !answered {
        // Print the skip note - Purpose: Never let a skip look like a pass
        println!("SKIPPED google_cloud_write_against_storage_testbench: nothing answers at {}; start storage-testbench or set GOOGLE_TESTBENCH_HOST", testbench_host());
    }
    // Return the answer to the calling function - Purpose: Let the test return early
    answered
}

// Define a function called platform_endpoint taking a platform - Purpose: Give the host and port where its emulator listens
pub fn platform_endpoint(platform: Platform) -> &'static str {
    // Conditional block: Choose by platform - Purpose: Keep the three addresses in one place
    match platform {
        // Match Google - Purpose: fake-gcs-server port
        Platform::Google => "127.0.0.1:4443",
        // Match the Google testbench - Purpose: Its documented variable or default
        Platform::GoogleTestbench => testbench_host(),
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
        Platform::Google | Platform::GoogleTestbench => vec![("STORAGE_EMULATOR_HOST", endpoint.to_string())],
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

// Define a function called open_adapter taking a platform and an address - Purpose: Open the real adapter for an address while pointing the Google variable at the right look-alike, because two Google look-alikes share one variable name
pub fn open_adapter(platform: Platform, address: &str) -> canonical_transform_atlas::error_model::AtlasResult<Box<dyn canonical_transform_atlas::storage_adapter::StorageAdapter>> {
    // Open the adapter at the platform's adapter endpoint - Purpose: Use the relay for the testbench and the emulator itself otherwise
    open_adapter_at(platform, address, adapter_endpoint(platform))
}

// Define a function called open_adapter_at taking a platform, an address, and an endpoint - Purpose: Open the real adapter aimed at one chosen endpoint so a test can also talk to an emulator with no relay in between
pub fn open_adapter_at(platform: Platform, address: &str, endpoint: &str) -> canonical_transform_atlas::error_model::AtlasResult<Box<dyn canonical_transform_atlas::storage_adapter::StorageAdapter>> {
    // Create the lock - Purpose: Let only one thread set the variable and open an adapter at a time
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    // Take the lock - Purpose: Keep the two Google look-alikes from racing; a poisoned lock is still usable
    let _guard = LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    // Set every platform's variables - Purpose: Use the standard names
    configure_environment();
    // Conditional block: If this is a Google look-alike, then perform the following actions - Purpose: Aim the adapter at the right one, since the adapter reads the variable when it opens
    if is_google(platform) {
        // Set the Google variable for this platform - Purpose: Choose fake-gcs-server or the testbench
        std::env::set_var("STORAGE_EMULATOR_HOST", endpoint);
    }
    // Open the adapter exactly the way the program does - Purpose: Test the real code path
    canonical_transform_atlas::location_resolution::location_resolution_choose_storage(address)
}

// Define a function called http_body taking an endpoint and a path - Purpose: Fetch the bytes of one object straight from an emulator's JSON interface, bypassing the adapter
pub fn http_body(endpoint: &str, path: &str) -> (u16, Vec<u8>) {
    // Open the connection - Purpose: Reach the emulator on this computer only
    let mut stream = TcpStream::connect(endpoint).expect("the emulator must be reachable");
    // Send the request - Purpose: Ask for the object with the connection closed afterwards
    stream.write_all(format!("GET {} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n\r\n", path, endpoint).as_bytes()).expect("the request must be sent");
    // Read the whole answer - Purpose: Collect head and body
    let mut answer = Vec::new();
    // Read until the emulator closes - Purpose: Finish the answer
    let _ = stream.read_to_end(&mut answer);
    // Find the end of the head - Purpose: Split head from body
    let split = answer.windows(4).position(|window| window == b"\r\n\r\n").map(|position| position + 4).unwrap_or(answer.len());
    // Read the status code - Purpose: Report success or failure
    let status = String::from_utf8_lossy(&answer[..split]).split_whitespace().nth(1).and_then(|code| code.parse().ok()).unwrap_or(0);
    // Decide whether the body is chunked - Purpose: Decode it if so
    let chunked = String::from_utf8_lossy(&answer[..split]).to_lowercase().contains("transfer-encoding: chunked");
    // Return status and body to the calling function - Purpose: Let tests compare bytes
    (status, if chunked { decode_chunked(&answer[split..]) } else { answer[split..].to_vec() })
}

// Define a function called decode_chunked taking bytes - Purpose: Undo the chunked transfer framing of an http answer body
fn decode_chunked(bytes: &[u8]) -> Vec<u8> {
    // Create the output - Purpose: Collect the decoded bytes
    let mut output = Vec::new();
    // Create the position - Purpose: Walk the framed bytes
    let mut position = 0;
    // Loop block: While a size line can be read, repeat the following steps - Purpose: Copy each chunk
    while let Some(end) = bytes[position..].windows(2).position(|window| window == b"\r\n") {
        // Read the chunk size in hexadecimal - Purpose: Know how many bytes follow
        let size = usize::from_str_radix(String::from_utf8_lossy(&bytes[position..position + end]).trim(), 16).unwrap_or(0);
        // Conditional block: If the size is zero, then perform the following actions - Purpose: Stop at the last chunk
        if size == 0 {
            // Leave the loop - Purpose: The body is complete
            break;
        }
        // Move to the chunk data - Purpose: Skip the size line
        position += end + 2;
        // Copy the chunk - Purpose: Keep the data
        output.extend_from_slice(&bytes[position..position + size]);
        // Skip the data and its closing line break - Purpose: Reach the next size line
        position += size + 2;
    }
    // Return the decoded bytes to the calling function - Purpose: Give the plain body
    output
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
pub fn percent_encode(text: &str) -> String {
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
        (Platform::Google | Platform::GoogleTestbench, "PUT") => http_request(platform_endpoint(platform), "POST", "/storage/v1/b?project=emulator", &[("Content-Type".to_string(), "application/json".to_string())], format!("{{\"name\":\"{}\"}}", container).as_bytes()),
        // Match Google delete - Purpose: Use the JSON interface
        (Platform::Google | Platform::GoogleTestbench, _) => http_request(platform_endpoint(platform), "DELETE", &format!("/storage/v1/b/{}", container), &[], b""),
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
            let scheme = if is_google(self.platform) { "gs" } else { "s3" };
            // Build the root address - Purpose: Name the container
            let root = format!("{}://{}", scheme, self.name);
            // Conditional block: If this is the testbench, then perform the following actions - Purpose: Its XML-style list is not implemented, so list and delete through its JSON interface
            if self.platform == Platform::GoogleTestbench {
                // Loop block: For each object name, repeat the following steps - Purpose: Empty the container
                for key in json_object_names(&self.name) {
                    // Delete through the JSON interface - Purpose: The testbench takes unsigned requests
                    http_request(platform_endpoint(self.platform), "DELETE", &format!("/storage/v1/b/{}/o/{}", self.name, percent_encode(&key)), &[], b"");
                }
            // Conditional block: Otherwise, if the adapter lists objects, then perform the following actions - Purpose: Delete each one
            } else if let Ok(adapter) = open_adapter(self.platform, &root) {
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

// Define a function called json_object_names taking a bucket - Purpose: List every object name in a testbench bucket through its JSON interface, because its XML-style list is not implemented
pub fn json_object_names(bucket: &str) -> Vec<String> {
    // Ask for the listing - Purpose: Read the names
    let (status, body) = http_body(testbench_host(), &format!("/storage/v1/b/{}/o", bucket));
    // Conditional block: If the listing failed, then perform the following actions - Purpose: Report nothing to delete
    if status != 200 {
        // Return an empty list to the calling function - Purpose: Nothing to clean
        return Vec::new();
    }
    // Parse the answer - Purpose: Find the items
    let parsed: serde_json::Value = serde_json::from_slice(&body).unwrap_or(serde_json::Value::Null);
    // Return the names to the calling function - Purpose: Let the cleanup and tests use them
    parsed["items"].as_array().map(|items| items.iter().filter_map(|item| item["name"].as_str().map(|name| name.to_string())).collect()).unwrap_or_default()
}

// Define a function called container_base taking a container and a folder - Purpose: Build the address in the form the tool accepts for that platform
pub fn container_base(container: &Container, folder: &str) -> String {
    // Conditional block: Choose by platform - Purpose: Use each platform's address form
    match container.platform {
        // Match Google - Purpose: gs form
        Platform::Google | Platform::GoogleTestbench => format!("gs://{}/{}", container.name, folder),
        // Match Amazon - Purpose: s3 form
        Platform::Amazon => format!("s3://{}/{}", container.name, folder),
        // Match Azure - Purpose: abfss form with the development account
        Platform::Azure => format!("abfss://{}@devstoreaccount1.dfs.core.windows.net/{}", container.name, folder),
    }
}

// Define a function called start_counting_relay taking a target and a flag - Purpose: Start a local relay that forwards to an emulator and counts the bytes coming back, and optionally adds the ETag and Last-Modified headers that storage-testbench leaves out although real Google always sends them
pub fn start_counting_relay(target: &'static str, add_missing_etag: bool) -> (String, Arc<AtomicU64>) {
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
            let (from_client, mut to_client, mut from_server, to_server) = (incoming.try_clone().unwrap(), incoming, outgoing.try_clone().unwrap(), outgoing);
            // Remember the relay's own address as bytes - Purpose: Rewrite the Host header so look-alikes that route by host name accept the request
            let local_name = address_for_thread.clone().into_bytes();
            // Clone the client socket for direct replies - Purpose: Let the relay answer a list request itself
            let reply_to_client = to_client.try_clone().unwrap();
            // Start the request direction - Purpose: Forward the program's bytes with the Host header rewritten, answering XML-style list requests itself when asked to
            std::thread::spawn(move || relay_requests(from_client, to_server, reply_to_client, local_name, target, add_missing_etag));
            // Clone the counter - Purpose: Count in the response direction
            let count = shared.clone();
            // Start the response direction - Purpose: Forward and count the emulator's bytes
            std::thread::spawn(move || { let mut buffer = [0u8; 65_536]; while let Ok(read) = from_server.read(&mut buffer) { if read == 0 || to_client.write_all(&headers_added(&buffer[..read], add_missing_etag)).is_err() { break; } count.fetch_add(read as u64, Ordering::SeqCst); } });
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

// Define a function called headers_added taking bytes and a flag - Purpose: Add the ETag and Last-Modified headers to a successful http answer that lacks them, imitating what real Google always sends and storage-testbench omits, and leave every other byte alone
fn headers_added(bytes: &[u8], enabled: bool) -> Vec<u8> {
    // Conditional block: If the feature is off or this is not the start of a successful answer, then perform the following actions - Purpose: Pass the bytes through untouched
    if !enabled || !bytes.starts_with(b"HTTP/1.1 200 OK\r\n") {
        // Return the bytes unchanged to the calling function - Purpose: Touch nothing else
        return bytes.to_vec();
    }
    // Find the end of the head - Purpose: Look for existing headers only in the head
    let head_end = bytes.windows(4).position(|window| window == b"\r\n\r\n").unwrap_or(bytes.len());
    // Lower-case the head - Purpose: Match header names without regard to case
    let head = String::from_utf8_lossy(&bytes[..head_end]).to_lowercase();
    // Build the new answer starting with the status line - Purpose: Insert headers right after it
    let mut output = b"HTTP/1.1 200 OK\r\n".to_vec();
    // Conditional block: If no ETag is present, then perform the following actions - Purpose: Never override the emulator's own header
    if !head.contains("\r\netag:") {
        // Add a fixed ETag - Purpose: The adapter library requires one on every upload answer
        output.extend_from_slice(b"ETag: \"storage-testbench\"\r\n");
    }
    // Conditional block: If no Last-Modified is present, then perform the following actions - Purpose: Never override the emulator's own header
    if !head.contains("\r\nlast-modified:") {
        // Add a fixed date - Purpose: The adapter library requires one on every object answer
        output.extend_from_slice(b"Last-Modified: Wed, 23 Dec 2026 00:00:00 GMT\r\n");
    }
    // Append the rest of the answer - Purpose: Keep every other byte
    output.extend_from_slice(&bytes[b"HTTP/1.1 200 OK\r\n".len()..]);
    // Return the new answer to the calling function - Purpose: Give the adapter the headers it requires
    output
}

// Define a function called relay_requests taking the sockets and settings - Purpose: Copy the program's requests to the emulator with the Host header rewritten, and answer list requests directly when the translation is switched on
fn relay_requests(mut from_client: TcpStream, mut to_server: TcpStream, mut reply_to_client: TcpStream, local_name: Vec<u8>, target: &'static str, translate_lists: bool) {
    // Create the buffer - Purpose: Hold one read
    let mut buffer = [0u8; 65_536];
    // Loop block: While the program keeps sending, repeat the following steps - Purpose: Forward everything
    while let Ok(read) = from_client.read(&mut buffer) {
        // Conditional block: If the program closed the connection, then perform the following actions - Purpose: Stop relaying
        if read == 0 {
            // Leave the loop - Purpose: Nothing more to forward
            break;
        }
        // Compute a direct answer when translation is on - Purpose: Answer XML-style list requests from the testbench's JSON listing
        let direct = if translate_lists { list_answer(&buffer[..read], target) } else { None };
        // Conditional block: If a direct answer exists, then perform the following actions - Purpose: Send it and do not forward the request
        if let Some(answer) = direct {
            // Conditional block: If the answer cannot be sent, then perform the following actions - Purpose: Stop relaying
            if reply_to_client.write_all(&answer).is_err() {
                // Leave the loop - Purpose: The program went away
                break;
            }
            // Wait for the next request - Purpose: The list request is finished
            continue;
        }
        // Forward the request with the Host header rewritten - Purpose: Let the emulator accept it
        if to_server.write_all(&replace_bytes(&buffer[..read], &local_name, target.as_bytes())).is_err() {
            // Leave the loop - Purpose: The emulator went away
            break;
        }
    }
}

// Define a function called percent_decode taking text - Purpose: Undo percent escapes in a web address part
fn percent_decode(text: &str) -> String {
    // Create the output bytes - Purpose: Collect the decoded bytes
    let mut output = Vec::new();
    // Turn the text into bytes - Purpose: Walk it
    let bytes = text.as_bytes();
    // Create the position - Purpose: Walk the bytes
    let mut position = 0;
    // Loop block: While bytes remain, repeat the following steps - Purpose: Decode escapes
    while position < bytes.len() {
        // Conditional block: If an escape starts here, then perform the following actions - Purpose: Decode two hexadecimal digits
        if bytes[position] == b'%' && position + 2 < bytes.len() && u8::from_str_radix(&text[position + 1..position + 3], 16).is_ok() {
            // Push the decoded byte - Purpose: Replace the escape
            output.push(u8::from_str_radix(&text[position + 1..position + 3], 16).unwrap());
            // Skip the escape - Purpose: Continue after it
            position += 3;
        // Conditional block: Otherwise, perform the following actions - Purpose: Copy the byte
        } else {
            // Push the byte as it is - Purpose: Keep it
            output.push(bytes[position]);
            // Step forward - Purpose: Move on
            position += 1;
        }
    }
    // Return the text to the calling function - Purpose: Give the decoded text
    String::from_utf8_lossy(&output).to_string()
}

// Define a function called list_answer taking request bytes and a target - Purpose: Answer an XML-style list request (which storage-testbench does not implement and answers 404) by reading the testbench's own JSON listing and writing it out in the XML shape the adapter expects; return nothing for any other request
fn list_answer(request: &[u8], target: &str) -> Option<Vec<u8>> {
    // Read the first line - Purpose: Decide whether this is a list request
    let text = String::from_utf8_lossy(request).to_string();
    // Take the request line - Purpose: Find the path and query
    let line = text.lines().next()?;
    // Conditional block: If this is not a list request, then perform the following actions - Purpose: Let it pass through
    if !line.starts_with("GET /") || !line.contains("list-type=2") {
        // Return nothing to the calling function - Purpose: Forward it unchanged
        return None;
    }
    // Take the address part of the line - Purpose: Split it
    let address = line.split_whitespace().nth(1)?;
    // Split path and query - Purpose: Find the bucket and the prefix
    let (path, query) = address.split_once('?')?;
    // Decode the bucket name - Purpose: Name the bucket
    let bucket = percent_decode(path.trim_start_matches('/'));
    // Find the prefix - Purpose: Filter the listing
    let prefix = query.split('&').find_map(|pair| pair.strip_prefix("prefix=")).map(percent_decode).unwrap_or_default();
    // Ask the testbench for its JSON listing - Purpose: Use its real listing
    let (status, body) = http_body(target, &format!("/storage/v1/b/{}/o?prefix={}", percent_encode(&bucket), percent_encode(&prefix)));
    // Parse it - Purpose: Read names and sizes
    let parsed: serde_json::Value = serde_json::from_slice(&body).unwrap_or(serde_json::Value::Null);
    // Build the contents elements - Purpose: Write each object the way the XML list does
    let contents: String = parsed["items"].as_array().cloned().unwrap_or_default().iter().map(|item| format!("<Contents><Key>{}</Key><LastModified>2026-12-23T00:00:00.000Z</LastModified><ETag>\"storage-testbench\"</ETag><Size>{}</Size></Contents>", item["name"].as_str().unwrap_or(""), item["size"].as_str().unwrap_or("0"))).collect();
    // Build the whole document - Purpose: Complete the answer
    let document = format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?><ListBucketResult><Name>{}</Name><Prefix>{}</Prefix><IsTruncated>false</IsTruncated>{}</ListBucketResult>", bucket, prefix, contents);
    // Return the full http answer to the calling function - Purpose: Give the adapter what it asked for
    Some(format!("HTTP/1.1 {} OK\r\nContent-Type: application/xml\r\nContent-Length: {}\r\nConnection: keep-alive\r\n\r\n{}", if status == 200 { 200 } else { 404 }, document.len(), document).into_bytes())
}

// Define a function called adapter_endpoint taking a platform - Purpose: Give the address the adapter and the program should be pointed at, which for storage-testbench is a small relay that adds the ETag and Last-Modified headers the testbench omits
pub fn adapter_endpoint(platform: Platform) -> &'static str {
    // Conditional block: If this is not the testbench, then perform the following actions - Purpose: Every other emulator is used directly
    if platform != Platform::GoogleTestbench {
        // Return the emulator address to the calling function - Purpose: Use it as it is
        return platform_endpoint(platform);
    }
    // Create the one-time holder - Purpose: Start the relay once and keep it for the whole test run
    static RELAY: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    // Start the relay once - Purpose: Share it between all checks
    RELAY.get_or_init(|| start_counting_relay(testbench_host(), true).0).as_str()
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

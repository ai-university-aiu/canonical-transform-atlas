<h1 align="center">Canonical Transform Atlas</h1>

<p align="center">Founder: D. R. Dison (https://www.linkedin.com/in/d-r-dison)</p>

<p align="center">
  <img src="https://img.shields.io/badge/license-Apache--2.0-blue?style=for-the-badge" alt="license Apache--2.0">
  <img src="https://img.shields.io/badge/language-Rust-orange?style=for-the-badge" alt="language Rust">
  <img src="https://img.shields.io/badge/status-0.1.0%20built%20(local%20path%3B%20cloud%20tested%20on%20emulators%20only)-yellow?style=for-the-badge" alt="status 0.1.0 built, local path tested, cloud adapters untested against a real cloud">
  <img src="https://img.shields.io/badge/version-0.1.0-blue?style=for-the-badge" alt="version 0.1.0">
</p>

<p align="center"><strong>A searchable, version-controlled catalog of approved preprocessing patterns, with owners, known failure modes, and a list of pipelines on unapproved patterns.</strong></p>

---

## What is Canonical Transform Atlas?

> Canonical Transform Atlas is a searchable, version-controlled catalog of approved preprocessing patterns that tells every team which pattern to use, who owns it, how it usually goes wrong, and which pipelines still point at a pattern that is no longer approved.

## Status: version 0.1.0, built and tested for the local path, with optional cloud adapters that are untested against a real cloud

Version 0.1.0 is **built, tested, and runs** on the open source software path (an ordinary computer with no cloud account). Everything in this section was actually run.

| What | Result |
|---|---|
| Commands built | `search`, `match`, `show`, `checklist`, `validate_references`, `validate_atlas`, `verify_implementations`, `ownership_map`, `build_site`, `compile_atlas`, `schemas` |
| Tests | Default build: 95 passed, 0 failed. With `--all-features`: 108 passed (4 of them are emulator tests that skip unless EMULATOR_TESTS=1), 0 failed (London style with fakes, Chicago style, property, real Git, and whole-program tests) |
| Conformance suite | 54 command cases with byte-exact golden outputs in `tests/conformance` |
| Output formats | JSON (default), text, Markdown, HTML, DOT, SARIF; 13 published JSON schemas in `schemas` |
| Code rules | English Readable Code checker: 0 violations; clippy: no warnings (default and `--all-features`) |
| Platform tested | Linux on one machine only |
| Cloud adapters | Built behind the feature flags `google_cloud`, `amazon_web_services`, and `microsoft_azure`; tested against a simulated in-memory store and against three free open source emulators; **real-cloud tests NOT RUN** |

### Cloud storage adapters (optional, untested against a real cloud)

| Cloud | Address form | Feature flag | Status |
|---|---|---|---|
| Google Cloud Storage | `gs://bucket/path` | `google_cloud` | adapter BUILT, tested against fake-gcs-server 1.56.1 (7 of 7 checks; the adapter's own write is **not testable** there), real-cloud tests NOT RUN (untested) |
| Amazon Simple Storage Service | `s3://bucket/path` | `amazon_web_services` | adapter BUILT, tested against Moto 5.2.7 (7 of 7 checks), real-cloud tests NOT RUN (untested) |
| Azure Blob Storage | `abfss://container@account.dfs.core.windows.net/path` | `microsoft_azure` | adapter BUILT, tested against Azurite 3.38.0 (7 of 7 checks, blob endpoint only, not the dfs endpoint), real-cloud tests NOT RUN (untested) |

No cloud may be called supported or tested. The default build has no new dependency and behaves exactly as before: the three address forms are recognized and stop with a storage error and exit code 3 (`cloud_adapter_not_built`). With a flag on, the matching address form is served through the same storage trait, using the platform's standard credential search (environment variables or an attached service identity) done by the open source `object_store` crate, so the core never sees a credential and no secret is printed. Addresses with empty or dotted path segments, backslashes, query marks, or number signs are refused before any request, an object over the 64 MiB size limit is refused after a size request and before download, and every cloud failure gives exit code 3.

```bash
# build with one cloud, or with all three (the release program grows from about 1.7 MB to about 9.8 MB)
cargo build --release --features google_cloud
cargo build --release --all-features
cargo test --all-features

# a cloud location (this contacts the cloud with whatever credentials your environment holds)
./target/release/canonical_transform_atlas search --atlas_location gs://my-bucket/atlas --modality tabular
./target/release/canonical_transform_atlas validate_atlas --atlas_location s3://my-bucket/atlas
./target/release/canonical_transform_atlas validate_atlas --atlas_location abfss://files@myaccount.dfs.core.windows.net/atlas
```

The conformance case `cloud_location_not_built` expects a refusal, so it is skipped when a cloud feature is on; the rest of the suite is unchanged.

### Testing the adapters against free open source emulators

The tests in `tests/emulator_storage.rs` run the real adapters and the real program against storage emulators on your own computer. They skip with a printed note unless `EMULATOR_TESTS=1`, so a plain `cargo test` stays offline.

| Platform | Emulator (version tested) | Licence (read from its LICENSE file) | Where to get it | Default local address |
|---|---|---|---|---|
| Amazon Simple Storage Service | Moto 5.2.7 | Apache-2.0 | https://github.com/getmoto/moto (`pip install "moto[server]"`, then `moto_server -p 5001`) | `127.0.0.1:5001` |
| Google Cloud Storage | fake-gcs-server 1.56.1 | BSD 2-Clause | https://github.com/fsouza/fake-gcs-server | `127.0.0.1:4443` (plain http) |
| Google Cloud Storage (write path) | storage-testbench, commit 34353fb of 2026-11-30 | Apache-2.0 | https://github.com/googleapis/storage-testbench (see below) | `127.0.0.1:9000` (set `GOOGLE_TESTBENCH_HOST` to change) |
| Azure Blob Storage | Azurite 3.38.0 | MIT | https://github.com/Azure/Azurite (`npm install azurite`, then `azurite-blob`) | `127.0.0.1:10000` |

```bash
# with the three emulators already running on those ports
EMULATOR_TESTS=1 cargo test --all-features --test emulator_storage -- --nocapture
```

Each platform runs seven checks: byte round trip, write, exists, sorted listing, missing object (exit code 3), oversized object refused without download, and the real program matching local results. Containers are named `canonical_transform_atlas_emulator_<process number>` and deleted afterwards. The adapters are pointed at the emulators only through each platform's standard variables: `AWS_ENDPOINT`, `AWS_ALLOW_HTTP`, dummy `AWS_ACCESS_KEY_ID` and `AWS_SECRET_ACCESS_KEY`, and `AWS_REGION` for Amazon; `AZURE_STORAGE_USE_EMULATOR=true` and `AZURITE_BLOB_STORAGE_URL` for Azure (its public development account `devstoreaccount1`); and `STORAGE_EMULATOR_HOST` for Google, which the Google adapter now honours (a defect the emulator tests found and fixed).

**Safety note for `STORAGE_EMULATOR_HOST`:** this setting is for local test emulators only. When it is set, the Google adapter skips the real credential search, sends an empty credential and allows plain http to whatever address it names. Never set it in production, in a shared environment, or with real data, and point it only at a local address such as `127.0.0.1`. When it is absent or blank, nothing changes.

Limits, stated plainly: an emulator is an imitation and not the real service. fake-gcs-server does not implement the upload request the Google adapter sends, so the Google adapter's write is tested against the second Google emulator, storage-testbench, described next. Azurite offers the blob endpoint only, so the dfs endpoint that real `abfss://` addresses name is untested. Real credentials, permissions, latency, and throttling are untested everywhere.

#### The Google write path against storage-testbench

Google's own `storage-testbench` accepts the plain object upload that the Google adapter sends. Its test, `google_cloud_write_against_storage_testbench`, runs the seven checks plus `output_write`, which compares what the tool writes with `--output_location`, `--bundle_location`, and `--site_location` to a Google location against what it writes to a local file. It skips with a printed note unless `EMULATOR_TESTS=1`, and also skips if nothing answers at `GOOGLE_TESTBENCH_HOST` (default `127.0.0.1:9000`).

```bash
# get and start the testbench (needs Python 3 and git; it listens on this computer only)
git clone https://github.com/googleapis/storage-testbench
cd storage-testbench
python3 -m venv venv
./venv/bin/pip install -e .
# the run script looks for gunicorn by name, so put the virtual environment's bin folder on PATH
PATH="$PWD/venv/bin:$PATH" python testbench_run.py 127.0.0.1 9000 10
# then, in the repository
EMULATOR_TESTS=1 cargo test --all-features --test emulator_storage -- --nocapture
```

Limits of this emulator, stated plainly: it sends no `ETag` header on uploads and no `Last-Modified` header on object answers (real Google sends both, and the object_store crate requires them), its plain list request returns 404, its plain delete returns 405, and its resumable upload returns 501. The test therefore records each limit with a direct request and then runs through a small relay in `tests/emulator_support/mod.rs` that adds only those two headers and answers the one list request from the testbench's own JSON listing, so the adapter's handling of a real `ETag`, `Last-Modified`, and list answer, and of large multipart uploads, remains untested. No defect was found in the adapter. Real Google is NOT RUN.

### Not built in 0.1.0

- **Real-cloud tests.** No cloud account was used, so no run against a real Google Cloud Storage bucket, Amazon Simple Storage Service bucket, or Azure Blob Storage container exists.
- **The `serve` command and the read-only REST interface.**
- **Thin libraries** for Python, Java, JavaScript or TypeScript, Go, and C Sharp.
- **Continuous integration examples** for GitHub Actions, Google Cloud Build, AWS CodeBuild, and Azure Pipelines.
- **Four-platform tests.** The compatibility matrix lists Google Cloud Platform, Amazon Web Services, and Microsoft Azure as adapter built, tested against an emulator only, and untested against the real service; none may be called supported.

## Build and use

```bash
# build (needs Rust and, for verify_implementations, the Git program)
cargo build --release
cargo test

# search the starter atlas, then match a plain-language description
./target/release/canonical_transform_atlas search --atlas_location starter_atlas --modality tabular --problem missing_values
./target/release/canonical_transform_atlas match --atlas_location starter_atlas --description_text "we fill empty age values with the column average computed over whatever data is being served"

# a review checklist, and a check of a project manifest (exit code 1 means findings)
./target/release/canonical_transform_atlas checklist --atlas_location starter_atlas --modalities tabular,text --output_format markdown
./target/release/canonical_transform_atlas validate_references --atlas_location starter_atlas --manifest_location tests/conformance/manifests/bad.yaml --as_of_date 2026-12-23

# the atlas itself, ownership, a bundle, a static site, and the schemas
./target/release/canonical_transform_atlas validate_atlas --atlas_location starter_atlas
./target/release/canonical_transform_atlas ownership_map --atlas_location starter_atlas --output_format dot
./target/release/canonical_transform_atlas compile_atlas --atlas_location starter_atlas --bundle_location /tmp/atlas_bundle.json
./target/release/canonical_transform_atlas build_site --atlas_location starter_atlas --site_location /tmp/atlas_site
./target/release/canonical_transform_atlas schemas
```

Exit codes: `0` success, `1` a finding or failed gate, `2` a usage, configuration, or schema error, `3` an unreadable location or repository, `4` an internal error. Add `--output_format sarif` to `validate_references`, `validate_atlas`, or `verify_implementations` for code-review systems. Commands never write inside the atlas location. The starter atlas entries point at an example repository that does not exist, so use them for demonstrations only.

### Changelog

- **Bundle size limit (2026-12-24)** - a single-file atlas bundle over 16,777,216 bytes (16 MiB) is now refused with a schema error (exit code 2) naming the size, the limit, and the location, before parsing and, for a cloud location, before download, and `compile_atlas` will not write one; 11 new tests (95 in the default build, 108 with every feature), the 54 conformance outputs unchanged.
- **Repeated JSON keys refused, including the atlas bundle (2026-12-24)** - a JSON object that repeats a key, in a single-file atlas bundle or in any JSON file the tool reads, is now refused with a schema error (exit code 2) naming the key, line, and column; 14 new tests (84 in the default build, 95 with every feature) and one new conformance case, with the 53 earlier outputs unchanged.
- **Repeated YAML keys refused (2026-12-24)** - a YAML or JSON file in which one mapping repeats a key is now refused with a schema error (exit code 2) that names the key, at every nesting level; 15 new tests (70 in the default build, 81 with every feature) and one new conformance case, with the 52 earlier outputs unchanged.
- **Feature rename and YAML library switch (2026-12-24)** - the shared base feature that `google_cloud`, `amazon_web_services`, and `microsoft_azure` switch on is now named `cloud_storage` (it was `cloud_runtime`), and the YAML library is now `serde_yaml_ng` 0.10.0 instead of the unmaintained `serde_yaml` 0.9. The 79 conformance files are byte-identical before and after, and 8 new tests prove the safe-parsing limits still hold (55 tests in the default build, 66 with every feature). The emulator tests were not re-run for this change.
- **Google write tests (2026-12-24)** - the Google adapter's real write now runs against Google's own storage-testbench (1 new test, 58 in all with every feature; 47 in the default build; 8 of 8 checks, with the limits listed above, run through a test relay); no defect found, no source change; real Google NOT RUN.
- **Emulator tests (2026-12-23)** - the three cloud adapters now run against Moto, fake-gcs-server, and Azurite (3 new tests, 57 in all at that time with every feature; 47 in the default build); one defect fixed (the Google adapter now honours `STORAGE_EMULATOR_HOST`); the Google adapter's own write and the Azure dfs endpoint remain untested; real-cloud tests NOT RUN.
- **0.1.0 plus cloud storage adapters (2026-12-23)** - optional `google_cloud`, `amazon_web_services`, and `microsoft_azure` features serve `gs://`, `s3://`, and `abfss://` locations through the existing storage trait; 7 new tests with a cloud feature plus 4 address-parsing tests in every build; the crate version stays 0.1.0 because raising it would change SARIF conformance output bytes; untested against a real cloud.
- **0.1.0 (2026-12-23)** - first build: eleven working commands, the starter atlas of 20 entries, 13 JSON schemas, local-folder and bundle atlas loading, waivers, and verification of canonical code references against Git.

## The documents

| Document | What it holds |
|---|---|
| [Definition](docs/1_Definition_v1.txt) | what the tool is, what it is not, and why it exists (the vision) |
| [Specification](docs/2_Specification_v4.txt) | the full product requirements |
| [Pseudocode](docs/3_Pseudocode_v4.txt) | every algorithm, written in English Readable Code |
| [Architecture](docs/4_Architecture_v5.txt) | the Rust design and the platform adapters |
| [Refinement](docs/5_Refinement_v9.txt) | what was measured and decided, risks, and gate checklist |
| [Completion](docs/6_Completion_v9.txt) | the honest status report, with what is not built |
| [Demonstration](docs/7_Demonstration_v7.txt) | the scenarios that were really run, and those not run |
| [Announcing paper](paper/canonical_transform_atlas_paper_v8.txt) | the scientific paper that announces version 0.1.0 with its optional cloud storage adapters and their emulator tests, with measurements and limits |

## How it is built

- **Portable.** Runs on open source software with no cloud account, and on Google Cloud Platform, Amazon Web Services, and Microsoft Azure, with the open source path first.
- **Reachable from any language.** One Rust core, a JSON command-line interface, JSON schemas, a REST interface, and thin official libraries for Python, Java, JavaScript or TypeScript, Go, and C Sharp.
- **Independent.** This tool stands alone, with no shared library between it and the other five tools of the family.
- **Readable.** Names are whole English words, and code carries English Readable Code comments with a Purpose clause on every function, block, and line.

## The rules this repository follows

Read [CONSTITUTION.md](CONSTITUTION.md) for the full text: The Portability Commandment, The Language Reach Commandment, The English Readable Code Commandment, The Documentation-First Commandment, The Names-Not-Numbers Commandment, The Scientific Paper Commandment, The Whole-Word Commandment, and the Ratified Decisions.

## License

Apache-2.0. See [LICENSE](LICENSE).

---

<p align="center">Part of the <strong>AIU</strong> (Artificial Intelligence University) family of open standards and tools.</p>

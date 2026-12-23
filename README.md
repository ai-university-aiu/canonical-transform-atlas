<h1 align="center">Canonical Transform Atlas</h1>

<p align="center">Founder: D. R. Dison (https://www.linkedin.com/in/d-r-dison)</p>

<p align="center">
  <img src="https://img.shields.io/badge/license-Apache--2.0-blue?style=for-the-badge" alt="license Apache--2.0">
  <img src="https://img.shields.io/badge/language-Rust-orange?style=for-the-badge" alt="language Rust">
  <img src="https://img.shields.io/badge/status-0.1.0%20built%20(local%20path%3B%20cloud%20untested)-yellow?style=for-the-badge" alt="status 0.1.0 built, local path tested, cloud adapters untested against a real cloud">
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
| Tests | Default build: 47 passed, 0 failed. With `--all-features`: 54 passed, 0 failed (London style with fakes, Chicago style, property, real Git, and whole-program tests) |
| Conformance suite | 52 command cases with byte-exact golden outputs in `tests/conformance` |
| Output formats | JSON (default), text, Markdown, HTML, DOT, SARIF; 13 published JSON schemas in `schemas` |
| Code rules | English Readable Code checker: 0 violations; clippy: no warnings (default and `--all-features`) |
| Platform tested | Linux on one machine only |
| Cloud adapters | Built behind the feature flags `google_cloud`, `amazon_web_services`, and `microsoft_azure`; translation tested against a simulated in-memory store only; **real-cloud tests NOT RUN** |

### Cloud storage adapters (optional, untested against a real cloud)

| Cloud | Address form | Feature flag | Status |
|---|---|---|---|
| Google Cloud Storage | `gs://bucket/path` | `google_cloud` | adapter BUILT, translation tested against a simulated store only, real-cloud tests NOT RUN (untested) |
| Amazon Simple Storage Service | `s3://bucket/path` | `amazon_web_services` | adapter BUILT, translation tested against a simulated store only, real-cloud tests NOT RUN (untested) |
| Azure Blob Storage | `abfss://container@account.dfs.core.windows.net/path` | `microsoft_azure` | adapter BUILT, translation tested against a simulated store only, real-cloud tests NOT RUN (untested) |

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

### Not built in 0.1.0

- **Real-cloud tests.** No cloud account was used, so no run against a real Google Cloud Storage bucket, Amazon Simple Storage Service bucket, or Azure Blob Storage container exists.
- **The `serve` command and the read-only REST interface.**
- **Thin libraries** for Python, Java, JavaScript or TypeScript, Go, and C Sharp.
- **Continuous integration examples** for GitHub Actions, Google Cloud Build, AWS CodeBuild, and Azure Pipelines.
- **Four-platform tests.** The compatibility matrix lists Google Cloud Platform, Amazon Web Services, and Microsoft Azure as adapter built, simulated tests only, and untested; none may be called supported.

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

- **0.1.0 plus cloud storage adapters (2026-12-23)** - optional `google_cloud`, `amazon_web_services`, and `microsoft_azure` features serve `gs://`, `s3://`, and `abfss://` locations through the existing storage trait; 7 new tests with a cloud feature plus 4 address-parsing tests in every build; the crate version stays 0.1.0 because raising it would change SARIF conformance output bytes; untested against a real cloud.
- **0.1.0 (2026-12-23)** - first build: eleven working commands, the starter atlas of 20 entries, 13 JSON schemas, local-folder and bundle atlas loading, waivers, and verification of canonical code references against Git.

## The documents

| Document | What it holds |
|---|---|
| [Definition](docs/1_Definition_v1.txt) | what the tool is, what it is not, and why it exists (the vision) |
| [Specification](docs/2_Specification_v1.txt) | the full product requirements |
| [Pseudocode](docs/3_Pseudocode_v2.txt) | every algorithm, written in English Readable Code |
| [Architecture](docs/4_Architecture_v1.txt) | the Rust design and the platform adapters |
| [Refinement](docs/5_Refinement_v3.txt) | what was measured and decided, risks, and gate checklist |
| [Completion](docs/6_Completion_v3.txt) | the honest status report, with what is not built |
| [Demonstration](docs/7_Demonstration_v3.txt) | the scenarios that were really run, and those not run |
| [Announcing paper](paper/canonical_transform_atlas_paper_v2.txt) | the scientific paper that announces version 0.1.0 with its optional cloud storage adapters, with measurements and limits |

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

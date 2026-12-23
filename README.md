<h1 align="center">Canonical Transform Atlas</h1>

<p align="center">Founder: D. R. Dison (https://www.linkedin.com/in/d-r-dison)</p>

<p align="center">
  <img src="https://img.shields.io/badge/license-Apache--2.0-blue?style=for-the-badge" alt="license Apache--2.0">
  <img src="https://img.shields.io/badge/language-Rust-orange?style=for-the-badge" alt="language Rust">
  <img src="https://img.shields.io/badge/status-0.1.0%20built%20(local%20path)-green?style=for-the-badge" alt="status 0.1.0 built, local path">
  <img src="https://img.shields.io/badge/version-0.1.0-blue?style=for-the-badge" alt="version 0.1.0">
</p>

<p align="center"><strong>A searchable, version-controlled catalog of approved preprocessing patterns, with owners, known failure modes, and a list of pipelines on unapproved patterns.</strong></p>

---

## What is Canonical Transform Atlas?

> Canonical Transform Atlas is a searchable, version-controlled catalog of approved preprocessing patterns that tells every team which pattern to use, who owns it, how it usually goes wrong, and which pipelines still point at a pattern that is no longer approved.

## Status: version 0.1.0, built for the local path

Version 0.1.0 is **built, tested, and runs** on the open source software path (an ordinary computer with no cloud account). Everything in this section was actually run.

| What | Result |
|---|---|
| Commands built | `search`, `match`, `show`, `checklist`, `validate_references`, `validate_atlas`, `verify_implementations`, `ownership_map`, `build_site`, `compile_atlas`, `schemas` |
| Tests | 43 passed, 0 failed (12 London style with fakes, 31 Chicago style, property, real Git, and whole-program tests) |
| Conformance suite | 52 command cases with byte-exact golden outputs in `tests/conformance` |
| Output formats | JSON (default), text, Markdown, HTML, DOT, SARIF; 13 published JSON schemas in `schemas` |
| Code rules | English Readable Code checker: 0 violations; clippy: no warnings |
| Platform tested | Linux on one machine only |

### Not built in 0.1.0

- **Cloud storage adapters** for `gs://`, `s3://`, and `abfss://` addresses. They are recognized and stop with a clear storage error and exit code 3.
- **The `serve` command and the read-only REST interface.**
- **Thin libraries** for Python, Java, JavaScript or TypeScript, Go, and C Sharp.
- **Continuous integration examples** for GitHub Actions, Google Cloud Build, AWS CodeBuild, and Azure Pipelines.
- **Four-platform tests.** The compatibility matrix lists Google Cloud Platform, Amazon Web Services, and Microsoft Azure as untested and none may be called supported.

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

- **0.1.0 (2026-12-23)** - first build: eleven working commands, the starter atlas of 20 entries, 13 JSON schemas, local-folder and bundle atlas loading, waivers, and verification of canonical code references against Git.

## The documents

| Document | What it holds |
|---|---|
| [Definition](docs/1_Definition_v1.txt) | what the tool is, what it is not, and why it exists (the vision) |
| [Specification](docs/2_Specification_v1.txt) | the full product requirements |
| [Pseudocode](docs/3_Pseudocode_v1.txt) | every algorithm, written in English Readable Code |
| [Architecture](docs/4_Architecture_v1.txt) | the Rust design and the platform adapters |
| [Refinement](docs/5_Refinement_v2.txt) | what was measured and decided, risks, and gate checklist |
| [Completion](docs/6_Completion_v2.txt) | the honest status report, with what is not built |
| [Demonstration](docs/7_Demonstration_v2.txt) | the scenarios that were really run, and those not run |
| [Announcing paper](paper/canonical_transform_atlas_paper_v1.txt) | the scientific paper that announces version 0.1.0, with measurements and limits |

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

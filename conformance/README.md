# Conformance

PHP is the oracle. The pinned PHP project in `php/` runs every case in `cases/` through
ssddanbrown/htmldiff and writes the results to `fixtures/`. The Rust tests compare the package's
output with those fixtures.

```text
conformance/
├── cases/       inputs, one case per call or scenario, each with a stable id
├── php/         the Composer project that pins ssddanbrown/htmldiff v2.0.0
├── fixtures/    PHP's output, generated and committed, with provenance
└── generate.sh  the regeneration command named in parity.toml
```

Regenerate in the pinned image (`[environment] image` in `parity.toml`), then compare:

```sh
scripts/kit parity regenerate
scripts/kit parity check     # fails if the committed fixtures differ from what PHP generates
```

Never edit a fixture by hand. The php-parity skill describes cases, diffs and differences from PHP.

The heavy attribute fixture stores a SHA-256 digest of the PHP result instead of repeating a large
attribute in JSON. The UTF-8 block, zero-width, and Unicode version divergences record both the PHP result
and the documented Rust result. The test verifies both rather than silently skipping those fixtures.

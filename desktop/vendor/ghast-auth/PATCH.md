# Temporary ghast-auth dependency patch

The desktop manifest overrides ghast-auth 0.9.4 with its upstream source, distributed under the original [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE) terms. DisIsCraft's noncommercial license does not apply to this directory.

The starting archive is [ghast-auth 0.9.4 on crates.io](https://crates.io/api/v1/crates/ghast-auth/0.9.4/download). Its SHA256 is `8167766dbc33855e8d435ca658739db52ffac96a46a96ea27d33a257c5c30340`, as recorded in desktop/Cargo.lock before the patch. Only src, the normalized manifest, README and the two license files were imported. The examples and integration-test targets are omitted. Publishing this local copy is disabled.

## Changes

- Cargo.toml selects the maintained RSA library version required by [RUSTSEC-2023-0071](https://rustsec.org/advisories/RUSTSEC-2023-0071.html), the existing protocol padding support, SHA-256 OID support and the operating system random source for the new API.
- src/crypto.rs uses the library's rand_core traits and getrandom's system RNG. Other modules keep the RNG versions required by their own dependencies.
- src/chat.rs uses the library's SHA-256 signature scheme constructor. No signing keys or live accounts are needed by DisIsCraft.
- DisIsCraft still creates offline profiles only. No changes to packet IDs or game protocol selection.

## Removal

When upstream accepts the patched RSA dependency, remove the desktop manifest override, update the locked dependency and rerun the Windows tests, audit and license inventory. Remove the vendored files only after verifying that Cargo uses the new upstream release.

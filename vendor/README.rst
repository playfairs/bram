Bundled release crates
======================

These directories are intentional snapshots of the public AIR and ATR
2.1.0 crate sources and ATR's atom-std 2.1.0 crate. Each retains its
Apache-2.0 license and package metadata. The standard crate's dependency
path points to the bundled ATR crate. The snapshots allow Cargo, Nox and
Nix to build Bram from a single checkout.

Update the snapshots together with the exact dependency versions in
Cargo.toml. See ``docs/releases.rst`` for verification steps.

Release dependencies
====================

Bram builds against the explicitly bundled release snapshots under
``vendor``. Each directory contains only the required crate source,
manifest, license and standard Atom declarations. These are intentional
source distributions, not working copies of the AIR or ATR repositories.
Cargo pins each dependency to exactly 2.1.0. The standard library uses
the same bundled ATR crate. The Nix package builds from these sources
without sibling paths.

The build script creates target-specific static runtime archives from
the bundled sources for native linking. The host C linker is required
when building an Atom executable.

To update a dependency, first verify the independent upstream crate and
its license. Replace the corresponding snapshot from the matching release,
update the directory and manifest versions, and keep the standard crate's
ATR path aligned. Update the build script and Cargo.lock, then run the
full tests and a standalone Nix build. Check the AIR compatibility and ATR-ABI contracts
before changing the pinned versions.

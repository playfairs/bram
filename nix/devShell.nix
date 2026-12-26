{ pkgs, nox }:
pkgs.mkShell {
  packages = [
    pkgs.rustc
    pkgs.cargo
    pkgs.rustfmt
    pkgs.clippy
    pkgs.stdenv.cc
    pkgs.git
    nox
  ];
}

{ pkgs, package }:
package.overrideAttrs (old: {
  nativeBuildInputs = (old.nativeBuildInputs or [ ]) ++ [ pkgs.pkg-config ];
  buildInputs = (old.buildInputs or [ ]) ++ [
    pkgs.zstd.dev
    pkgs.zstd
  ];
})

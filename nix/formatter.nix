{ pkgs }:
pkgs.writeShellApplication {
  name = "atom-format";
  runtimeInputs = [
    pkgs.rustfmt
    pkgs.nixfmt
  ];
  text = ''
    cargo fmt
    find . -name '*.nix' -not -path './target/*' -print0 | xargs -0 -r nixfmt
  '';
}

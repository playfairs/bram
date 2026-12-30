{
  pkgs,
  src,
  nox,
}:
pkgs.rustPlatform.buildRustPackage {
  pname = "bram";
  version = builtins.replaceStrings [ "\n" ] [ "" ] (builtins.readFile ../VERSION);
  inherit src;
  cargoLock.lockFile = ../Cargo.lock;
  nativeBuildInputs = [
    nox
    pkgs.makeWrapper
  ];
  buildPhase = ''
    runHook preBuild
    nox setup build --release
    nox build --release
    runHook postBuild
  '';
  checkPhase = ''
    runHook preCheck
    nox test
    runHook postCheck
  '';
  installPhase = ''
    runHook preInstall
    mkdir -p "$out/bin"
    cp build/release/bram/bram "$out/bin/bram"
    cp build/release/bram/atom "$out/bin/atom"
    wrapProgram "$out/bin/bram" --prefix PATH : ${pkgs.lib.makeBinPath [ pkgs.stdenv.cc ]}
    wrapProgram "$out/bin/atom" --prefix PATH : ${pkgs.lib.makeBinPath [ pkgs.stdenv.cc ]}
    mkdir -p "$out/share/zsh/site-functions" "$out/share/bash-completion/completions" "$out/share/fish/vendor_completions.d"
    "$out/bin/bram" completions zsh > "$out/share/zsh/site-functions/_bram"
    "$out/bin/bram" completions bash > "$out/share/bash-completion/completions/bram"
    "$out/bin/bram" completions fish > "$out/share/fish/vendor_completions.d/bram.fish"
    runHook postInstall
  '';
  meta.mainProgram = "bram";
}

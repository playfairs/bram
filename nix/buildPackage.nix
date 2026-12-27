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
    wrapProgram "$out/bin/bram" --prefix PATH : ${pkgs.lib.makeBinPath [ pkgs.stdenv.cc ]}
    runHook postInstall
  '';
  meta.mainProgram = "bram";
}

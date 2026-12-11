{
  lib,
  rustPlatform,
}:
let
  manifest = (lib.importTOML ../../../antigrafo/Cargo.toml).package;
in rustPlatform.buildRustPackage (finalAttrs: {
  pname = manifest.version;
  inherit (manifest) version;

  src = with lib.fileset; toSource {
    root = ../../../antigrafo;
    fileset = unions [
      ../../../antigrafo/src
      ../../../antigrafo/Cargo.lock
      ../../../antigrafo/Cargo.toml
    ];
  };

  cargoLock.lockFile = ../../../antigrafo/Cargo.lock;

  meta = with lib; {
    description = "Extremely efficient duplicate file checker";
    homepage = "https://github.com/Frontear/antigrafo";

    license = licenses.agpl3Plus;
    maintainers = with maintainers; [ frontear ];
    platforms = platforms.linux;

    mainProgram = "antigrafo";
  };
})
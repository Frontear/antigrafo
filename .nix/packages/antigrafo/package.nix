{
  lib,
  rustPlatform,
}:
let
  srcRoot = ../../../antigrafo;
  manifest = (lib.importTOML (srcRoot + /Cargo.toml)).package;
in rustPlatform.buildRustPackage {
  pname = manifest.name;
  inherit (manifest) version;

  src = with lib.fileset; toSource {
    root = srcRoot;
    fileset = unions [
      (srcRoot + /src)
      (srcRoot + /Cargo.lock)
      (srcRoot + /Cargo.toml)
    ];
  };

  cargoLock.lockFile = srcRoot + /Cargo.lock;

  meta = with lib; {
    description = "Extremely efficient duplicate file checker";
    homepage = "https://github.com/Frontear/antigrafo";

    license = licenses.agpl3Plus;
    maintainers = with maintainers; [ frontear ];
    platforms = platforms.linux ++ platforms.windows;

    mainProgram = "antigrafo";
  };
}
{
  mkShell,
  inputsFrom,

  clippy,
}:
mkShell {
  inherit inputsFrom;

  packages = [
    clippy
  ];
}
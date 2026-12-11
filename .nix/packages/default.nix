{
  ...
}:
{
  perSystem = { pkgs, ... }: {
    packages.default = pkgs.callPackage ./antigrafo/package.nix {};
  };
}
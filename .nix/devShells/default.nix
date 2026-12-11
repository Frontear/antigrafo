{
  ...
}:
{
  perSystem = { self', pkgs, ... }: {
    devShells.default = pkgs.callPackage ./default/shell.nix {
      antigrafo = self'.packages.default;
    };
  };
}
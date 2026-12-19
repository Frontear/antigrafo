{
  ...
}:
{
  perSystem = { self', pkgs, ... }: {
    packages = {
      default = self'.packages.antigrafo;

      antigrafo = pkgs.callPackage ./antigrafo/package.nix {};
    };
  };
}
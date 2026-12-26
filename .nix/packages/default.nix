{
  ...
}:
{
  perSystem = { self', pkgs, ... }: {
    packages = {
      default = self'.packages.antigrafo;

      antigrafo = pkgs.callPackage ./antigrafo/package.nix {};
      antigrafo-x86_64-windows =
        pkgs.pkgsCross.mingw-ucrt-x86_64.callPackage ./antigrafo/package.nix {};
    };
  };
}
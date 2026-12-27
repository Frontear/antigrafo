# Antigrafo

A blazing fast duplicate file checker, written in Rust 🦀.

## Installation

The easiest way to install Antigrafo is via [Nix](https://nixos.org/download/):

```console
$ nix run github:Frontear/antigrafo -- [OPTS]
```

## Usage

```console
# Scans `~/Pictures` to find duplicate files
$ antigrafo ~/Pictures
$ nix run github:Frontear/antigrafo -- ~/Pictures

# Scans `~/Documents` and `~/Pictures` to find duplicate files
$ antigrafo ~/Documents ~/Pictures
$ nix run github:Frontear/antigrafo -- ~/Documents ~/Pictures
```

<!--
## Contributing
-->

## License

[GNU AGPL v3 or later](./LICENSE)
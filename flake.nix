{
  description = "lang-katas";

  inputs = {
    nixpkgs.url = "github:nixOS/nixpkgs";
    utils.url = "github:numtide/flake-utils";
  };

  outputs =
    {
      self,
      nixpkgs,
      utils,
    }:
    utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = nixpkgs.legacyPackages.${system};
      in
      {
        devShells.default = pkgs.mkShell {
          name = "lang-katas";
          nativeBuildInputs = with pkgs; [
            # Meta
            jujutsu

            # Odin
            odin
            ols

            # Zig
            zig

            # Rust
            rustup
            rust-analyzer
            cargo

            # C
            clang
            valgrind
            gnumake
            gdb
            gf
          ];
        };
      }
    );
}

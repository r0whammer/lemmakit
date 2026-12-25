{
  description = "LemmaKit proof environment";
  inputs.aeneas.url = "github:AeneasVerif/aeneas";
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  outputs = { self, nixpkgs, aeneas }:
    let
      system = "x86_64-linux";
      charon = aeneas.inputs.charon;
      pkgs = import nixpkgs { inherit system; overlays = [ (import charon.inputs.rust-overlay) ]; };
      date = pkgs.lib.removePrefix "nightly-" (pkgs.lib.importTOML "${charon}/rust-toolchain").toolchain.channel;
      rust = pkgs.rust-bin.nightly.${date}.minimal.override {
        extensions = [ "clippy" "rustfmt" "llvm-tools" ];
        targets = [ "wasm32-unknown-unknown" ];
      };
      tools = aeneas.packages.${system};
      translator = pkgs.runCommand "aeneas-program" { } ''
        install -D ${tools.aeneas}/bin/aeneas $out/bin/aeneas
      '';
    in {
      devShells.${system}.default = pkgs.mkShell {
        packages = [ rust translator tools.charon pkgs.elan pkgs.git pkgs.python3 ];
        AENEAS_REV = aeneas.rev;
      };
    };
}

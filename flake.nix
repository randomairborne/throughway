{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs =
    {
      self,
      nixpkgs,
      flake-utils,
      ...
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = import nixpkgs { inherit system; };
        pkgDesc = (pkgs.lib.importTOML ./server/Cargo.toml).package;
        botPkg = pkgs.rustPlatform.buildRustPackage {
          pname = pkgDesc.name;
          version = pkgDesc.version;
          meta.mainProgram = pkgDesc.name;

          src = pkgs.lib.sources.cleanSource ./.;
          cargoLock.lockFile = ./Cargo.lock;

          env = {
            RUSTC_BOOTSTRAP = "1";
          };

          buildInputs = with pkgs; [
            aws-lc
            zstd
            rust-jemalloc-sys
            sqlite
          ];
          nativeBuildInputs = with pkgs; [
            pkg-config
          ];

          hardeningDisable = [ "fortify" ];
          checkPhase = ''
            cargo test -p tts_commands
          '';
        };
      in
      {
        nixpkgs = pkgs;

        packages.default = botPkg;
        devShell = pkgs.mkShell {
          inputsFrom = [ botPkg ];
          buildInputs = (
            with pkgs;
            [
              rust-analyzer
              rustfmt
              clippy
              (rustfmt.override { asNightly = true; })
              nodejs_26
            ]
          );

          RUST_SRC_PATH = pkgs.rustPlatform.rustLibSrc;
        };
        dockerImage = nixpkgs.dockerTools.buildLayeredImage {
          name = botPkg.name;
          tag = "latest-${nixpkgs.stdenv.system}";

          contents = with pkgs; [ dockerTools.caCertificates ];

          config.Cmd = [ (nixpkgs.lib.getExe botPkg) ];
        };
      }
    );
}

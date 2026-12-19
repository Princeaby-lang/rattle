{
  description = "Rattle compiler and development environment";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    { nixpkgs, rust-overlay, ... }:
    let
      # Rattle's bootstrap and generated executables require x86-64 Linux.
      system = "x86_64-linux";
      pkgs = import nixpkgs {
        inherit system;
        overlays = [ rust-overlay.overlays.default ];
      };
      inherit (pkgs) lib;
      rust = (pkgs.rust-bin.fromRustupToolchainFile ./antt/rust-toolchain.toml).override {
        targets = [ "x86_64-unknown-linux-musl" ];
      };
      rustDev = rust.override {
        extensions = [
          "clippy"
          "rustfmt"
          "rust-src"
          "rust-analyzer"
        ];
      };
      # The bootstrap's rustc wrapper invokes this linker by name.
      rustLinkerPath = "${rust}/lib/rustlib/x86_64-unknown-linux-gnu/bin";
      cargoDeps = pkgs.rustPlatform.importCargoLock {
        lockFile = ./antt/Cargo.lock;
      };
      # Bazel's launcher enforces the workspace's exact version.
      bazelVersion = lib.trim (builtins.readFile ./rattle/.bazelversion);
      bazel = (pkgs.bazel_9.override { version = bazelVersion; }).overrideAttrs (_: {
        src = pkgs.fetchzip {
          url = "https://github.com/bazelbuild/bazel/releases/download/${bazelVersion}/bazel-${bazelVersion}-dist.zip";
          hash = "sha256-3+QcyQDRn7yG3Ug2uSHTMX3CKn1HgIK2EZf4mmNvGzo=";
          stripRoot = false;
        };
      });
      buildTools = with pkgs; [
        rust
        bash
        coreutils
        diffutils
        findutils
        gawk
        gnugrep
        gnused
      ];
      source = lib.fileset.toSource {
        root = ./.;
        # Keep the sibling layout and symlinks, excluding local build artifacts.
        fileset = lib.fileset.intersection (lib.fileset.gitTracked ./.) (
          lib.fileset.unions [
            ./antt
            ./rattle
            ./x86-model
            ./LICENSE
            ./NOTICE
          ]
        );
      };
      notices = pkgs.runCommand "rattle-notices" { nativeBuildInputs = [ pkgs.findutils ]; } ''
        set -o pipefail
        copy_notices() (
          cd "$1"
          destination=$2
          shift 2
          mkdir -p "$destination"
          find "$@" . -regextype posix-extended -type f \
            -regex '.*/((UN)?LICEN[CS]E|NOTICE|COPY|AUTHORS)[^/]*' \
            -print0 | while IFS= read -r -d "" file; do
              install -Dm644 "$file" "$destination/$file"
            done
        )
        copy_notices ${source} "$out"
        copy_notices ${cargoDeps} "$out/crates" -L
        rustLibrary=${rustDev}/lib/rustlib/src/rust/library
        copy_notices "$rustLibrary/vendor" "$out/toolchain/vendor" -L
        copy_notices "$rustLibrary/compiler-builtins" "$out/toolchain/compiler-builtins" -L
        cp -rL ${rust}/share/doc/rust/{COPYRIGHT-library.html,licenses} "$out/toolchain/"
        cat > "$out/README" <<'EOF'
        Notices for Rattle and its statically linked dependencies. Repository licenses and notices retain their original paths. Cargo dependency licenses are in crates/. Rust standard library and runtime licenses are in toolchain/.
        EOF
      '';
      rattle = pkgs.stdenv.mkDerivation {
        pname = "rattle";
        version = "0-unstable";
        src = source;

        nativeBuildInputs = buildTools;
        strictDeps = true;
        dontConfigure = true;
        # The compiler is a self-contained executable produced by its own linker.
        dontStrip = true;
        dontPatchELF = true;

        postPatch = ''
          patchShebangs rattle
        '';

        buildPhase = ''
          runHook preBuild
          export CARGO_HOME="$TMPDIR/cargo-home"
          mkdir -p "$CARGO_HOME"
          cat > "$CARGO_HOME/config.toml" <<EOF
          [source.crates-io]
          replace-with = "nix-vendor"
          [source.nix-vendor]
          directory = "${cargoDeps}"
          [build]
          jobs = $NIX_BUILD_CORES
          [net]
          offline = true
          EOF
          export PATH="${rustLinkerPath}:$PATH"
          # nproc also controls concurrency in the self-hosting stages.
          export OMP_NUM_THREADS="$NIX_BUILD_CORES"
          (cd rattle && ./bootstrap.sh)
          runHook postBuild
        '';

        installPhase = ''
          runHook preInstall
          install -Dm755 rattle/build/rattle "$out/bin/rattle"
          install -Dm644 LICENSE "$out/share/doc/rattle/LICENSE"
          install -Dm644 NOTICE "$out/share/doc/rattle/NOTICE"
          cp -r ${notices} "$out/share/doc/rattle/notices"
          runHook postInstall
        '';

        doInstallCheck = true;
        installCheckPhase = ''
          runHook preInstallCheck
          "$out/bin/rattle" --help
          runHook postInstallCheck
        '';

        meta = {
          description = "Self-hosted Rattle compiler, bootstrapped through AnTT";
          license = lib.licenses.asl20;
          platforms = [ system ];
          mainProgram = "rattle";
        };
        passthru = { inherit notices; };
      };
    in
    {
      packages.${system} = {
        inherit rattle;
        default = rattle;
        # Explicit opt-in for machines with enough RAM or dynamically managed memory.
        rattle-parallel = rattle.overrideAttrs (_: {
          preBuild = ''
            export JOBS="$NIX_BUILD_CORES"
          '';
        });
      };

      checks.${system}.bootstrap-parallelism =
        pkgs.runCommand "rattle-bootstrap-parallelism"
          {
            nativeBuildInputs = [
              pkgs.bash
              pkgs.python3
            ];
          }
          ''
            bash ${source}/rattle/bootstrap/check-parallelism.sh
            touch "$out"
          '';

      devShells.${system}.default = pkgs.mkShell {
        packages =
          (lib.remove rust buildTools)
          ++ (with pkgs; [
            rustDev
            bazel
            gcc
            gnumake
            pkg-config
            python3
            git
            ripgrep
            gdb
            strace
            time
            shellcheck
            nixfmt
          ]);
        shellHook = ''
          export PATH="${rustDev}/lib/rustlib/x86_64-unknown-linux-gnu/bin:$PATH"
        '';
      };

      formatter.${system} = pkgs.nixfmt-tree;
    };
}

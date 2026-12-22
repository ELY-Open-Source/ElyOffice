{
  description = "Ely Office: offline desktop apps for documents, sheets, slides, PDF, Git and Markdown";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs =
    { self, nixpkgs }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      lib = nixpkgs.lib;
      # Written by packaging/nix.sh from a release's manifest.
      release = lib.importJSON ./nix/release.json;
      inherit (release) version;
      # One image holds every app and the shared kernel.
      suite = pkgs.appimageTools.extract {
        pname = "ely-office";
        inherit version;
        src = pkgs.fetchurl { inherit (release) url sha256; };
      };
      fhs = pkgs.appimageTools.defaultFhsEnvArgs;
      # AppRun writes menus and services home; run apps directly.
      app =
        slug: info:
        pkgs.buildFHSEnv (
          fhs
          // {
            pname = slug;
            inherit version;
            # GPUI loads these by name.
            targetPkgs =
              pkgs:
              fhs.targetPkgs pkgs
              ++ (with pkgs; [
                vulkan-loader
                wayland
                libxkbcommon
              ]);
            runScript = "${suite}/${slug}/bin/${slug}";
            extraInstallCommands = ''
              install -Dm444 ${suite}/${slug}/share/applications/${slug}.desktop -t $out/share/applications
              install -Dm444 ${suite}/${slug}/share/icons/hicolor/512x512/apps/${slug}.png -t $out/share/icons/hicolor/512x512/apps
              # Login starts each kernel app's idle engine.
              if [ -e ${suite}/${slug}/bin/libreoffice ]; then
                mkdir -p $out/etc/xdg/autostart
                printf '%s\n' '[Desktop Entry]' Type=Application 'Name=${info.name} idle engine' \
                  "Exec=$out/bin/${slug} engine" NoDisplay=true >$out/etc/xdg/autostart/ely-engine-${slug}.desktop
              fi
            '';
            meta = {
              description = "${info.name}, from Ely Office ${version}";
              homepage = "https://github.com/ELY-Open-Source/ElyOffice";
              license = map lib.getLicenseFromSpdxId (lib.splitString " AND " info.license);
              sourceProvenance = [ lib.sourceTypes.binaryNativeCode ];
              platforms = [ system ];
              mainProgram = slug;
            };
          }
        );
      apps = lib.mapAttrs app release.apps;
    in
    {
      packages.${system} = rec {
        ely-office = pkgs.symlinkJoin {
          name = "ely-office-${version}";
          paths = lib.attrValues apps;
          meta.license = lib.unique (lib.concatMap (each: each.meta.license) (lib.attrValues apps));
        };
        default = ely-office;
      };
    };
}

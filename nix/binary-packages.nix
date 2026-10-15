{ pkgs, release }:
let
  graphicsRuntime = with pkgs; [ libglvnd libxkbcommon vulkan-loader wayland ];
  names = { wall = "skwd-wall-v2"; deck = "skwd-deck"; paper = "skwd-paper"; lens = "skwd-lens"; model = "skwd-lens-model"; drawing = "skwd-drawing-model"; "drawing-light" = "skwd-drawing-model-light"; plasma = "skwd-paper-plasma"; };
  drawingComponents = [ "drawing" "drawing-light" ];
  ffmpegUsers = [ "wall" "deck" ];
  drawingDirectory = component: if component == "drawing-light" then "drawing-light" else "drawing";
  components = pkgs.lib.mapAttrs (component: source: pkgs.stdenvNoCC.mkDerivation {
    pname = names.${component};
    version = source.version;
    src = pkgs.fetchurl { inherit (source) url hash; };
    nativeBuildInputs = with pkgs; [ autoPatchelfHook jq zstd ];
    buildInputs = with pkgs; [
      alsa-lib dav1d libdrm libpulseaudio libva-minimal libyuv shaderc
      stdenv.cc.cc.lib zlib
    ] ++ graphicsRuntime
      ++ pkgs.lib.optional (builtins.elem component [ "wall" "paper" ]) pkgs.fontconfig.lib
      ++ pkgs.lib.optionals (component == "plasma") [ pkgs.qt6.qtbase pkgs.qt6.qtdeclarative pkgs.wayland ]
      ++ pkgs.lib.optional (builtins.elem component ffmpegUsers) components.paper;
    runtimeDependencies = pkgs.lib.optionals (builtins.elem component [ "wall" "deck" "paper" ]) graphicsRuntime
      ++ pkgs.lib.optional (builtins.elem component drawingComponents) pkgs.vulkan-loader
      ++ pkgs.lib.optional (builtins.elem component [ "wall" "paper" ]) pkgs.fontconfig.lib;
    preFixup = ''
      while IFS= read -r -d "" file; do
        if isELF "$file"; then
          patchelf --remove-rpath "$file"
        fi
      done < <(find "$out" -type f -print0)
    '' + pkgs.lib.optionalString (builtins.elem component ffmpegUsers) ''
      addAutoPatchelfSearchPath ${components.paper}/lib/skwd-paper
    '';
    doInstallCheck = builtins.hasAttr component executables;
    installCheckPhase = ''
      runHook preInstallCheck
      ${pkgs.lib.optionalString (builtins.hasAttr component executables) ''"$out/bin/${executables.${component}}" --version''}
      runHook postInstallCheck
    '';
    dontConfigure = true;
    dontBuild = true;
    dontStrip = true;
    dontMoveSystemdUserUnits = true;
    dontWrapQtApps = true;
    propagatedBuildInputs = pkgs.lib.optional (component == "plasma") components.paper
      ++ pkgs.lib.optional (component == "lens") components.model
      ++ pkgs.lib.optional (builtins.elem component drawingComponents) components.model;
    unpackPhase = ''
      export HOME="$TMPDIR/skwd-home"
      mkdir -p "$HOME"
      runHook preUnpack
      mkdir package
      tar -xf "$src" -C package
      runHook postUnpack
    '';
    installPhase = ''
      runHook preInstall
      mkdir -p "$out"
      cp -a package/usr/. "$out/"
      chmod -R u+w "$out"
      ${pkgs.lib.optionalString (builtins.elem component drawingComponents) ''
        pack="$out/share/skwd-deck/models/${drawingDirectory component}/pack.json"
        jq --arg runtime ${components.model}/share/skwd-lens/models/semantic/runtime/libonnxruntime.so.1.27.0 \
          '${if component == "drawing-light" then ".runtime = $runtime | .device = \"cpu\"" else ".runtime = $runtime"}' "$pack" > "$pack.next"
        mv "$pack.next" "$pack"
      ''}
      ${pkgs.lib.optionalString (component == "plasma") ''
        if [ -d "$out/lib/qt6/qml" ]; then
          mkdir -p "$out/${pkgs.qt6.qtbase.qtQmlPrefix}"
          cp -a "$out/lib/qt6/qml/." "$out/${pkgs.qt6.qtbase.qtQmlPrefix}/"
          rm -r "$out/lib/qt6"
        fi
      ''}
      runHook postInstall
    '';
    passthru = pkgs.lib.optionalAttrs (builtins.elem component drawingComponents) {
      drawingModelDirectory = drawingDirectory component;
    };
    meta.platforms = [ "x86_64-linux" ];
  }) release.binaries;
  executables = { wall = "skwd-wall-v2"; deck = "skwd-walld"; paper = "skwd-paper-v2"; lens = "skwd-lens"; };
in components // {
  skwd-wall-v2 = components.wall;
  skwd-deck = components.deck;
  skwd-paper = components.paper;
  skwd-lens = components.lens;
  default = pkgs.symlinkJoin {
    name = "skwd-suite-binary-${release.version}";
    paths = with components; [ wall deck paper lens model ];
    nativeBuildInputs = [ pkgs.makeWrapper ];
    postBuild = ''
      for program in skwd-wall-v2 skwd-walld skwd-wall-scan; do
        wrapProgram "$out/bin/$program" \
          --set-default SKWD_LENS_HOME ${components.model}/share/skwd-lens/models/semantic \
          --prefix PATH : ${pkgs.lib.makeBinPath [ components.deck components.paper components.lens pkgs.bash pkgs.coreutils pkgs.util-linux ]}
      done
      rm "$out/share/systemd/user/skwd-walld.service"
      substitute ${components.deck}/share/systemd/user/skwd-walld.service \
        "$out/share/systemd/user/skwd-walld.service" \
        --replace-fail /usr/bin/skwd-walld "$out/bin/skwd-walld"
    '';
  };
} // pkgs.lib.optionalAttrs release.hasModel {
  skwd-lens-model = components.model;
} // pkgs.lib.optionalAttrs (release.hasDrawingModel or false) {
  skwd-drawing-model = components.drawing;
} // pkgs.lib.optionalAttrs (release.hasDrawingLightModel or false) {
  skwd-drawing-model-light = components."drawing-light";
} // pkgs.lib.optionalAttrs release.hasPlasma {
  skwd-paper-plasma = components.plasma;
}
 // pkgs.lib.optionalAttrs (release ? steamworks) {
  skwd-deck-steamworks = pkgs.stdenvNoCC.mkDerivation {
    pname = "skwd-deck-steamworks";
    version = release.steamworks.version;
    src = pkgs.fetchurl { inherit (release.steamworks) url hash; };
    nativeBuildInputs = with pkgs; [ autoPatchelfHook zstd ];
    buildInputs = [ pkgs.stdenv.cc.cc.lib ];
    dontConfigure = true;
    dontBuild = true;
    dontStrip = true;
    unpackPhase = ''
      runHook preUnpack
      mkdir package
      tar -xf "$src" -C package
      runHook postUnpack
    '';
    installPhase = ''
      runHook preInstall
      mkdir -p "$out"
      cp -a package/usr/. "$out/"
      chmod -R u+w "$out"
      runHook postInstall
    '';
    preFixup = ''
      patchelf --remove-rpath "$out/lib/skwd-deck/skwd-steam"
      patchelf --remove-rpath "$out/lib/skwd-deck/libsteam_api.so"
      addAutoPatchelfSearchPath "$out/lib/skwd-deck"
    '';
    doInstallCheck = true;
    installCheckPhase = ''
      runHook preInstallCheck
      test "$("$out/bin/skwd-steam" --version)" = "skwd-steam ${release.steamworks.version}"
      test -s "$out/share/licenses/skwd-deck-steamworks/third-party/companion/Steamworks.txt"
      runHook postInstallCheck
    '';
    meta = {
      description = "Optional Steam Client Workshop backend for Skwd Deck";
      license = pkgs.lib.licenses.unfree;
      platforms = [ "x86_64-linux" ];
    };
  };
}

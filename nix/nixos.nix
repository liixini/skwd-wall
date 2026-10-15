{ self, release }:
{ config, lib, pkgs, ... }:
  let
    cfg = config.services.skwd-deck;
    drawingDirectory = cfg.drawingModelPackage.drawingModelDirectory or "drawing";
  in {
    options.services.skwd-deck = {
      enable = lib.mkEnableOption "Skwd Deck user service";
      extraPackages = lib.mkOption {
        type = lib.types.listOf lib.types.package;
        default = [ ];
        description = "Optional Deck backends such as skwd-deck-steamworks.";
      };
      modelPackage = lib.mkOption {
        type = lib.types.package;
        default = self.packages.${pkgs.system}.skwd-lens-model;
        description = "Semantic model pack used by Skwd Lens. The default SigLIP 2 pack is installed with the suite.";
      };
      drawingModelPackage = lib.mkOption {
        type = lib.types.nullOr lib.types.package;
        default = null;
        description = "Drawing model pack for Skwd Deck, or null to install neither. The full pack is the most accurate and needs a graphics card, or the processor with up to 7 GB of free memory per wallpaper. The light pack runs on the processor. Only one pack can be installed here, so Deck cannot fall back to the light pack: on a computer without a graphics card, choose the light pack.";
      };
    };
    config = lib.mkIf cfg.enable {
      environment.systemPackages =
        [ self.packages.${pkgs.system}.default cfg.modelPackage ]
        ++ lib.optional (cfg.drawingModelPackage != null) cfg.drawingModelPackage
        ++ cfg.extraPackages;
      environment.pathsToLink = lib.optional (cfg.drawingModelPackage != null) "/share/skwd-deck";
      environment.sessionVariables.SKWD_LENS_HOME =
        "${cfg.modelPackage}/share/skwd-lens/models/semantic";
      systemd.user.services.skwd-walld = {
        description = "skwd-wall control daemon";
        conflicts = [ "skwd-daemon.service" ];
        wantedBy = [ "graphical-session.target" ];
        after = [ "graphical-session.target" ];
        partOf = [ "graphical-session.target" ];
        path = [
          self.packages.${pkgs.system}.paper
          self.packages.${pkgs.system}.lens
        ] ++ cfg.extraPackages;
        environment = {
          SKWD_LENS_HOME =
            "${cfg.modelPackage}/share/skwd-lens/models/semantic";
        } // lib.optionalAttrs (cfg.drawingModelPackage != null) {
          SKWD_DRAWING_HOME =
            "/run/current-system/sw/share/skwd-deck/models/${drawingDirectory}";
        };
        serviceConfig = {
          ExecStart = "${self.packages.${pkgs.system}.deck}/bin/skwd-walld";
          Restart = "on-failure";
        };
      };
    };
  }

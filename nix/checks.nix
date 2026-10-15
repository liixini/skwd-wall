{ pkgs, packages, nixosModule, release }:
let
  scratch = "/var/lib/skwd-test";
  drawingPacks = pkgs.lib.optional (release.hasDrawingLightModel or false) packages.skwd-drawing-model-light
    ++ pkgs.lib.optional (release.hasDrawingModel or false) packages.skwd-drawing-model;
  drawingProbe = pkgs.writeText "drawing-status.py" ''
    import json
    import socket
    import sys
    import time

    SOCKET = "/run/user/1000/skwd-wall-v2/wall.sock"
    DEADLINE = 900


    def call(method, params):
        with socket.socket(socket.AF_UNIX) as client:
            client.settimeout(30)
            client.connect(SOCKET)
            client.sendall(json.dumps({"id": 1, "method": method, "params": params}).encode() + b"\n")
            return json.loads(client.makefile().readline())


    if len(sys.argv) > 1:
        reply = call(sys.argv[1], json.loads(sys.argv[2]))
        assert reply.get("error") is None, reply
    deadline = time.monotonic() + DEADLINE
    while True:
        try:
            status = call("drawing.status", {})["result"]
        except OSError:
            status = None
        if status is not None and status["phase"] != "checking" or time.monotonic() > deadline:
            print(json.dumps(status))
            break
        time.sleep(1)
  '';
  cpuDrawingMemory = 8192;
  confirmCpu = "import json, pathlib; path = pathlib.Path.home() / '.config/skwd-wall-v2/config.json'; "
    + "config = json.loads(path.read_text()) if path.exists() else {}; "
    + "config.setdefault('drawing', {}).update({'cpuConfirmed': True, 'device': 'cpu'}); "
    + "path.parent.mkdir(parents=True, exist_ok=True); path.write_text(json.dumps(config))";
  sharedFfmpeg = pkgs.lib.optionalString (!(release ? binaries)) "--shared-ffmpeg";
  touchedMebibytes = 4096;
  touchMemory = "held = b'1' * (${toString touchedMebibytes} << 20)";
  drawingHelpers = ''
    machine.succeed("cp ${drawingProbe} ${scratch}/drawing-status.py")

    def drawing_status(*call):
        return json.loads(machine.succeed(user("python3 ${scratch}/drawing-status.py " + shlex.join(call))))

    def require_gpu(status):
        assert status["pack"] == "invalid" and status["phase"] == "failed" and status["gpu_first"] is True, status
        assert "this drawing pack needs a GPU: confirm CPU use" in status["error"], status

    def confirm_cpu(status):
        machine.succeed(user("python3 -c " + shlex.quote("${confirmCpu}")))
        confirmed = drawing_status("drawing.register", json.dumps({"path": status["pack_path"]}))
        print("drawing status after confirming cpu: " + json.dumps(confirmed))
        assert confirmed["pack"] == "available" and confirmed["phase"] == "idle", confirmed
        return confirmed
  '';
  stableModels = "/run/current-system/sw/share/skwd-deck/models";
  adoptedAtStablePath = directory: ''
    stable = "${stableModels}/${directory}"
    machine.succeed("test -f " + stable + "/pack.json")
    machine.succeed("grep -F SKWD_DRAWING_HOME=" + stable + " /etc/systemd/user/skwd-walld.service")
    machine.wait_until_succeeds(user("systemctl --user is-active skwd-walld"))
    status = drawing_status()
    print("drawing status: " + json.dumps(status))
    assert status["pack"] != "missing", status
    assert machine.succeed("realpath " + shlex.quote(status["pack_path"])).strip() == machine.succeed("realpath " + stable + "/pack.json").strip(), status
  '';
  systemPackagesCheck = linked: pkgs.testers.runNixOSTest {
    name = "skwd-systempackages-${if linked then "linked" else "unlinked"}";
    nodes.machine = { ... }: {
      imports = [ scratchModule ];
      users.users.alice = { isNormalUser = true; uid = 1000; };
      environment.systemPackages = [ packages.default packages.skwd-drawing-model-light pkgs.python3 ];
      environment.pathsToLink = pkgs.lib.optional linked "/share/skwd-deck";
      virtualisation.memorySize = 4096;
      system.stateVersion = "25.05";
    };
    testScript = ''
      import json
      import shlex

      def user(command):
          return "su - alice -c " + shlex.quote("export TMPDIR=${scratch} TMP=${scratch} TEMP=${scratch} XDG_RUNTIME_DIR=/run/user/1000; " + command)

      start_all()
      machine.wait_for_unit("multi-user.target")
      machine.succeed("case $(findmnt -n -o FSTYPE -T ${scratch}) in \"\"|tmpfs|ramfs) exit 1;; esac; df -h ${scratch}")
      machine.succeed("loginctl enable-linger alice")
      machine.wait_for_unit("user@1000.service")
      ${drawingHelpers}
      machine.succeed(user("systemd-run --user --unit=skwd-walld-test --collect /run/current-system/sw/bin/skwd-walld"))
      status = drawing_status()
      print("drawing status: " + json.dumps(status))
      ${if linked then ''
        machine.succeed("test -f /run/current-system/sw/share/skwd-deck/models/drawing-light/pack.json")
        assert status["pack"] == "available", status
        assert machine.succeed("realpath " + shlex.quote(status["pack_path"])).strip() == "${packages.skwd-drawing-model-light}/share/skwd-deck/models/drawing-light/pack.json", status
      '' else ''
        machine.fail("test -e /run/current-system/sw/share/skwd-deck")
        assert status["pack"] == "missing" and status["phase"] == "idle", status
      ''}
    '';
  };
  scratchEnvironment = { TMPDIR = scratch; TMP = scratch; TEMP = scratch; };
  scratchModule = {
    environment.variables = scratchEnvironment;
    systemd.globalEnvironment = scratchEnvironment;
    systemd.user.settings.Manager.DefaultEnvironment =
      pkgs.lib.mapAttrsToList (name: value: "${name}=${value}") scratchEnvironment;
    systemd.tmpfiles.rules = [ "d ${scratch} 1777 root root -" ];
    virtualisation.diskImage = "skwd-test.qcow2";
  };
in
{
  profile-install = pkgs.testers.runNixOSTest {
    name = "skwd-profile-install";
    nodes.machine = { ... }: {
      imports = [ scratchModule ];
      users.users.alice = { isNormalUser = true; uid = 1000; };
      nix.settings.experimental-features = [ ];
      virtualisation.additionalPaths = [ packages.default ] ++ drawingPacks;
      virtualisation.memorySize = if drawingPacks == [ ] then 2048 else cpuDrawingMemory;
      environment.systemPackages = pkgs.lib.optional (drawingPacks != [ ]) pkgs.python3;
      system.stateVersion = "25.05";
    };
    testScript = ''
      import json
      import shlex

      def user(command):
          return "su - alice -c " + shlex.quote("export TMPDIR=${scratch} TMP=${scratch} TEMP=${scratch} XDG_RUNTIME_DIR=/run/user/1000; " + command)

      start_all()
      machine.wait_for_unit("multi-user.target")
      machine.succeed("case $(findmnt -n -o FSTYPE -T ${scratch}) in \"\"|tmpfs|ramfs) exit 1;; esac; df -h ${scratch}")
      machine.succeed("loginctl enable-linger alice")
      machine.wait_for_unit("user@1000.service")
      machine.fail(user("command -v skwd-wall-v2"))
      machine.fail(user("nix profile install ${packages.default}"))
      machine.succeed(user("nix --extra-experimental-features 'nix-command flakes' profile install ${packages.default}"))
      machine.succeed(user("skwd-wall-v2 --version; skwd-helm --version; skwd-lens --version"))
      ${pkgs.lib.optionalString release.hasModel ''
        machine.succeed(user("test -s ~/.nix-profile/share/skwd-lens/models/semantic/semantic-pack.json"))
        machine.succeed(user("test -f ~/.nix-profile/share/skwd-lens/models/semantic/runtime/libonnxruntime.so.1.27.0"))
      ''}
      machine.succeed(user("test -f ~/.nix-profile/share/applications/skwd-wall-v2.desktop"))
      machine.succeed(user("systemctl --user daemon-reload"))
      machine.fail(user("systemctl --user is-enabled skwd-walld"))
      machine.succeed(user("systemctl --user enable --now skwd-walld"))
      machine.sleep(3)
      machine.succeed(user("systemctl --user is-active skwd-walld"))
      pid = machine.succeed(user("systemctl --user show skwd-walld -p MainPID --value")).strip()
      assert pid != "0"
      assert "skwd-walld" in machine.succeed("readlink /proc/" + pid + "/exe")
      ${pkgs.lib.optionalString release.hasModel ''
        machine.succeed("tr '\\0' '\\n' < /proc/" + pid + "/environ | grep '^SKWD_LENS_HOME=/nix/store/'")
      ''}
      target = machine.succeed(user("readlink ~/.config/systemd/user/default.target.wants/skwd-walld.service")).strip()
      assert target == "/home/alice/.nix-profile/share/systemd/user/skwd-walld.service", target
      ${pkgs.lib.optionalString (drawingPacks != [ ]) ''
        ${drawingHelpers}
        machine.succeed(user("mkdir -p ~/.config/systemd/user/skwd-walld.service.d"))
        machine.succeed(user("printf '[Service]\\nExecStart=\\nExecStart=/home/alice/.nix-profile/bin/skwd-walld\\n' > ~/.config/systemd/user/skwd-walld.service.d/no-session.conf"))
        machine.succeed(user("systemctl --user daemon-reload"))

        def adopted(package, home):
            machine.succeed(user("nix --extra-experimental-features 'nix-command flakes' profile install " + package))
            machine.succeed(user("systemctl --user restart skwd-walld"))
            status = drawing_status()
            print("drawing status for " + package + ": " + json.dumps(status))
            manifest = package + "/share/skwd-deck/models/" + home + "/pack.json"
            assert machine.succeed("realpath " + shlex.quote(status["pack_path"])).strip() == manifest, status
            return status
      ''}
      ${pkgs.lib.optionalString (release.hasDrawingLightModel or false) ''
        light = adopted("${packages.skwd-drawing-model-light}", "drawing-light")
        assert light["pack"] == "available" and light["phase"] == "idle", light
        machine.succeed(user("nix --extra-experimental-features 'nix-command flakes' profile remove skwd-drawing-model-light"))
      ''}
      ${pkgs.lib.optionalString (release.hasDrawingModel or false) ''
        full = adopted("${packages.skwd-drawing-model}", "drawing")
        require_gpu(full)
        confirmed = confirm_cpu(full)
        assert machine.succeed("realpath " + shlex.quote(confirmed["pack_path"])).strip() == "${packages.skwd-drawing-model}/share/skwd-deck/models/drawing/pack.json", confirmed
      ''}
      machine.succeed(user("systemctl --user disable --now skwd-walld"))
      machine.fail(user("systemctl --user is-active skwd-walld"))
      machine.fail(user("systemctl --user is-enabled skwd-walld"))
    '';
  };
  release-install = pkgs.testers.runNixOSTest {
    name = "skwd-release-install";
    nodes.machine = { lib, ... }: {
      imports = [ nixosModule scratchModule ];
      services.skwd-deck.enable = true;
      services.skwd-deck.drawingModelPackage =
        lib.mkIf (release.hasDrawingModel or false) packages.skwd-drawing-model;
      users.users.alice = { isNormalUser = true; uid = 1000; extraGroups = [ "video" "render" ]; };
      services.getty.autologinUser = "alice";
      programs.sway.enable = true;
      programs.bash.loginShellInit = ''
        if [ "$(tty)" = /dev/tty1 ]; then
          case "$(findmnt -n -o FSTYPE -T "$TMPDIR")" in
            ""|tmpfs|ramfs) exit 1 ;;
          esac
          exec sway
        fi
      '';
      environment.variables.WLR_RENDERER = "pixman";
      environment.systemPackages =
        [ pkgs.grim pkgs.jq pkgs.python3 ] ++ lib.optional release.hasPlasma packages.skwd-paper-plasma;
      virtualisation.memorySize = cpuDrawingMemory;
      virtualisation.cores = 4;
      virtualisation.qemu.options = [ "-vga none -device virtio-gpu-pci" ];
      system.stateVersion = "25.05";
    };
    testScript = ''
      import base64
      import json
      import shlex
      import struct
      import zlib

      def user(command):
          return "su - alice -c " + shlex.quote("export TMPDIR=${scratch} TMP=${scratch} TEMP=${scratch} XDG_RUNTIME_DIR=/run/user/1000 WAYLAND_DISPLAY=wayland-1; " + command)

      start_all()
      machine.wait_for_unit("multi-user.target")
      virtualisation = machine.succeed("systemd-detect-virt").strip()
      assert virtualisation == "kvm", "the release install gate runs under " + virtualisation + ", not KVM"
      machine.succeed("case $(findmnt -n -o FSTYPE -T ${scratch}) in \"\"|tmpfs|ramfs) exit 1;; esac; df -h ${scratch}")
      print(machine.succeed("find ${packages.wall} ${packages.deck} ${packages.paper} ${packages.lens} -type f | PATH=${pkgs.glibc.bin}/bin:$PATH bash ${./packaged-form}/installed-binaries.sh 2>&1"))
      print(machine.succeed("PATH=${pkgs.glibc.bin}/bin:$PATH python3 -B ${./packaged-form}/paper-runtime.py ${packages.paper} ${sharedFfmpeg} 2>&1"))
      machine.succeed("grep -F ${packages.deck}/bin/skwd-walld /etc/systemd/user/skwd-walld.service")
      machine.succeed("grep -F ${packages.paper}/bin /etc/systemd/user/skwd-walld.service")
      machine.succeed("grep -F ${packages.lens}/bin /etc/systemd/user/skwd-walld.service")
      ${pkgs.lib.optionalString (release.hasDrawingModel or false) ''
        drawing = "${stableModels}/drawing"
        machine.succeed("test -f \"$(jq -r .runtime " + drawing + "/pack.json)\"")
        machine.succeed("test -f " + drawing + "/libonnxruntime_providers_webgpu.so")
        ${drawingHelpers}
        machine.wait_for_file("/run/user/1000/wayland-1")
        ${adoptedAtStablePath "drawing"}
        require_gpu(status)
        machine.succeed("python3 -c " + shlex.quote("${touchMemory}"))
        confirmed = confirm_cpu(status)
        assert machine.succeed("realpath " + shlex.quote(confirmed["pack_path"])).strip() == "${packages.skwd-drawing-model}/share/skwd-deck/models/drawing/pack.json", confirmed
        machine.succeed("test \"$(realpath " + drawing + ")\" = ${packages.skwd-drawing-model}/share/skwd-deck/models/drawing")
      ''}
      ${pkgs.lib.optionalString release.hasModel ''
        machine.succeed("test -d ${packages.skwd-lens-model}/share/skwd-lens/models/semantic")
        machine.succeed("grep -F ${packages.skwd-lens-model}/share/skwd-lens/models/semantic /etc/systemd/user/skwd-walld.service")
        def chunk(kind, data):
            return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))

        entries = []
        for key, color in [("red", bytes([255, 0, 0])), ("blue", bytes([0, 0, 255]))]:
            png = bytes([137, 80, 78, 71, 13, 10, 26, 10])
            png += chunk(b"IHDR", struct.pack(">IIBBBBB", 224, 224, 8, 2, 0, 0, 0))
            png += chunk(b"IDAT", zlib.compress((bytes([0]) + color * 224) * 224))
            png += chunk(b"IEND", b"")
            path = "${scratch}/" + key + ".png"
            machine.succeed("echo " + base64.b64encode(png).decode() + " | base64 -d > " + path)
            entries.append({"key": key, "path": path, "fingerprint": 1})

        model = "${packages.skwd-lens-model}/share/skwd-lens/models/semantic"
        lens = "${packages.lens}/bin/skwd-lens --manifest " + model + "/semantic-pack.json"
        lens += " --runtime " + model + "/runtime/libonnxruntime.so.1.27.0 --index ${scratch}/lens.sidx --threads 2"
        catalog = shlex.quote(json.dumps({"fingerprint": 1, "entries": entries}))
        machine.succeed("echo " + catalog + " | " + lens + " --build-index")
        for color in ["red", "blue"]:
            response = machine.succeed(lens + " --query " + shlex.quote("a solid " + color + " background"))
            result = json.loads(response)
            assert result.get("error") is None, result
            assert result["matches"][0]["key"] == color, result
        machine.succeed("test -s ${scratch}/lens.sidx")
        machine.wait_for_file("/run/user/1000/wayland-1")
        machine.wait_until_succeeds(user("systemctl --user is-active skwd-walld"))
        machine.succeed(user("mkdir -p ~/Pictures/Wallpapers; cp ${scratch}/red.png ${scratch}/blue.png ~/Pictures/Wallpapers/"))
        machine.wait_until_succeeds(user("test -s ~/.cache/skwd-wall-v2/semantic/index-siglip2.sidx"))
        machine.succeed(user("systemd-run --user --unit=skwd-picker-test --collect env -u SKWD_LENS_HOME /run/current-system/sw/bin/skwd-wall-v2"))
        machine.wait_until_succeeds(user("skwd-helm ui state | jq -e '.shown and .viewport.w > 0'"))
        machine.succeed(user("skwd-helm ui search 'a solid blue background'"))
        machine.wait_until_succeeds(user("skwd-helm ui state | jq -e '.semantic.resolved and .semantic.error == null and .selection == \"static:blue.png\"'"))
        machine.sleep(1)
        machine.screenshot("describe-search")
        machine.succeed(user("skwd-helm apply ~/Pictures/Wallpapers/blue.png"))
        machine.wait_until_succeeds(user("skwd-helm current --json | jq -e '.outputs | any(.path | endswith(\"/blue.png\"))'"))
        machine.succeed(user("skwd-helm ui hide"))
        machine.wait_until_fails(user("systemctl --user is-active skwd-picker-test"))
        machine.sleep(1)
        machine.screenshot("wallpaper")
      ''}
      ${pkgs.lib.optionalString release.hasPlasma ''
        machine.succeed("test -f ${packages.skwd-paper-plasma}/share/plasma/wallpapers/org.skwd.wall.plasma/metadata.json")
        machine.succeed("test -f ${packages.skwd-paper-plasma}/${pkgs.qt6.qtbase.qtQmlPrefix}/org/skwd/wallpaper/qmldir")
        probe = "import QtQuick; import QtQuick.Window; import org.skwd.wallpaper 1.0; Window { width: 64; height: 64; visible: true; SkwdVideoItem {} Timer { interval: 100; running: true; onTriggered: Qt.quit() } }"
        machine.succeed("echo " + shlex.quote(probe) + " > ${scratch}/plasma-probe.qml")
        machine.succeed("QT_QPA_PLATFORM=offscreen ${pkgs.qt6.qtdeclarative}/bin/qml -I ${packages.skwd-paper-plasma}/${pkgs.qt6.qtbase.qtQmlPrefix} -I ${pkgs.qt6.qtdeclarative}/${pkgs.qt6.qtbase.qtQmlPrefix} ${scratch}/plasma-probe.qml")
      ''}
    '';
  };
}
// pkgs.lib.optionalAttrs (release.hasDrawingLightModel or false) {
  light-model-install = pkgs.testers.runNixOSTest {
    name = "skwd-light-model-install";
    nodes.machine = { ... }: {
      imports = [ nixosModule scratchModule ];
      services.skwd-deck.enable = true;
      services.skwd-deck.drawingModelPackage = packages.skwd-drawing-model-light;
      users.users.alice = { isNormalUser = true; uid = 1000; };
      environment.systemPackages = [ pkgs.jq pkgs.python3 ];
      virtualisation.memorySize = 4096;
      system.stateVersion = "25.05";
    };
    testScript = ''
      import json
      import shlex

      def user(command):
          return "su - alice -c " + shlex.quote("export TMPDIR=${scratch} TMP=${scratch} TEMP=${scratch} XDG_RUNTIME_DIR=/run/user/1000; " + command)

      start_all()
      machine.wait_for_unit("multi-user.target")
      machine.succeed("case $(findmnt -n -o FSTYPE -T ${scratch}) in \"\"|tmpfs|ramfs) exit 1;; esac; df -h ${scratch}")
      light = "${stableModels}/drawing-light"
      runtime = "${packages.skwd-lens-model}/share/skwd-lens/models/semantic/runtime/libonnxruntime.so.1.27.0"
      machine.succeed("test -f " + light + "/pack.json")
      machine.succeed("test \"$(jq -r .device " + light + "/pack.json)\" = cpu")
      machine.succeed("test \"$(jq -r .runtime " + light + "/pack.json)\" = " + runtime)
      machine.succeed("test -f " + runtime)
      machine.succeed("test \"$(realpath " + light + ")\" = ${packages.skwd-drawing-model-light}/share/skwd-deck/models/drawing-light")
      machine.succeed("loginctl enable-linger alice")
      machine.wait_for_unit("user@1000.service")
      ${drawingHelpers}
      machine.succeed(user("systemctl --user start skwd-walld"))
      ${adoptedAtStablePath "drawing-light"}
      assert status["pack"] == "available" and status["phase"] == "idle", status
      machine.succeed(user("grep -F " + stable + "/pack.json ~/.config/skwd-wall-v2/config.json"))
    '';
  };
  systempackages-linked = systemPackagesCheck true;
  systempackages-unlinked = systemPackagesCheck false;
}
// pkgs.lib.optionalAttrs (release ? steamworks) {
  steamworks-install = pkgs.testers.runNixOSTest {
    name = "skwd-steamworks-install";
    nodes.machine = { ... }: {
      imports = [ nixosModule scratchModule ];
      services.skwd-deck = {
        enable = true;
        extraPackages = [ packages.skwd-deck-steamworks ];
      };
      users.users.alice = { isNormalUser = true; uid = 1000; };
      environment.systemPackages = [ pkgs.python3 ];
      virtualisation.memorySize = 2048;
      system.stateVersion = "25.05";
    };
    testScript = ''
      import json
      import shlex

      def user(command):
          return "su - alice -c " + shlex.quote("export TMPDIR=${scratch} TMP=${scratch} TEMP=${scratch} XDG_RUNTIME_DIR=/run/user/1000; " + command)

      start_all()
      machine.wait_for_unit("multi-user.target")
      machine.succeed("case $(findmnt -n -o FSTYPE -T ${scratch}) in \"\"|tmpfs|ramfs) exit 1;; esac; df -h ${scratch}")
      machine.succeed("loginctl enable-linger alice")
      machine.wait_for_unit("user@1000.service")
      machine.fail("test -e ${packages.default}/bin/skwd-steam")
      machine.succeed(user("skwd-steam --version"))
      machine.succeed("grep -F ${packages.skwd-deck-steamworks}/bin /etc/systemd/user/skwd-walld.service")
      machine.succeed(user("systemctl --user start skwd-walld"))
      machine.wait_until_succeeds(user("test -S /run/user/1000/skwd-wall-v2/wall.sock"))
      probe = "import json,socket; s=socket.socket(socket.AF_UNIX); s.settimeout(30); s.connect('/run/user/1000/skwd-wall-v2/wall.sock'); s.sendall(json.dumps(dict(id=1,method='steam.search',params={})).encode()+bytes([10])); print(s.makefile().readline())"
      response = json.loads(machine.succeed(user("python3 -c " + shlex.quote(probe))))
      message = response["error"]["message"]
      assert "Steam is not running, or the account does not own Wallpaper Engine" in message, response
      assert "needs the optional" not in message, response
      machine.succeed(user("systemctl --user stop skwd-walld"))
    '';
  };
}

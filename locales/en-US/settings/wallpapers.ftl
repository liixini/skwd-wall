settings-wallpapers-displays-desc = What each display shows, and its placement.
settings-wallpapers-play = How wallpapers play
settings-wallpapers-play-desc = Engines, the layer they draw on, and scenes.
settings-wallpapers-transitions-desc = How one wallpaper changes into the next.
settings-wallpapers-awww-desc = The transition awww plays for images.
settings-wallpapers-sound = Sound
settings-wallpapers-sound-desc = Volume, and when wallpaper audio steps aside.
settings-wallpapers-pause-desc = Pause animated wallpapers when a rule is met.
settings-wallpapers-plasma = Plasma lock screen
settings-wallpapers-plasma-desc = Which wallpaper Plasma shows when locked.
settings-wallpapers-niri = Niri overview
settings-wallpapers-niri-desc = Shown on niri. A backdrop behind the overview.
settings-wallpapers-display-more = More
settings-wallpapers-lock = Lock { $name }
settings-wallpapers-lock-only = A locked display only changes through the multipicker.
settings-wallpapers-layer-background = Background
settings-wallpapers-gpu-hint = Falls back to Automatic
settings-wallpapers-timeout-hint = For very large images
settings-wallpapers-animated = Animated wallpapers
settings-wallpapers-scenes = Scenes
settings-wallpapers-scenes-hint = FPS cap · scaling
settings-wallpapers-particles-hint = Scenes only
settings-wallpapers-preview-hint = Frame rate
settings-wallpapers-primary-blank = first available
settings-wallpapers-colours-every-hint = Each transition uses these colours whenever it plays, also with Random or when it is pinned on a card.
settings-wallpapers-colour-slot = { $transition }: { $slot }
settings-wallpapers-colours-unfollowed = No theme colours yet, so the originals play
settings-wallpapers-wave = Wave
settings-wallpapers-wave-hint = Width × height
settings-wallpapers-position-hint = center, top-left or 0.5,0.5
settings-wallpapers-bezier-hint = x1,y1,x2,y2
settings-wallpapers-bezier-blank = awww default
settings-wallpapers-invert-hint = Flip the origin's Y axis
settings-wallpapers-preparing = Preparing
settings-wallpapers-prepare = Prepare
settings-wallpapers-pack-blank = None yet
settings-wallpapers-drawing-blocked = Drawing is unavailable. Choose processing files first.
settings-wallpapers-volume = Volume
settings-wallpapers-other-apps = Other apps
settings-wallpapers-pause-apps = Pauses while listed applications run.
settings-wallpapers-pause-none = No pause rule is on.
settings-wallpapers-process-hint = * and ? match
settings-wallpapers-process-action = Choose
settings-wallpapers-process-blank = none yet
settings-wallpapers-resume-hint = After the last rule clears
settings-wallpapers-scope-all = all displays
settings-wallpapers-scope-display = the window's display
settings-wallpapers-rule-fullscreen = fullscreen windows
settings-wallpapers-rule-maximised = maximised windows
settings-wallpapers-rule-focused = focused windows
settings-wallpapers-rule-full-width = full-width columns
settings-wallpapers-plasma-left = is left to Plasma
settings-wallpapers-plasma-static = shows a static image
settings-wallpapers-plasma-follow = follows the last applied wallpaper
settings-wallpapers-plasma-off-row = Unmanaged leaves Plasma alone.
settings-wallpapers-image-hint = Absolute path, or one starting with ~/
settings-wallpapers-image-blank = no image set
settings-wallpapers-dynamic-hint = Poster frame is one silent image
settings-wallpapers-niri-off = Off. The overview keeps niri's own backdrop.
settings-wallpapers-source = Source
settings-wallpapers-look = Look
settings-wallpapers-source-blank = last wallpaper
settings-wallpapers-blur = Blur the backdrop
settings-wallpapers-radii = Blur radius
settings-wallpapers-radii-hint = Images · videos · scenes
settings-wallpapers-dim-hint = 0 none, 100 black
settings-wallpapers-transitions-off = Off. Wallpapers cut straight to the next, unless their card sets a transition.
settings-wallpapers-transitions-off-foot = Turn transitions on to choose the preview, monitors and sand quality.
settings-wallpapers-awww-none = Images change with { $type }.
settings-wallpapers-awww-no-type = no transition
settings-wallpapers-sound-muted = Wallpaper audio is muted.
settings-wallpapers-displays-say = { $state ->
        [none] No display is locked.
        [one] { $names } is locked.
        [some] { $names } are locked.
       *[detecting] Detecting displays.
    } Displays without their own placement use { $fill }.
settings-wallpapers-play-say = Images use { $backend }, videos use { $val }Vulkan{ $end }, on the { $layer } layer.
settings-wallpapers-awww-say = Images play { $type } with the { $filter } filter, over { $duration }.
settings-wallpapers-sound-say = Wallpaper audio plays at { $volume }{ $duck ->
        [yes] { " " }and pauses while other apps play sound.
       *[no] .
    }
settings-wallpapers-pause-say = Pauses on { $rules } on { $scope }{ $apps ->
        [yes] , and for listed applications.
       *[no] .
    }
settings-wallpapers-pause-blind = { $blind ->
        [some] This compositor does not report every window state your rules need, so some rules cannot pause wallpapers.
       *[all] This compositor does not report window states, so window rules cannot pause wallpapers.
    } { $apps ->
        [yes] Listed applications still do.
       *[no] Pausing for running applications still works, but it is off.
    }
settings-wallpapers-pause-rules = { $count } window rules
settings-wallpapers-plasma-say = { $state ->
        [off] The lock screen { $mode }.
        [static] The lock screen { $mode }: { $image }.
       *[follow] The lock screen { $mode }, scenes as a { $scenes ->
        [live] live render.
       *[poster] poster frame.
    }
    }
settings-wallpapers-niri-say = Shows { $source ->
       *[current] the current wallpaper
        [own] its own source
        [stationary] one stationary wallpaper
    }{ $blur ->
        [yes] , blurred
       *[no] { "" }
    }, dimmed { $dim }{ $auto ->
        [yes] , recoloured
       *[no] { "" }
    }.
settings-wallpapers-device-hint = Automatic tries CUDA, WebGPU, then the processor
settings-wallpapers-pack-gpu = Needs a graphics card
settings-wallpapers-pack-light = Lighter files, run anywhere
settings-wallpapers-device-gpu-hint = Automatic tries CUDA, then WebGPU
settings-wallpapers-device-cpu-hint = You confirmed the memory cost. Automatic would use a graphics card if one appears
settings-wallpapers-no-gpu-say = Wallpapers are not prepared: no graphics card can run these processing files.
settings-wallpapers-no-gpu-found = CUDA and WebGPU found no usable device.
settings-wallpapers-no-gpu-choose = Choose one of the two ways below.
settings-wallpapers-no-gpu-title = No graphics card can prepare wallpapers with these files
settings-wallpapers-processor = Use the processor
settings-wallpapers-processor-hint = Same results. Needs up to { $memory } GB of free memory and up to { $seconds } seconds per wallpaper.
settings-wallpapers-light = Lighter processing files
settings-wallpapers-light-hint = Install skwd-drawing-model-light. Rougher subject outlines, up to { $memory } GB of memory.
settings-wallpapers-light-installed = Switches to the installed skwd-drawing-model-light and prepares your wallpapers with it. Rougher subject outlines, up to { $memory } GB of memory.
settings-wallpapers-files-desc = The models that prepare wallpapers, where they run and how much memory they may use.
settings-wallpapers-preparing-say = Prepares { $scope }, { $battery ->
        [yes] also on battery
       *[no] not on battery
    }; { $auto ->
        [yes] new wallpapers are prepared automatically.
       *[no] new wallpapers wait until you prepare them.
    }
settings-wallpapers-scope-selected-phrase = the selected wallpaper
settings-wallpapers-scope-view-phrase = the wallpapers in the current view
settings-wallpapers-processor-ask = Prepare on the processor?
settings-wallpapers-processor-cost = Each wallpaper takes up to { $memory } GB of memory and up to { $seconds } seconds while it is prepared. Other programs can slow down or close if memory runs out. You can switch back any time.
settings-wallpapers-processor-cancel = Cancel
settings-wallpapers-slow-say = The processing files are fine, but this processor took longer than { $seconds } seconds to check them.
settings-wallpapers-slow-memory = Likely cause: only { $free } GB of memory was free for this check, which needs about { $needed } GB on the processor.
settings-wallpapers-slow-cores = Likely cause: this processor has { $cores } cores, and these files need { $minimum } or more to finish in time.
settings-wallpapers-slow-unknown = Nothing measured on this computer explains why.
settings-wallpapers-slow-memory-fix = Use a graphics card if this computer has one. Otherwise close other programs and try again.
settings-wallpapers-slow-cores-fix = Use a graphics card if this computer has one.
settings-wallpapers-slow-unknown-fix = Use a graphics card if this computer has one. Otherwise trying again may help.
settings-wallpapers-slow-contact = If it keeps failing, ask the developer on Discord: { $link }
settings-wallpapers-preparation = Preparation
settings-wallpapers-preparation-desc = Gets wallpapers ready for transitions made from them.
settings-wallpapers-preparation-say = { $state ->
        [empty] No wallpapers can be prepared yet.
        [stale] { $ready } of { $total } wallpapers are ready for { $sides }. { $stale } need preparing again after a model change.
       *[ready] { $ready } of { $total } wallpapers are ready for { $sides }.
    }
settings-wallpapers-sides-both = Drawing and Subject first
settings-wallpapers-sides-drawing = Drawing
settings-wallpapers-sides-subject-first = Subject first
settings-wallpapers-preparation-counting = Counting prepared wallpapers.
settings-wallpapers-preparation-uncounted = Couldn't count prepared wallpapers.
settings-wallpapers-plan = { $reason ->
        [not_prepared] This wallpaper isn't prepared
        [stale] This wallpaper's drawing is out of date
        [source_unavailable] This wallpaper's file can't be read
        [disabled] Transitions are off
       *[other] This wallpaper can't play { $wanted } right now
    }{ $cut ->
        [yes] , so it cuts straight in.
       *[no] , so it plays { $played }.
    }
settings-wallpapers-preview-stands-in = { $cut ->
        [yes] The preview can't play { $shader }, and Otherwise is None, so it stays still.
       *[no] The preview can't play { $shader }, so it loops { $otherwise }.
    }

settings-wallpapers-preview-prepared = The preview uses two prepared sample images.
settings-wallpapers-transitions-kept = { $kind ->
        [random] Each change picks a random effect.
       *[shader] Changes play { $effect }.
    }
settings-wallpapers-prepare-now = Prepare now
settings-wallpapers-colours-hint = From the theme or your own
settings-wallpapers-colours-for = For { $transition }
settings-wallpapers-scope-view = Current view · { $count }
settings-wallpapers-memory-hint = Over the limit, Automatic retries on the processor
settings-wallpapers-memory-gpu-hint = Over the limit, preparation stops for that wallpaper
settings-wallpapers-memory-integrated = Integrated graphics need up to { $memory } GB of free memory
settings-wallpapers-memory-cpu-hint = Raised for the processor; over the limit, preparation stops for that wallpaper

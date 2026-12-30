filter-bar-type-all = ALL
filter-bar-type-pic = PIC
filter-bar-type-vid = VID
filter-bar-type-we = WE
filter-bar-sort-date = Newest
filter-bar-sort-recent = Recently applied
filter-bar-sort-color = Default (by colour)
filter-bar-sort-pop = Colour pop
filter-bar-sort-richness = Colourful
filter-bar-sort-minimalist = Minimalist
filter-bar-sort-res = Highest resolution
filter-bar-orient-any = SHAPE
filter-bar-orient-wide = WIDE
filter-bar-orient-tall = TALL
filter-bar-size = SIZE
filter-bar-task-tags = Tags
filter-bar-task-index = Index
filter-bar-task-scan = Scan
filter-bar-task-download = Download
filter-bar-task-drawing = Drawings
filter-bar-state-running = Running
filter-bar-state-paused = Paused
filter-bar-state-done = Done
filter-bar-state-failed = Failed
filter-bar-state-stopped = Stopped
filter-bar-pause = Pause
filter-bar-resume = Resume
filter-bar-stop = Stop
filter-bar-stash = Hide picker
filter-bar-colour-lime = Lime
filter-bar-colour-mint = Mint
filter-bar-colour-cyan = Cyan
filter-bar-colour-azure = Azure
filter-facets-tip-all =
    { $colour } · { $count } { $count ->
        [one] wallpaper
       *[other] wallpapers
    }
filter-facets-tip-static =
    { $colour } · { $count } { $count ->
        [one] image
       *[other] images
    }
filter-facets-tip-video =
    { $colour } · { $count } { $count ->
        [one] video
       *[other] videos
    }
filter-facets-tip-we =
    { $colour } · { $count } { $count ->
        [one] scene
       *[other] scenes
    }
filter-sentence =
    Showing { $type ->
        [hidden] wallpapers
       *[shown] { $type }
    }{ $shape ->
        [hidden] {""}
       *[shown] , { $shape }
    }{ $size ->
        [hidden] {""}
       *[shown] , { $size }
    }{ $folder ->
        [hidden] {""}
       *[shown] {" "}from { $folder }
    }{ $colour ->
        [hidden] {""}
       *[shown] {" "}in { $colour }
    }{ $sort ->
        [hidden] {""}
       *[shown] , { $sort }
    }
filter-sentence-count = { $shown } of { $total }
filter-sentence-type-all = all wallpapers
filter-sentence-type-static = images
filter-sentence-type-video = videos
filter-sentence-type-we = scenes
filter-sentence-shape-any = any shape
filter-sentence-shape-wide = wide
filter-sentence-shape-tall = tall
filter-sentence-size-any = any size
filter-sentence-folder-all = all folders
filter-sentence-colour-any = any colour
filter-sentence-colour-red = red
filter-sentence-colour-orange = orange
filter-sentence-colour-yellow = yellow
filter-sentence-colour-lime = lime
filter-sentence-colour-green = green
filter-sentence-colour-mint = mint
filter-sentence-colour-cyan = cyan
filter-sentence-colour-azure = azure
filter-sentence-colour-blue = blue
filter-sentence-colour-purple = purple
filter-sentence-colour-magenta = magenta
filter-sentence-colour-pink = pink
filter-sentence-colour-grey = grey
filter-sentence-sort-date = newest first
filter-sentence-sort-recent = recently applied first
filter-sentence-sort-color = sorted by colour
filter-sentence-sort-pop = sorted by colour pop
filter-sentence-sort-richness = most colourful first
filter-sentence-sort-minimalist = most minimal first
filter-sentence-sort-res = highest resolution first
filter-sentence-list-type-all = All wallpapers
filter-sentence-list-type-static = Images
filter-sentence-list-type-video = Videos
filter-sentence-list-type-we = Scenes
filter-sentence-list-shape-any = Any shape
filter-sentence-list-shape-wide = Wide
filter-sentence-list-shape-tall = Tall
filter-sentence-list-size-any = Any size
filter-sentence-list-folder-all = All folders
filter-sentence-list-colour-any = Any colour

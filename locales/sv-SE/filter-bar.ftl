filter-bar-type-all = ALLA
filter-bar-type-pic = BILD
filter-bar-type-vid = VIDEO
filter-bar-type-we = WE
filter-bar-sort-date = Nyast
filter-bar-sort-recent = Nyligen använda
filter-bar-sort-color = Standard (efter färg)
filter-bar-sort-pop = Färgklick
filter-bar-sort-richness = Färgrik
filter-bar-sort-minimalist = Minimalistisk
filter-bar-sort-res = Högsta upplösning
filter-bar-orient-any = FORM
filter-bar-orient-wide = BRED
filter-bar-orient-tall = HÖG
filter-bar-size = STORLEK
filter-bar-task-tags = Taggar
filter-bar-task-index = Index
filter-bar-task-scan = Skanning
filter-bar-task-download = Nedladdning
filter-bar-task-drawing = Teckningar
filter-bar-state-running = Pågår
filter-bar-state-paused = Pausad
filter-bar-state-done = Klar
filter-bar-state-failed = Misslyckades
filter-bar-state-stopped = Stoppad
filter-bar-pause = Pausa
filter-bar-resume = Återuppta
filter-bar-stop = Stoppa
filter-bar-stash = Dölj väljaren
filter-bar-colour-lime = Limegrön
filter-bar-colour-mint = Mintgrön
filter-bar-colour-cyan = Cyan
filter-bar-colour-azure = Azurblå
filter-facets-tip-all =
    { $colour } · { $count } { $count ->
        [one] bakgrundsbild
       *[other] bakgrundsbilder
    }
filter-facets-tip-static =
    { $colour } · { $count } { $count ->
        [one] bild
       *[other] bilder
    }
filter-facets-tip-video =
    { $colour } · { $count } { $count ->
        [one] video
       *[other] videor
    }
filter-facets-tip-we =
    { $colour } · { $count } { $count ->
        [one] scen
       *[other] scener
    }
filter-sentence =
    Visar { $type ->
        [hidden] bakgrunder
       *[shown] { $type }
    }{ $shape ->
        [hidden] {""}
       *[shown] , { $shape }
    }{ $size ->
        [hidden] {""}
       *[shown] , { $size }
    }{ $folder ->
        [hidden] {""}
       *[shown] {" "}från { $folder }
    }{ $colour ->
        [hidden] {""}
       *[shown] {" "}i { $colour }
    }{ $sort ->
        [hidden] {""}
       *[shown] , { $sort }
    }
filter-sentence-count = { $shown } av { $total }
filter-sentence-type-all = alla bakgrunder
filter-sentence-type-static = bilder
filter-sentence-type-video = videor
filter-sentence-type-we = scener
filter-sentence-shape-any = alla former
filter-sentence-shape-wide = breda
filter-sentence-shape-tall = höga
filter-sentence-size-any = alla storlekar
filter-sentence-folder-all = alla mappar
filter-sentence-colour-any = alla färger
filter-sentence-colour-red = rött
filter-sentence-colour-orange = orange
filter-sentence-colour-yellow = gult
filter-sentence-colour-lime = limegrönt
filter-sentence-colour-green = grönt
filter-sentence-colour-mint = mintgrönt
filter-sentence-colour-cyan = cyan
filter-sentence-colour-azure = azurblått
filter-sentence-colour-blue = blått
filter-sentence-colour-purple = lila
filter-sentence-colour-magenta = magenta
filter-sentence-colour-pink = rosa
filter-sentence-colour-grey = grått
filter-sentence-sort-date = nyaste först
filter-sentence-sort-recent = senast använda först
filter-sentence-sort-color = sorterade efter färg
filter-sentence-sort-pop = sorterade efter färgklick
filter-sentence-sort-richness = färgrikaste först
filter-sentence-sort-minimalist = mest minimalistiska först
filter-sentence-sort-res = högsta upplösning först
filter-sentence-list-type-all = Alla bakgrunder
filter-sentence-list-type-static = Bilder
filter-sentence-list-type-video = Videor
filter-sentence-list-type-we = Scener
filter-sentence-list-shape-any = Alla former
filter-sentence-list-shape-wide = Breda
filter-sentence-list-shape-tall = Höga
filter-sentence-list-size-any = Alla storlekar
filter-sentence-list-folder-all = Alla mappar
filter-sentence-list-colour-any = Alla färger

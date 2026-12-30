filter-bar-type-all = TOUT
filter-bar-type-pic = IMG
filter-bar-type-vid = VID
filter-bar-type-we = WE
filter-bar-sort-date = Plus récents
filter-bar-sort-recent = Appliqués récemment
filter-bar-sort-color = Par défaut (par couleur)
filter-bar-sort-pop = Couleur vive
filter-bar-sort-richness = Coloré
filter-bar-sort-minimalist = Minimaliste
filter-bar-sort-res = Résolution la plus élevée
filter-bar-orient-any = FORME
filter-bar-orient-wide = LARGE
filter-bar-orient-tall = HAUT
filter-bar-size = TAILLE
filter-bar-task-tags = Tags
filter-bar-task-index = Index
filter-bar-task-scan = Analyse
filter-bar-task-download = Téléchargement
filter-bar-task-drawing = Dessins
filter-bar-state-running = En cours
filter-bar-state-paused = En pause
filter-bar-state-done = Terminé
filter-bar-state-failed = Échec
filter-bar-state-stopped = Arrêté
filter-bar-pause = Pause
filter-bar-resume = Reprendre
filter-bar-stop = Arrêter
filter-bar-stash = Masquer le sélecteur
filter-bar-colour-lime = Citron vert
filter-bar-colour-mint = Menthe
filter-bar-colour-cyan = Cyan
filter-bar-colour-azure = Azur
filter-facets-tip-all =
    { $colour } · { $count } { $count ->
        [one] fond d'écran
       *[other] fonds d'écran
    }
filter-facets-tip-static =
    { $colour } · { $count } { $count ->
        [one] image
       *[other] images
    }
filter-facets-tip-video =
    { $colour } · { $count } { $count ->
        [one] vidéo
       *[other] vidéos
    }
filter-facets-tip-we =
    { $colour } · { $count } { $count ->
        [one] scène
       *[other] scènes
    }
filter-sentence =
    Affichés : { $type ->
        [hidden] fonds d’écran
       *[shown] { $type }
    }{ $shape ->
        [hidden] {""}
       *[shown] , { $shape }
    }{ $size ->
        [hidden] {""}
       *[shown] , { $size }
    }{ $folder ->
        [hidden] {""}
       *[shown] {" "}dans { $folder }
    }{ $colour ->
        [hidden] {""}
       *[shown] {" "}en { $colour }
    }{ $sort ->
        [hidden] {""}
       *[shown] , { $sort }
    }
filter-sentence-count = { $shown } sur { $total }
filter-sentence-type-all = tous les fonds d’écran
filter-sentence-type-static = images
filter-sentence-type-video = vidéos
filter-sentence-type-we = scènes
filter-sentence-shape-any = toutes formes
filter-sentence-shape-wide = larges
filter-sentence-shape-tall = hauts
filter-sentence-size-any = toutes tailles
filter-sentence-folder-all = tous les dossiers
filter-sentence-colour-any = toutes couleurs
filter-sentence-colour-red = rouge
filter-sentence-colour-orange = orange
filter-sentence-colour-yellow = jaune
filter-sentence-colour-lime = citron vert
filter-sentence-colour-green = vert
filter-sentence-colour-mint = menthe
filter-sentence-colour-cyan = cyan
filter-sentence-colour-azure = azur
filter-sentence-colour-blue = bleu
filter-sentence-colour-purple = pourpre
filter-sentence-colour-magenta = magenta
filter-sentence-colour-pink = rose
filter-sentence-colour-grey = gris
filter-sentence-sort-date = plus récents d’abord
filter-sentence-sort-recent = appliqués récemment d’abord
filter-sentence-sort-color = triés par couleur
filter-sentence-sort-pop = triés par couleur vive
filter-sentence-sort-richness = plus colorés d’abord
filter-sentence-sort-minimalist = plus minimalistes d’abord
filter-sentence-sort-res = plus haute résolution d’abord
filter-sentence-list-type-all = Tous les fonds d’écran
filter-sentence-list-type-static = Images
filter-sentence-list-type-video = Vidéos
filter-sentence-list-type-we = Scènes
filter-sentence-list-shape-any = Toutes formes
filter-sentence-list-shape-wide = Larges
filter-sentence-list-shape-tall = Hauts
filter-sentence-list-size-any = Toutes tailles
filter-sentence-list-folder-all = Tous les dossiers
filter-sentence-list-colour-any = Toutes couleurs

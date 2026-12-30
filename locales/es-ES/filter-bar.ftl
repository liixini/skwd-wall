filter-bar-type-all = TODO
filter-bar-type-pic = IMG
filter-bar-type-vid = VID
filter-bar-type-we = WE
filter-bar-sort-date = Más reciente
filter-bar-sort-recent = Aplicado recientemente
filter-bar-sort-color = Por defecto (por color)
filter-bar-sort-pop = Contraste de color
filter-bar-sort-richness = Colorido
filter-bar-sort-minimalist = Minimalista
filter-bar-sort-res = Mayor resolución
filter-bar-orient-any = FORMA
filter-bar-orient-wide = ANCHO
filter-bar-orient-tall = ALTO
filter-bar-size = TAMAÑO
filter-bar-task-tags = Etiquetas
filter-bar-task-index = Índice
filter-bar-task-scan = Escanear
filter-bar-task-download = Descargar
filter-bar-task-drawing = Dibujos
filter-bar-state-running = En ejecución
filter-bar-state-paused = En pausa
filter-bar-state-done = Completado
filter-bar-state-failed = Fallido
filter-bar-state-stopped = Detenido
filter-bar-pause = Pausar
filter-bar-resume = Reanudar
filter-bar-stop = Detener
filter-bar-stash = Ocultar selector
filter-bar-colour-lime = Lima
filter-bar-colour-mint = Menta
filter-bar-colour-cyan = Cian
filter-bar-colour-azure = Azur
filter-facets-tip-all =
    { $colour } · { $count } { $count ->
        [one] fondo
       *[other] fondos
    }
filter-facets-tip-static =
    { $colour } · { $count } { $count ->
        [one] imagen
       *[other] imágenes
    }
filter-facets-tip-video =
    { $colour } · { $count } { $count ->
        [one] vídeo
       *[other] vídeos
    }
filter-facets-tip-we =
    { $colour } · { $count } { $count ->
        [one] escena
       *[other] escenas
    }
filter-sentence =
    Mostrando { $type ->
        [hidden] fondos de pantalla
       *[shown] { $type }
    }{ $shape ->
        [hidden] {""}
       *[shown] , { $shape }
    }{ $size ->
        [hidden] {""}
       *[shown] , { $size }
    }{ $folder ->
        [hidden] {""}
       *[shown] {" "}de { $folder }
    }{ $colour ->
        [hidden] {""}
       *[shown] {" "}en { $colour }
    }{ $sort ->
        [hidden] {""}
       *[shown] , { $sort }
    }
filter-sentence-count = { $shown } de { $total }
filter-sentence-type-all = todos los fondos
filter-sentence-type-static = imágenes
filter-sentence-type-video = vídeos
filter-sentence-type-we = escenas
filter-sentence-shape-any = cualquier forma
filter-sentence-shape-wide = anchos
filter-sentence-shape-tall = altos
filter-sentence-size-any = cualquier tamaño
filter-sentence-folder-all = todas las carpetas
filter-sentence-colour-any = cualquier color
filter-sentence-colour-red = rojo
filter-sentence-colour-orange = naranja
filter-sentence-colour-yellow = amarillo
filter-sentence-colour-lime = lima
filter-sentence-colour-green = verde
filter-sentence-colour-mint = menta
filter-sentence-colour-cyan = cian
filter-sentence-colour-azure = azur
filter-sentence-colour-blue = azul
filter-sentence-colour-purple = púrpura
filter-sentence-colour-magenta = magenta
filter-sentence-colour-pink = rosa
filter-sentence-colour-grey = gris
filter-sentence-sort-date = más recientes primero
filter-sentence-sort-recent = aplicados recientemente primero
filter-sentence-sort-color = ordenados por color
filter-sentence-sort-pop = ordenados por contraste de color
filter-sentence-sort-richness = más coloridos primero
filter-sentence-sort-minimalist = más minimalistas primero
filter-sentence-sort-res = mayor resolución primero
filter-sentence-list-type-all = Todos los fondos
filter-sentence-list-type-static = Imágenes
filter-sentence-list-type-video = Vídeos
filter-sentence-list-type-we = Escenas
filter-sentence-list-shape-any = Cualquier forma
filter-sentence-list-shape-wide = Anchos
filter-sentence-list-shape-tall = Altos
filter-sentence-list-size-any = Cualquier tamaño
filter-sentence-list-folder-all = Todas las carpetas
filter-sentence-list-colour-any = Cualquier color

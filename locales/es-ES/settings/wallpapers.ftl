settings-wallpapers-displays-desc = Qué muestra cada pantalla y su colocación.
settings-wallpapers-play = Cómo se reproducen los fondos
settings-wallpapers-play-desc = Motores, su capa y escenas.
settings-wallpapers-transitions-desc = Cómo cambia un fondo al siguiente.
settings-wallpapers-awww-desc = La transición de awww para imágenes.
settings-wallpapers-sound = Sonido
settings-wallpapers-sound-desc = Volumen, y cuándo se aparta el audio del fondo.
settings-wallpapers-pause-desc = Pausa los fondos animados según reglas.
settings-wallpapers-plasma = Pantalla de bloqueo de Plasma
settings-wallpapers-plasma-desc = Qué fondo muestra Plasma al bloquear.
settings-wallpapers-niri = Vista general de Niri
settings-wallpapers-niri-desc = En niri. Un fondo detrás de la vista general.
settings-wallpapers-display-more = Más
settings-wallpapers-lock = Bloquear { $name }
settings-wallpapers-lock-only = Una pantalla bloqueada solo cambia con el multiselector.
settings-wallpapers-layer-background = Fondo
settings-wallpapers-gpu-hint = Vuelve a Automático
settings-wallpapers-timeout-hint = Para imágenes muy grandes
settings-wallpapers-animated = Fondos animados
settings-wallpapers-scenes = Escenas
settings-wallpapers-scenes-hint = Límite FPS · escala
settings-wallpapers-particles-hint = Solo escenas
settings-wallpapers-preview-hint = Frecuencia
settings-wallpapers-primary-blank = la primera disponible
settings-wallpapers-colours-every-hint = Cada transición usa estos colores siempre que se reproduce, también con Aleatorio o cuando está fijada en una tarjeta.
settings-wallpapers-colour-slot = { $transition }: { $slot }
settings-wallpapers-colours-unfollowed = Aún no hay colores del tema, así que se usan los originales
settings-wallpapers-wave = Onda
settings-wallpapers-wave-hint = Ancho × alto
settings-wallpapers-position-hint = center, top-left o 0.5,0.5
settings-wallpapers-bezier-hint = x1,y1,x2,y2
settings-wallpapers-bezier-blank = predeterminado de awww
settings-wallpapers-invert-hint = Invierte el eje Y del origen
settings-wallpapers-preparing = Preparación
settings-wallpapers-prepare = Preparar
settings-wallpapers-pack-blank = Ninguno aún
settings-wallpapers-drawing-blocked = Dibujo no disponible. Elige primero los archivos de procesado.
settings-wallpapers-volume = Volumen
settings-wallpapers-other-apps = Otras apps
settings-wallpapers-pause-apps = Se pausa mientras se ejecutan las apps de la lista.
settings-wallpapers-pause-none = No hay ninguna regla de pausa activa.
settings-wallpapers-process-hint = Admite * y ?
settings-wallpapers-process-action = Elegir
settings-wallpapers-process-blank = ninguno aún
settings-wallpapers-resume-hint = Tras terminar la última regla
settings-wallpapers-scope-all = todas las pantallas
settings-wallpapers-scope-display = la pantalla de la ventana
settings-wallpapers-rule-fullscreen = ventanas a pantalla completa
settings-wallpapers-rule-maximised = ventanas maximizadas
settings-wallpapers-rule-focused = ventanas enfocadas
settings-wallpapers-rule-full-width = columnas de ancho completo
settings-wallpapers-plasma-left = queda en manos de Plasma
settings-wallpapers-plasma-static = muestra una imagen fija
settings-wallpapers-plasma-follow = sigue el último fondo aplicado
settings-wallpapers-plasma-off-row = Sin gestionar deja Plasma como está.
settings-wallpapers-image-hint = Ruta absoluta, o que empiece por ~/
settings-wallpapers-image-blank = sin imagen
settings-wallpapers-dynamic-hint = El fotograma es una imagen muda
settings-wallpapers-niri-off = Desactivada. La vista general mantiene el fondo de niri.
settings-wallpapers-source = Origen
settings-wallpapers-look = Aspecto
settings-wallpapers-source-blank = último fondo
settings-wallpapers-blur = Desenfocar el fondo
settings-wallpapers-radii = Radio de desenfoque
settings-wallpapers-radii-hint = Imágenes · vídeos · escenas
settings-wallpapers-dim-hint = 0 nada, 100 negro
settings-wallpapers-transitions-off = Desactivado. Los fondos cortan directamente al siguiente, salvo que su tarjeta fije una transición.
settings-wallpapers-transitions-off-foot = Activa las transiciones para elegir la vista previa, las pantallas y la calidad de arena.
settings-wallpapers-awww-none = Las imágenes cambian con { $type }.
settings-wallpapers-awww-no-type = ninguna transición
settings-wallpapers-sound-muted = El audio de los fondos está silenciado.
settings-wallpapers-displays-say = { $state ->
        [none] Ninguna pantalla bloqueada.
        [one] { $names } está bloqueada.
        [some] { $names } están bloqueadas.
       *[detecting] Detectando pantallas.
    } Sin colocación propia, las pantallas usan { $fill }.
settings-wallpapers-play-say = Imágenes con { $backend }, vídeos con { $val }Vulkan{ $end }, en la capa { $layer }.
settings-wallpapers-awww-say = Imágenes con { $type } y filtro { $filter }, en { $duration }.
settings-wallpapers-sound-say = El audio de los fondos suena a { $volume }{ $duck ->
        [yes] { " " }y se pausa si otra app reproduce sonido.
       *[no] .
    }
settings-wallpapers-pause-say = Pausa con { $rules } en { $scope }{ $apps ->
        [yes] , y con apps de la lista.
       *[no] .
    }
settings-wallpapers-pause-blind = { $blind ->
        [some] Este compositor no informa de todos los estados de ventana que necesitan tus reglas, así que algunas no pueden pausar los fondos.
       *[all] Este compositor no informa del estado de las ventanas, así que las reglas de ventana no pueden pausar los fondos.
    } { $apps ->
        [yes] Las apps de la lista sí lo hacen.
       *[no] La pausa por aplicaciones en ejecución sigue funcionando, pero está desactivada.
    }
settings-wallpapers-pause-rules = { $count } reglas
settings-wallpapers-plasma-say = { $state ->
        [off] La pantalla de bloqueo { $mode }.
        [static] La pantalla de bloqueo { $mode }: { $image }.
       *[follow] La pantalla de bloqueo { $mode }, escenas como { $scenes ->
        [live] render en vivo.
       *[poster] fotograma fijo.
    }
    }
settings-wallpapers-niri-say = Muestra { $source ->
       *[current] el fondo actual
        [own] su propio origen
        [stationary] un fondo fijo
    }{ $blur ->
        [yes] , desenfocado
       *[no] { "" }
    }, atenuado { $dim }{ $auto ->
        [yes] , recoloreado
       *[no] { "" }
    }.
settings-wallpapers-device-hint = Automático prueba CUDA, WebGPU y luego el procesador
settings-wallpapers-pack-gpu = Necesita una tarjeta gráfica
settings-wallpapers-pack-light = Archivos más ligeros, funcionan en cualquier equipo
settings-wallpapers-device-gpu-hint = Automático prueba CUDA y luego WebGPU
settings-wallpapers-device-cpu-hint = Aceptaste el coste de memoria. Automático usaría una tarjeta gráfica si aparece una
settings-wallpapers-no-gpu-say = Los fondos no se preparan: ninguna tarjeta gráfica puede ejecutar estos archivos de procesamiento.
settings-wallpapers-no-gpu-found = CUDA y WebGPU no encontraron ningún dispositivo utilizable.
settings-wallpapers-no-gpu-choose = Elige una de las dos opciones de abajo.
settings-wallpapers-no-gpu-title = Ninguna tarjeta gráfica puede preparar fondos con estos archivos
settings-wallpapers-processor = Usar el procesador
settings-wallpapers-processor-hint = Mismo resultado. Necesita hasta { $memory } GB de memoria libre y hasta { $seconds } segundos por fondo.
settings-wallpapers-light = Archivos de procesamiento más ligeros
settings-wallpapers-light-hint = Instala skwd-drawing-model-light. Contornos del sujeto más toscos, hasta { $memory } GB de memoria.
settings-wallpapers-light-installed = Cambia al skwd-drawing-model-light instalado y prepara tus fondos con él. Contornos del sujeto más toscos, hasta { $memory } GB de memoria.
settings-wallpapers-files-desc = Los modelos que preparan los fondos, dónde se ejecutan y cuánta memoria pueden usar.
settings-wallpapers-preparing-say = Prepara { $scope }, { $battery ->
        [yes] también con batería
       *[no] no con batería
    }; { $auto ->
        [yes] los fondos nuevos se preparan automáticamente.
       *[no] los fondos nuevos esperan hasta que los prepares.
    }
settings-wallpapers-scope-selected-phrase = el fondo seleccionado
settings-wallpapers-scope-view-phrase = los fondos de la vista actual
settings-wallpapers-processor-ask = ¿Preparar en el procesador?
settings-wallpapers-processor-cost = Cada fondo usa hasta { $memory } GB de memoria y hasta { $seconds } segundos mientras se prepara. Otros programas pueden ralentizarse o cerrarse si se acaba la memoria. Puedes volver atrás cuando quieras.
settings-wallpapers-processor-cancel = Cancelar
settings-wallpapers-slow-say = Los archivos de procesamiento están bien, pero este procesador tardó más de { $seconds } segundos en comprobarlos.
settings-wallpapers-slow-memory = Causa probable: solo había { $free } GB de memoria libre para esta comprobación, que necesita unos { $needed } GB en el procesador.
settings-wallpapers-slow-cores = Causa probable: este procesador tiene { $cores } núcleos y estos archivos necesitan { $minimum } o más para terminar a tiempo.
settings-wallpapers-slow-unknown = Nada de lo medido en este equipo explica por qué.
settings-wallpapers-slow-memory-fix = Usa una tarjeta gráfica si este equipo tiene una. Si no, cierra otros programas y vuelve a intentarlo.
settings-wallpapers-slow-cores-fix = Usa una tarjeta gráfica si este equipo tiene una.
settings-wallpapers-slow-unknown-fix = Usa una tarjeta gráfica si este equipo tiene una. Si no, volver a intentarlo puede ayudar.
settings-wallpapers-slow-contact = Si sigue fallando, pregunta al desarrollador en Discord: { $link }
settings-wallpapers-preparation = Preparación
settings-wallpapers-preparation-desc = Deja los fondos listos para las transiciones hechas a partir de ellos.
settings-wallpapers-preparation-say = { $state ->
        [empty] Todavía no se puede preparar ningún fondo.
        [stale] { $ready } de { $total } fondos están listos para { $sides }. { $stale } necesitan prepararse de nuevo tras un cambio de modelo.
       *[ready] { $ready } de { $total } fondos están listos para { $sides }.
    }
settings-wallpapers-sides-both = Dibujo y El sujeto primero
settings-wallpapers-sides-drawing = Dibujo
settings-wallpapers-sides-subject-first = El sujeto primero
settings-wallpapers-preparation-counting = Contando fondos preparados.
settings-wallpapers-preparation-uncounted = No se pudieron contar los fondos preparados.
settings-wallpapers-plan = { $reason ->
        [not_prepared] Este fondo no está preparado
        [stale] El dibujo de este fondo está desactualizado
        [source_unavailable] No se puede leer el archivo de este fondo
        [disabled] Las transiciones están desactivadas
       *[other] Este fondo no puede reproducir { $wanted } ahora mismo
    }{ $cut ->
        [yes] , así que corta directamente.
       *[no] , así que reproduce { $played }.
    }
settings-wallpapers-preview-stands-in = { $cut ->
        [yes] La vista previa no puede reproducir { $shader } y Si no es Ninguna, así que se queda quieta.
       *[no] La vista previa no puede reproducir { $shader }, así que repite { $otherwise }.
    }

settings-wallpapers-preview-prepared = La vista previa usa dos imágenes de ejemplo preparadas.
settings-wallpapers-transitions-kept = { $kind ->
        [random] Cada cambio usa un efecto aleatorio.
       *[shader] Los cambios reproducen { $effect }.
    }
settings-wallpapers-prepare-now = Preparar ahora
settings-wallpapers-colours-hint = Del tema o propios
settings-wallpapers-colours-for = Para { $transition }
settings-wallpapers-scope-view = Vista actual · { $count }
settings-wallpapers-memory-hint = Si se supera, Automático reintenta en el procesador
settings-wallpapers-memory-gpu-hint = Si se supera, la preparación de ese fondo se detiene
settings-wallpapers-memory-integrated = Los gráficos integrados necesitan hasta { $memory } GB de memoria libre
settings-wallpapers-memory-cpu-hint = Aumentado para el procesador; si se supera, la preparación de ese fondo se detiene

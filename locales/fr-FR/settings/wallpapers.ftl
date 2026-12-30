settings-wallpapers-displays-desc = Ce que chaque écran affiche et son placement.
settings-wallpapers-play = Lecture des fonds d’écran
settings-wallpapers-play-desc = Moteurs, couche d’affichage et scènes.
settings-wallpapers-transitions-desc = Comment un fond d’écran passe au suivant.
settings-wallpapers-awww-desc = La transition d’awww pour les images.
settings-wallpapers-sound = Son
settings-wallpapers-sound-desc = Volume, et quand l’audio du fond s’efface.
settings-wallpapers-pause-desc = Mettre en pause les fonds animés selon une règle.
settings-wallpapers-plasma = Écran de verrouillage Plasma
settings-wallpapers-plasma-desc = Le fond affiché par Plasma une fois verrouillé.
settings-wallpapers-niri = Vue d’ensemble Niri
settings-wallpapers-niri-desc = Sur niri. Un fond derrière la vue d’ensemble.
settings-wallpapers-display-more = Plus
settings-wallpapers-lock = Verrouiller { $name }
settings-wallpapers-lock-only = Un écran verrouillé ne change que par le multisélecteur.
settings-wallpapers-layer-background = Arrière-plan
settings-wallpapers-gpu-hint = Revient à Automatique
settings-wallpapers-timeout-hint = Pour les très grandes images
settings-wallpapers-animated = Fonds animés
settings-wallpapers-scenes = Scènes
settings-wallpapers-scenes-hint = Limite FPS · mise à l’échelle
settings-wallpapers-particles-hint = Scènes uniquement
settings-wallpapers-preview-hint = Fréquence d’images
settings-wallpapers-primary-blank = premier disponible
settings-wallpapers-colours-every-hint = Chaque transition utilise ces couleurs dès qu’elle est jouée, y compris avec Aléatoire ou quand elle est épinglée sur une carte.
settings-wallpapers-colour-slot = { $transition } : { $slot }
settings-wallpapers-colours-unfollowed = Pas encore de couleurs du thème, donc les originales sont utilisées
settings-wallpapers-wave = Vague
settings-wallpapers-wave-hint = Largeur × hauteur
settings-wallpapers-position-hint = center, top-left ou 0.5,0.5
settings-wallpapers-bezier-hint = x1,y1,x2,y2
settings-wallpapers-bezier-blank = défaut d’awww
settings-wallpapers-invert-hint = Inverse l’axe Y de l’origine
settings-wallpapers-preparing = Préparation
settings-wallpapers-prepare = Préparer
settings-wallpapers-pack-blank = Aucun pour l’instant
settings-wallpapers-drawing-blocked = Dessin indisponible. Choisissez d’abord les fichiers de traitement.
settings-wallpapers-volume = Volume
settings-wallpapers-other-apps = Autres applications
settings-wallpapers-pause-apps = Pause tant que les applications listées tournent.
settings-wallpapers-pause-none = Aucune règle de pause active.
settings-wallpapers-process-hint = * et ? acceptés
settings-wallpapers-process-action = Choisir
settings-wallpapers-process-blank = aucun pour l’instant
settings-wallpapers-resume-hint = Après la fin de la dernière règle
settings-wallpapers-scope-all = tous les écrans
settings-wallpapers-scope-display = l’écran de la fenêtre
settings-wallpapers-rule-fullscreen = les fenêtres plein écran
settings-wallpapers-rule-maximised = les fenêtres maximisées
settings-wallpapers-rule-focused = les fenêtres actives
settings-wallpapers-rule-full-width = les colonnes pleine largeur
settings-wallpapers-plasma-left = reste géré par Plasma
settings-wallpapers-plasma-static = affiche une image fixe
settings-wallpapers-plasma-follow = suit le dernier fond appliqué
settings-wallpapers-plasma-off-row = Non géré laisse Plasma tranquille.
settings-wallpapers-image-hint = Chemin absolu, ou commençant par ~/
settings-wallpapers-image-blank = aucune image
settings-wallpapers-dynamic-hint = Image d’affiche : une image muette
settings-wallpapers-niri-off = Désactivé. La vue d’ensemble garde le fond de niri.
settings-wallpapers-source = Source
settings-wallpapers-look = Aspect
settings-wallpapers-source-blank = dernier fond
settings-wallpapers-blur = Flouter le fond
settings-wallpapers-radii = Rayon du flou
settings-wallpapers-radii-hint = Images · vidéos · scènes
settings-wallpapers-dim-hint = 0 aucun, 100 noir
settings-wallpapers-transitions-off = Désactivé. Les fonds d'écran passent directement au suivant, sauf si leur carte fixe une transition.
settings-wallpapers-transitions-off-foot = Activez les transitions pour choisir l’aperçu, les écrans et la qualité du sable.
settings-wallpapers-awww-none = Les images changent avec { $type }.
settings-wallpapers-awww-no-type = aucune transition
settings-wallpapers-sound-muted = L’audio des fonds est coupé.
settings-wallpapers-displays-say = { $state ->
        [none] Aucun écran verrouillé.
        [one] { $names } est verrouillé.
        [some] { $names } sont verrouillés.
       *[detecting] Détection des écrans.
    } Sans placement propre, les écrans utilisent { $fill }.
settings-wallpapers-play-say = Images avec { $backend }, vidéos avec { $val }Vulkan{ $end }, sur la couche { $layer }.
settings-wallpapers-awww-say = Images en { $type } avec le filtre { $filter }, sur { $duration }.
settings-wallpapers-sound-say = L’audio des fonds joue à { $volume }{ $duck ->
        [yes] { " " }et s’arrête quand une autre app émet du son.
       *[no] .
    }
settings-wallpapers-pause-say = Pause sur { $rules } sur { $scope }{ $apps ->
        [yes] , et pour les applis listées.
       *[no] .
    }
settings-wallpapers-pause-blind = { $blind ->
        [some] Ce compositeur ne signale pas tous les états de fenêtre dont vos règles ont besoin : certaines règles ne peuvent donc pas mettre les fonds en pause.
       *[all] Ce compositeur ne signale pas l’état des fenêtres : les règles de fenêtre ne peuvent donc pas mettre les fonds en pause.
    } { $apps ->
        [yes] Les applications listées le font toujours.
       *[no] La pause selon les applications en cours fonctionne toujours, mais elle est désactivée.
    }
settings-wallpapers-pause-rules = { $count } règles de fenêtre
settings-wallpapers-plasma-say = { $state ->
        [off] L’écran de verrouillage { $mode }.
        [static] L’écran de verrouillage { $mode } : { $image }.
       *[follow] L’écran de verrouillage { $mode }, scènes en { $scenes ->
        [live] rendu direct.
       *[poster] image d’affiche.
    }
    }
settings-wallpapers-niri-say = Affiche { $source ->
       *[current] le fond actuel
        [own] sa propre source
        [stationary] un fond fixe
    }{ $blur ->
        [yes] , flouté
       *[no] { "" }
    }, assombri à { $dim }{ $auto ->
        [yes] , recoloré
       *[no] { "" }
    }.
settings-wallpapers-device-hint = Automatique essaie CUDA, WebGPU, puis le processeur
settings-wallpapers-pack-gpu = Nécessite une carte graphique
settings-wallpapers-pack-light = Fichiers plus légers, fonctionnent partout
settings-wallpapers-device-gpu-hint = Automatique essaie CUDA, puis WebGPU
settings-wallpapers-device-cpu-hint = Vous avez accepté le coût en mémoire. Automatique utiliserait une carte graphique si elle apparaît
settings-wallpapers-no-gpu-say = Les fonds d'écran ne sont pas préparés : aucune carte graphique ne peut exécuter ces fichiers de traitement.
settings-wallpapers-no-gpu-found = CUDA et WebGPU n'ont trouvé aucun appareil utilisable.
settings-wallpapers-no-gpu-choose = Choisissez l'une des deux solutions ci-dessous.
settings-wallpapers-no-gpu-title = Aucune carte graphique ne peut préparer les fonds d'écran avec ces fichiers
settings-wallpapers-processor = Utiliser le processeur
settings-wallpapers-processor-hint = Même résultat. Nécessite jusqu'à { $memory } Go de mémoire libre et jusqu'à { $seconds } secondes par fond d'écran.
settings-wallpapers-light = Fichiers de traitement plus légers
settings-wallpapers-light-hint = Installez skwd-drawing-model-light. Contours du sujet plus grossiers, jusqu'à { $memory } Go de mémoire.
settings-wallpapers-light-installed = Passe au skwd-drawing-model-light installé et prépare vos fonds d'écran avec. Contours du sujet plus grossiers, jusqu'à { $memory } Go de mémoire.
settings-wallpapers-files-desc = Les modèles qui préparent les fonds d'écran, où ils s'exécutent et combien de mémoire ils peuvent utiliser.
settings-wallpapers-preparing-say = Prépare { $scope }, { $battery ->
        [yes] aussi sur batterie
       *[no] pas sur batterie
    }; { $auto ->
        [yes] les nouveaux fonds d'écran sont préparés automatiquement.
       *[no] les nouveaux fonds d'écran attendent que vous les prépariez.
    }
settings-wallpapers-scope-selected-phrase = le fond d'écran sélectionné
settings-wallpapers-scope-view-phrase = les fonds d'écran de la vue actuelle
settings-wallpapers-processor-ask = Préparer sur le processeur ?
settings-wallpapers-processor-cost = Chaque fond d'écran prend jusqu'à { $memory } Go de mémoire et jusqu'à { $seconds } secondes pendant sa préparation. D'autres programmes peuvent ralentir ou se fermer si la mémoire manque. Vous pouvez revenir en arrière à tout moment.
settings-wallpapers-processor-cancel = Annuler
settings-wallpapers-slow-say = Les fichiers de traitement sont corrects, mais ce processeur a mis plus de { $seconds } secondes à les vérifier.
settings-wallpapers-slow-memory = Cause probable : seulement { $free } Go de mémoire étaient libres pour cette vérification, qui demande environ { $needed } Go sur le processeur.
settings-wallpapers-slow-cores = Cause probable : ce processeur a { $cores } cœurs, et ces fichiers en demandent { $minimum } ou plus pour finir à temps.
settings-wallpapers-slow-unknown = Rien de ce qui a été mesuré sur cet ordinateur n'explique pourquoi.
settings-wallpapers-slow-memory-fix = Utilisez une carte graphique si cet ordinateur en a une. Sinon, fermez d'autres programmes et réessayez.
settings-wallpapers-slow-cores-fix = Utilisez une carte graphique si cet ordinateur en a une.
settings-wallpapers-slow-unknown-fix = Utilisez une carte graphique si cet ordinateur en a une. Sinon, réessayer peut aider.
settings-wallpapers-slow-contact = Si l'échec se répète, demandez au développeur sur Discord : { $link }
settings-wallpapers-preparation = Préparation
settings-wallpapers-preparation-desc = Prépare les fonds d'écran pour les transitions créées à partir d'eux.
settings-wallpapers-preparation-say = { $state ->
        [empty] Aucun fond d'écran ne peut encore être préparé.
        [stale] { $ready } fonds d'écran sur { $total } sont prêts pour { $sides }. { $stale } doivent être préparés à nouveau après un changement de modèle.
       *[ready] { $ready } fonds d'écran sur { $total } sont prêts pour { $sides }.
    }
settings-wallpapers-sides-both = Dessin et Sujet d'abord
settings-wallpapers-sides-drawing = Dessin
settings-wallpapers-sides-subject-first = Sujet d'abord
settings-wallpapers-preparation-counting = Décompte des fonds d'écran préparés.
settings-wallpapers-preparation-uncounted = Impossible de compter les fonds d'écran préparés.
settings-wallpapers-plan = { $reason ->
        [not_prepared] Ce fond d'écran n'est pas préparé
        [stale] Le dessin de ce fond d'écran est périmé
        [source_unavailable] Le fichier de ce fond d'écran est illisible
        [disabled] Les transitions sont désactivées
       *[other] Ce fond d'écran ne peut pas jouer { $wanted } pour l'instant
    }{ $cut ->
        [yes] , donc il apparaît sans transition.
       *[no] , donc il joue { $played }.
    }
settings-wallpapers-preview-stands-in = { $cut ->
        [yes] L'aperçu ne peut pas jouer { $shader }, et Sinon vaut Aucune, donc il reste immobile.
       *[no] L'aperçu ne peut pas jouer { $shader }, donc il boucle sur { $otherwise }.
    }

settings-wallpapers-preview-prepared = L’aperçu utilise deux images d’exemple préparées.
settings-wallpapers-transitions-kept = { $kind ->
        [random] Effet aléatoire à chaque changement.
       *[shader] Effet joué : { $effect }.
    }
settings-wallpapers-prepare-now = Préparer maintenant
settings-wallpapers-colours-hint = Du thème ou les vôtres
settings-wallpapers-colours-for = Pour { $transition }
settings-wallpapers-scope-view = Vue actuelle · { $count }
settings-wallpapers-memory-hint = Au-delà, Automatique réessaie sur le processeur
settings-wallpapers-memory-gpu-hint = Au-delà, la préparation de ce fond d'écran s'arrête
settings-wallpapers-memory-integrated = Les graphiques intégrés nécessitent jusqu'à { $memory } Go de mémoire libre
settings-wallpapers-memory-cpu-hint = Relevée pour le processeur ; au-delà, la préparation de ce fond d'écran s'arrête

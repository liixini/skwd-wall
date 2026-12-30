settings-wallpapers-displays-desc = Vad varje skärm visar och hur den placeras.
settings-wallpapers-play = Så spelas bakgrunder
settings-wallpapers-play-desc = Motorer, deras lager och scener.
settings-wallpapers-transitions-desc = Hur en bakgrund övergår i nästa.
settings-wallpapers-awww-desc = Övergången awww spelar för bilder.
settings-wallpapers-sound = Ljud
settings-wallpapers-sound-desc = Volym, och när bakgrundsljudet viker undan.
settings-wallpapers-pause-desc = Pausa animerade bakgrunder när en regel uppfylls.
settings-wallpapers-plasma = Plasmas låsskärm
settings-wallpapers-plasma-desc = Vilken bakgrund Plasma visar när skärmen är låst.
settings-wallpapers-niri = Niri-översikt
settings-wallpapers-niri-desc = Visas på niri. En bakgrund bakom översikten.
settings-wallpapers-display-more = Mer
settings-wallpapers-lock = Lås { $name }
settings-wallpapers-lock-only = En låst skärm ändras bara genom multiväljaren.
settings-wallpapers-layer-background = Bakgrund
settings-wallpapers-gpu-hint = Faller tillbaka på Automatisk
settings-wallpapers-timeout-hint = För mycket stora bilder
settings-wallpapers-animated = Animerade bakgrunder
settings-wallpapers-scenes = Scener
settings-wallpapers-scenes-hint = FPS-tak · skalning
settings-wallpapers-particles-hint = Bara scener
settings-wallpapers-preview-hint = Bildfrekvens
settings-wallpapers-primary-blank = första tillgängliga
settings-wallpapers-colours-every-hint = Varje övergång använder de här färgerna när den spelas, även med Slumpad eller när den är fäst på ett kort.
settings-wallpapers-colour-slot = { $transition }: { $slot }
settings-wallpapers-colours-unfollowed = Inga temafärger än, så originalen spelas
settings-wallpapers-wave = Våg
settings-wallpapers-wave-hint = Bredd × höjd
settings-wallpapers-position-hint = center, top-left eller 0.5,0.5
settings-wallpapers-bezier-hint = x1,y1,x2,y2
settings-wallpapers-bezier-blank = awwws standard
settings-wallpapers-invert-hint = Vänder ursprungets Y-axel
settings-wallpapers-preparing = Förberedelse
settings-wallpapers-prepare = Förbered
settings-wallpapers-pack-blank = Inga än
settings-wallpapers-drawing-blocked = Teckning är inte tillgänglig. Välj bearbetningsfiler först.
settings-wallpapers-volume = Volym
settings-wallpapers-other-apps = Andra appar
settings-wallpapers-pause-apps = Pausar medan listade appar körs.
settings-wallpapers-pause-none = Ingen pausregel är på.
settings-wallpapers-process-hint = * och ? matchar
settings-wallpapers-process-action = Välj
settings-wallpapers-process-blank = inga än
settings-wallpapers-resume-hint = När sista regeln släppt
settings-wallpapers-scope-all = alla skärmar
settings-wallpapers-scope-display = fönstrets skärm
settings-wallpapers-rule-fullscreen = helskärmsfönster
settings-wallpapers-rule-maximised = maximerade fönster
settings-wallpapers-rule-focused = fönster i fokus
settings-wallpapers-rule-full-width = kolumner i full bredd
settings-wallpapers-plasma-left = lämnas till Plasma
settings-wallpapers-plasma-static = visar en fast bild
settings-wallpapers-plasma-follow = följer den senast tillämpade bakgrunden
settings-wallpapers-plasma-off-row = Ohanterad lämnar Plasma i fred.
settings-wallpapers-image-hint = Absolut sökväg, eller en som börjar med ~/
settings-wallpapers-image-blank = ingen bild
settings-wallpapers-dynamic-hint = Stillbilden är en tyst bild
settings-wallpapers-niri-off = Av. Översikten behåller niris egen bakgrund.
settings-wallpapers-source = Källa
settings-wallpapers-look = Utseende
settings-wallpapers-source-blank = senaste bakgrunden
settings-wallpapers-blur = Gör bakgrunden suddig
settings-wallpapers-radii = Oskärperadie
settings-wallpapers-radii-hint = Bilder · videor · scener
settings-wallpapers-dim-hint = 0 ingen, 100 svart
settings-wallpapers-transitions-off = Av. Bakgrunder klipper direkt till nästa, om inte deras kort anger en övergång.
settings-wallpapers-transitions-off-foot = Slå på övergångar för att välja förhandsvisning, skärmar och sandkvalitet.
settings-wallpapers-awww-none = Bilder byts med { $type }.
settings-wallpapers-awww-no-type = ingen övergång
settings-wallpapers-sound-muted = Bakgrundsljudet är tystat.
settings-wallpapers-displays-say = { $state ->
        [none] Ingen skärm är låst.
        [one] { $names } är låst.
        [some] { $names } är låsta.
       *[detecting] Söker efter skärmar.
    } Skärmar utan egen placering använder { $fill }.
settings-wallpapers-play-say = Bilder använder { $backend }, videor { $val }Vulkan{ $end }, på lagret { $layer }.
settings-wallpapers-awww-say = Bilder spelar { $type } med filtret { $filter }, över { $duration }.
settings-wallpapers-sound-say = Bakgrundsljudet spelas på { $volume }{ $duck ->
        [yes] { " " }och pausas när andra appar spelar ljud.
       *[no] .
    }
settings-wallpapers-pause-say = Pausar vid { $rules } på { $scope }{ $apps ->
        [yes] , och för listade appar.
       *[no] .
    }
settings-wallpapers-pause-blind = { $blind ->
        [some] Den här kompositorn rapporterar inte alla fönstertillstånd som dina regler behöver, så vissa regler kan inte pausa bakgrunder.
       *[all] Den här kompositorn rapporterar inte fönstertillstånd, så fönsterregler kan inte pausa bakgrunder.
    } { $apps ->
        [yes] Listade appar gör det fortfarande.
       *[no] Paus för appar som körs fungerar fortfarande, men är av.
    }
settings-wallpapers-pause-rules = { $count } fönsterregler
settings-wallpapers-plasma-say = { $state ->
        [off] Låsskärmen { $mode }.
        [static] Låsskärmen { $mode }: { $image }.
       *[follow] Låsskärmen { $mode }, scener som { $scenes ->
        [live] direktrendering.
       *[poster] stillbild.
    }
    }
settings-wallpapers-niri-say = Visar { $source ->
       *[current] den aktuella bakgrunden
        [own] sin egen källa
        [stationary] en fast bakgrund
    }{ $blur ->
        [yes] , suddig
       *[no] { "" }
    }, dämpad { $dim }{ $auto ->
        [yes] , omfärgad
       *[no] { "" }
    }.
settings-wallpapers-device-hint = Automatiskt provar CUDA, WebGPU, sedan processorn
settings-wallpapers-pack-gpu = Kräver ett grafikkort
settings-wallpapers-pack-light = Lättare filer, körs överallt
settings-wallpapers-device-gpu-hint = Automatiskt provar CUDA, sedan WebGPU
settings-wallpapers-device-cpu-hint = Du har godkänt minnesåtgången. Automatiskt skulle använda ett grafikkort om ett dyker upp
settings-wallpapers-no-gpu-say = Bakgrunder förbereds inte: inget grafikkort kan köra de här bearbetningsfilerna.
settings-wallpapers-no-gpu-found = CUDA och WebGPU hittade ingen användbar enhet.
settings-wallpapers-no-gpu-choose = Välj ett av de två sätten nedan.
settings-wallpapers-no-gpu-title = Inget grafikkort kan förbereda bakgrunder med de här filerna
settings-wallpapers-processor = Använd processorn
settings-wallpapers-processor-hint = Samma resultat. Kräver upp till { $memory } GB ledigt minne och upp till { $seconds } sekunder per bakgrund.
settings-wallpapers-light = Lättare bearbetningsfiler
settings-wallpapers-light-hint = Installera skwd-drawing-model-light. Grövre motivkonturer, upp till { $memory } GB minne.
settings-wallpapers-light-installed = Byter till det installerade skwd-drawing-model-light och förbereder dina bakgrunder med det. Grövre motivkonturer, upp till { $memory } GB minne.
settings-wallpapers-files-desc = Modellerna som förbereder bakgrunder, var de körs och hur mycket minne de får använda.
settings-wallpapers-preparing-say = Förbereder { $scope }, { $battery ->
        [yes] även på batteri
       *[no] inte på batteri
    }; { $auto ->
        [yes] nya bakgrunder förbereds automatiskt.
       *[no] nya bakgrunder väntar tills du förbereder dem.
    }
settings-wallpapers-scope-selected-phrase = den valda bakgrunden
settings-wallpapers-scope-view-phrase = bakgrunderna i den aktuella vyn
settings-wallpapers-processor-ask = Förbered på processorn?
settings-wallpapers-processor-cost = Varje bakgrund tar upp till { $memory } GB minne och upp till { $seconds } sekunder medan den förbereds. Andra program kan bli långsamma eller stängas om minnet tar slut. Du kan byta tillbaka när som helst.
settings-wallpapers-processor-cancel = Avbryt
settings-wallpapers-slow-say = Bearbetningsfilerna är hela, men den här processorn behövde mer än { $seconds } sekunder för att kontrollera dem.
settings-wallpapers-slow-memory = Trolig orsak: bara { $free } GB minne var ledigt för kontrollen, som behöver ungefär { $needed } GB på processorn.
settings-wallpapers-slow-cores = Trolig orsak: processorn har { $cores } kärnor, och de här filerna behöver { $minimum } eller fler för att hinna klart.
settings-wallpapers-slow-unknown = Inget som mättes på datorn förklarar varför.
settings-wallpapers-slow-memory-fix = Använd ett grafikkort om datorn har ett. Annars stänger du andra program och försöker igen.
settings-wallpapers-slow-cores-fix = Använd ett grafikkort om datorn har ett.
settings-wallpapers-slow-unknown-fix = Använd ett grafikkort om datorn har ett. Annars kan det hjälpa att försöka igen.
settings-wallpapers-slow-contact = Om det fortsätter att misslyckas kan du fråga utvecklaren på Discord: { $link }
settings-wallpapers-preparation = Förberedelse
settings-wallpapers-preparation-desc = Gör bakgrunder redo för övergångar som skapas ur dem.
settings-wallpapers-preparation-say = { $state ->
        [empty] Inga bakgrunder kan förberedas än.
        [stale] { $ready } av { $total } bakgrunder är redo för { $sides }. { $stale } behöver förberedas igen efter ett modellbyte.
       *[ready] { $ready } av { $total } bakgrunder är redo för { $sides }.
    }
settings-wallpapers-sides-both = Teckning och Motivet först
settings-wallpapers-sides-drawing = Teckning
settings-wallpapers-sides-subject-first = Motivet först
settings-wallpapers-preparation-counting = Räknar förberedda bakgrunder.
settings-wallpapers-preparation-uncounted = Kunde inte räkna förberedda bakgrunder.
settings-wallpapers-plan = { $reason ->
        [not_prepared] Den här bakgrunden är inte förberedd
        [stale] Teckningen för den här bakgrunden är inaktuell
        [source_unavailable] Filen för den här bakgrunden kan inte läsas
        [disabled] Övergångar är avstängda
       *[other] Den här bakgrunden kan inte spela { $wanted } just nu
    }{ $cut ->
        [yes] , så den klipper direkt in.
       *[no] , så den spelar { $played }.
    }
settings-wallpapers-preview-stands-in = { $cut ->
        [yes] Förhandsvisningen kan inte spela { $shader }, och Annars är Ingen, så den står still.
       *[no] Förhandsvisningen kan inte spela { $shader }, så den loopar { $otherwise }.
    }

settings-wallpapers-preview-prepared = Förhandsvisningen använder två förberedda exempelbilder.
settings-wallpapers-transitions-kept = { $kind ->
        [random] Varje byte väljer en slumpad effekt.
       *[shader] Byten spelar { $effect }.
    }
settings-wallpapers-prepare-now = Förbered nu
settings-wallpapers-colours-hint = Från temat eller egna
settings-wallpapers-colours-for = För { $transition }
settings-wallpapers-scope-view = Aktuell vy · { $count }
settings-wallpapers-memory-hint = Över gränsen försöker Automatiskt igen på processorn
settings-wallpapers-memory-gpu-hint = Över gränsen stoppas förberedelsen för den bakgrunden
settings-wallpapers-memory-integrated = Integrerad grafik kräver upp till { $memory } GB ledigt minne
settings-wallpapers-memory-cpu-hint = Höjd för processorn; över gränsen stoppas förberedelsen för den bakgrunden

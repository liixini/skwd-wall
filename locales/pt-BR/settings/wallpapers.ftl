settings-wallpapers-displays-desc = O que cada tela mostra e sua posição.
settings-wallpapers-play = Como os papéis de parede tocam
settings-wallpapers-play-desc = Motores, a camada deles e cenas.
settings-wallpapers-transitions-desc = Como um papel de parede muda para o próximo.
settings-wallpapers-awww-desc = A transição do awww para imagens.
settings-wallpapers-sound = Som
settings-wallpapers-sound-desc = Volume, e quando o áudio do papel dá lugar.
settings-wallpapers-pause-desc = Pausa papéis animados por regra.
settings-wallpapers-plasma = Tela de bloqueio do Plasma
settings-wallpapers-plasma-desc = Qual papel o Plasma mostra ao bloquear.
settings-wallpapers-niri = Visão geral do Niri
settings-wallpapers-niri-desc = No niri. Um fundo atrás da visão geral.
settings-wallpapers-display-more = Mais
settings-wallpapers-lock = Bloquear { $name }
settings-wallpapers-lock-only = Uma tela bloqueada só muda pelo multisseletor.
settings-wallpapers-layer-background = Fundo
settings-wallpapers-gpu-hint = Volta para Automático
settings-wallpapers-timeout-hint = Para imagens muito grandes
settings-wallpapers-animated = Papéis animados
settings-wallpapers-scenes = Cenas
settings-wallpapers-scenes-hint = Limite de FPS · escala
settings-wallpapers-particles-hint = Só cenas
settings-wallpapers-preview-hint = Taxa de quadros
settings-wallpapers-primary-blank = a primeira disponível
settings-wallpapers-colours-every-hint = Cada transição usa estas cores sempre que é exibida, também com Aleatória ou quando está fixada em um cartão.
settings-wallpapers-colour-slot = { $transition }: { $slot }
settings-wallpapers-colours-unfollowed = Ainda não há cores do tema, então as originais são usadas
settings-wallpapers-wave = Onda
settings-wallpapers-wave-hint = Largura × altura
settings-wallpapers-position-hint = center, top-left ou 0.5,0.5
settings-wallpapers-bezier-hint = x1,y1,x2,y2
settings-wallpapers-bezier-blank = padrão do awww
settings-wallpapers-invert-hint = Inverte o eixo Y da origem
settings-wallpapers-preparing = Preparação
settings-wallpapers-prepare = Preparar
settings-wallpapers-pack-blank = Nenhum ainda
settings-wallpapers-drawing-blocked = Desenho indisponível. Escolha primeiro os arquivos de processamento.
settings-wallpapers-volume = Volume
settings-wallpapers-other-apps = Outros apps
settings-wallpapers-pause-apps = Pausa enquanto os apps da lista rodam.
settings-wallpapers-pause-none = Nenhuma regra de pausa ativa.
settings-wallpapers-process-hint = Aceita * e ?
settings-wallpapers-process-action = Escolher
settings-wallpapers-process-blank = nenhum ainda
settings-wallpapers-resume-hint = Depois que a última regra termina
settings-wallpapers-scope-all = todas as telas
settings-wallpapers-scope-display = a tela da janela
settings-wallpapers-rule-fullscreen = janelas em tela cheia
settings-wallpapers-rule-maximised = janelas maximizadas
settings-wallpapers-rule-focused = janelas em foco
settings-wallpapers-rule-full-width = colunas de largura total
settings-wallpapers-plasma-left = fica a cargo do Plasma
settings-wallpapers-plasma-static = mostra uma imagem fixa
settings-wallpapers-plasma-follow = segue o último papel aplicado
settings-wallpapers-plasma-off-row = Sem gestão deixa o Plasma como está.
settings-wallpapers-image-hint = Caminho absoluto, ou começando com ~/
settings-wallpapers-image-blank = sem imagem
settings-wallpapers-dynamic-hint = O quadro é uma imagem muda
settings-wallpapers-niri-off = Desativada. A visão geral mantém o fundo do niri.
settings-wallpapers-source = Origem
settings-wallpapers-look = Aparência
settings-wallpapers-source-blank = último papel
settings-wallpapers-blur = Desfocar o fundo
settings-wallpapers-radii = Raio do desfoque
settings-wallpapers-radii-hint = Imagens · vídeos · cenas
settings-wallpapers-dim-hint = 0 nada, 100 preto
settings-wallpapers-transitions-off = Desativado. Os papéis de parede cortam direto para o próximo, a menos que o cartão defina uma transição.
settings-wallpapers-transitions-off-foot = Ative as transições para escolher a prévia, as telas e a qualidade da areia.
settings-wallpapers-awww-none = As imagens mudam com { $type }.
settings-wallpapers-awww-no-type = nenhuma transição
settings-wallpapers-sound-muted = O áudio dos papéis está mudo.
settings-wallpapers-displays-say = { $state ->
        [none] Nenhuma tela bloqueada.
        [one] { $names } está bloqueada.
        [some] { $names } estão bloqueadas.
       *[detecting] Detectando telas.
    } Sem posição própria, as telas usam { $fill }.
settings-wallpapers-play-say = Imagens com { $backend }, vídeos com { $val }Vulkan{ $end }, na camada { $layer }.
settings-wallpapers-awww-say = Imagens com { $type } e filtro { $filter }, em { $duration }.
settings-wallpapers-sound-say = O áudio dos papéis toca a { $volume }{ $duck ->
        [yes] { " " }e pausa quando outro app toca som.
       *[no] .
    }
settings-wallpapers-pause-say = Pausa com { $rules } em { $scope }{ $apps ->
        [yes] , e com apps da lista.
       *[no] .
    }
settings-wallpapers-pause-blind = { $blind ->
        [some] Este compositor não informa todos os estados de janela que suas regras precisam, então algumas não conseguem pausar os papéis de parede.
       *[all] Este compositor não informa o estado das janelas, então as regras de janela não conseguem pausar os papéis de parede.
    } { $apps ->
        [yes] Os apps da lista ainda conseguem.
       *[no] A pausa por aplicativos em execução ainda funciona, mas está desligada.
    }
settings-wallpapers-pause-rules = { $count } regras
settings-wallpapers-plasma-say = { $state ->
        [off] A tela de bloqueio { $mode }.
        [static] A tela de bloqueio { $mode }: { $image }.
       *[follow] A tela de bloqueio { $mode }, cenas como { $scenes ->
        [live] render ao vivo.
       *[poster] quadro fixo.
    }
    }
settings-wallpapers-niri-say = Mostra { $source ->
       *[current] o papel atual
        [own] sua própria origem
        [stationary] um papel fixo
    }{ $blur ->
        [yes] , desfocado
       *[no] { "" }
    }, escurecido { $dim }{ $auto ->
        [yes] , recolorido
       *[no] { "" }
    }.
settings-wallpapers-device-hint = Automático tenta CUDA, WebGPU e depois o processador
settings-wallpapers-pack-gpu = Precisa de uma placa de vídeo
settings-wallpapers-pack-light = Arquivos mais leves, rodam em qualquer lugar
settings-wallpapers-device-gpu-hint = Automático tenta CUDA e depois WebGPU
settings-wallpapers-device-cpu-hint = Você aceitou o custo de memória. Automático usaria uma placa de vídeo se uma aparecer
settings-wallpapers-no-gpu-say = Os papéis de parede não são preparados: nenhuma placa de vídeo consegue executar estes arquivos de processamento.
settings-wallpapers-no-gpu-found = CUDA e WebGPU não encontraram nenhum dispositivo utilizável.
settings-wallpapers-no-gpu-choose = Escolha uma das duas opções abaixo.
settings-wallpapers-no-gpu-title = Nenhuma placa de vídeo consegue preparar papéis de parede com estes arquivos
settings-wallpapers-processor = Usar o processador
settings-wallpapers-processor-hint = Mesmo resultado. Precisa de até { $memory } GB de memória livre e até { $seconds } segundos por papel de parede.
settings-wallpapers-light = Arquivos de processamento mais leves
settings-wallpapers-light-hint = Instale skwd-drawing-model-light. Contornos do motivo mais grosseiros, até { $memory } GB de memória.
settings-wallpapers-light-installed = Muda para o skwd-drawing-model-light instalado e prepara seus papéis de parede com ele. Contornos do motivo mais grosseiros, até { $memory } GB de memória.
settings-wallpapers-files-desc = Os modelos que preparam os papéis de parede, onde rodam e quanta memória podem usar.
settings-wallpapers-preparing-say = Prepara { $scope }, { $battery ->
        [yes] também na bateria
       *[no] não na bateria
    }; { $auto ->
        [yes] papéis de parede novos são preparados automaticamente.
       *[no] papéis de parede novos esperam até você prepará-los.
    }
settings-wallpapers-scope-selected-phrase = o papel de parede selecionado
settings-wallpapers-scope-view-phrase = os papéis de parede da visão atual
settings-wallpapers-processor-ask = Preparar no processador?
settings-wallpapers-processor-cost = Cada papel de parede usa até { $memory } GB de memória e até { $seconds } segundos enquanto é preparado. Outros programas podem ficar lentos ou fechar se a memória acabar. Você pode voltar atrás a qualquer momento.
settings-wallpapers-processor-cancel = Cancelar
settings-wallpapers-slow-say = Os arquivos de processamento estão corretos, mas este processador levou mais de { $seconds } segundos para verificá-los.
settings-wallpapers-slow-memory = Causa provável: só havia { $free } GB de memória livre para esta verificação, que precisa de cerca de { $needed } GB no processador.
settings-wallpapers-slow-cores = Causa provável: este processador tem { $cores } núcleos, e estes arquivos precisam de { $minimum } ou mais para terminar a tempo.
settings-wallpapers-slow-unknown = Nada do que foi medido neste computador explica o motivo.
settings-wallpapers-slow-memory-fix = Use uma placa de vídeo se este computador tiver uma. Caso contrário, feche outros programas e tente novamente.
settings-wallpapers-slow-cores-fix = Use uma placa de vídeo se este computador tiver uma.
settings-wallpapers-slow-unknown-fix = Use uma placa de vídeo se este computador tiver uma. Caso contrário, tentar novamente pode ajudar.
settings-wallpapers-slow-contact = Se continuar falhando, pergunte ao desenvolvedor no Discord: { $link }
settings-wallpapers-preparation = Preparação
settings-wallpapers-preparation-desc = Deixa papéis de parede prontos para transições feitas a partir deles.
settings-wallpapers-preparation-say = { $state ->
        [empty] Nenhum papel de parede pode ser preparado ainda.
        [stale] { $ready } de { $total } papéis de parede estão prontos para { $sides }. { $stale } precisam ser preparados de novo após uma troca de modelo.
       *[ready] { $ready } de { $total } papéis de parede estão prontos para { $sides }.
    }
settings-wallpapers-sides-both = Desenho e Assunto primeiro
settings-wallpapers-sides-drawing = Desenho
settings-wallpapers-sides-subject-first = Assunto primeiro
settings-wallpapers-preparation-counting = Contando papéis de parede preparados.
settings-wallpapers-preparation-uncounted = Não foi possível contar os papéis de parede preparados.
settings-wallpapers-plan = { $reason ->
        [not_prepared] Este papel de parede não está preparado
        [stale] O desenho deste papel de parede está desatualizado
        [source_unavailable] O arquivo deste papel de parede não pode ser lido
        [disabled] As transições estão desativadas
       *[other] Este papel de parede não pode tocar { $wanted } agora
    }{ $cut ->
        [yes] , então ele entra direto.
       *[no] , então ele toca { $played }.
    }
settings-wallpapers-preview-stands-in = { $cut ->
        [yes] A prévia não consegue tocar { $shader }, e Senão é Nenhuma, então ela fica parada.
       *[no] A prévia não consegue tocar { $shader }, então repete { $otherwise }.
    }

settings-wallpapers-preview-prepared = A prévia usa duas imagens de exemplo preparadas.
settings-wallpapers-transitions-kept = { $kind ->
        [random] Cada troca usa um efeito aleatório.
       *[shader] As trocas usam { $effect }.
    }
settings-wallpapers-prepare-now = Preparar agora
settings-wallpapers-colours-hint = Do tema ou suas
settings-wallpapers-colours-for = Para { $transition }
settings-wallpapers-scope-view = Vista atual · { $count }
settings-wallpapers-memory-hint = Acima do limite, Automático tenta no processador
settings-wallpapers-memory-gpu-hint = Acima do limite, a preparação desse papel de parede para
settings-wallpapers-memory-integrated = Gráficos integrados precisam de até { $memory } GB de memória livre
settings-wallpapers-memory-cpu-hint = Aumentado para o processador; acima do limite, a preparação desse papel de parede para

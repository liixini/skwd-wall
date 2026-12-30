settings-wallpapers-displays-desc = Что на каждом дисплее и как размещено.
settings-wallpapers-play = Как воспроизводятся обои
settings-wallpapers-play-desc = Движки, их слой и сцены.
settings-wallpapers-transitions-desc = Как обои сменяют друг друга.
settings-wallpapers-awww-desc = Переход awww для изображений.
settings-wallpapers-sound = Звук
settings-wallpapers-sound-desc = Громкость и когда звук уступает.
settings-wallpapers-pause-desc = Пауза анимации по правилу.
settings-wallpapers-plasma = Экран блокировки Plasma
settings-wallpapers-plasma-desc = Обои Plasma при блокировке.
settings-wallpapers-niri = Обзор Niri
settings-wallpapers-niri-desc = На niri. Фон за обзором.
settings-wallpapers-display-more = Ещё
settings-wallpapers-lock = Заблокировать { $name }
settings-wallpapers-lock-only = Заблокированный дисплей меняется только через мультивыбор.
settings-wallpapers-layer-background = Фон
settings-wallpapers-gpu-hint = Откат на «Автоматически»
settings-wallpapers-timeout-hint = Для очень больших изображений
settings-wallpapers-animated = Анимированные обои
settings-wallpapers-scenes = Сцены
settings-wallpapers-scenes-hint = Предел FPS · масштаб
settings-wallpapers-particles-hint = Только сцены
settings-wallpapers-preview-hint = Частота кадров
settings-wallpapers-primary-blank = первый доступный
settings-wallpapers-colours-every-hint = Каждый переход использует эти цвета всякий раз, когда играет, в том числе в режиме «Случайный» или при закреплении на карточке.
settings-wallpapers-colour-slot = { $transition }: { $slot }
settings-wallpapers-colours-unfollowed = Цветов темы пока нет, поэтому играют исходные
settings-wallpapers-wave = Волна
settings-wallpapers-wave-hint = Ширина × высота
settings-wallpapers-position-hint = center, top-left или 0.5,0.5
settings-wallpapers-bezier-hint = x1,y1,x2,y2
settings-wallpapers-bezier-blank = по умолчанию awww
settings-wallpapers-invert-hint = Отразить ось Y от начала
settings-wallpapers-preparing = Подготовка
settings-wallpapers-prepare = Подготовить
settings-wallpapers-pack-blank = Пока нет
settings-wallpapers-drawing-blocked = Рисование недоступно. Сначала выберите файлы обработки.
settings-wallpapers-volume = Громкость
settings-wallpapers-other-apps = Другие приложения
settings-wallpapers-pause-apps = Пауза, пока работают приложения из списка.
settings-wallpapers-pause-none = Правила паузы выключены.
settings-wallpapers-process-hint = Можно * и ?
settings-wallpapers-process-action = Выбрать
settings-wallpapers-process-blank = пока нет
settings-wallpapers-resume-hint = После отмены последнего правила
settings-wallpapers-scope-all = всех дисплеях
settings-wallpapers-scope-display = дисплее окна
settings-wallpapers-rule-fullscreen = полноэкранных окнах
settings-wallpapers-rule-maximised = развёрнутых окнах
settings-wallpapers-rule-focused = окнах в фокусе
settings-wallpapers-rule-full-width = колонках на всю ширину
settings-wallpapers-plasma-left = управляется Plasma
settings-wallpapers-plasma-static = показывает статичное изображение
settings-wallpapers-plasma-follow = следует за последними обоями
settings-wallpapers-plasma-off-row = Без управления: Plasma не трогаем.
settings-wallpapers-image-hint = Абсолютный путь или путь с ~/
settings-wallpapers-image-blank = изображение не задано
settings-wallpapers-dynamic-hint = Постер это одно беззвучное изображение
settings-wallpapers-niri-off = Выкл. Обзор сохраняет собственный фон niri.
settings-wallpapers-source = Источник
settings-wallpapers-look = Вид
settings-wallpapers-source-blank = последние обои
settings-wallpapers-blur = Размыть фон
settings-wallpapers-radii = Радиус размытия
settings-wallpapers-radii-hint = Изображения · видео · сцены
settings-wallpapers-dim-hint = 0 нет, 100 чёрный
settings-wallpapers-transitions-off = Выключено. Обои сразу сменяются следующими, если их карточка не задаёт переход.
settings-wallpapers-transitions-off-foot = Включите переходы, чтобы выбрать предпросмотр, мониторы и качество песка.
settings-wallpapers-awww-none = Изображения сменяются так: { $type }.
settings-wallpapers-awww-no-type = без перехода
settings-wallpapers-sound-muted = Звук обоев выключен.
settings-wallpapers-displays-say = { $state ->
        [none] Заблокированных дисплеев нет.
        [one] { $names } заблокирован.
        [some] { $names } заблокированы.
       *[detecting] Поиск дисплеев.
    } Дисплеи без своего размещения используют { $fill }.
settings-wallpapers-play-say = Изображения: { $backend }, видео: { $val }Vulkan{ $end }, на слое { $layer }.
settings-wallpapers-awww-say = Изображения: { $type }, фильтр { $filter }, за { $duration }.
settings-wallpapers-sound-say = Звук обоев на { $volume }{ $duck ->
        [yes] { " " }и пауза, когда звучат другие приложения.
       *[no] .
    }
settings-wallpapers-pause-say = Пауза при { $rules } на { $scope }{ $apps ->
        [yes]  и для приложений из списка.
       *[no] .
    }
settings-wallpapers-pause-blind = { $blind ->
        [some] Этот композитор сообщает не обо всех состояниях окон, которые нужны вашим правилам, поэтому часть правил не может приостанавливать обои.
       *[all] Этот композитор не сообщает о состоянии окон, поэтому правила для окон не могут приостанавливать обои.
    } { $apps ->
        [yes] Приложения из списка по-прежнему это делают.
       *[no] Пауза для запущенных приложений по-прежнему работает, но она выключена.
    }
settings-wallpapers-pause-rules = правилах окон ({ $count })
settings-wallpapers-plasma-say = { $state ->
        [off] Экран блокировки { $mode }.
        [static] Экран блокировки { $mode }: { $image }.
       *[follow] Экран блокировки { $mode }, сцены как { $scenes ->
        [live] живой рендер.
       *[poster] постер.
    }
    }
settings-wallpapers-niri-say = Показывает { $source ->
       *[current] текущие обои
        [own] свой источник
        [stationary] одни постоянные обои
    }{ $blur ->
        [yes] , с размытием
       *[no] { "" }
    }, затемнение { $dim }{ $auto ->
        [yes] , перекрашено
       *[no] { "" }
    }.
settings-wallpapers-device-hint = «Автоматически»: CUDA, WebGPU, затем процессор
settings-wallpapers-pack-gpu = Нужна видеокарта
settings-wallpapers-pack-light = Облегчённые файлы, работают везде
settings-wallpapers-device-gpu-hint = «Автоматически»: CUDA, затем WebGPU
settings-wallpapers-device-cpu-hint = Вы приняли расход памяти. «Автоматически» выберет видеокарту, если она появится
settings-wallpapers-no-gpu-say = Обои не подготовлены: ни одна видеокарта не может выполнить эти файлы обработки.
settings-wallpapers-no-gpu-found = CUDA и WebGPU не нашли подходящего устройства.
settings-wallpapers-no-gpu-choose = Выберите один из двух способов ниже.
settings-wallpapers-no-gpu-title = Ни одна видеокарта не может подготовить обои с этими файлами
settings-wallpapers-processor = Использовать процессор
settings-wallpapers-processor-hint = Тот же результат. Нужно до { $memory } ГБ свободной памяти и до { $seconds } секунд на одни обои.
settings-wallpapers-light = Облегчённые файлы обработки
settings-wallpapers-light-hint = Установите skwd-drawing-model-light. Контуры объекта грубее, до { $memory } ГБ памяти.
settings-wallpapers-light-installed = Переключает на установленный skwd-drawing-model-light и готовит им ваши обои. Контуры объекта грубее, до { $memory } ГБ памяти.
settings-wallpapers-files-desc = Модели, которые готовят обои, где они работают и сколько памяти могут занять.
settings-wallpapers-preparing-say = Готовит { $scope }, { $battery ->
        [yes] и от батареи
       *[no] не от батареи
    }; { $auto ->
        [yes] новые обои готовятся автоматически.
       *[no] новые обои ждут, пока вы их подготовите.
    }
settings-wallpapers-scope-selected-phrase = выбранные обои
settings-wallpapers-scope-view-phrase = обои текущего вида
settings-wallpapers-processor-ask = Готовить на процессоре?
settings-wallpapers-processor-cost = Каждые обои занимают до { $memory } ГБ памяти и до { $seconds } секунд во время подготовки. Если памяти не хватит, другие программы могут замедлиться или закрыться. Вернуться можно в любой момент.
settings-wallpapers-processor-cancel = Отмена
settings-wallpapers-slow-say = Файлы обработки в порядке, но этому процессору понадобилось больше { $seconds } секунд, чтобы их проверить.
settings-wallpapers-slow-memory = Вероятная причина: для этой проверки было свободно только { $free } ГБ памяти, а на процессоре ей нужно около { $needed } ГБ.
settings-wallpapers-slow-cores = Вероятная причина: ядер у этого процессора: { $cores }, а этим файлам нужно не меньше { $minimum }, чтобы уложиться во время.
settings-wallpapers-slow-unknown = Измерения на этом компьютере не объясняют причину.
settings-wallpapers-slow-memory-fix = Используйте видеокарту, если она есть в этом компьютере. Иначе закройте другие программы и попробуйте снова.
settings-wallpapers-slow-cores-fix = Используйте видеокарту, если она есть в этом компьютере.
settings-wallpapers-slow-unknown-fix = Используйте видеокарту, если она есть в этом компьютере. Иначе может помочь повторная попытка.
settings-wallpapers-slow-contact = Если ошибка повторяется, напишите разработчику в Discord: { $link }
settings-wallpapers-preparation = Подготовка
settings-wallpapers-preparation-desc = Готовит обои к переходам, которые создаются из них самих.
settings-wallpapers-preparation-say = { $state ->
        [empty] Пока нет обоев, которые можно подготовить.
        [stale] Готово { $ready } из { $total } обоев для { $sides }. { $stale } нужно подготовить заново после смены модели.
       *[ready] Готово { $ready } из { $total } обоев для { $sides }.
    }
settings-wallpapers-sides-both = рисования и «Сначала объект»
settings-wallpapers-sides-drawing = рисования
settings-wallpapers-sides-subject-first = «Сначала объект»
settings-wallpapers-preparation-counting = Подсчёт подготовленных обоев.
settings-wallpapers-preparation-uncounted = Не удалось подсчитать подготовленные обои.
settings-wallpapers-plan = { $reason ->
        [not_prepared] Эти обои не подготовлены
        [stale] Рисунок этих обоев устарел
        [source_unavailable] Файл этих обоев не читается
        [disabled] Переходы выключены
       *[other] Эти обои сейчас не могут сыграть { $wanted }
    }{ $cut ->
        [yes] , поэтому они появятся сразу.
       *[no] , поэтому играет { $played }.
    }
settings-wallpapers-preview-stands-in = { $cut ->
        [yes] Предпросмотр не может сыграть { $shader }, а «Иначе» стоит на «Нет», поэтому он стоит на месте.
       *[no] Предпросмотр не может сыграть { $shader }, поэтому повторяет { $otherwise }.
    }

settings-wallpapers-preview-prepared = Предпросмотр использует два подготовленных примера изображений.
settings-wallpapers-transitions-kept = { $kind ->
        [random] Каждая смена использует случайный эффект.
       *[shader] Смена идёт эффектом { $effect }.
    }
settings-wallpapers-prepare-now = Подготовить сейчас
settings-wallpapers-colours-hint = Из темы или свои
settings-wallpapers-colours-for = Для { $transition }
settings-wallpapers-scope-view = Текущий вид · { $count }
settings-wallpapers-memory-hint = При превышении «Автоматически» перейдёт на процессор
settings-wallpapers-memory-gpu-hint = При превышении подготовка этих обоев останавливается
settings-wallpapers-memory-integrated = Встроенной графике нужно до { $memory } ГБ свободной памяти
settings-wallpapers-memory-cpu-hint = Повышен для процессора; при превышении подготовка этих обоев останавливается

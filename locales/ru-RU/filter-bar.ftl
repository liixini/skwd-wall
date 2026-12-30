filter-bar-type-all = ВСЕ
filter-bar-type-pic = ФОТО
filter-bar-type-vid = ВИДЕО
filter-bar-type-we = WE
filter-bar-sort-date = Сначала новые
filter-bar-sort-recent = Недавно применённые
filter-bar-sort-color = По умолчанию (по цвету)
filter-bar-sort-pop = Яркий акцент
filter-bar-sort-richness = Красочные
filter-bar-sort-minimalist = Минималистичные
filter-bar-sort-res = Наибольшее разрешение
filter-bar-orient-any = ФОРМА
filter-bar-orient-wide = ШИРОКИЕ
filter-bar-orient-tall = ВЫСОКИЕ
filter-bar-size = РАЗМЕР
filter-bar-task-tags = Теги
filter-bar-task-index = Индекс
filter-bar-task-scan = Сканирование
filter-bar-task-download = Загрузка
filter-bar-task-drawing = Рисунки
filter-bar-state-running = Выполняется
filter-bar-state-paused = Приостановлено
filter-bar-state-done = Готово
filter-bar-state-failed = Ошибка
filter-bar-state-stopped = Остановлено
filter-bar-pause = Пауза
filter-bar-resume = Продолжить
filter-bar-stop = Остановить
filter-bar-stash = Скрыть окно выбора
filter-bar-colour-lime = Лаймовый
filter-bar-colour-mint = Мятный
filter-bar-colour-cyan = Голубой
filter-bar-colour-azure = Лазурный
filter-facets-tip-all =
    { $colour } · { $count } { $count ->
        [one] фон
        [few] фона
        [many] фонов
       *[other] фона
    }
filter-facets-tip-static =
    { $colour } · { $count } { $count ->
        [one] изображение
        [few] изображения
        [many] изображений
       *[other] изображения
    }
filter-facets-tip-video =
    { $colour } · { $count } { $count ->
        [one] видео
        [few] видео
        [many] видео
       *[other] видео
    }
filter-facets-tip-we =
    { $colour } · { $count } { $count ->
        [one] сцена
        [few] сцены
        [many] сцен
       *[other] сцены
    }
filter-sentence =
    Показаны { $type ->
        [hidden] обои
       *[shown] { $type }
    }{ $shape ->
        [hidden] {""}
       *[shown] , { $shape }
    }{ $size ->
        [hidden] {""}
       *[shown] , { $size }
    }{ $folder ->
        [hidden] {""}
       *[shown] {" "}из { $folder }
    }{ $colour ->
        [hidden] {""}
       *[shown] , цвет: { $colour }
    }{ $sort ->
        [hidden] {""}
       *[shown] , { $sort }
    }
filter-sentence-count = { $shown } из { $total }
filter-sentence-type-all = все обои
filter-sentence-type-static = изображения
filter-sentence-type-video = видео
filter-sentence-type-we = сцены
filter-sentence-shape-any = любой формы
filter-sentence-shape-wide = широкие
filter-sentence-shape-tall = высокие
filter-sentence-size-any = любого размера
filter-sentence-folder-all = всех папок
filter-sentence-colour-any = любой
filter-sentence-colour-red = красный
filter-sentence-colour-orange = оранжевый
filter-sentence-colour-yellow = жёлтый
filter-sentence-colour-lime = лаймовый
filter-sentence-colour-green = зелёный
filter-sentence-colour-mint = мятный
filter-sentence-colour-cyan = бирюзовый
filter-sentence-colour-azure = лазурный
filter-sentence-colour-blue = синий
filter-sentence-colour-purple = фиолетовый
filter-sentence-colour-magenta = пурпурный
filter-sentence-colour-pink = розовый
filter-sentence-colour-grey = серый
filter-sentence-sort-date = сначала новые
filter-sentence-sort-recent = сначала недавно применённые
filter-sentence-sort-color = по цвету
filter-sentence-sort-pop = по яркому акценту
filter-sentence-sort-richness = сначала красочные
filter-sentence-sort-minimalist = сначала минималистичные
filter-sentence-sort-res = сначала с наибольшим разрешением
filter-sentence-list-type-all = Все обои
filter-sentence-list-type-static = Изображения
filter-sentence-list-type-video = Видео
filter-sentence-list-type-we = Сцены
filter-sentence-list-shape-any = Любая форма
filter-sentence-list-shape-wide = Широкие
filter-sentence-list-shape-tall = Высокие
filter-sentence-list-size-any = Любой размер
filter-sentence-list-folder-all = Все папки
filter-sentence-list-colour-any = Любой цвет

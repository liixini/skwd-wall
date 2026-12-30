filter-bar-type-all = الكل
filter-bar-type-pic = صور
filter-bar-type-vid = فيديو
filter-bar-type-we = WE
filter-bar-sort-date = الأحدث
filter-bar-sort-recent = المطبّقة مؤخرًا
filter-bar-sort-color = الافتراضي (حسب اللون)
filter-bar-sort-pop = بروز اللون
filter-bar-sort-richness = زاهية الألوان
filter-bar-sort-minimalist = بسيطة
filter-bar-sort-res = الأعلى دقة
filter-bar-orient-any = الشكل
filter-bar-orient-wide = عريض
filter-bar-orient-tall = طويل
filter-bar-size = الحجم
filter-bar-task-tags = الوسوم
filter-bar-task-index = الفهرسة
filter-bar-task-scan = الفحص
filter-bar-task-download = التنزيل
filter-bar-task-drawing = الرسومات
filter-bar-state-running = قيد التشغيل
filter-bar-state-paused = موقوف مؤقتًا
filter-bar-state-done = اكتمل
filter-bar-state-failed = فشل
filter-bar-state-stopped = متوقف
filter-bar-pause = إيقاف مؤقت
filter-bar-resume = استئناف
filter-bar-stop = إيقاف
filter-bar-stash = إخفاء المنتقي
filter-bar-colour-lime = ليموني
filter-bar-colour-mint = نعناعي
filter-bar-colour-cyan = سماوي
filter-bar-colour-azure = لازوردي
filter-facets-tip-all =
    { $colour } · { $count ->
        [zero] لا توجد خلفيات
        [one] خلفية واحدة
        [two] خلفيتان
        [few] { $count } خلفيات
        [many] { $count } خلفيةً
       *[other] { $count } خلفية
    }
filter-facets-tip-static =
    { $colour } · { $count ->
        [zero] لا توجد صور
        [one] صورة واحدة
        [two] صورتان
        [few] { $count } صور
        [many] { $count } صورةً
       *[other] { $count } صورة
    }
filter-facets-tip-video =
    { $colour } · { $count ->
        [zero] لا توجد مقاطع فيديو
        [one] مقطع فيديو واحد
        [two] مقطعا فيديو
        [few] { $count } مقاطع فيديو
        [many] { $count } مقطع فيديو
       *[other] { $count } مقطع فيديو
    }
filter-facets-tip-we =
    { $colour } · { $count ->
        [zero] لا توجد مشاهد
        [one] مشهد واحد
        [two] مشهدان
        [few] { $count } مشاهد
        [many] { $count } مشهدًا
       *[other] { $count } مشهد
    }
filter-sentence =
    عرض { $type ->
        [hidden] الخلفيات
       *[shown] { $type }
    }{ $shape ->
        [hidden] {""}
       *[shown] ، { $shape }
    }{ $size ->
        [hidden] {""}
       *[shown] ، { $size }
    }{ $folder ->
        [hidden] {""}
       *[shown] {" "}من { $folder }
    }{ $colour ->
        [hidden] {""}
       *[shown] ، اللون: { $colour }
    }{ $sort ->
        [hidden] {""}
       *[shown] ، { $sort }
    }
filter-sentence-count = { $shown } من { $total }
filter-sentence-type-all = كل الخلفيات
filter-sentence-type-static = الصور
filter-sentence-type-video = الفيديوهات
filter-sentence-type-we = المشاهد
filter-sentence-shape-any = أي شكل
filter-sentence-shape-wide = العريضة
filter-sentence-shape-tall = الطويلة
filter-sentence-size-any = أي حجم
filter-sentence-folder-all = كل المجلدات
filter-sentence-colour-any = أي لون
filter-sentence-colour-red = أحمر
filter-sentence-colour-orange = برتقالي
filter-sentence-colour-yellow = أصفر
filter-sentence-colour-lime = ليموني
filter-sentence-colour-green = أخضر
filter-sentence-colour-mint = نعناعي
filter-sentence-colour-cyan = سماوي
filter-sentence-colour-azure = لازوردي
filter-sentence-colour-blue = أزرق
filter-sentence-colour-purple = أرجواني
filter-sentence-colour-magenta = ماجنتا
filter-sentence-colour-pink = وردي
filter-sentence-colour-grey = رمادي
filter-sentence-sort-date = الأحدث أولًا
filter-sentence-sort-recent = المطبّقة مؤخرًا أولًا
filter-sentence-sort-color = مرتبة حسب اللون
filter-sentence-sort-pop = مرتبة حسب بروز اللون
filter-sentence-sort-richness = الأكثر ألوانًا أولًا
filter-sentence-sort-minimalist = الأبسط أولًا
filter-sentence-sort-res = الأعلى دقة أولًا
filter-sentence-list-type-all = كل الخلفيات
filter-sentence-list-type-static = الصور
filter-sentence-list-type-video = الفيديوهات
filter-sentence-list-type-we = المشاهد
filter-sentence-list-shape-any = أي شكل
filter-sentence-list-shape-wide = عريضة
filter-sentence-list-shape-tall = طويلة
filter-sentence-list-size-any = أي حجم
filter-sentence-list-folder-all = كل المجلدات
filter-sentence-list-colour-any = أي لون

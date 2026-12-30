settings-wallpapers-displays-desc = ما تعرضه كل شاشة وموضعه.
settings-wallpapers-play = كيف تعمل الخلفيات
settings-wallpapers-play-desc = المحركات وطبقتها والمشاهد.
settings-wallpapers-transitions-desc = كيف تنتقل خلفية إلى التالية.
settings-wallpapers-awww-desc = انتقال awww للصور.
settings-wallpapers-sound = الصوت
settings-wallpapers-sound-desc = مستوى الصوت ومتى يتنحى صوت الخلفية.
settings-wallpapers-pause-desc = إيقاف الخلفيات المتحركة مؤقتًا عند تحقق قاعدة.
settings-wallpapers-plasma = شاشة قفل Plasma
settings-wallpapers-plasma-desc = الخلفية التي يعرضها Plasma عند القفل.
settings-wallpapers-niri = نظرة Niri العامة
settings-wallpapers-niri-desc = في niri. خلفية وراء النظرة العامة.
settings-wallpapers-display-more = المزيد
settings-wallpapers-lock = قفل { $name }
settings-wallpapers-lock-only = لا تتغير الشاشة المقفلة إلا عبر المحدد المتعدد.
settings-wallpapers-layer-background = الخلفية
settings-wallpapers-gpu-hint = يعود إلى التلقائي
settings-wallpapers-timeout-hint = للصور الكبيرة جدًا
settings-wallpapers-animated = الخلفيات المتحركة
settings-wallpapers-scenes = المشاهد
settings-wallpapers-scenes-hint = حد الإطارات · التحجيم
settings-wallpapers-particles-hint = المشاهد فقط
settings-wallpapers-preview-hint = معدل الإطارات
settings-wallpapers-primary-blank = أول شاشة متاحة
settings-wallpapers-colours-every-hint = يستخدم كل انتقال هذه الألوان كلما تم تشغيله، حتى مع عشوائي أو عند تثبيته على بطاقة.
settings-wallpapers-colour-slot = { $transition }: { $slot }
settings-wallpapers-colours-unfollowed = لا توجد ألوان سمة بعد، لذا تُستخدم الألوان الأصلية
settings-wallpapers-wave = الموجة
settings-wallpapers-wave-hint = العرض × الارتفاع
settings-wallpapers-position-hint = center أو top-left أو 0.5,0.5
settings-wallpapers-bezier-hint = x1,y1,x2,y2
settings-wallpapers-bezier-blank = افتراضي awww
settings-wallpapers-invert-hint = يقلب محور Y للنقطة الأصل
settings-wallpapers-preparing = التحضير
settings-wallpapers-prepare = تحضير
settings-wallpapers-pack-blank = لا شيء بعد
settings-wallpapers-drawing-blocked = الرسم غير متاح. اختر ملفات المعالجة أولًا.
settings-wallpapers-volume = مستوى الصوت
settings-wallpapers-other-apps = تطبيقات أخرى
settings-wallpapers-pause-apps = يتوقف مؤقتًا أثناء تشغيل التطبيقات المدرجة.
settings-wallpapers-pause-none = لا توجد قاعدة إيقاف مفعلة.
settings-wallpapers-process-hint = يقبل * و?
settings-wallpapers-process-action = اختيار
settings-wallpapers-process-blank = لا شيء بعد
settings-wallpapers-resume-hint = بعد انتهاء آخر قاعدة
settings-wallpapers-scope-all = كل الشاشات
settings-wallpapers-scope-display = شاشة النافذة
settings-wallpapers-rule-fullscreen = نوافذ ملء الشاشة
settings-wallpapers-rule-maximised = النوافذ المكبرة
settings-wallpapers-rule-focused = النوافذ المركزة
settings-wallpapers-rule-full-width = الأعمدة كاملة العرض
settings-wallpapers-plasma-left = يُترك لـ Plasma
settings-wallpapers-plasma-static = يعرض صورة ثابتة
settings-wallpapers-plasma-follow = يتبع آخر خلفية مطبقة
settings-wallpapers-plasma-off-row = غير مُدار يترك Plasma كما هو.
settings-wallpapers-image-hint = مسار مطلق أو يبدأ بـ ~/
settings-wallpapers-image-blank = لم تُحدد صورة
settings-wallpapers-dynamic-hint = إطار الملصق صورة واحدة صامتة
settings-wallpapers-niri-off = معطل. تحتفظ النظرة العامة بخلفية niri.
settings-wallpapers-source = المصدر
settings-wallpapers-look = المظهر
settings-wallpapers-source-blank = آخر خلفية
settings-wallpapers-blur = تمويه الخلفية
settings-wallpapers-radii = نصف قطر التمويه
settings-wallpapers-radii-hint = الصور · الفيديو · المشاهد
settings-wallpapers-dim-hint = 0 بلا، 100 أسود
settings-wallpapers-transitions-off = معطل. تنتقل الخلفيات مباشرة إلى التالية، ما لم تحدد بطاقتها انتقالًا.
settings-wallpapers-transitions-off-foot = فعّل الانتقالات لاختيار المعاينة والشاشات وجودة الرمل.
settings-wallpapers-awww-none = تتغير الصور بـ { $type }.
settings-wallpapers-awww-no-type = بلا انتقال
settings-wallpapers-sound-muted = صوت الخلفيات مكتوم.
settings-wallpapers-displays-say = { $state ->
        [none] لا توجد شاشة مقفلة.
        [one] { $names } مقفلة.
        [some] { $names } مقفلة.
       *[detecting] جارٍ اكتشاف الشاشات.
    } الشاشات بلا موضع خاص تستخدم { $fill }.
settings-wallpapers-play-say = الصور تستخدم { $backend }، والفيديو { $val }Vulkan{ $end }، على طبقة { $layer }.
settings-wallpapers-awww-say = الصور تعرض { $type } بمرشح { $filter }، خلال { $duration }.
settings-wallpapers-sound-say = يعمل صوت الخلفيات عند { $volume }{ $duck ->
        [yes] { " " }ويتوقف عندما تصدر تطبيقات أخرى صوتًا.
       *[no] .
    }
settings-wallpapers-pause-say = يتوقف مع { $rules } على { $scope }{ $apps ->
        [yes] ، وللتطبيقات المدرجة.
       *[no] .
    }
settings-wallpapers-pause-blind = { $blind ->
        [some] لا يبلّغ هذا المركّب عن كل حالات النوافذ التي تحتاجها قواعدك، لذلك لا يمكن لبعضها إيقاف الخلفيات مؤقتًا.
       *[all] لا يبلّغ هذا المركّب عن حالات النوافذ، لذلك لا يمكن لقواعد النوافذ إيقاف الخلفيات مؤقتًا.
    } { $apps ->
        [yes] التطبيقات المدرجة لا تزال توقفها.
       *[no] لا يزال الإيقاف عند تشغيل التطبيقات يعمل، لكنه غير مفعّل.
    }
settings-wallpapers-pause-rules = { $count } قواعد للنوافذ
settings-wallpapers-plasma-say = { $state ->
        [off] شاشة القفل { $mode }.
        [static] شاشة القفل { $mode }: { $image }.
       *[follow] شاشة القفل { $mode }، والمشاهد { $scenes ->
        [live] بعرض حي.
       *[poster] كإطار ملصق.
    }
    }
settings-wallpapers-niri-say = تعرض { $source ->
       *[current] الخلفية الحالية
        [own] مصدرها الخاص
        [stationary] خلفية ثابتة
    }{ $blur ->
        [yes] ، مموهة
       *[no] { "" }
    }، معتمة { $dim }{ $auto ->
        [yes] ، بألوان جديدة
       *[no] { "" }
    }.
settings-wallpapers-device-hint = «تلقائي» يجرّب CUDA ثم WebGPU ثم المعالج
settings-wallpapers-pack-gpu = يحتاج إلى بطاقة رسومات
settings-wallpapers-pack-light = ملفات أخف، تعمل في أي مكان
settings-wallpapers-device-gpu-hint = «تلقائي» يجرّب CUDA ثم WebGPU
settings-wallpapers-device-cpu-hint = وافقت على استهلاك الذاكرة. سيستخدم «تلقائي» بطاقة رسومات إن ظهرت
settings-wallpapers-no-gpu-say = لا تُعدّ الخلفيات: لا توجد بطاقة رسومات تستطيع تشغيل ملفات المعالجة هذه.
settings-wallpapers-no-gpu-found = لم يجد CUDA ولا WebGPU جهازًا صالحًا.
settings-wallpapers-no-gpu-choose = اختر إحدى الطريقتين أدناه.
settings-wallpapers-no-gpu-title = لا توجد بطاقة رسومات تستطيع إعداد الخلفيات بهذه الملفات
settings-wallpapers-processor = استخدام المعالج
settings-wallpapers-processor-hint = النتيجة نفسها. يحتاج إلى ما يصل إلى { $memory } GB من الذاكرة الحرة وحتى { $seconds } ثانية لكل خلفية.
settings-wallpapers-light = ملفات معالجة أخف
settings-wallpapers-light-hint = ثبّت skwd-drawing-model-light. حدود الموضوع أخشن، وحتى { $memory } GB من الذاكرة.
settings-wallpapers-light-installed = يبدّل إلى skwd-drawing-model-light المثبّتة ويجهّز خلفياتك بها. حدود الموضوع أخشن، وحتى { $memory } GB من الذاكرة.
settings-wallpapers-files-desc = النماذج التي تُعدّ الخلفيات، وأين تعمل، وكم من الذاكرة يمكنها استخدامها.
settings-wallpapers-preparing-say = يُعدّ { $scope }, { $battery ->
        [yes] وأيضًا على البطارية
       *[no] وليس على البطارية
    }; { $auto ->
        [yes] تُعدّ الخلفيات الجديدة تلقائيًا.
       *[no] تنتظر الخلفيات الجديدة حتى تُعدّها.
    }
settings-wallpapers-scope-selected-phrase = الخلفية المحددة
settings-wallpapers-scope-view-phrase = الخلفيات في العرض الحالي
settings-wallpapers-processor-ask = الإعداد على المعالج؟
settings-wallpapers-processor-cost = تأخذ كل خلفية حتى { $memory } GB من الذاكرة وحتى { $seconds } ثانية أثناء إعدادها. قد تتباطأ البرامج الأخرى أو تُغلق إذا نفدت الذاكرة. يمكنك العودة في أي وقت.
settings-wallpapers-processor-cancel = إلغاء
settings-wallpapers-slow-say = ملفات المعالجة سليمة، لكن هذا المعالج استغرق أكثر من { $seconds } ثانية لفحصها.
settings-wallpapers-slow-memory = السبب المرجّح: لم يتوفر لهذا الفحص سوى { $free } GB من الذاكرة الحرة، وهو يحتاج إلى نحو { $needed } GB على المعالج.
settings-wallpapers-slow-cores = السبب المرجّح: لهذا المعالج { $cores } أنوية، وتحتاج هذه الملفات إلى { $minimum } أنوية أو أكثر لتنتهي في الوقت المحدد.
settings-wallpapers-slow-unknown = لا شيء مما قيس على هذا الحاسوب يفسّر السبب.
settings-wallpapers-slow-memory-fix = استخدم بطاقة رسومات إن كانت في هذا الحاسوب. وإلا فأغلق البرامج الأخرى وحاول مرة أخرى.
settings-wallpapers-slow-cores-fix = استخدم بطاقة رسومات إن كانت في هذا الحاسوب.
settings-wallpapers-slow-unknown-fix = استخدم بطاقة رسومات إن كانت في هذا الحاسوب. وإلا فقد تفيد المحاولة مرة أخرى.
settings-wallpapers-slow-contact = إن استمر الفشل، فاسأل المطوّر على Discord: { $link }
settings-wallpapers-preparation = الإعداد
settings-wallpapers-preparation-desc = يجهز الخلفيات للانتقالات المصنوعة منها.
settings-wallpapers-preparation-say = { $state ->
        [empty] لا توجد خلفيات يمكن إعدادها بعد.
        [stale] { $ready } من { $total } خلفية جاهزة لاستخدام { $sides }. تحتاج { $stale } إلى إعداد من جديد بعد تغيير النموذج.
       *[ready] { $ready } من { $total } خلفية جاهزة لاستخدام { $sides }.
    }
settings-wallpapers-sides-both = الرسم و«الموضوع أولًا»
settings-wallpapers-sides-drawing = الرسم
settings-wallpapers-sides-subject-first = «الموضوع أولًا»
settings-wallpapers-preparation-counting = جارٍ عدّ الخلفيات المُعدة.
settings-wallpapers-preparation-uncounted = تعذر عدّ الخلفيات المُعدة.
settings-wallpapers-plan = { $reason ->
        [not_prepared] هذه الخلفية غير مُعدة
        [stale] رسم هذه الخلفية قديم
        [source_unavailable] تعذرت قراءة ملف هذه الخلفية
        [disabled] الانتقالات معطلة
       *[other] لا يمكن لهذه الخلفية تشغيل { $wanted } الآن
    }{ $cut ->
        [yes] ، لذا تظهر مباشرة.
       *[no] ، لذا تُشغَّل { $played }.
    }
settings-wallpapers-preview-stands-in = { $cut ->
        [yes] لا تستطيع المعاينة تشغيل { $shader }، ووإلا مضبوط على بلا، لذا تبقى ثابتة.
       *[no] لا تستطيع المعاينة تشغيل { $shader }، لذا تكرر { $otherwise }.
    }

settings-wallpapers-preview-prepared = تستخدم المعاينة صورتين نموذجيتين مجهزتين.
settings-wallpapers-transitions-kept = { $kind ->
        [random] يستخدم كل تبديل تأثيرًا عشوائيًا.
       *[shader] تستخدم التبديلات { $effect }.
    }
settings-wallpapers-prepare-now = التجهيز الآن
settings-wallpapers-colours-hint = من السمة أو من اختيارك
settings-wallpapers-colours-for = لـ { $transition }
settings-wallpapers-scope-view = العرض الحالي · { $count }
settings-wallpapers-memory-hint = عند تجاوز الحد يعيد «تلقائي» المحاولة على المعالج
settings-wallpapers-memory-gpu-hint = عند تجاوز الحد يتوقف إعداد تلك الخلفية
settings-wallpapers-memory-integrated = تحتاج الرسومات المدمجة إلى ما يصل إلى { $memory } GB من الذاكرة الحرة
settings-wallpapers-memory-cpu-hint = مرفوع للمعالج؛ عند تجاوز الحد يتوقف إعداد تلك الخلفية

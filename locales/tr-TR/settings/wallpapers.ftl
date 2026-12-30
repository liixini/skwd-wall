settings-wallpapers-displays-desc = Her ekran ne gösteriyor ve yerleşimi.
settings-wallpapers-play = Duvar kâğıtları nasıl oynar
settings-wallpapers-play-desc = Motorlar, katmanları ve sahneler.
settings-wallpapers-transitions-desc = Bir kâğıt diğerine nasıl geçer.
settings-wallpapers-awww-desc = awww'un görseller için geçişi.
settings-wallpapers-sound = Ses
settings-wallpapers-sound-desc = Ses düzeyi ve ne zaman çekildiği.
settings-wallpapers-pause-desc = Kural sağlanınca animasyonu duraklatır.
settings-wallpapers-plasma = Plasma kilit ekranı
settings-wallpapers-plasma-desc = Plasma kilitliyken ne gösterir.
settings-wallpapers-niri = Niri genel görünümü
settings-wallpapers-niri-desc = niri'de. Genel görünüm zemini.
settings-wallpapers-display-more = Daha fazla
settings-wallpapers-lock = { $name } kilitle
settings-wallpapers-lock-only = Kilitli bir ekran yalnızca çoklu seçiciyle değişir.
settings-wallpapers-layer-background = Arka plan
settings-wallpapers-gpu-hint = Otomatik'e döner
settings-wallpapers-timeout-hint = Çok büyük görseller için
settings-wallpapers-animated = Animasyonlu duvar kâğıtları
settings-wallpapers-scenes = Sahneler
settings-wallpapers-scenes-hint = FPS sınırı · ölçek
settings-wallpapers-particles-hint = Yalnızca sahneler
settings-wallpapers-preview-hint = Kare hızı
settings-wallpapers-primary-blank = ilk uygun olan
settings-wallpapers-colours-every-hint = Her geçiş, oynatıldığı her seferde bu renkleri kullanır; Rastgele seçiliyken veya bir karta sabitlendiğinde de.
settings-wallpapers-colour-slot = { $transition }: { $slot }
settings-wallpapers-colours-unfollowed = Henüz tema rengi yok, bu yüzden orijinaller oynatılıyor
settings-wallpapers-wave = Dalga
settings-wallpapers-wave-hint = Genişlik × yükseklik
settings-wallpapers-position-hint = center, top-left veya 0.5,0.5
settings-wallpapers-bezier-hint = x1,y1,x2,y2
settings-wallpapers-bezier-blank = awww varsayılanı
settings-wallpapers-invert-hint = Başlangıcın Y eksenini çevirir
settings-wallpapers-preparing = Hazırlama
settings-wallpapers-prepare = Hazırla
settings-wallpapers-pack-blank = Henüz yok
settings-wallpapers-drawing-blocked = Çizim kullanılamıyor. Önce işleme dosyalarını seçin.
settings-wallpapers-volume = Ses düzeyi
settings-wallpapers-other-apps = Diğer uygulamalar
settings-wallpapers-pause-apps = Listedeki uygulamalar çalışırken duraklatır.
settings-wallpapers-pause-none = Açık duraklatma kuralı yok.
settings-wallpapers-process-hint = * ve ? eşleşir
settings-wallpapers-process-action = Seç
settings-wallpapers-process-blank = henüz yok
settings-wallpapers-resume-hint = Son kural bitince
settings-wallpapers-scope-all = tüm ekranlarda
settings-wallpapers-scope-display = pencerenin ekranında
settings-wallpapers-rule-fullscreen = tam ekran pencerelerde
settings-wallpapers-rule-maximised = büyütülmüş pencerelerde
settings-wallpapers-rule-focused = odaktaki pencerelerde
settings-wallpapers-rule-full-width = tam genişlik sütunlarda
settings-wallpapers-plasma-left = Plasma'ya bırakılır
settings-wallpapers-plasma-static = sabit bir görsel gösterir
settings-wallpapers-plasma-follow = son uygulanan duvar kâğıdını izler
settings-wallpapers-plasma-off-row = Yönetilmiyor, Plasma'ya dokunmaz.
settings-wallpapers-image-hint = Mutlak yol ya da ~/ ile başlayan
settings-wallpapers-image-blank = görsel yok
settings-wallpapers-dynamic-hint = Poster karesi tek sessiz görseldir
settings-wallpapers-niri-off = Kapalı. Genel görünüm niri'nin kendi zeminini korur.
settings-wallpapers-source = Kaynak
settings-wallpapers-look = Görünüm
settings-wallpapers-source-blank = son duvar kâğıdı
settings-wallpapers-blur = Zemini bulanıklaştır
settings-wallpapers-radii = Bulanıklık yarıçapı
settings-wallpapers-radii-hint = Görseller · videolar · sahneler
settings-wallpapers-dim-hint = 0 yok, 100 siyah
settings-wallpapers-transitions-off = Kapalı. Kartı bir geçiş belirlemedikçe duvar kağıtları doğrudan sonrakine geçer.
settings-wallpapers-transitions-off-foot = Önizleme, monitörler ve kum kalitesini seçmek için geçişleri açın.
settings-wallpapers-awww-none = Görseller { $type } ile değişir.
settings-wallpapers-awww-no-type = geçiş yok
settings-wallpapers-sound-muted = Duvar kâğıdı sesi kapalı.
settings-wallpapers-displays-say = { $state ->
        [none] Kilitli ekran yok.
        [one] { $names } kilitli.
        [some] { $names } kilitli.
       *[detecting] Ekranlar algılanıyor.
    } Kendi yerleşimi olmayan ekranlar { $fill } kullanır.
settings-wallpapers-play-say = Görseller { $backend }, videolar { $val }Vulkan{ $end } kullanır, { $layer } katmanında.
settings-wallpapers-awww-say = Görseller { $type } oynatır, { $filter } filtresiyle, { $duration } boyunca.
settings-wallpapers-sound-say = Duvar kâğıdı sesi { $volume } düzeyinde çalar{ $duck ->
        [yes] { " " }ve başka uygulamalar ses çalınca durur.
       *[no] .
    }
settings-wallpapers-pause-say = { $rules } { $scope } duraklatır{ $apps ->
        [yes] , listedekilerde de.
       *[no] .
    }
settings-wallpapers-pause-blind = { $blind ->
        [some] Bu birleştirici kurallarınızın gerektirdiği tüm pencere durumlarını bildirmiyor, bu yüzden bazı kurallar duvar kâğıtlarını duraklatamaz.
       *[all] Bu birleştirici pencere durumlarını bildirmiyor, bu yüzden pencere kuralları duvar kâğıtlarını duraklatamaz.
    } { $apps ->
        [yes] Listedeki uygulamalar yine de duraklatır.
       *[no] Çalışan uygulamalara göre duraklatma hâlâ kullanılabilir, ancak kapalı.
    }
settings-wallpapers-pause-rules = { $count } pencere kuralında
settings-wallpapers-plasma-say = { $state ->
        [off] Kilit ekranı { $mode }.
        [static] Kilit ekranı { $mode }: { $image }.
       *[follow] Kilit ekranı { $mode }, sahneler { $scenes ->
        [live] canlı çizimle.
       *[poster] poster karesiyle.
    }
    }
settings-wallpapers-niri-say = Gösterir: { $source ->
       *[current] geçerli duvar kâğıdı
        [own] kendi kaynağı
        [stationary] sabit bir duvar kâğıdı
    }{ $blur ->
        [yes] , bulanık
       *[no] { "" }
    }, karartma { $dim }{ $auto ->
        [yes] , yeniden renklendirilmiş
       *[no] { "" }
    }.
settings-wallpapers-device-hint = Otomatik: CUDA, WebGPU, sonra işlemci
settings-wallpapers-pack-gpu = Ekran kartı gerekir
settings-wallpapers-pack-light = Daha hafif dosyalar, her yerde çalışır
settings-wallpapers-device-gpu-hint = Otomatik: CUDA, sonra WebGPU
settings-wallpapers-device-cpu-hint = Bellek maliyetini onayladınız. Otomatik, bir ekran kartı çıkarsa onu kullanır
settings-wallpapers-no-gpu-say = Duvar kağıtları hazırlanmıyor: hiçbir ekran kartı bu işleme dosyalarını çalıştıramıyor.
settings-wallpapers-no-gpu-found = CUDA ve WebGPU kullanılabilir bir aygıt bulamadı.
settings-wallpapers-no-gpu-choose = Aşağıdaki iki yoldan birini seçin.
settings-wallpapers-no-gpu-title = Hiçbir ekran kartı bu dosyalarla duvar kağıdı hazırlayamıyor
settings-wallpapers-processor = İşlemciyi kullan
settings-wallpapers-processor-hint = Aynı sonuç. Duvar kağıdı başına en fazla { $memory } GB boş bellek ve en fazla { $seconds } saniye gerekir.
settings-wallpapers-light = Daha hafif işleme dosyaları
settings-wallpapers-light-hint = skwd-drawing-model-light paketini kurun. Daha kaba konu hatları, en fazla { $memory } GB bellek.
settings-wallpapers-light-installed = Kurulu skwd-drawing-model-light paketine geçer ve duvar kâğıtlarınızı onunla hazırlar. Daha kaba konu hatları, en fazla { $memory } GB bellek.
settings-wallpapers-files-desc = Duvar kağıtlarını hazırlayan modeller, nerede çalıştıkları ve ne kadar bellek kullanabilecekleri.
settings-wallpapers-preparing-say = Hazırlar: { $scope }, { $battery ->
        [yes] pilde de
       *[no] pilde değil
    }; { $auto ->
        [yes] yeni duvar kağıtları otomatik hazırlanır.
       *[no] yeni duvar kağıtları siz hazırlayana kadar bekler.
    }
settings-wallpapers-scope-selected-phrase = seçili duvar kağıdı
settings-wallpapers-scope-view-phrase = geçerli görünümdeki duvar kağıtları
settings-wallpapers-processor-ask = İşlemcide hazırlansın mı?
settings-wallpapers-processor-cost = Her duvar kağıdı hazırlanırken en fazla { $memory } GB bellek ve en fazla { $seconds } saniye alır. Bellek biterse diğer programlar yavaşlayabilir veya kapanabilir. İstediğiniz zaman geri dönebilirsiniz.
settings-wallpapers-processor-cancel = İptal
settings-wallpapers-slow-say = İşleme dosyalarında sorun yok, ancak bu işlemcinin onları denetlemesi { $seconds } saniyeden uzun sürdü.
settings-wallpapers-slow-memory = Olası neden: bu denetim için yalnızca { $free } GB bellek boştu, oysa denetim işlemcide yaklaşık { $needed } GB gerektirir.
settings-wallpapers-slow-cores = Olası neden: bu işlemcide { $cores } çekirdek var ve bu dosyaların zamanında bitmesi için { $minimum } veya daha fazla çekirdek gerekir.
settings-wallpapers-slow-unknown = Bu bilgisayarda ölçülen hiçbir şey nedenini açıklamıyor.
settings-wallpapers-slow-memory-fix = Bu bilgisayarda ekran kartı varsa onu kullanın. Yoksa diğer programları kapatıp yeniden deneyin.
settings-wallpapers-slow-cores-fix = Bu bilgisayarda ekran kartı varsa onu kullanın.
settings-wallpapers-slow-unknown-fix = Bu bilgisayarda ekran kartı varsa onu kullanın. Yoksa yeniden denemek işe yarayabilir.
settings-wallpapers-slow-contact = Sorun sürerse Discord'da geliştiriciye sorun: { $link }
settings-wallpapers-preparation = Hazırlık
settings-wallpapers-preparation-desc = Duvar kağıtlarını kendilerinden yapılan geçişlere hazırlar.
settings-wallpapers-preparation-say = { $state ->
        [empty] Henüz hazırlanabilecek duvar kağıdı yok.
        [stale] { $total } duvar kağıdından { $ready } tanesi { $sides } için hazır. Model değiştiği için { $stale } tanesinin yeniden hazırlanması gerekiyor.
       *[ready] { $total } duvar kağıdından { $ready } tanesi { $sides } için hazır.
    }
settings-wallpapers-sides-both = Çizim ve Önce özne
settings-wallpapers-sides-drawing = Çizim
settings-wallpapers-sides-subject-first = Önce özne
settings-wallpapers-preparation-counting = Hazır duvar kağıtları sayılıyor.
settings-wallpapers-preparation-uncounted = Hazır duvar kağıtları sayılamadı.
settings-wallpapers-plan = { $reason ->
        [not_prepared] Bu duvar kağıdı hazırlanmadı
        [stale] Bu duvar kağıdının çizimi güncel değil
        [source_unavailable] Bu duvar kağıdının dosyası okunamıyor
        [disabled] Geçişler kapalı
       *[other] Bu duvar kağıdı şu anda { $wanted } oynatamıyor
    }{ $cut ->
        [yes] , bu yüzden doğrudan geçer.
       *[no] , bu yüzden { $played } oynatılır.
    }
settings-wallpapers-preview-stands-in = { $cut ->
        [yes] Önizleme { $shader } oynatamaz ve Aksi halde Yok olduğu için hareketsiz kalır.
       *[no] Önizleme { $shader } oynatamaz, bu yüzden { $otherwise } döngüye alınır.
    }

settings-wallpapers-preview-prepared = Önizleme, hazırlanmış iki örnek görüntü kullanır.
settings-wallpapers-transitions-kept = { $kind ->
        [random] Her değişim rastgele bir efekt kullanır.
       *[shader] Değişimler { $effect } kullanır.
    }
settings-wallpapers-prepare-now = Şimdi hazırla
settings-wallpapers-colours-hint = Temadan ya da kendiniz
settings-wallpapers-colours-for = { $transition } için
settings-wallpapers-scope-view = Geçerli görünüm · { $count }
settings-wallpapers-memory-hint = Sınır aşılırsa Otomatik işlemcide dener
settings-wallpapers-memory-gpu-hint = Sınır aşılırsa o duvar kağıdının hazırlığı durur
settings-wallpapers-memory-integrated = Tümleşik ekran kartları en fazla { $memory } GB boş bellek gerektirir
settings-wallpapers-memory-cpu-hint = İşlemci için yükseltildi; sınır aşılırsa o duvar kağıdının hazırlığı durur

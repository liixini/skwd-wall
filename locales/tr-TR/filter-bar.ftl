filter-bar-type-all = TÜMÜ
filter-bar-type-pic = GÖRSEL
filter-bar-type-vid = VİDEO
filter-bar-type-we = WE
filter-bar-sort-date = En yeniler
filter-bar-sort-recent = Son uygulanan
filter-bar-sort-color = Varsayılan (renge göre)
filter-bar-sort-pop = Renk vurgusu
filter-bar-sort-richness = Renkli
filter-bar-sort-minimalist = Minimalist
filter-bar-sort-res = En yüksek çözünürlük
filter-bar-orient-any = ŞEKİL
filter-bar-orient-wide = GENİŞ
filter-bar-orient-tall = DİKEY
filter-bar-size = BOYUT
filter-bar-task-tags = Etiketler
filter-bar-task-index = Dizinleme
filter-bar-task-scan = Tarama
filter-bar-task-download = İndir
filter-bar-task-drawing = Çizimler
filter-bar-state-running = Çalışıyor
filter-bar-state-paused = Duraklatıldı
filter-bar-state-done = Tamamlandı
filter-bar-state-failed = Başarısız
filter-bar-state-stopped = Durduruldu
filter-bar-pause = Duraklat
filter-bar-resume = Sürdür
filter-bar-stop = Durdur
filter-bar-stash = Seçiciyi gizle
filter-bar-colour-lime = Limon yeşili
filter-bar-colour-mint = Nane yeşili
filter-bar-colour-cyan = Camgöbeği
filter-bar-colour-azure = Gök mavisi
filter-facets-tip-all =
    { $colour } · { $count } { $count ->
        [one] duvar kâğıdı
       *[other] duvar kâğıdı
    }
filter-facets-tip-static =
    { $colour } · { $count } { $count ->
        [one] görüntü
       *[other] görüntü
    }
filter-facets-tip-video =
    { $colour } · { $count } { $count ->
        [one] video
       *[other] video
    }
filter-facets-tip-we =
    { $colour } · { $count } { $count ->
        [one] sahne
       *[other] sahne
    }
filter-sentence =
    Gösterilen: { $type ->
        [hidden] duvar kâğıtları
       *[shown] { $type }
    }{ $shape ->
        [hidden] {""}
       *[shown] , { $shape }
    }{ $size ->
        [hidden] {""}
       *[shown] , { $size }
    }{ $folder ->
        [hidden] {""}
       *[shown] , klasör: { $folder }
    }{ $colour ->
        [hidden] {""}
       *[shown] , renk: { $colour }
    }{ $sort ->
        [hidden] {""}
       *[shown] , { $sort }
    }
filter-sentence-count = { $shown } / { $total }
filter-sentence-type-all = tüm duvar kâğıtları
filter-sentence-type-static = görseller
filter-sentence-type-video = videolar
filter-sentence-type-we = sahneler
filter-sentence-shape-any = her şekil
filter-sentence-shape-wide = geniş
filter-sentence-shape-tall = dikey
filter-sentence-size-any = her boyut
filter-sentence-folder-all = tüm klasörler
filter-sentence-colour-any = her renk
filter-sentence-colour-red = kırmızı
filter-sentence-colour-orange = turuncu
filter-sentence-colour-yellow = sarı
filter-sentence-colour-lime = limon yeşili
filter-sentence-colour-green = yeşil
filter-sentence-colour-mint = nane yeşili
filter-sentence-colour-cyan = camgöbeği
filter-sentence-colour-azure = gök mavisi
filter-sentence-colour-blue = mavi
filter-sentence-colour-purple = mor
filter-sentence-colour-magenta = macenta
filter-sentence-colour-pink = pembe
filter-sentence-colour-grey = gri
filter-sentence-sort-date = önce en yeniler
filter-sentence-sort-recent = önce son uygulananlar
filter-sentence-sort-color = renge göre sıralı
filter-sentence-sort-pop = renk vurgusuna göre sıralı
filter-sentence-sort-richness = önce en renkliler
filter-sentence-sort-minimalist = önce en sadeler
filter-sentence-sort-res = önce en yüksek çözünürlük
filter-sentence-list-type-all = Tüm duvar kâğıtları
filter-sentence-list-type-static = Görseller
filter-sentence-list-type-video = Videolar
filter-sentence-list-type-we = Sahneler
filter-sentence-list-shape-any = Her şekil
filter-sentence-list-shape-wide = Geniş
filter-sentence-list-shape-tall = Dikey
filter-sentence-list-size-any = Her boyut
filter-sentence-list-folder-all = Tüm klasörler
filter-sentence-list-colour-any = Her renk

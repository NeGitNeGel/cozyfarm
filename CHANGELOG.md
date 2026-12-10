# Changelog

Sürüm notları. Bir `vX.Y.Z` etiketi gönderilince o sürümün bölümü GitHub sürüm notu olur.

## [Yayımlanmadı] - Büyük harita

### Eklendi
- Zaman daha yavaş akıyor: 1x hızda bir gün 2 değil 8 dakika sürüyor. Çiftçi ekranda aynı hızla yürüyor ama yol artık
  oyun saatiyle saatler değil dakikalar sürüyor; işler biraz daha uzun sürüyor, günün verimi aynı kaldı.
- Harita 48x28'den 160x96'ya büyüdü ve tohumdan üretiliyor: kuzeyde orman, kuzeydoğuda taşlık tepe, doğuda dere ve köprü,
  küçük göller, doğuya giden köy yolu, harita kenarında ağaç duvarı. Çiftliğin çevresi eski yoğunlukta kaldı.
- Daha detaylı çizimler: zemin türleri (çayır, kuru ot, orman toprağı, çakıl), dört ağaç türü (meşe, çam, huş, çalı),
  kayalar, çiçekler, taş döşeli yol, yerde küçük ayrıntılar. Mevsim paletleri: sonbaharda turuncu yapraklar, kışın kar.
- Göl, tarla ve yol kenarları yumuşak ve yuvarlak (autotile); gölün kıyısında köpük, kışın buz.
- Derinlik: ağaçlar, binalar, çiftçi ve hayvanlar öne-arkaya doğru sırayla çiziliyor, altlarında gölge var.
- Kamera çiftçiyi yumuşakça izliyor; + / - ya da fare tekerleği ile yakınlaştırma.
- Planlı çiftlik avlusu: ev, ahır, sera, kümes, değirmen ve pazar tezgâhı artık birkaç karelik büyük, detaylı binalar.
  Ev her seviyede değişiyor (panjur, sundurma, çatı penceresi, taş kat). Değirmenin kanatları dönüyor, kışın çatılarda kar var.
- Işık katmanı: gün boyunca renk değişiyor (şafakta mor ve turuncu, gece mavi); fener, çiftçinin lambası ve yanan pencereler
  karanlığı yumuşak ışık halkalarıyla aydınlatıyor.
- Çiftçi yukarı yürürken arkadan görünüyor ve işin aletini elinde tutuyor: çapa, balta, kazma, olta, tohum kesesi,
  sepet, çekiç, sulama kovası. Çalışırken aleti sallıyor.
- Ekinler daha çok evreden geçiyor: tohum, filiz, fide, yapraklı, olgun; fazla bekleyen ekinin yaprakları sararıyor.
- Yolun sonunda bir köy var: evler, kuyu, tabela. Köylüler gündüz yoldan pazara yürüyüp geri dönüyor.
- Yaban hayatı: çayırda tavşanlar, orman kenarında otlayan geyikler, suda ördekler, gece tilki. Çiftçiden ve köpekten kaçıyorlar.
- Rüzgâr: esintiyle ağaçların tepesi dalga dalga eğiliyor (gövde yerinde kalıyor, her ağaç için ayrı çizilmiş kareler), fırtınada daha çok; duman, değirmen, bayrak, yağmur ve yapraklar rüzgârla gidiyor.
- Kıyıdaki ağaçlar, kayalar ve binalar suya yansıyor, yansıma dalgalanıyor.
- Şenlik günlerinde köy meydanında tezgâhlar, kuyunun çevresinde dans eden köylüler ve geceleri yanan bayrak süsleri var.
- Kamera turu: C tuşuyla (ve çiftçi uyurken kendiliğinden) kamera çiftliği, gölü, ormanı, tepeyi, köprüyü ve köyü dolaşıyor.
- İnşaat evreleri: çiftçi bina yaparken iskele içinde bina yerden yükseliyor.
- Üst paneldeki erzak sayıları artık küçük simgelerle gösteriliyor.
- Kar kışın ilk gününde yavaş yavaş yağıp yerleşiyor, ilkbaharın ilk gününde eriyor; göl de onunla donup çözülüyor.

### Düzeltildi
- Telefonda (iPhone, yan ekran) haritada tile sıraları arasında beliren yatay çizgiler: harita artık tam piksel
  sınırından başlıyor ve her çizim atlasta 1 piksellik kenar payıyla duruyor.
- Binalar kadraja girmeden önce çiziliyor; önceden köşe karesi görünene kadar hiç çizilmiyordu.
- Korkuluk rüzgârda sallanmıyor.
- Üst panel açılıp kapanıyor: panelin altındaki ok düğmesine (ya da Yukarı ok tuşuna) basınca panel yumuşakça ekranın
  üstüne kayıp gizleniyor, aşağı ok (ya da Aşağı ok tuşu) geri açıyor. Ok düğmesi hep görünür, dokunmaya uygun.
- Telefonda "Tam ekran" düğmesi oyunu donduruyordu (iPhone'da tam ekran yok, hata oyun döngüsünü durduruyordu). Artık tam ekran
  olmayan tarayıcıda düğme hiçbir şey yapmıyor, oyun akmaya devam ediyor.

### Değişti
- Kayıt biçimi CFS2: harita boyutunu ve tohumu saklıyor, sıkıştırılmış. Eski kayıtlar yeni haritanın ortasına taşınarak yüklenir;
  ileride harita yine büyüyünce kayıtlar aynı şekilde taşınacak.
- Eski kayıtlardaki binalar yüklenirken avludaki yeni yerlerine taşınır.

## [0.2.0] - Geliştirme planı

### Eklendi
- Köy siparişleri, mutfak ve yemek pişirme, ikinci yılda ahır ve inek (peynir).
- Bahçe süsleri (bank, kuş evi, çeşme, heykel) ve köy meydanına bitmeyen bağışlar: altın artık birikip durmuyor.
- Çiftçinin iki karakter özelliği; günlükte günün olayları; yıl sonunda yıl özeti.
- Türkçe harfli piksel yazı tipi: bütün ekran yazıları artık doğru Türkçe (ç, ğ, ı, İ, ö, ş, ü).
- Web: tarayıcıda kayıt, adres satırı seçenekleri (`?seed=`, `?day=`...), tıklanabilir düğmeler, telefon boyutu, karşılama kartı.
- Kayıt artık elindeki işi de saklar; yüklenen çiftçi işine devam eder.
- CI: her PR'da testler, clippy, web derlemesi, boyut sınırı ve 3 tohumlu telemetri. Etiketle sürüm paketleri.

### Değişti
- İkinci yılda tarım durmuyor (günlük hasat 0,5 -> 22-25); geç oyunda balık tutma %24 -> %2-13.
- Olgun ekinler gece çürümüyor.
- Kod modüllere bölündü (`src/sim/`, `hud.rs`, `font.rs`).

## [0.1.0]

- İlk sürüm: kendi kendine yaşayan çiftçi, mevsimler, hava, binalar, ev geliştirmeleri, balık tutma,
  şenlikler, günlük, kayıt, telemetri ve GitHub Pages'te web sürümü.

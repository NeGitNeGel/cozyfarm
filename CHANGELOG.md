# Changelog

Sürüm notları. Bir `vX.Y.Z` etiketi gönderilince o sürümün bölümü GitHub sürüm notu olur.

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

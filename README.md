# Cozy Farm

Kendi kendine yaşayan bir çiftçinin piksel-sanat çiftliği. Çiftçiyi bir yapay zekâ yönetir:
ne ekeceğine, ne zaman uyuyacağına, ne inşa edeceğine o karar verir. Sen sadece izlersin
(ve istersen zamanı hızlandırırsın).

**Tarayıcıda oyna:** https://negitnegel.github.io/cozyfarm/

## Neler oluyor?

- Dört mevsim (her biri 7 gün), yağmur, kar, fırtına, sıcak dalgası; kargalar ve tilkiler.
- Havuç, patates, tavuklar, arılar, meyve bahçesi, ahırda bir inek; göl kenarında balık.
- On bina, ev geliştirmeleri, çelik aletler, bayrak, yelkovan, bahçe süsleri ve köy meydanına bağışlar.
- Köyden siparişler, mutfakta yemek, şenlikler ve gezgin tüccar.
- Her çiftçinin iki karakter özelliği vardır (çalışkan, uykucu, balıkçı, bahçıvan, tutumlu).
- Çiftçi her akşam günlüğüne yazar (D tuşu); yıl bitince bir yıl özeti çıkar.
- Üst paneldeki "Karar puanları" çiftçinin o anda neden o işi seçtiğini gösterir.

## Kontroller

| Tuş | İş |
| --- | --- |
| 1 / 2 / 3 / 4 | Hız 1x / 4x / 16x / 64x |
| P | Durdur / devam |
| D | Günlük |
| S | Hemen kaydet (oyun her gün kendiliğinden kaydeder) |
| F / F11 | Tam ekran |
| ↑ / ↓ (ya da paneldeki ok) | Üst paneli gizle / aç |
| + / - veya fare tekerleği | Yakınlaştır / uzaklaştır |
| C | Kamera turu: kamera araziyi dolaşır (çiftçi uyurken kendiliğinden de) |
| Esc | Çık (masaüstü) |

Panelin altındaki düğmeler de aynı işi yapar; telefonda dokunmak yeterli.

## Başlangıç seçenekleri

Web'de adres satırına, masaüstünde ortam değişkeni olarak (`COZY_SEED=42` gibi):

| Web | Masaüstü | Anlamı |
| --- | --- | --- |
| `?seed=42` | `COZY_SEED` | Bu tohumla yeni bir dünya (paylaşılabilir; kaydını ezmez) |
| `?day=20` | `COZY_DAY` | O güne kadar ileri sar |
| `?phase=50` | `COZY_PHASE` | Günün saati, yüzde (50 = öğlen) |
| `?weather=2` | `COZY_WEATHER` | 0 güneşli, 1 yağmur, 2 fırtına, 3 kar |
| `?speed=16` | `COZY_SPEED` | Başlangıç hızı (0 = durmuş) |
| `?new=1` | `COZY_NEW=1` | Kaydı silip baştan başla |
| `?quiet=1` | `COZY_QUIET=1` | Karşılama kartını gösterme |

## Derleme

Rust (stable) yeterli; tek bağımlılık [macroquad](https://github.com/not-fl3/macroquad).

```sh
cargo run --release                                   # masaüstü
cargo test --release                                  # başsız testler
cargo build --release --target wasm32-unknown-unknown && python3 tools/serve_web.py   # web, http://localhost:8765
```

Linux'ta macroquad için `libx11-dev libxi-dev libgl1-mesa-dev libasound2-dev` gerekir.
Windows-GNU için `.cargo/config.toml` ve `linklibs/` bağlama sorununu çözer.

## Geliştirme

- Oyun kuralları `src/sim/` altında, çizim `src/main.rs`, `src/hud.rs`, `src/font.rs` içinde.
  Bütün çizimler `src/sprites.rs` içinde metin olarak durur; resim ya da ses dosyası yoktur.
- Denge değişikliğinden önce ve sonra: `COZY_SEED=7 cargo test --release export_headless -- --ignored`
  ve `python3 tools/analyze.py` (ayrıntılar `CLAUDE.md` içinde).
- Görsel kontrol: `node tools/shots.js` dört mevsimin ekran görüntülerini alır.
- Yapılacaklar `ROADMAP.md`, sürüm notları `CHANGELOG.md` içinde.
- `v0.2.0` gibi bir etiket gönderilince GitHub Actions Linux, Windows ve web paketlerini bir sürüme ekler.

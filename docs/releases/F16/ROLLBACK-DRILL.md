# F16 — Atomik güncelleme ve geri dönüş tatbikatı

- **Durum:** Tatbikat yapıldı (otomatik, gerçek dosyalarla), **uygulama içi
  akışa bağlandı** (Ayarlar → “Güncelleme öncesi yedeğe dön”) ve **çökme +
  gerçek disk dolması** senaryoları ölçüldü
- **Tarih:** 2026-10-24 (tatbikat) · 2026-10-25 (uygulama içi akış) ·
  2026-10-26 (süreç öldürme + gerçek ENOSPC)
- **Kod:** `crates/storage/src/lib.rs` (güncelleme zarfı + `rollback_vault`),
  `crates/storage/src/atomic.rs` (sabit bağlantı, geçici artık süpürme,
  tatbikat kancası), `crates/storage/src/error.rs` (`E_DB_ROLLBACK_WAL`,
  `E_DB_ROLLBACK_JOURNAL`, `E_DB_IO`), `crates/storage/src/pre_update.rs` (yedek keşfi +
  `rollback_and_resume`), `crates/storage/src/upgrade_tests.rs`,
  `crates/storage/tests/rollback_drill.rs`,
  `apps/desktop/src-tauri/src/commands.rs`
  (`vault_pre_update_backups`, `vault_rollback_pre_update`)

Bu belge bir **tatbikat kaydıdır**: her adım gerçek SQLCipher kasa dosyasıyla,
gerçek migrasyon dosyalarıyla ve gerçek geri dönüş koduyla çalıştırıldı.
Aşağıdaki davranışlar testle sabitlendi; hiçbiri "tasarım niyeti" değildir.

## Ne garanti ediliyor

1. **Yedeksiz güncelleme başlamaz.** Bekleyen migrasyon varsa `Database::open`
   önce `sqlcipher_export` ile şifreli kopya yazar, kopyayı açar, anahtarını ve
   `PRAGMA integrity_check` sonucunu doğrular; ancak ondan sonra migrasyonu
   uygular. Yedek yazılamaz/doğrulanamazsa hata `E_DB_MIGRATION_BACKUP` olur ve
   dosya **eski sürümde** kalır.
2. **Migrasyon tek işlemde.** Bir migrasyon dosyası yarıda düşerse (`CREATE
   INDEX` çakışması ile denendi) `schema_migrations` kaydı yazılmaz, şema eski
   sürümde kalır, yedek kullanılabilir durumda kalır.
3. **Yeni şema eski uygulamaya kapalı.** `schema_migrations` içinde daha yeni
   bir sürüm varsa `open` **hiçbir yazma yapmadan** `E_DB_SCHEMA_NEWER` döner;
   eski uygulama yeni kasayı açıp üzerine yazamaz.
4. **Geri dönüş kendi içinde atomik.** `rollback_vault` yedeği doğrular,
   mevcut dosyayı **sabit bağlantıyla** güvenlik kopyası olarak saklar
   (desteklenmiyorsa tam kopya + doğrulama), yedeği `rename` ile yerine koyar ve
   yerleşen dosyayı yeniden doğrular. Son doğrulama düşerse güvenlik kopyası
   atomik olarak geri konur. Yan dosyalar taşınmazsa eski `-wal` yeni dosyaya
   uygulanır ve kasa bozulur; bu yüzden taşınıyor.
5. **Kasa dosyası geri dönüş sırasında hiç ortadan kalkmaz.** Eski sıra dosyayı
   önce `rename` ile taşıyordu; süreç o arada ölürse kasa "yok" görünüyor ve
   `Database::open` (`SQLITE_OPEN_CREATE`) **boş bir kasa yaratıyordu**. Artık
   güvenlik kopyası bağlanır, yedek `rename` ile **üzerine** konur: `vault.db`
   her an vardır (süreç öldürme tatbikatıyla ölçüldü).
6. **Dolu yan dosya varken geri dönüş başlamaz.** Kasa yanında dolu `-wal`/
   `-shm` varsa (başka süreç/ düzgün kapanmamış kasa) `E_DB_ROLLBACK_WAL`
   döner; yan dosyalar yerinden oynatılıp içlerindeki işlemler kaybettirilmez.
   Dolu `-journal` (geri alma günlüğü) varsa `E_DB_ROLLBACK_JOURNAL` döner:
   günlükteki eski sayfalar `rename` sonrası **yeni** dosyaya uygulanıp kasayı
   bozardı (2026-12-01 tatbikatı).
7. **Disk doluysa geri dönüş başlamaz.** Yedek geçici ada kopyalanırken
   `E_DISK_FULL` döner; kasa **bayt bayt** değişmez, hedefte yarım dosya
   kalmaz. Dolu diskte kasa açılamıyorsa hata artık "yanlış anahtar" değil
   `E_DB_IO`'dur (yer açılınca açılır).
8. **Bozuk yedek reddedilir.** Yedek dosyası bozulmuşsa `rollback_vault`
   `E_DB_MIGRATION_BACKUP` verir ve **mevcut kasa dosyasına dokunmaz**.
9. **Uygulama içi akış kilitler → geri koyar → yeniden açar.**
   `rollback_and_resume` yedeği geri koyduktan sonra kasayı açar ve **güncel
   şemaya ilerletir**; dönen bağlantı kullanıma hazırdır. Geri dönüş düşerse
   `Err` döner ve çağıran kasayı eski hâlinde yeniden açar (kullanıcı kilitli
   kalmaz). Geri dönüş başarılı olup yeniden açılış düşerse
   `E_DB_ROLLBACK_REOPEN` **hangi sürümün geri konduğunu ve güvenlik
   kopyasının yolunu** taşır; sessizce yutulmaz.

## Yedek dosyası nerede

`<kasa>/vault.db.v<eski sürüm>-pre-update.bak`

Örnek: `vault.db.v12-pre-update.bak`. Aynı sürüm için yedek zaten varsa
üzerine yazılmaz; ilk sağlam yedek korunur (yeniden doğrulanır).
Geri dönüşün güvenlik kopyası: `vault.db.rollback-<unix>.safety`.

## Tatbikat adımları (testlerin yaptığı)

1. v12 şeması, **gerçek** `0001…0012` migrasyon dosyalarıyla kurulur; içine bir
   dosya kaydı (`Eski dosya`) yazılır.
2. `Database::open` çağrılır → v13'e güncellenir. Kontrol: `applied = [13]`,
   `pre_migration_backup()` dolu, yedek dosyası v12 şemasında ve açılıyor.
3. Ayrı senaryoda yedek yolu bir klasörle kapatılır → `open` `E_DB_MIGRATION_BACKUP`
   verir, dosya v12'de kalır.
4. Ayrı senaryoda v13'ün oluşturacağı indeks adı önceden yaratılır → migrasyon
   yarıda düşer (`E_DB_MIGRATION`), dosya v12'de kalır, yedek hâlâ açılıyor.
5. Ayrı senaryoda `schema_migrations`'a v14 satırı eklenir → `E_DB_SCHEMA_NEWER`;
   v13 kaydı ve `precedent_versions.full_text` sütunu **yok** (yazma olmadı).
6. Güncelleme sonrası yeni kayıt (`Yeni dosya`) eklenir, sonra
   `rollback_vault` çalıştırılır: ana dosya v12'ye döner, yalnız `Eski dosya`
   görünür; güvenlik kopyasında iki kayıt da durur.
7. Yedek bozulup `rollback_vault` çağrılır → hata; ana kasa v13'te ve verisi
   yerinde.

## Uygulama içi akış (Ayarlar → “Güncelleme öncesi yedeğe dön”)

Arayüzdeki düğme gerçek çekirdeği çalıştırır; local state ile “geri döndü”
görüntüsü üretilmez.

1. **Liste — `vault_pre_update_backups`:** kasanın yanındaki
   `<kasa>.db.v<N>-pre-update.bak` dosyaları bulunur. Her dosya **salt okunur**
   açılıp anahtarı ve `PRAGMA integrity_check` sonucu doğrulanır; addan okunan
   sürüm ile dosyanın bildirdiği sürüm ayrı alanlardır. Doğrulama yedeği
   değiştirmez; kendi bıraktığı boş `-wal`/`-shm` yan dosyalarını temizler,
   **dolu** bir `-wal` görürse bunu sorun olarak bildirir. Bozuk ya da başka
   kasanın yedeği listede **görünür** ama `usable=false` olur ve düğme kapalı
   kalır; neden yazılır.
2. **Onay:** düğme, kullanıcı onay alanına birebir `GERİ DÖN` yazmadan
   açılmaz (`E_ROLLBACK_CONFIRM`). Tek tıkla veri geri alma yok.
3. **Seçim:** istemci **yol göndermez**, listedeki dosya adını gönderir; ad
   yeniden doğrulanır, yol ayırıcısı/`..` reddedilir ve ad listede bulunanla
   birebir eşleşmek zorundadır (`E_ROLLBACK_BACKUP`).
4. **Geri dönüş:** kasa kilitlenir (bağlantı + önizleme belleği kapanır —
   Windows'ta açık dosya yerine konmaz), `rollback_and_resume` yedeği geri
   koyar, kasayı yeniden açar ve güncel şemaya ilerletir. Geri dönüş öncesi
   dosya `vault.db.rollback-<unix>.safety` olarak saklanır.
5. **Denetim:** istek **eski** kasaya (`vault_rollback`/`requested`, şema
   sürümleri), tamamlanma **geri konan** kasaya
   (`vault_rollback`/`completed`, `restoredVersion`, `resumedVersion`,
   `safetyCopy=true`) yazılır. Denetime dosya yolu yazılmaz.

Testler: `pre_update` 4 birim testi (kapsam/bozuk yedek/yanlış anahtar/ad
uyuşmazlığı/yan dosya temizliği), `upgrade_tests` 1 yeni uçtan uca test
(`in_app_rollback_restores_old_data_and_resumes_current_schema`: v12 kasa →
güncelleme → yeni kayıt → liste → geri dönüş → yalnız eski kayıt, şema güncel,
güvenlik kopyasında iki kayıt, denetim kaydı), komut testleri (ad kapısı, onay
metni).

## Çökme ve disk dolması tatbikatı (2026-10-26)

İki senaryo **gerçek** dosyalarla ölçüldü; hiçbiri taklit değil
(`crates/storage/tests/rollback_drill.rs`).

### 1) Geri dönüşün ortasında süreç öldürme

Çocuk süreç gerçek `rollback_vault` çağrısını yapar ve yedek **yerine
konmadan önce** bekler (`before_install` noktası; `atomic::drill_pause` yalnız
hata ayıklama derlemesinde etkin). Ebeveyn güvenlik kopyası görününce
`SIGKILL` gönderir.

| Ölçüm | Sonuç |
|---|---|
| Öldürme noktası | güvenlik kopyası hazır, `rename` **yapılmadı** |
| `vault.db` dosyası | **yerinde** (eski sırada *yoktu* — aşağıdaki kırmızı kanıt) |
| Açılış | açılır; kayıtlar `Eski dosya` + `Yeni dosya` (güncelleme sonrası veri) |
| Şema | güncel sürüm |
| Çökme artığı | 1 geçici dosya (`.vault.db.rollback-<pid>-<sıra>`) + güvenlik kopyası |
| Tekrar deneme | `sweptTemps=1` ile artık silinir; sonuç yalnız `Eski dosya` |

**Kırmızı kanıt:** eski sıra (kasayı önce `rename` ile taşıyan kod) geçici
olarak geri konup aynı tatbikat koşturuldu; `kasa dosyası yerinde kalmalı`
iddiası **düştü**. Yani test gerçekten kusuru yakalıyor, süs değil.

### 2) Gerçek disk dolması (8 MB APFS imajı, `#[ignore]`)

| Ölçüm | Sonuç |
|---|---|
| Kasa / yedek | 876.544 / 876.544 bayt (300 eski + 1 yeni kayıt) |
| Doldurucu | 5.177.344 bayt · **48 KiB** boşluk |
| `rollback_vault` | **`E_DISK_FULL`** ("No space left on device (os error 28)") |
| Kasa baytları | **birebir aynı**; geçici artık yok, güvenlik kopyası oluşmadı |
| Dolu diskte `Database::open` | **`E_DB_IO`** ("disk I/O error"; SQLCipher `SystemIoFailure`/`SHMCLOSE`) — *eskiden `E_DB_KEY` "anahtar yanlış veya veritabanı bozuk" diyordu* |
| Yer açıldıktan sonra | kasa açılır (**301** kayıt), geri dönüş başarılı (**300** kayıt), güvenlik kopyası 876.544 bayt |

### Bulunan kusurlar (defter #39–#41)

- **#39 (kritik): geri dönüşte "kasa yok" penceresi.** Eski sıra kasayı önce
  `rename` ile güvenlik kopyasına taşıyordu; süreç o arada ölürse dosya
  ortadan kalkıyor ve `Database::open` (`SQLITE_OPEN_CREATE`) **boş kasa**
  yaratıyordu — kullanıcı için "bütün dosyalar kayboldu". Düzeltme: sabit
  bağlantı (`hard_link_or_copy`; desteklenmiyorsa doğrulanmış tam kopya) +
  yedeğin `rename` ile **üzerine** konması.
- **#40 (işlevsel): her geri dönüş 32 KiB `-shm` artığı bırakıyordu.**
  `remove_empty_sidecars` yalnız **boş** dosyaları siliyordu; SQLite'ın
  bıraktığı `-shm` 32 KiB olduğu için kalıyordu. Ayrıca yedek doğrulaması
  kullanıcının klasöründe `-wal`/`-shm` bırakabiliyordu. Düzeltme:
  `remove_temp_sidecars` (yalnız bizim geçici kopyalarımızda) ve yedek
  doğrulaması `pre_update::verify_without_residue` ile.
- **#41 (işlevsel): disk dolu, "yanlış anahtar" gibi görünüyordu.** Tam dolu
  APFS'te ilk okuma `SystemIoFailure`/`SHMCLOSE` veriyor; kod bunu `E_DB_KEY`
  ("anahtar yanlış veya veritabanı bozuk") olarak bildiriyordu. Düzeltme:
  `classify_first_read_failure` → `E_DB_IO` (G/Ç sınıfı) / `E_DISK_FULL` /
  `E_DB_KEY` ayrımı; `retryable=true`.

### Bu turda eklenen davranış

- `rollback_vault` güvenlik kopyasını **bağlar** (kopyalamaz): kasa dosyası
  hiçbir an yok olmaz, ek yer maliyeti yok.
- Dolu `-wal`/`-shm` varken geri dönüş **başlamaz** (`E_DB_ROLLBACK_WAL`).
- Sahipsiz `.vault.db.rollback-*` artıkları geri dönüş başında süpürülür
  (`RollbackOutcome.swept_temps` sayısı döner).
- Aynı saniyedeki ikinci deneme önceki güvenlik kopyasının üzerine yazmaz
  (`-1`, `-2` sırası).

## Komut

```bash
cargo test -p dim-storage upgrade_tests
cargo test -p dim-storage pre_update
```

## Dürüst sınırlamalar

- **İkili (uygulama) geri dönüşü yok.** Uygulama içi düğme **veriyi**
  güncelleme öncesi hâline döndürür ve kasayı bu uygulamanın şema sürümüne
  yeniden yükseltir. Eski bir uygulama sürümüne dönmek kurulumla yapılır; bu
  akış onu yapmaz ve yaptığını iddia etmez. Gerçek bir imzalı sürüm
  yükseltmesi denenmedi (updater `active=false`, ADR-0012).
- **Ayrı kasaya kopyalama bu kartta yok.** Plan “güvenli dönüş” olarak
  doğrulanmış snapshot'ın ayrı kasaya yüklenmesini de sayar; bunun için
  Ayarlar'daki “Yedek al / Yedekten geri yükle” akışı kullanılır (tam yedek
  klasörü). Güncelleme öncesi `.bak` dosyasını tek başına yeni kasaya açma
  düğmesi **yok**.
- **Blob'lar geri alınmaz.** Güncelleme öncesi yedek yalnız veritabanıdır
  (`sqlcipher_export`); şifreli blob dosyaları şema güncellemesinden
  etkilenmediği için yerinde kalır. Blob'ları da geri almak isteyen tam yedek
  (`vault_backup`) kullanmalıdır.
- **Disk:** geri dönüş sırasında kasa dosyası bir kez güvenlik kopyası olarak
  saklanır; sabit bağlantı kurulabildiğinde **ek yer gerekmez**, kurulamayan
  dosya sisteminde kasa boyutu kadar boş alan gerekir. Yetersiz alanda işlem
  `E_DISK_FULL` verir ve kasa dosyası yerinde kalır (ölçüldü, 2026-10-26).
- **Dolu diskte kasa açılamaz.** SQLite WAL için yer bulamıyor; hata `E_DB_IO`
  (eskiden yanıltıcı biçimde `E_DB_KEY` idi). Yer açılınca kasa normal açılır
  (ölçüldü: 301 kayıt).
- **Tek yazıcı:** geri dönüş kasa kilidi altında çalışır; süre kasa boyutu ve
  migrasyon sayısıyla artar, bu sırada arayüzün diğer kasa komutları bekler.
  Dolu `-wal` görülürse geri dönüş **başlamaz** (`E_DB_ROLLBACK_WAL`); dolu
  `-journal` görülürse yine **başlamaz** (`E_DB_ROLLBACK_JOURNAL`, 2026-12-01).
- **Günlük kapısı varlık/doluluk düzeyindedir:** SQLite'ın "sıcak günlük"
  tanımını (başlık sağlaması) yeniden uygulamaz; bayt taşıyan her `-journal`
  geri dönüşü durdurur. Eskimiş/geçersiz günlük de bir kez açılışla temizlenir,
  veri kaybı yoktur — kapı **fail-closed**'dur.
- **Arayüz görsel QA'sı yok:** Tauri penceresi bu ortamda açılmadı; kart
  typecheck + birim testleri + üretim derlemesiyle doğrulandı, gerçek tıklama
  ve ekran görüntüsü doğrulaması yapılmadı. Bu turda karta iki sınır satırı
  eklendi (çökme + disk dolması); `vitest` lokalde koşulmadı (`node_modules`
  yok) — CI `arayüz` işi koşuyor.
- **Tatbikat sınırları:** süreç öldürme yalnız **macOS/APFS** ve hata ayıklama
  derlemesinde `drill_pause` kancasıyla; ürün derlemesinde kanca yok, gerçek
  çökme zamanlaması rastgele. Disk dolması tatbikatı 48 KiB boşlukla ve
  **876.544 baytlık** kasayla yapıldı. `hard_link` desteklemeyen dosya
  sistemindeki **kopya yolu** kodda var ama gerçek ortamda denenmedi. Ağ
  biriminde `rename`/bağlantı semantiği denenmedi. Uyku/uyanma ve harici disk
  kopması hâlâ denenmedi.

### 2026-11-10 yeniden koşum (şema v29)

`#[ignore]` tatbikatı bu makinede yeniden koşturuldu
(`cargo test -p dim-storage --test rollback_drill -- --ignored --nocapture`), güncel şemayla (v29):
kasa **925.696 bayt**, yedek **921.600 bayt**, imaj 48 KiB boşlukla dolduruldu (**5.111.808 bayt**) →
`rollback_vault` **`E_DISK_FULL`** ("No space left on device (os error 28)"); dolu diskte kasa açma
**`E_DB_IO`**; hedefte yarım dosya kalmadı (`yedek.db`, `vault.db`, `-shm`, `-wal`, `doldur.bin`);
yer açıldıktan sonra aynı çağrı başarılı ve `vault.db.rollback-…safety` güvenlik kopyası
**925.696 bayt**; `1 passed · 0 failed` (2,44 s). Şema büyüdüğü için kasa boyutu 2026-10-26
ölçümünden (876.544 bayt) farklı — tatbikat yine **gerçek dosyalarla**.

### 2026-11-14 yeniden koşum (şema v30, iki ayak)

Şema v30 (onay-maske bağı) sonrası tatbikatın **iki ayağı** da yeniden koşuldu:

- **Süreç öldürme** (hata ayıklama derlemesi, `drill_pause` kancası):
  `cargo test -p dim-storage --test rollback_drill -- --test-threads=1` →
  `2 passed · 0 failed · 1 ignored` (0,92 s). Kasa öldürmeden sonra **yerinde**
  ve açılabilir; yedeği yerine koyma adımı çalışmamış (301 kayıt değil, güncelleme
  sonrası veri); çökme geçici dosya + güvenlik kopyası bırakmış; **tekrar deneme**
  artıkları süpürüp yedekteki veriye dönmüş.
- **Gerçek disk dolması** (release,
  `cargo test --release -p dim-storage --test rollback_drill -- --ignored
  --test-threads=1`): kasa **925.696 bayt**, yedek **921.600 bayt** (v29 ile aynı
  boyut — v30 bu profilde yer büyütmedi), imaj 48 KiB boşlukla dolduruldu
  (**5.111.808 bayt**) → `rollback_vault` **`E_DISK_FULL`**; kasa dosyası yerinde
  ve **bayt bayt değişmedi**; bizim geçici/güvenlik artığımız kalmadı; dolu
  diskte `Database::open` **`E_DB_IO`**; yer açılınca kasa **301** kayıtla açıldı,
  aynı çağrı başarılı oldu, **300** kayda döndü ve güvenlik kopyası
  **925.696 bayt** yazıldı; `1 passed · 0 failed` (2,70 s).

**Dürüst sınır (2026-11-21):** öldürme ayağı yalnız macOS/APFS + hata ayıklama
derlemesinde ölçülür. `hard_link` desteklemeyen birimde **kopya dalı artık
ölçüldü** (exFAT, 32 MB, `linked=false`), ama ağ birimi `rename`/bağlantı
semantiği, uyku/uyanma, harici disk kopması ve bulut eşleme klasörleri hâlâ
denenmedi. Arayüz görsel QA'sı insan bekliyor.

### 2026-11-21 yeniden koşum (şema v62) + `hard_link` desteklemeyen birim

Şema v62'de üç ayak yeniden koşuldu; **üçüncü ayak yeni**: ürün kodundaki
`hard_link_or_copy`in **kopya** dalı (`linked = false`) bugüne dek hiç gerçek
ortamda koşmamıştı (APFS'te bağlantı kuruluyor). Gerçek **exFAT** imajında
`link(2)` desteklenmiyor.

- **Süreç öldürme** (hata ayıklama derlemesi, `drill_pause` kancası):
  `cargo test -p dim-storage --test rollback_drill -- --test-threads=1` →
  `2 passed · 0 failed · 2 ignored` (0,63 s). Öldürmeden sonra kasa **yerinde**
  ve açılabilir; yedeği yerine koyma adımı çalışmamış (güncelleme sonrası veri
  duruyor); çökme geçici dosya + güvenlik kopyası bırakmış; **tekrar deneme**
  artıkları süpürüp yedekteki veriye dönmüş.
- **Gerçek disk dolması** (release,
  `cargo test --release -p dim-storage --test rollback_drill -- --ignored
  --test-threads=1`): kasa **1.044.480 bayt**, yedek **1.032.192 bayt** (v30'daki
  925.696'dan büyük — arada 32 migrasyon var), imaj 48 KiB boşlukla dolduruldu
  (**4.849.664 bayt**) → `rollback_vault` **`E_DISK_FULL`**; kasa dosyası
  **bayt bayt değişmedi**; bizim geçici/güvenlik artığımız kalmadı; dolu diskte
  `Database::open` **`E_DB_IO`**; yer açılınca kasa **301** kayıtla açıldı, aynı
  çağrı **300** kayda döndü, güvenlik kopyası **1.044.480 bayt**; ayaklar
  birlikte `2 passed · 0 failed` (4,89 s).
- **Yeni ayak — `linked = false` (exFAT, 32 MB):** önce **ön koşul** ölçüldü:
  aynı birimde `hard_link_or_copy` **`false`** döndü (sabit bağlantı yok;
  kurulsaydı tatbikat yanlış dalı ölçerdi). Sonra gerçek geri dönüş: kasa
  **839.680 bayt**, yedek **827.392 bayt**, güvenlik kopyası **839.680 bayt** ve
  kasanın **baytları birebir aynı** — kopya dalında güvenlik kopyası doğrulanmış
  tam kopyadır; yedek dosyası tüketilmedi; ürünün `.rollback-` artığı kalmadı;
  geri konan kasa exFAT'ten kopyalanıp açıldığında **yalnız `Eski dosya`** var ve
  şema **güncel (v62)**.
  Dürüst not: exFAT'te macOS her dosya için `._*` AppleDouble yan dosyası bırakır
  (`._vault.db.rollback-…safety` dâhil) — bu **dosya sistemi üst verisi**, ürünün
  geçici dosyası değil; testin `.rollback-` filtresi bunları saymaz (adları `._`
  ile başlar). Disk dolması ayağında dolu diskteki başarısız açma denemesi
  SQLite'ın kendi `vault.db-wal`/`-shm` dosyalarını bırakır; bunlar da ürünün
  geçici artığı değildir.

### 2026-11-24 yeniden koşum (şema v68)

v62'den bu yana **6 migrasyon** geçti (v63–v68). Tatbikat kodu, ürün geri dönüş
yolu ve test fikstürleri **değişmedi**; üç ayak v68'de yeniden koşuldu. Bu bir
**yeniden koşum**dur: yeni davranış kanıtı değil, v62'de ölçülen garantilerin
yeni şemada hâlâ geçerli olduğunun kanıtı.

- **Süreç öldürme** (hata ayıklama derlemesi, `drill_pause` kancası):
  `cargo test -p dim-storage --test rollback_drill -- --test-threads=1` →
  `2 passed · 0 failed · 2 ignored` (**0,70 s**). Öldürmeden sonra kasa yerinde
  ve açılabilir; geri koyma adımı çalışmamış (güncelleme sonrası veri duruyor);
  tekrar deneme artıkları süpürüp yedekteki veriye dönmüş (test assertion'ları).
- **Gerçek disk dolması** (release,
  `cargo test --release -p dim-storage --test rollback_drill -- --ignored
  --test-threads=1`): kasa **1.089.536 bayt**, yedek **1.077.248 bayt**
  (v62'de 1.044.480 / 1.032.192 — 6 migrasyonun farkı), imaj 48 KiB boşlukla
  dolduruldu (**4.784.128 bayt**) → `rollback_vault` **`E_DISK_FULL`**; kasa
  dosyası **bayt bayt değişmedi**; bizim geçici/güvenlik artığımız kalmadı;
  dolu diskte `Database::open` **`E_DB_IO`**; yer açılınca kasa **301** kayıtla
  açıldı, aynı çağrı **300** kayda döndü, güvenlik kopyası **1.089.536 bayt**;
  iki ayak birlikte `2 passed · 0 failed` (**5,01 s**).
- **`linked = false` (exFAT, 32 MB):** ön koşul yine ölçüldü — aynı birimde
  `hard_link_or_copy` **`false`**. Kasa **884.736 bayt**, yedek **872.448
  bayt**, güvenlik kopyası **884.736 bayt** ve kasanın **baytları birebir
  aynı**; yedek tükenmedi; ürünün `.rollback-` artığı kalmadı; geri konan kasa
  açıldığında yalnız `Eski dosya` var ve şema **güncel (v68)**. exFAT'in `._*`
  AppleDouble yan dosyaları yine dosya sistemi üst verisidir.
- **Dürüst sınır:** aynı sınırlar geçerli — öldürme ayağı yalnız macOS/APFS +
  hata ayıklama derlemesinde; ağ birimi, uyku/uyanma, harici disk kopması ve
  bulut eşleme klasörleri denenmedi; her iki disk-dolması ayağı da yerel imajda
  (8 MB APFS / 32 MB exFAT) ölçüldü. Arayüz görsel QA'sı **insan bekliyor**.

### 2026-12-01 — sıcak işlem günlüğü (`-journal`) kapısı (yeni ayak)

Şema değişmedi (v68). Bu tur **yeni bir davranış** ekler: geri dönüş, kasa
yanında dolu `-journal` varken **başlamaz**. Tatbikat gerçek dosyalarla ve
öldürülen bir çocuk süreçle koşuldu.

**Ölçülen kusur (kırmızı-önce).** Kasa normalde WAL kipindedir; ama geri alma
(rollback) günlük kipinde açılmış bir kasa ya da düzgün kapanmamış eski bir
dosya `vault.db-journal` bırakabilir. Bugüne dek `rollback_vault` yalnız dolu
`-wal`/`-shm` dosyalarına bakıyordu; dolu `-journal` **hiçbir kapıya
takılmıyordu**. Çocuk süreç kasayı DELETE kipinde açtı, küçük sayfa önbelleğiyle
(`cache_size=2`) yarım işlem başlattı ve `SIGKILL` aldı →
`vault.db-journal` **36.360 bayt** (SQLite sihirli başlığı doğrulandı; kasa
905.216 bayt). Düzeltmeden önce `rollback_vault` bu günlüğü yok saydı, yedeği
`rename` ile yerine koydu ve dosyayı doğrularken SQLite sıcak günlüğü **yeni**
dosyaya uyguladı:

- dönen hata `E_DB_MIGRATION_BACKUP` — "güncelleme öncesi yedek alınamadı veya
  doğrulanamadı: E_DB_SQL: SQL hatası: vtable constructor failed:
  text_segments_fts"; yani hata **yedeği suçluyor**, oysa yedek sağlam;
- sıcak günlük **silindi** — yarım kalan işlemin kurtarma kaydı yok edildi;
- güvenlik kopyası geri konduktan sonra kasa **açılamadı**:
  `DatabaseCorrupt: database disk image is malformed` — yarım işlemin sayfaları
  günlüksüz kaldı; dosya boyutu aynı kaldı ama içerik bozuk (ayrı koşuda
  909.312 bayt).

**Düzeltme.** `rollback_vault`, dolu `-wal`/`-shm` kapısının hemen ardından
`journal_has_data` ile **dolu** `-journal` görürse `E_DB_ROLLBACK_JOURNAL` ile
durur; kasa ve günlük bayt bayt korunur, güvenlik kopyası/geçici dosya
oluşmaz. **Boş** günlük (SQLite onu sıcak saymaz) engellemez. Kurtarma tek
adım: kasa bir kez açılıp kapanınca günlük uygulanır ve silinir, sonra geri
dönüş normal çalışır. Arayüz eşlemesinde kod `retryable=true` (`ApiError`).

**Testler (yeni 3, `crates/storage/tests/rollback_drill.rs`):**

- `drill_child_leaves_hot_journal` — yardımcı çocuk (env yoksa hiçbir şey
  yapmaz); DELETE kipi + `cache_size=2` + yarım işlem + öldürülme.
- `rollback_refuses_while_a_hot_journal_is_present` — gerçek sıcak günlük:
  `E_DB_ROLLBACK_JOURNAL`, kasa ve günlük bayt bayt aynı, dosya kümesi
  değişmedi, sonra açılış günlüğü tüketir (yarım işlem görünmez) ve geri dönüş
  yedekteki veriye iner.
- `empty_journal_does_not_block_rollback` — negatif kontrol (boş günlük).

**Kapı (`scratch/dim-t16b-gate.py`, log `dim-t16b-gate-v2.log`):** taban üç
test yeşil; **5/5 KANIT** — M1 kapı kaldırılır, M2 günlük hiç dolu sayılmaz,
M3 (gevşetme) boş günlük de engeller, M4 eşik hatası (yalnız >10 MB engeller),
M5 yanlış hata kodu; her mutantta hedef test kırmızı, geri yazım sha256
`2aab6be2…`/`31b4eb58…` **birebir**. Dürüst olay: ilk kapı koşusu 3/5 verdi —
M3 metni iki yerde eşleşti, M4 `with_file_name` yüzünden aynı dizine baktığı
için davranışsızdı → mutantlar düzeltilip kapı **baştan** koşuldu; ilk
hükümler kanıt sayılmadı.

**Aynı turda yeniden koşulanlar:** öldürme ayağı
(`killing_rollback_before_install_keeps_vault_readable`) yeşil; imaj ayakları
(APFS `E_DISK_FULL`, exFAT `linked=false`) **bu turda yeniden koşulmadı** —
değişen kod yolu onların önünde yalnız yeni bir erken ret ekliyor, günlük
yokken davranış aynı; en son 2026-11-24'te v68'de ölçüldüler.

**Dürüst sınırlar:** (a) kapı **varlık/doluluk** düzeyindedir, SQLite'ın
"başlık sağlaması" denetimini yeniden uygulamaz (fail-closed); (b) kurtarma
kasayı bir kez açıp kapatmayı gerektirir; uygulama bunu kendiliğinden
yapmıyorsa kullanıcıya mesaj bunu söyler; (c) tatbikat macOS/APFS + hata
ayıklama derlemesinde; Windows'ta `-journal` semantiği ve gerçek Tauri
penceresi/görsel QA **insan bekliyor**; (d) yerel ağaçta başka ajanın
commit'siz `0069` migrasyonu vardı — tatbikat yerelde v69'da koştu; testler
`CURRENT_SCHEMA_VERSION` kullanır, CI'da v68'de de koşar.

### 2026-12-05 — üç ayak birlikte yeniden koşuldu (şema v69 çalışma ağacı)

2026-12-01'de yalnız öldürme ayağı yeniden koşulmuş, imaj ayakları
2026-11-24'teki v68 ölçümünde kalmıştı. Bu koşuda **üç ayak birlikte**
yeniden koşuldu: `cargo test -p dim-storage --test rollback_drill` →
**5 passed · 2 ignored · 0 failed (3,44 s)** (öldürme, sıcak günlük kapısı ve
yardımcı çocuk testleri dâhil); `cargo test -p dim-storage --test
rollback_drill -- --ignored --nocapture` → **2 passed · 0 failed (3,26 s)**.

- **Gerçek disk dolması (8 MB APFS imajı):** kasa **1.089.536 bayt**, yedek
  **1.077.248 bayt**, imaj 48 KiB boşlukla dolduruldu (**4.784.128 bayt**) →
  `rollback_vault` **`E_DISK_FULL`**; kasa bayt bayt değişmedi (test
  assertion); dolu diskte `Database::open` **`E_DB_IO`**; ürünün
  geçici/güvenlik artığı kalmadı; yer açılınca kasa **301** kayıtla açıldı,
  aynı çağrı **300** kayda döndü, güvenlik kopyası **1.089.536 bayt**.
- **`linked = false` (32 MB exFAT):** ön koşul `hard_link_or_copy` **`false`**;
  kasa **884.736 bayt**, yedek **872.448 bayt**, güvenlik kopyası **884.736
  bayt** kasanın baytlarıyla birebir; yedek tükenmedi; ürünün `.rollback-`
  artığı kalmadı; geri konan kasa açıldı, şema güncel (**v69**).
- **Dürüst not:** Bu bir **yeniden koşum**dur — tatbikat kodu ve ürün geri
  dönüş yolu 2026-11-24'e göre değişmedi; yeni davranış kanıtı değil.
  Koşum **çalışma ağacında v69'da** yapıldı (başka ajanın commit'siz `0069`
  migrasyonu; commit'li HEAD v68). Kasa/yedek baytları 2026-11-24 v68
  ölçümüyle **aynen aynı** (1.089.536 / 1.077.248; exFAT 884.736), `0069`
  sayfa büyütmüyor. Sınırlar aynı: yerel imajlar, macOS/APFS; Windows, ağ
  birimi, uyku/uyanma ve görsel QA **insan bekliyor**.

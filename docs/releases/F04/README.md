# F04 — UX ve dosya çalışma alanları

- **Sürüm etiketi:** `v0.3.0`
- **Durum:** Devam ediyor (aşağıdaki açık işler)
- **Tarih:** 2026-10-23

| İş | Durum | Kanıt |
|---|---|---|
| F04-T01 | ✅ | Dosyalar ekranı: liste, oluşturma, detay |
| F04-T02 | ✅ | arşivle / geri al / geri dönüşümlü silme |
| F04-T03 | ✅ | `row_version` çakışmasında `E_ROW_VERSION` |
| F04-T04 | ✅ | saklama kilidi (`retention_hold`) silmeyi engeller |
| F04-T07 | ✅ | **iptal gerçek** (süreç durdurulur, yarım çıktı yazılmaz) + ayrıştırma arayüz iş parçacığını kilitlemez + **canlı aşama/sayım** (worker ilerleme çerçevesi → `parse-progress` olayı → arayüz sayacı) + **maskeleme de kuyruk işi** (kasa kilidi worker boyunca tutulmaz, `redact-progress` aşamaları, iptal) + **yeniden deneme gerçekten çalışır** + **yeniden deneme kaydedilmiş ayarlarla koşar** (2026-10-28) |
| F04-T08 | 🚧 | **merkezi sözlük + biçimlendirme katmanı** — kabuk (`App.tsx`), **14 ekran** + **5 bileşen** (`JobQueueCard`, `WorkerBudgetCard`, `Notes`, `DualReader`, `PageMap`) + **26 yardımcı lib** taşındı → kapı kapsamı **46 dosya**; **kalan yüzey 0 gömülü kullanıcı metni** (3 belgelenmiş istisna: geliştirici iddiası `main.tsx`, dosya adı regex'i `lib/filename.ts`, satır sonu yorumu `lib/backup-schedule.ts`). Kapı **genel** (taşınmış dosyada yorum dışında Türkçe harf kalmaz) + **sözlük bağı** testi. **Okuyucu davranış testi eklendi** (`components/DualReader.test.tsx`, 6 test; mutasyonla kanıtlandı) — 2026-10-31. **İnceleme davranış testi eklendi** (`screens/Review.test.tsx`, 7 test; 4 mutasyonla kanıtlandı; dosya değişiminde bayat alıntı hükmü kusuru düzeltildi) — 2026-10-31. **Arama davranış testi eklendi** (`screens/Search.test.tsx`, 10 test; başarısız aramada bayat sonuç kusuru düzeltildi) — 2026-11-01; **uçuş yarışları bölümüyle 20 teste genişletildi** (+10 test, 10 mutasyonla kanıtlandı; geç gelen arama yanıtı yeni aramayı/dosyayı/kapsamı eziyordu, kilit erken açılıyordu, düşen belge okuması önceki dosyanın tür/etiketlerini bırakıyordu) — 2026-11-03. **Dosyalar davranış testi eklendi** (`screens/Cases.test.tsx`, 13 test; 3 mutasyonla kanıtlandı; dosya değişiminde bayat veri + bayat hata bildirimi kusurları düzeltildi) — 2026-11-01. **Emsal davranış testi eklendi** (`screens/Precedents.test.tsx`, 15 test; 5 mutasyonla kanıtlandı; emsal/dosya değişiminde bayat türetilmiş veri + başka karara izin kaydı yazılması + bayat doğrulama/hata kusurları düzeltildi) — 2026-11-01. **Sağlayıcılar davranış testi eklendi** (`screens/Providers.test.tsx`, 17 test; 8 mutasyonla kanıtlandı; yoklama/yenileme/matris/sınama/mimari/paket/kalıntı yollarında **bayat rapor** kusurları + bayraksız yetenek uyarısı düzeltildi) — 2026-11-01. **AI davranış testi eklendi** (`screens/Ai.test.tsx`, 20 test; 5 mutasyonla kanıtlandı; dosya değişiminde **önceki dosyanın aktarım onayı/önizlemesi/adayları/raporu** kalıyordu — eski onayla yeni dosyada çalıştırma başlatılabiliyordu —, düşen çalıştırma seçimi ve düşen doğrulama bayat durum bırakıyordu, önizleme isteği sessizce yutuluyordu) — 2026-11-01. **Kronoloji davranış testi eklendi** (`screens/Timeline.test.tsx`, 15 test; 4 mutasyonla kanıtlandı; dosya değişiminde bayat olay/panel (INV-05), düşen kaynak isteğinde bayat bağlantı/çapa, başarılı işlemde bayat hata ve ham ilişki rozeti düzeltildi) — 2026-11-02. **Kontrol listesi davranış testi eklendi** (`screens/Checklists.test.tsx`, 15 test; 5 mutasyonla kanıtlandı; dosya değişiminde bayat madde/katalog/belge/bildirim (INV-05), düşen yüklemede bayat veri, “Güncel kaydı yükle” sonrası bayat hata ve başarısız işlemde bayat yeşil bildirim düzeltildi) — 2026-11-02. **Ayarlar davranış testi eklendi** (`screens/Settings.test.tsx`, 17 test; 5 mutasyonla kanıtlandı; geri dönüş sonucu paneli yedek listesi boşalınca **hiç görünmüyordu**, düşen yedek alma/GC/geri yükleme önceki yeşil sonucu bırakıyordu, başarılı parola değişiminden sonra eşleşmeyen deneme eski yeşil bildirimi silmiyordu) — 2026-11-02. **Görevler davranış testi eklendi** (`screens/Tasks.test.tsx`, 17 test; 7 mutasyonla kanıtlandı; dosya değişiminde bayat görev/hatırlatıcı/bildirim (INV-05) ve **geç gelen eski yanıtın yeni listeyi ezmesi**, düşen yükleme/tazelemede bayat liste, başarılı işlemde bayat kırmızı hata, düşen kuyrukta bayat yeşil bildirim, tarih silinince sessizce taşınan hatırlatma politikası ve dosya yokken yanlış gerekçe düzeltildi) — 2026-11-02. **Çıktılar davranış testi eklendi** (`screens/Exports.test.tsx`, 22 test; 9 mutasyonla kanıtlandı; dosya değişiminde bayat kapsam/çıktı/paket satırı (INV-05), düşen kapsam isteğinde bayat kapsam, başarılı tazelemede silinmeyen kırmızı hata, uçuştaki dışa aktarma/tazeleme yanıtlarının yeni dosyayı ezmesi, devir paketi parolasının başarıdan sonra ekranda kalması ve “Kapsam okunamadı” ile “okunuyor”un karışması düzeltildi) — 2026-11-02. **Maskeleme davranış testi eklendi** (`screens/Redaction.test.tsx`, 20 test; 8 mutasyonla kanıtlandı; dosya değişiminde bayat sonuç/önizleme/bölge ve geç gelen belge listesinin yeni dosyayı ezmesi (INV-05), sürüm değişiminde bölgelerin **başka sürüme** taşınması (§13.5), önizlemenin yüklendiği sayfaya bağlı olmaması (yanlış sayfaya bölge yazımı), sayfa getirmenin “Maskeleniyor…” görünmesi, düşen belge listesinin önceki dosyanın belgelerini bırakması, maskeleme sürerken hedefin değiştirilebilmesi ve sözlük dışı yer tutucu düzeltildi) — 2026-11-02. **İş kuyruğu/bütçe kartı ve çalışma alanı davranış testleri eklendi** (`JobQueueCard` **20** + `WorkerBudgetCard` **7** + `Workspace` **4** = 33 test; 7 mutasyonla kanıtlandı; hata dalı bütün kartı siliyordu, üç asenkron yazma yolunda yanıt sırası yoktu, kasa kilitlenince önceki oturumun bildirimi/izlemesi taşınıyordu) — 2026-11-02. **Notlar davranış testi eklendi** (`components/Notes.test.tsx`, **23 test**; 9 mutasyonla kanıtlandı; dosya değişiminde önceki dosyanın notları/not paneli/taslak metni taşınıyor ve **eski dosyanın notuna yazılabiliyordu** (INV-05), düşen liste ve düşen tazeleme bayat satır bırakıyordu, liste/taslak okumalarında yanıt sırası yoktu, uçuştaki taslak yazımı not eklendikten sonra taslağı geri getiriyordu) — 2026-11-02. **Kasa kapısı davranış testi eklendi** (`screens/Unlock.test.tsx`, **14 test** + `lock-behavior.test.tsx`te 1 App düzeyi; 9 mutasyonla kanıtlandı; faz kartı çalışan belge içe aktarmayı "henüz yok" diye yazıyordu, "Geri" tek kopya kurtarma anahtarını onaysız düşürüyordu, **gezinme anahtarı yok ediyordu** (anahtar artık `App`te), istek sürerken kip/alanlar açıktı, kip değişiminde bayat hata kalıyordu ve seçili kip ekran okuyucuya bildirilmiyordu) — 2026-11-02. **Dosyalar ekranının yazma yolları genişletildi** (`screens/Cases.test.tsx`, **+10 test** = 23; 9 mutasyonla kanıtlandı; içe aktarma/etiket ekleme/etiket kaldırma **başarılarında bayat kırmızı hata** kalıyordu, işlem uçuşta dosya değişince içe aktarma sonucu/ayrıştırma özeti/toplu sonuç **yeni dosyaya** yazılıyordu, eski sürümün ilerleme olayı yeni dosyada çiziliyordu, arşivleme yeni seçimi kapatıyordu ve düşen kapsam okuması önceki kapsamın listesini bırakıyordu) — 2026-11-03. **Sayfa haritası davranış testi eklendi** (`components/PageMap.test.tsx`, **10 test** + `DualReader.test.tsx`te **+2**; 8 mutasyonla kanıtlandı; künye/aria kutusu olmayan blokları da sayıyordu, künye ham döndürmeyi yazıyordu (450° → 90°), hedef sayfadan başka sayfaya geçilince arama vurgusu yeni sayfaya taşınıyordu ve vurgu aralığı yokken tüm kutular isabet gibi boyanıyordu) — 2026-11-03. **Kabuk davranış testi eklendi** (`src/app-shell.test.tsx`, **16 test**; 9 mutasyonla kanıtlandı; kilit başarılı ama durum okuması düşünce açık ekran/içerik kalıyordu (fail-open), otomatik kilit hatası sessizce yutuluyor ve ikinci deneme on dakika bekliyordu, çift tık iki kilit isteği gönderiyordu, başarılı kilitte bayat hata kalıyordu, kasa açılışında hareketsizlik sayacı sıfırlanmıyordu, otomatik yedek açılışta hiç koşmuyordu) — 2026-11-03. **Dosyalar ekranının eşzamanlı okumaları genişletildi** (`screens/Cases.test.tsx`, **+10 test** = **33**; 10 mutasyonla kanıtlandı; liste ve kaynak okumalarında yanıt **sırası** yoktu — geç gelen eski kapsam listeyi eziyor, geç "kayıt bulunamadı"/hata son seçimin üstüne yazılıyordu —, toplu ayrıştırma sürerken tekil Ayrıştır/OCR açıktı (aynı sürüm iki kez), etiket girişi koşulsuz temizleniyordu (uçuşta yazılan yeni etiket siliniyordu), etiket ekleme/kaldırmada uçuş kilidi yoktu (çift yazma) ve dosya seçici reddi sessizdi) — 2026-11-04. **Kontrol listesi ekranının uçuş yolları genişletildi** (`screens/Checklists.test.tsx`, **+12 test** = **27**; 12 mutasyonla kanıtlandı; `load`, kopyalama ve kaydetme yanıtlarında **dosya nesli** yoktu — geç gelen liste yanıtı ve geç hata yeni dosyayı eziyordu —, arka plan tazelemesi uçuşta yazılan **başka maddenin notunu siliyordu** (sessiz kayıp), kaydetme bildirimi tazeleme sürerken dosya değişirse yeni dosyaya yazılıyordu, dosya değişimi uçuştaki yazmanın kilidini devretmiyor ve eski yazmanın `finally`si yeni kilidi erken açıyordu) — 2026-11-04. **Çıktılar ekranının uçuş yolları genişletildi** (`screens/Exports.test.tsx`, **+9 test** = **31**; 10 mutasyonla kanıtlandı; dışa aktarma uçuştayken dosya değişince `busy` **devredilmiyordu** — yeni dosyanın altı düğmesi eski isteğin yanıtına kadar (yanıt hiç gelmezse süresiz) kapalı kalıyordu —, `run`/`runPackage` `finally`si **koşulsuz** kilidi bırakıyordu (devredilen isteğin kapanışı yeni dosyada başlatılan yazmanın kilidini erken açıyordu), paket başarısı uçuşta yazılan **yeni parolayı** siliyordu, kaydet/klasör diyaloğu açıkken ikinci tık **ikinci pencere + ikinci yazma** üretiyordu ve seçici reddi (`save`/`open`) **sessizdi**) — 2026-11-04. **Kapsam şeridi ayrıldı** (`screens/Exports.test.tsx`, **+7 test** = **38**; 9 mutasyonla kanıtlandı; tek nesil sayacı yüzünden **ilgisiz bir yazma** kullanıcının istediği kapsam tazelemesini düşürüyor ve `coverageLoading` kilidi **asılı** kalıyordu; **diyalog açıkken dosya değişince** yazma eski dosya için başlıyor, istek yeni nesli aldığı için kapıdan geçiyor ve eski dosyanın “yazıldı” satırı + kapsamı **yeni dosyanın altına** düşüyordu (INV-05); kapsam okuması uçuştayken “Yenile” her tıkta yeni tam sayım sorgusu açıyordu) — 2026-11-05. **Çekirdek parola kapısı + `PackageView.path` sözleşmesi** (`crates/vault/src/package.rs` + `commands.rs`): kısa parola artık **çekirdekte** `E_PACKAGE_PASSWORD` ile reddediliyor (hiçbir dosya yazılmadan), `path` şifreli pakette `null`, silinemezse dolu + arayüz uyarısı; paket içi `README.txt` şifreli pakette "açık metin" demiyor — 2026-11-05. **Paketleme çekirdeğe taşındı** (`dim_vault::package::seal_dir`): zip/şifreleme düşünce **açık metin klasörü ve geçici arşiv** silinir, yarım `.dimpak` hedef adda görünmez, düşen paketleme kaydı `ready` bırakmaz — 2026-11-05. **Dosyalar ekranının yazma kilidi dosya nesline bağlandı** (`screens/Cases.test.tsx`, **+3 test** = **44**; 3 mutasyonla kanıtlandı; ayrıştırma/içe aktarma/oluşturma/arşivleme uçuşta dosya değişince kilit **devredilmiyordu** — yeni dosyanın düğmeleri ve sürükle-bırak eski isteğin yanıtına kadar kapalıydı —, eski isteğin `finally`si yeni dosyada başlatılan yazmanın kilidini erken açıyordu) — 2026-11-06. **Sözlük vurgu temizliği (2026-11-29):** düz metne sızmış markdown `**` 11 değerden kaldırıldı, sözlük kapısı eklendi (aşağıdaki bölüm). Açık: **görsel QA** (Tauri penceresi bir kez bile açılmadı) + Vite 500 kB kod bölme kararı (**insan**); **JSX metni kapısı (2026-11-29):** gömülü ASCII Türkçe sözcük (`· karakter`) sözlüğe taşındı, TSX metin/öznitelik kapısı eklendi (aşağıdaki bölüm). **Belge durumu rozeti (2026-11-29):** arama sonucunda ham `archived`/`quarantined` token'ı sözlük etiketine çevrildi (aşağıdaki bölüm). **Dışa aktarma dosya adı (2026-11-29):** şapkalı Türkçe harf korunur, Windows aygıt adı ve son boşluk tuzağı kapatıldı (aşağıdaki bölüm) |

## Dosyalar ekranı — yazma kilidi dosya nesline bağlıdır (2026-11-06)

**Ölçülen kusur (eski kod, gerçek):** `Cases.tsx` yazma kilidini düz bir `busy`
bayrağı ve `workingRef` ile tutuyordu; ikisi de **dosya nesline** bağlı değildi.
Dosya listesi düğmeleri `busy` ile kapatılmadığı için ayrıştırma sürerken başka
dosyaya geçilebiliyordu ve:

1. **Kilit devredilmiyordu.** Uzun bir ayrıştırma (worker, dakikalar) sürerken
   başka dosyaya geçen kullanıcıda "Belge ekle", "Yeni dosya", arşivle/sil ve
   **sürükle-bırak** eski isteğin yanıtına kadar — yanıt hiç gelmezse süresiz —
   kapalı kalıyordu; bırakılan dosya `E_DROP_BUSY` ile reddediliyordu.
2. **Devredilen kilidin erken açılması (kapı yok).** `endWork()` koşulsuz
   `setBusy(false)` + `workingRef=false` yapıyordu; dosya değişiminden sonra yeni
   dosyada başlatılan bir içe aktarma uçuştayken eski isteğin `finally`si onun
   kilidini açabilir, bırakılan ikinci dosya paralel içe aktarılabilirdi.

**Düzeltme (`Cases.tsx` +36/−10):** `beginWork()` artık bir **nesil numarası**
döndürür (`workSeq`); `endWork(seq)` yalnız kendi neslinde kilidi bırakır.
Dosya değişimi effect'i `workSeq`i artırır, `workingRef`i sıfırlar ve `busy`i
bırakır — kilit **devredilir**; eski isteğin kapanışı `workSeq` kapısından
geçemez, sonucu zaten `caseGen` kapısından yazmaz (INV-05). Dört yazma yolu da
(`create`, `importFromPath`, `parseDocument`, `mutate`) kendi neslini taşır.

**Neden güvenli (ürün sınırı):** devir, eski isteği durdurmaz — zaten çekirdekte
sürüyordu. Eşzamanlılığı çekirdek sınırlar: `ParsePool` en fazla **iki** worker
(§17.3, büyük belge tek başına) ve kasa yazımları tek yazıcı kilidinin arkasında
**seridir**. Yani devir yeni bir güvenlik sınırı açmaz; yalnız arayüzün eski
isteğe bağımlılığını kaldırır.

**Testler (`screens/Cases.test.tsx` 41 → 44):** (a) ayrıştırma sürerken dosya
değişince yeni dosyanın düğmeleri eski yanıtı beklemez; (b) eski isteğin kapanışı
yeni dosyada başlatılan içe aktarmanın kilidini erken açmaz (düğme kapalı kalır,
bırakılan dosya `E_DROP_BUSY`); (c) ayrıştırma sürerken dosya değişince bırakılan
dosya **yeni** dosyaya aktarılır (eski isteğe takılmaz).

**Kapı kanıtı (gerçek koşular, her mutasyon tek başına; geri yükleme sha256
`03a4e491…3575` birebir):** düzeltme öncesi HEAD sürümünde üç yeni testin üçü de
kırmızı (`3 failed | 41 passed`). M1 (dosya değişiminde devir kaldırıldı) → üçü
kırmızı; M2 (`endWork` nesil kapısı kaldırıldı) → yalnız (b); M3 (devirde
`workingRef` sıfırlanmıyor) → yalnız (c).

**Dürüst sınırlar:** toplu ayrıştırma (`batchBusy`) **hâlâ ekran genelinde tek
uçuş** ve dosya değişiminde devredilmez — çekirdekte aynı anda iki toplu koşu
(4+4 worker adayı) açmamak için bilinçli; yeni dosyada tekil Ayrıştır/OCR o
koşu boyunca kapalı kalır. Kilidin gerçek Tauri penceresinde ölçümü ve görsel QA
**insan bekliyor** (jsdom tarayıcı değil; `api` mock'lu).

## İlerleme olayı çalıştırma kimliği (2026-11-06)

**Ölçülen kusur:** `parse-progress` / `redact-progress` olayı yalnız `versionId`
taşıyordu; arayüz kapısı da yalnız sürüme bakıyordu. Aynı sürümde art arda iki
ayrıştırma/maskeleme koştuğunda birincinin **gecikmiş** karesi ikincinin ilerleme
satırına yazılabiliyordu (avukat, hiç işlenmemiş bir çalıştırma için "3 / 4 · %75"
görebiliyordu).

**Düzeltme:** `ParseProgressEvent` artık `runId` taşır (5 alan: `versionId`,
`runId`, `stage`, `done`, `total`). Kimliği **çağıran** üretir ve komuta verir
(`document_parse`, `document_redact`, `document_redact_regions`); çekirdek her
karede aynı kimliği yayımlar. `progress_run_id` kimliği kırpar, **boş kimliği
`null`** sayar (boş dize hiçbir çalıştırmayla eşleşmezdi). Kuyruktan kendiliğinden
başlatılan işler (`documents_parse_pending`, `job_retry`, `job_run`) `runId: null`
yayımlar — çekirdek çağıranın bilmediği bir kimliği uydurmaz; arayüz o kareleri
kendi satırına yazmaz, kuyruk satırını `jobs.progress_*` alanlarından okur.
`Cases.tsx` ve `Redaction.tsx` kapıları `(versionId, runId)` çifti üzerinden
çalışır; `finally` yalnız kendi kimliğinde temizler, hedef değişimi kimliği
kapatır (INV-05).

**Kapı kanıtı:** tek kapı mutasyonuyla R1 (Redaction kimlik kapısı), R2 (kimliksiz
olay) ve C1 (Cases kimlik kapısı) kendi testlerini düşürdü; Rust'ta `run_id: None`
ve normalizasyon kaldırıldı mutasyonları da kırmızı. Masaüstü kabuk test tabanı
**34 koşar / 5 yoksayılır** (kaynak 39), arayüz toplamı **1171 test**. Ayrıntı:
`docs/releases/F13/README.md` (2026-11-06 tur kaydı).

**Dürüst sınır:** kimlik arayüz üretimidir; doğrudan IPC kimlik vermezse ilerleme
**görünmez** (yanlış satır yazılmaz). Gerçek Tauri penceresi ve görsel QA insan
bekliyor.

## Paketleme çekirdeğe taşındı — açık metin kalıntısı kapatıldı (2026-11-05)

Önceki turun **açık kaydı (a)**: "klasör oluşturulduktan sonra `zip_dir`/`seal`/yazma düşerse açık
metin klasör diskte kalır — hata görünür ama temizlik yok". Koda karşı okundu; aynı sözleşmede
**iki yalan** daha ölçüldü.

**ÖLÇÜLEN KUSUR 1 (açık metin kalıntısı, en ağırı — açık kayıt a):** `export_package` klasörü
yazdıktan sonra zip → oku → `seal` → yaz → sil zincirini **çağıranın içinde** kuruyordu. Aradaki
her `?` hata dönüşü hedefte `case.json` / `KAPSAM.md` / `README.txt` / `manifest.json` taşıyan
**açık metin** klasör bırakıyordu; `seal` adımına kadarki düşüşlerde ayrıca **açık metin `.zip`**
kalıyordu. Kullanıcı "paket oluşturulamadı" görürken parola verdiği dosya şifresiz duruyordu ve
bunu hiçbir yerde yazmıyordu. (Kapı: `seal_dir` hata yolunda klasörü silmezse test kırmızı.)

**ÖLÇÜLEN KUSUR 2 (kayıt "hazır" diyordu):** `record_export` paketlemeden **önce** yazılıyor ve
durum `ready` oluyordu; paketleme düştüğünde kayıt "dışa aktarıldı" diyor, ortada dosya olmuyordu.
Sıra bilinçli (denetlenemeyen aktarım yapılmaz) — bu yüzden düşen adım kaydı **`failed`** işaretler.

**ÖLÇÜLEN KUSUR 3 (yarım `.dimpak`):** paket doğrudan hedef ada `fs::write` ile yazılıyordu;
kesilen bir yazma **yarım `.dimpak`** bırakabilirdi — geçerli paket sanılır.

**Düzeltme (`crates/vault/src/package.rs` +134, `crates/storage/src/exports.rs` +51,
`commands.rs` +44/−44, `crates/vault/Cargo.toml` +4, `crates/vault/src/lib.rs` +4):** paketleme
`dim_vault::package::seal_dir` + `zip_dir`e taşındı (tek sözleşme): parola **hiçbir şey
yazılmadan** doğrulanır; zip ve paket **geçici ada** yazılıp `rename` ile yerleştirilir (yarım
dosya hedef adda görünmez, başarısız yazma önceki geçerli arşivi bozmaz); her düşüşte geçici arşiv,
geçici paket ve **açık metin klasörü** silinir; klasör silinemezse `E_PACKAGE_PLAINTEXT`
**yolu yazar**. Silinebildiğinde `leftover_dir: None` döner. `export_package` ince bir kabuk
kaldı; düşüşte `fail_export` kaydı `failed` yapar. `zip_dir` yedeğin tek dosyalık arşiviyle
**aynı** yardımcıdır (geçici ad + `rename` davranışı korunur) → `zip` bağımlılığı masaüstü
kabuğundan çıktı, paket biçimiyle birlikte tek yerde duruyor.

**Testler:** `crates/vault/tests/package.rs` **4 → 13** (+9; mutlu yol, kısa parola hiçbir şey
yazmaz, zip düşünce açık metin silinir, silinemezse yol bildirilir, hem düşüş hem silinememe →
`E_PACKAGE_PLAINTEXT` + yol, `zip_dir` geçici dosya bırakmaz, yarım arşiv bırakmaz, **önceki
geçerli arşivi bozmaz**, hedef adda klasör varsa kullanıcının klasörü silinmez). `exports.rs`
**+1** (düşen kayıt `failed`, ikinci kez düşürülemez).

**Kapı kanıtı 8/8** (her koşu orijinal metinden; geri yükleme sha256
`ecd23fed7a2f491f70914db63857b1a0061a43a99869a70e743505c783dbee3f` /
`331b5de1f0bf4aa6100df0a69274946c74c989b774eb3a824f741980bf079bd7` birebir): M1 hata yolunda
açık metin silinmez (**3**), M2 geçici arşiv silinmez (1), M3 geçici paket silinmez (1),
M4 kalıntı yolu bildirilmez (**2** — biri silmenin kendisi), M5 kalıntı hatası ayrı kod taşımaz (1),
M6 kısa parola önce doğrulanmaz (1), M7 arşiv geçici ada yazılmaz (1), M8 başarısız kayıt yeniden
düşürülebilir (1). **Dürüst:** M7 ilk turda **YEŞİL kaldı** (temizlik yarım dosyayı zaten siliyordu
→ atomikliği ölçen test yoktu) → `zip_dir_failure_keeps_the_previous_archive` eklendi, M7 yeniden
ölçüldü (`1 failed`). M4 iki testi düşürür: mutasyon `remove_path(dir)` çağrısını da kaldırıyor.

**Ölçüm:** `cargo test --workspace --all-targets` tümü yeşil (dim-storage lib **392**; dim-vault
**17 lib + 13 `tests/package.rs` + 3 `tests/password_change.rs`**) · `cargo clippy --workspace
--all-targets -D warnings` temiz (16,6 sn) · masaüstü `cargo clippy --all-targets -D warnings`
temiz (2 dk 41 sn, soğuk) · `cargo fmt` iki manifest temiz · `tsc --noEmit` temiz · `vitest`
**1120/1120** (60 dosya) · `pnpm build` temiz (**588,78 kB**, `index-DTcoOR6K.js`, gzip
**158,94 kB**; TS değişmedi → paket birebir aynı).

**Dürüst sınırlar:** `export_package` ve `vault_backup` **komut olarak koşulmadı** —
`State<AppState>` kurup komutu çağıran test altyapısı yok, `commands_tests.rs` CI'da koşmuyordu
(masaüstü işi yalnız derlerdi; 2026-11-06: `masaüstü kabuk` işi bu testleri artık koşuyor —
beş `#[ignore]`lı gerçek-worker ölçümü de aynı tarihten beri
`scripts/desktop_test_gate.py --ignored` ile CI'da koşuyor). Kablolama **derleme + clippy** ile doğrulandı; davranış
`seal_dir`/`zip_dir` düzeyinde **gerçek dosya sistemiyle** test edildi. İzin tabanlı düşüş
testleri `#[cfg(unix)]` (CI matrisi ubuntu + macOS; Windows'ta koşmaz). `record_export` sırası
değişmedi (denetim önce); durum **arayüzde gösterilmiyor**, `list_exports` taşır.

**Açık kayıt:** (a) açık metin klasörü silinemezse paket yine üretilir ve kayıt `ready` kalır
(paket gerçekten var; yol ayrıca bildirilir) — kullanıcı klasörü elle silmeli; (b)
`record.output_hash` hâlâ **manifest** özeti (`.dimpak` özeti değil — sözleşme kararı);
(c) `vault_backup` yedeğinin kaydı `ready` durumu taşımıyor (ayrı dilim); (d) görsel QA
**insan bekliyor**.

## Çekirdek parola kapısı ve `PackageView.path` sözleşmesi (2026-11-05)

Önceki `Exports` turu parola kapısını **arayüzde** kapatmış, iki açık kayıt bırakmıştı:
(a) çekirdek kısa parolayı kendi başına reddetmiyordu, (b) `PackageView.path` şifreli pakette
silinmiş klasörü bildiriyordu. Bu tur ikisini de kapattı ve aynı ekranda üçüncü bir yalanı ölçtü.

**ÖLÇÜLEN KUSUR 1 (sessiz şifreleme düşüşü, çekirdek — açık kayıt a):** `export_package` parolayı
`password.filter(|p| p.chars().count() >= 10)` ile süzüyordu. Kısa parola **hata değil**, sessizce
`None` oluyordu: doğrudan IPC ile `"kisa"` gönderen çağrı `Ok(PackageView)` alıyor ve diskte
**açık metin** klasör kalıyordu; hiçbir yerde "şifrelenmedi" yazmıyordu. Arayüz kapısı bu yolu
kapatmaz (IPC'yi atlar). Kırmızı: kısa parola için `Err(WeakPassword)` beklenirken hata yoktu.

**ÖLÇÜLEN KUSUR 2 (var olmayan yol — açık kayıt b):** `PackageView.path` her durumda klasörü
bildiriyordu; şifreli pakette çekirdek klasörü `remove_dir_all` ile siliyor → künye var olmayan
bir yolu gösteriyordu. Sözleşme `Option<String>` oldu: klasör silindiyse `null`, **silinemediyse**
yol dolu döner (açık metin diskte kaldı) ve arayüz bunu ayrı uyarı olarak yazar.

**ÖLÇÜLEN KUSUR 3 (paketin içindeki README yalanı):** her paketin `README.txt`si "Paket açık
metindir; şifreli taşıma F16 kapsamındadır." diyordu — **şifreli** `.dimpak` içinde de. Metin
artık iki durumu da doğru yazıyor: bu klasördeki dosyalar açık metindir; parola verildiyse klasör
`.dimpak` içine şifrelenip silinir.

**Düzeltme (`crates/vault/src/package.rs` +73/−3, `commands.rs` +36/−5, `Exports.tsx` +13/−3,
`api.ts` +3/−1, `i18n.ts` +4/−0):** sınırın tek kaynağı `dim_vault::package::MIN_PASSWORD_CHARS` +
`check_password`; `seal` de bu kapıdan geçer. `export_package` parolayı **hiçbir şey yazmadan**
doğrular (`E_PACKAGE_PASSWORD`, mesajda yazılan karakter sayısı); `Some("")` de kısa paroladır,
"parola yok" yalnız `None`dur. `path` yalnız klasör gerçekten duruyorsa dolu; arayüz üç durumu
ayırır (`sealedConverted` / `sealedLeftover` / `packagePathMissing`) ve "paket hazır" demez.

**Testler:** `package.rs` **+2** (karakter↔UTF-16 sınırı, `seal` kısa parolada bayt üretmez +
roundtrip). `Exports.test.tsx` **47 → 49** (+2; eski "silinmiş klasör değil" testi `sealedPath` +
klasör yolunu birlikte bekliyordu — bu artık **leftover** durumudur; üçe ayrıldı: temiz `null`,
leftover, konum yok). **Ham koşu (düzeltme öncesi bileşen, nihai 49 test): 2 failed | 47 passed**
— ikisi de gerçek kusur; "klasör yolu null gelir" testi eski bileşende de yeşil (**sabitleme**).

**Kapı kanıtı 6/6** (her koşu orijinal metinden; geri yükleme sha256
`54bc84ed33d0e0a6a7c24b7cca5cb33e8c3dd8fc392f1bc059caea3a7a88ebad` /
`da2b2611121a6cfe16a1e8800c8da695a5d073c8449632c86f1a8069d6aada9e` birebir): M1 leftover dalı yok
(1), M2 konum-yok dalı yok (1), M3 kuyruk satırı koşulsuz (1), M4 sınır `<` yerine `<=` (**2** —
sınır testi + roundtrip; `seal` aynı kapıyı kullanır), M5 `seal` kapısı yok (1), M6 karakter
yerine bayt (1).

**Ölçüm:** `cargo test -p dim-vault` **24/24** (17 lib + 4 `tests/package.rs` + 3
`tests/password_change.rs`) · `cargo check --manifest-path apps/desktop/src-tauri/Cargo.toml
--all-targets` temiz (1 dk 20 sn) · `cargo fmt` iki manifestte `--check` temiz · `tsc --noEmit`
temiz · `vitest` **1120/1120** (60 dosya) · `pnpm build` temiz (**588,82 kB**,
`index-CADH_ZOa.js`, gzip **158,98 kB**; CSS `index-CPW4QqlF.css` 7,28 kB).

**Dürüst sınırlar:** masaüstü kabuğu yerelde **derlendi** ama `export_package` **koşulmadı** —
`State<AppState>` kurup komutu çağıran bir test altyapısı yok; `commands_tests.rs` yalnız saf
yardımcıları sınar ve **CI'da koşmazdı** (masaüstü işi `cargo clippy --all-targets` ile yalnız
derlerdi; 2026-11-06: iş artık `cargo test --lib` de koşuyor). jsdom tarayıcı değil: gerçek Tauri penceresi, gerçek klasör seçicisi ve **görsel QA
yok**; `api` mock'lu olduğu için SQL/Rust koşmaz.

**Açık kayıt:** (a) klasör oluşturulduktan **sonra** `zip_dir`/`seal`/yazma düşerse açık metin
klasör diskte kalır — hata görünür ama temizlik yok (ayrı dilim); (b) `record.output_hash`
şifreli pakette de **manifest** özetidir, `.dimpak` dosyasının özeti değil (sözleşme kararı);
(c) masaüstü Rust testleri CI'da **koşmuyordu** (yalnız derleniyordu) — **kapandı**
(2026-11-06: normal 33 test + beş gerçek-worker testi CI'da koşuyor); (d) görsel QA
**insan bekliyor**.

## Çıktılar ekranı — devir paketi dürüstlüğü: parola kapısı, şifreli paket yolu, kapsam kaynağı (2026-11-05)

Önceki `Exports` turu kapsam şeridinin okuma/yazma kuşaklarını ayırmış, açık kayıt (a) olarak
"panelde gösterilen kapsamın anlamı"nı bırakmıştı. Bu tur o kaydı kapattı ve aynı ekranda
**çıktının ne olduğunu** yanlış anlatan iki yol daha ölçtü.

**ÖLÇÜLEN KUSUR 1 (sessiz şifreleme düşüşü, en ağırı):** parola alanı doluyken arayüz
`submitted.trim().length >= 10` (UTF-16 birimi, kırpılmış) ile karar verip kısa parolayı
`undefined` gönderiyordu; çekirdek ise ham dizeyi `chars().count()` ile sayar. İki kapı
ayrıştığı için kullanıcı **parola yazdığı hâlde açık metin klasör** üretiliyor, yeşil
"Paket hazır" satırı gösteriliyor ve parolanın uygulanmadığı hiçbir yerde yazmıyordu.
Kırmızı: `"kisa"` ile `exportPackage` **1** çağrı (`undefined` parolayla), `.notice.ok` var,
hiç uyarı yok. Ters yön de ölçüldü: 5 emoji = 10 UTF-16 birimi → parola gönderiliyor,
çekirdek 5 karakter sayıp paketi **sessizce** açık metin yazıyordu (kırmızı: `exportPackage`
emoji parolayla çağrıldı).

**ÖLÇÜLEN KUSUR 2 (var olmayan yol):** şifreli pakette künye `pkg.path`i birincil konum
olarak yazıyordu; çekirdek (`commands.rs::export_package`) klasörü `.dimpak` içine paketleyip
`remove_dir_all` ile **siliyor**. Yani "Paket hazır: …/DimDevir-…" satırı var olmayan bir
klasörü gösteriyordu. Kırmızı: künye silinen klasör yolunu taşıyor.

**ÖLÇÜLEN KUSUR 3 (kapsam kaynağı — önceki turun açık kaydı a):** kapsam paneli tazeleme
sonrası "kasadaki güncel değer"i, yazma sonrası "çıktıya yazılan blok"u gösteriyordu; ikisi
aynı başlık/alt yazı altında dönüşümlüydü ve `generatedAt` (yanıtta var) hiç yazılmıyordu.
Avukat yazma anındaki sayıları "şu anki kapsam" sanabilirdi. Kırmızı: panelde ne kaynak ne
zaman satırı var.

**Düzeltme (`Exports.tsx` +72/−16, `i18n.ts` +11):**
- Parola ölçüsü çekirdekle **aynı**: `[...typed].length` (kod noktası = Rust `chars().count()`),
  kırpma yok. Parola yazıldıysa ve 10'dan azsa **istek hiç gitmez**: görünür
  `E_PACKAGE_PASSWORD` hatası, alan korunur (açık metin klasör üretilmez). Boş alan bilinçli
  açık metindir ve künyesi bunu **yazar** (`exports.packagePlaintext`).
- Parola gönderildiği hâlde `sealedPath` dönmezse `E_PACKAGE_NOT_SEALED` görünür: çekirdek
  sözleşmesi denetlenir, sessiz düşüş olmaz.
- Şifreli pakette birincil konum `.dimpak` yoludur + "klasör şifrelendi ve geçici klasör
  silindi" satırı (`exports.sealedConverted`).
- Kapsam şeridi kaynak + zaman yazar: `exports.coverageFromVault` ("Kasadan okundu: {at}") /
  `coverageFromExport` / `coverageFromPackage` ("Çıktıya yazılan blok (yazma anı): {at} —
  kasadaki güncel değer değil; “Kapsamı tazele” ile güncelleyin"). Zaman `formatDateTime` ile
  biçimlenir (ham ISO gösterilmez).

**Testler:** `Exports.test.tsx` **38 → 47** (+9; yeni `describe` "Çıktılar ekranı paket ve
kapsam dürüstlüğü"). **Ham koşu (düzeltme öncesi bileşen, nihai 47 test): 8 failed | 38 passed**
— sekizi de gerçek kusur; mevcut 38 test düzeltme öncesinde de yeşildi. **Dürüst:** eski
"parola 10 karakter eşiğinde gönderir" testi kısa parolanın `undefined` gönderilmesini
**sabitliyordu** (kusuru pinliyordu) → 10 karakterlik sınır testine dönüştürüldü; eski
"şifreli paket künyesi" testi de silinmiş klasör yolunu bekliyordu → `.dimpak` yoluna alındı.

**Kapı kanıtı 13/13** (her koşu orijinal metinden; geri yükleme sha256
`ec21afda2db6b75c2ae4ef0710100325c9dc97e12fc7f7203891331fd95b900d` birebir): M1 parola kapısı
kaldırıldı (**2**), M2 eşik `trim().length` (2), M3 eşik `> 10` sınır kayması (1), M4 boş parola
`''` gönderilir (2), M5 "parola gönderildi" kapısı kaldırıldı (2), M6 "sealedPath yok" kapısı
kaldırıldı (1), M7 birincil yol silinmiş klasör (2), M8 dosya değişimi kaynağı tazelemez (1),
M9 tazeleme kaynağı tazelemez (1), M10 dışa aktarma kaynağı yazılmaz (1), M11 paket kaynağı
yazılmaz (1), M12 açık metin satırı çizilmez (2), M13 şifreli dönüşüm satırı çizilmez (2).
**Dürüst:** M4/M5 ayrıca "düşen paket isteği" testini düşürür — başarı yolunda kırmızı uyarı
bıraktıkları için sonraki `findByRole("alert")` bayat uyarıyı yakalar; asıl kapılarını
M4 → test 40 (açık metin künyesi), M5 → aynı test ölçer.

**Ölçüm:** `tsc --noEmit` temiz · `vitest` **1118/1118** (60 dosya; 1109 → +9) · `npm run build`
temiz (**588,48 kB**, `index-BNHF7p0j.js`, gzip **158,88 kB**; CSS `index-CPW4QqlF.css`
7,28 kB). Rust değişmedi.

**Commit/CI (ölçüldü):** kod `0fe6a60` (3 dosya, +285/−33) → **`41966799363` 7/7 YEŞİL** (ilk
koşu; `arayüz` günlüğü **60 dosya / 1118 test** ve **aynı paket** `index-BNHF7p0j.js`
588,48 kB / gzip 158,88 kB → yerel/CI **birebir**).

**Dürüst ortam notu:** başlık numaralandırma düzeltmesi (`372d221`, yalnız yorum) koşusunda
(`41968936917`) `arayüz` **kırmızı** düştü — ürün kodu değil, **mevcut** bir testin
zamanlaması: "kapsam okunurken “Yenile” ikinci okuma başlatmaz" testi
`waitFor(mock çağrıldı)` döndükten hemen sonra `disabled` bekliyordu; durum boyası bir tik geç
kaldı. Beklenti `waitFor`a alındı; aynı sınıf "yazarken düğme 'Yazılıyor…'" testinde de
kapatıldı. O koşu yeşil sayılmadı.

**Dürüst sınırlar:** jsdom **tarayıcı değil** — gerçek Tauri penceresi, gerçek klasör seçicisi
ve **görsel QA yok**; `api` mock'lu olduğu için `export_package` SQL'i ve Rust **koşmaz**.
Parola kapısı **arayüz düzeyinde**: doğrudan IPC kısa parolayla çağrılırsa çekirdek yine
sessizce açık metin yazar (çekirdek `password.filter(|p| p.chars().count() >= 10)`); bu tur
arayüzün o çağrıyı **hiç yapmamasını** ve yanıtın denetlenmesini sağlar. Çekirdek
`PackageView.path` hâlâ silinen klasörü bildirir; arayüz birincil konum olarak `sealedPath`
gösterir (çekirdek sözleşmesini değiştirmek ayrı iş).

**Açık kayıt:** (a) çekirdek kısa parolayı **kendi başına** reddetmez (doğrudan IPC ile açık
metin paket üretilebilir) — kapı arayüzde; çekirdek tarafında `E_PACKAGE_PASSWORD` üretmek
ayrı dilim; (b) `PackageView.path` alanı şifreli pakette anlamsız (silinmiş klasör) — kaldırmak
sözleşme değişikliği; (c) görsel QA **insan bekliyor**.

## Çıktılar ekranı — kapsam şeridi: okuma/yazma kuşağı ayrımı, diyalog dosya kapısı (2026-11-05)

Önceki `Exports` turu **uyuş** yollarını (kilit devri, seçici kilidi, sessiz seçici hatası)
kapatmıştı. Açık kalan kayıt (b) şuydu: "kapsam tazeleme uçuştayken bir dışa aktarma başlarsa
`seqRef` artar → tazelemenin `finally`si kapıdan geçmez ve `coverageLoading` **açık kalır**".
Bu tur o kaydı kapattı ve aynı kökün iki yüzünü daha ölçtü.

**Kök neden (ölçüldü):** ekranın **tek** nesil sayacı (`seqRef`) hem kapsam **okumalarını**
(dosya değişimi, tazeleme) hem **yazmaları** (dışa aktarma, paket) geçersiz kılıyordu. İki
kuşak birbirine bağlı olduğu için ilgisiz bir yazma, kullanıcının istediği okumayı düşürüyordu.

**ÖLÇÜLEN KUSUR 1 (INV-05, en ağırı):** kaydet diyaloğu açıkken dosya değişince yazma yine
başlıyordu; istek **yeni** nesli aldığı için kendi kapısından geçiyor, `caseId` ise tıklama
anında donduğu için **eski dosya** yazılıyor ve yanıt yeni dosyanın altına "yazıldı" satırı +
eski dosyanın kapsamı olarak düşüyordu. Kırmızı: `exportJson` 0 beklenirken 1 çağrı; p2
ekranında `.notice.ok` var.

**ÖLÇÜLEN KUSUR 2 (aynı sınıf, paket):** klasör seçimi açıkken dosya değişince devir paketi
eski dosya için oluşturuluyordu (kırmızı: `exportPackage` 1 çağrı).

**ÖLÇÜLEN KUSUR 3 (sessiz yutulan tazeleme):** kullanıcı "Yenile"ye basar, okuma uçuşta iken
bir dışa aktarma başlar → tek sayaç arttığı için **başarılı** tazeleme yanıtı düşer; ekranda
ne hata ne güncelleme olur (düğmeye basıp hiçbir şey olmaması). Kırmızı: tazeleme PARTIAL
döndürdüğü hâlde başlık FULL kalıyor.

**ÖLÇÜLEN KUSUR 4 (asılı kilit — açık kayıt b):** aynı düşen okumanın `finally`si kapıdan
geçemediği için `coverageLoading` **hiç kapanmıyordu**; kapsam yoksa "Kapsam okunuyor…" satırı
süresiz asılı kalıyordu.

**ÖLÇÜLEN KUSUR 5 (çift tam sayım):** kapsam okuması uçuştayken "Yenile" **açıktı** → her tık
yeni `caseCoverage` (tam sayım) sorgusu açıyordu. Kırmızı: okuma sürerken düğme `disabled`
beklenirken `false`.

**Düzeltme (`Exports.tsx` +51/−23):** iki sayaç — `coverSeq` (dosya değişimi + tazeleme) ve
`writeSeq` (dışa aktarma + paket). Dosya değişimi yalnız `writeSeq`i devreder; kapsam
okumaları bundan etkilenmez. **Yazma başarısı** kapsam şeridini **devralır**
(`coverSeq += 1` + `setCoverageLoading(false)`): uçuştaki eski okuma, dosyaya yazılan bloğun
kapsamını ezemez ve okuma kilidi asılı kalmaz. `run`/`runPackage` diyaloğu açar, dosya
kimliğini (`asked`) dondurur ve yanıt geldiğinde `caseRef` hâlâ aynı değilse **yazma
başlatmaz**. "Yenile" düğmesi `coverageLoading` ile kapalı (React kapalı düğmede `onClick`
üretmez; `refreshCoverage` içine ikinci bir bayrak konmadı — tek başına mutasyonla **yeşil
kaldı**, yedekli kapı bırakılmadı).

**Testler:** `Exports.test.tsx` **31 → 38** (+7; yeni `describe` "Çıktılar ekranı kapsam
şeridi"). **Ham koşu (düzeltme öncesi bileşen, nihai 38 test): 5 failed | 31 passed** — beşi
de gerçek kusur; iki test (yazma devri, dosya değişimi okuması) düzeltmeyle yazıldı ve
kapıları M3–M6/M9 ile ölçüldü.

**Kapı kanıtı 9/9** (her koşu orijinal metinden; geri yükleme sha256
`02554d99fba968269ac50c0be04c1268d1ec3d2f697a5ba6b60229940282510c` birebir): M1 kaydet
diyaloğu dosya kapısı (1), M2 klasör seçimi dosya kapısı (1), M3 dışa aktarma kapsam devri
(1), M4 paket kapsam devri (1), M5 dışa aktarma başarısında okuma kilidi (1), M6 pakette aynı
(1), M7 "Yenile" kilidi (**3**), M8 tazeleme okuması yazma sayacına bağlandı (1), M9 dosya
değişimi okuması yazma sayacına bağlandı (**2**). **Dürüst:** M7 üç testi birden düşürüyor
(üçü de düğmenin kapalı olduğunu doğrular); tek kapı ilkesi korunmuştur (yalnız o ifade
değişti).

**Ölçüm:** `tsc --noEmit` temiz · `vitest` **1099/1099** (60 dosya; 1092 → +7) · `pnpm build`
temiz (**586,54 kB**, `index-C4NHMXgI.js`, gzip **158,33 kB**). Rust değişmedi; yeni i18n
anahtarı yok.

**Dürüst sınırlar:** jsdom **tarayıcı değil** — gerçek Tauri penceresi, gerçek dosya/klasör
seçicisi ve **görsel QA yok**. Gerçek Tauri'de seçici **modal** olduğu için "diyalog açıkken
dosya değiştirme" **gerçek işaretçiyle ulaşılamaz**; ölçülen şey kapının kendisidir (INV-05
savunması). `api` mock'lu: `case_coverage`, `export_*` SQL'i ve Rust **koşmaz**. "Yenile"
kilidi **arayüz düzeyinde** — doğrudan IPC okumayı yine başlatır. `busy` tek bayrak (iki
yazma paralel başlamaz); `coverageLoading` okuma şeridinin bayrağı.

**Açık kayıt:** (a) tazeleme **başarısından** sonra gösterilen kapsam "kasadaki güncel değer"dir,
yazma sonrası gösterilen ise "dosyaya yazılan blok"tur; iki anlam aynı panelde dönüşümlüdür
(çıktı künyesi her zaman `result.coverage` taşır — yalan yok, ama panel etiketi ikisini
ayırmaz) — **kapandı** (2026-11-05 paket/kapsam turu: panel kaynağı ve `generatedAt` zamanını
yazar); (b) seçici diyaloğu **reddedilirse** ve bu arada dosya değiştiyse `E_DIALOG` yeni
dosyanın altında görünür (hata gerçek, bağlam karışık); (c) görsel QA insan bekliyor.

## Çıktılar ekranı — uçuş yolları: kilit devri, seçici kilidi, sessiz seçici hatası (2026-11-04)

2026-11-02 turu ekranın **dosya kimliği** yollarını kapatmıştı: dosya değişince kapsam/çıktı/
paket satırları düşüyor, uçuştaki yanıtlar `seq` kapısından geçmiyor, düşen kapsam isteği
önceki dosyanın kapsamını bırakmıyordu. Bu tur aynı pencerede kalan **uçuş** davranışını
ölçtü: yazma kilidi, iki seçici diyaloğu ve geç gelen yanıtların kapanışı.

**ÖLÇÜLEN KUSUR 1 (kilit devri yok, en ağırı):** dosya değişimi `busy`yi bırakmıyordu →
dışa aktarma uçuştayken başka dosyaya geçilince **altı düğme** (dört biçim + kapsam tazele +
paket) eski isteğin yanıtına kadar — yanıt hiç gelmezse **süresiz** — kapalı kalıyordu.
Kırmızı: p2 seçili hâlde "Kaydet" düğmesi 4 değil **3** (biri hâlâ "Yazılıyor…").

**ÖLÇÜLEN KUSUR 2 (erken açılan kilit):** `run` ve `runPackage`ın `finally`si **koşulsuz**
`setBusy(null)` çağırıyordu → devredilen eski isteğin kapanışı, yeni dosyada başlatılan
yazmanın kilidini açıyordu (düğme yeniden "Kaydet" olur; ikinci yazma kapısı kalkar).
İki yazma yolu (dışa aktarma, paket) ayrı ayrı ölçüldü.

**ÖLÇÜLEN KUSUR 3 (sessiz kayıp, parola):** paket başarısı parola alanını koşulsuz
temizliyordu → uçuşta **bir sonraki paket için** yazılan yeni parola yanıtla birlikte
siliniyordu. Kırmızı: alan `""`, beklenen `"yeni-parola-1234"`.

**ÖLÇÜLEN KUSUR 4 (çift pencere + çift yazma):** kaydet diyaloğu `busy`yi **diyalog
kapandıktan sonra** kuruyordu; diyalog açıkken düğmeler açıktı → ikinci tık ikinci pencere
açıyor, ikinci seçim birincinin hedefini eziyor ve **iki ayrı biçim** yazılıyordu.

**ÖLÇÜLEN KUSUR 5 (aynı sınıf, klasör seçici):** paket düğmesi de seçim uçuşunda açıktı →
iki klasör penceresi; ikinci seçim paketin hedefini değiştiriyordu.

**ÖLÇÜLEN KUSUR 6-7 (sessiz seçici hatası):** `save` ve `open` reddederse (`plugin-dialog`
promise rejection) ne hata ne istek oluyordu — düğmeye basıp **hiçbir şey olmaması**.
(`Settings`/`Cases` ekranlarında aynı sınıf `E_DIALOG` ile kapatılmıştı; burada eksikti.)

**Düzeltme (`Exports.tsx` +45/−14, `i18n.ts` +2):** `pickBusy` — seçici diyaloğu uçuş kilidi
(düğme metni değişmez, henüz yazılmıyor); üç düğme grubu `busy !== null || pickBusy` ile
kapalı. `run`/`runPackage`ın `finally`si yalnız **kendi** isteğinde (`seq === seqRef.current`)
kilidi bırakır. Dosya değişimi `busy`yi **devreder** (yeni dosyanın düğmeleri beklemez).
Paket parolası gönderim anında donar, alan yalnız **gönderilen değer hâlâ yazılıysa** temizlenir.
İki seçici reddi `E_DIALOG` + `exports.savePickFailed` / `exports.dirPickFailed` ile görünür.

**Testler:** `Exports.test.tsx` **22 → 31** (+9; yeni `describe` "Çıktılar ekranı uçuş yolları";
`setupDefaults()`, `CSV_RESULT`, `switchToP2()`, `saveButtons()`/`packageButton()`/
`refreshButton()`/`passwordInput()`; ikinci blok `vi.resetAllMocks()` kullanır — bir kezlik
kuyruk taşınmasın).

**Ham koşu (düzeltme öncesi bileşen, o günkü 30 test): `7 failed | 23 passed`** — yedisi de
gerçek kusur (1–7); "uçuştaki paket yanıtı yeni dosyanın altına yazılmaz" testi düzeltme
öncesinde de **yeşildi** (sabitleme: paket yanıtı zaten `seq` kapısındaydı). Dokuzuncu test
(paket `finally` kapısı) düzeltmeden **sonra** eklendi; kapısı yalnız M3 mutasyonuyla ölçüldü.
**Dürüst:** 2 numaralı kusurun testi düzeltme öncesinde 1 numaralı kusur yüzünden düşüyordu
(ikinci yazma hiç başlamıyordu); asıl erken-açılma kapısını M2/M3 ölçer.

**Kapı kanıtı (10/10 tek kapı mutasyonu kırmızı; her koşu orijinal metinden, geri yükleme
sha256 `97925f8796725747fe03e31e59d848b0c149e08226b0d749f5ad1c28ac7dd3df` birebir):** M1
effect'te kilit devri (**3** test), M2 `run` `finally` kapısı (1), M3 `runPackage` `finally`
kapısı (1), M4 koşulsuz parola temizliği (1), M5 `run` seçici kilidi (1), M6 `runPackage`
seçici kilidi (1), M7 kaydet seçici hatası sessiz (1), M8 klasör seçici hatası sessiz (1),
M9 `run` seçici kilidini bırakma (**5**), M10 `runPackage` seçici kilidini bırakma (**4**).

**Ölçüm:** `tsc --noEmit` temiz · `vitest` **1071/1071** (60 dosya; 1062 → +9) · `pnpm build`
temiz (**585,50 kB**, `index-DJZZ4Np6.js`, gzip **157,95 kB**; CSS `index-CPW4QqlF.css`,
7,28 kB). Rust değişmedi; rustfmt gerekmedi (Rust dosyası yok).

**Commit/CI:** kod `116e3dd` (3 dosya, +299/−25) → koşu **`41908028258`**.

**Dürüst sınırlar:** jsdom **tarayıcı değil** — gerçek Tauri penceresi, gerçek işaretçi çift
tıklaması, gerçek dosya/klasör seçicisi ve **görsel QA yok**; `api` mock'lu olduğu için
`export_*` SQL'i ve Rust **koşmaz**. Gerçek Tauri'de seçici **modal**: çift pencere yarışı
gerçek işaretçiyle ulaşılamaz, ölçülen şey kapıdır (`disabled`). Kapılar **arayüz düzeyinde**:
doğrudan IPC bunları atlar. `busy` tek bayrak (iki yazma paralel başlamaz; kuyruk değil),
`pickBusy` ayrı bayrak (düğme metni "Yazılıyor…"a dönmesin diye).

**Açık kayıt:** (a) seçici diyaloğu açıkken dosya değişirse seçim yanıtı **eski** dosyanın
dışa aktarmasını başlatır (`caseId` tıklama anında donar) ve yanıt kapıdan geçmediği için
ekranda iz bırakmaz — gerçek Tauri'de modal olduğundan ulaşılamaz, jsdom'da ölçülmedi;
(b) kapsam tazeleme uçuştayken bir dışa aktarma başlarsa `seqRef` artar → tazelemenin
`finally`si kapıdan geçmez ve `coverageLoading` **açık kalır**; kapsam varsa görünür etkisi
yok, kapsam yoksa "Kapsam okunuyor…" satırı asılı kalır (ölçülmedi, kapatılmadı);
(c) dosya değişiminde parola alanı temizlenmez (kullanıcı girdisi korunur — bilinçli);
(d) görsel QA **insan bekliyor**.

## Dosyalar ekranı — oluşturma ve sürükle-bırak uçuş yolları (2026-11-04)

Önceki `Cases` turu ekranın **okuma** yarışlarını (liste/kaynak sırası, çift yazma)
kapatmış, iki açık kayıt bırakmıştı: `create()` başarısının uçuşta yazılan başlığı
silmesi ve sürükle-bırak yolunun (`onDragDropEvent` → `importFromPath`) yazma kilidini
atlaması. Bu tur o iki kaydı ve aynı penceredeki üç kusuru daha ölçtü.

**ÖLÇÜLEN KUSUR 1 (sessiz kayıp, en ağırı):** `create()` başarısı `setCreating(false)` +
`setForm(EMPTY_FORM)` çağırıyordu → yanıt beklerken forma yazılan **yeni** dosya taslağı
yanıtla birlikte siliniyordu (kullanıcı yazdığını kaybeder, ekranda hiçbir iz kalmaz).
Kırmızı: yanıt sonrası `#case-title` alanı DOM'da yok.

**ÖLÇÜLEN KUSUR 2 (yanlış düğme durumu):** oluşturma düğmesinin metni paylaşılan `busy`
bayrağına bağlıydı (`busy ? "Oluşturuluyor…" : "Dosyayı oluştur"`) → **içe aktarma veya
ayrıştırma** sürerken, oluşturma hiç başlamadığı hâlde düğme "Oluşturuluyor…" yazıyordu.

**ÖLÇÜLEN KUSUR 3 (sürükle-bırak kilidi atlıyor):** dinleyici `busy`yi hiç sormuyordu →
içe aktarma uçuşta iken bırakılan dosya **ikinci** `document_import` gönderiyordu (aynı
dosyaya paralel yazma; sürüm numarası çekirdeğin yarış sırasına kalır). Kırmızı:
`documentImport` 2 çağrı.

**ÖLÇÜLEN KUSUR 4 (aynı kapı oluşturmada da yok):** oluşturma uçuşta iken bırakılan
dosya içe aktarılıyordu; üstelik oluşturmanın `finally`si kilidi bıraktığı için ikinci
yazma sürerken düğmeler açılıyordu.

**ÖLÇÜLEN KUSUR 5 (seçim çalınması):** `setSelected(created)` koşulsuzdu → kullanıcı
yanıt beklerken **başka** dosyayı açtıysa yanıt onun seçimini kapatıp yeni dosyaya
atlıyordu.

**Düzeltme (`Cases.tsx` +71/−14, `i18n.ts` +1, test +210/−1):** modül düzeyinde `sameDraft()` +
`formRef` — form yalnız **gönderilen** taslak hâlâ ekrandaysa kapanır (uçuşta yazılan
metin korunur). Ayrı `createBusy` bayrağı: düğme metni yalnız kendi uçuşunda
"Oluşturuluyor…", `disabled={busy || createBusy}`. `workingRef` + `beginWork()/endWork()`
yardımcıları: yazma kilidi ref'te de tutulur (sürükle-bırak dinleyicisi **render anındaki**
durumu yakaladığı için state tek başına yetmez); uçuştaki işlem sırasında bırakılan dosya
çekirdeğe gitmez, nedeni `E_DROP_BUSY` + `cases.dropBusy` ile yazılır (sessiz yutma yok).
Dört yazma yolu (oluştur / içe aktar / ayrıştır / arşivle-sil) aynı yardımcılardan geçer.
`create()` başında nesil yakalanır; `setSelected(created)` yalnız nesil aynıysa koşar.

**Testler:** `Cases.test.tsx` **33 → 40** (+7; yeni `describe` "oluşturma ve sürükle-bırak
uçuş yolları"). `setup()`a `onDrop` seçeneği eklendi (Tauri dinleyicisi yakalanır; olay
jsdom'da elle tetiklenir). Sabitlenenler: uçuşta yazılan başlık silinmez; başka işlem
sürerken düğme "Oluşturuluyor…" yazmaz; içe aktarma sürerken bırakılan dosya paralel
aktarılmaz (ret yazılır); oluşturma sürerken bırakılan dosya çekirdeğe yazılmaz; uçuşta
başka dosyaya geçilirse o dosyanın seçimi korunur; **taslak değişmediyse** form kapanır
(sabitleme); **işlem yokken** bırakılan dosya içe aktarılır (olumlu kontrol — kapı meşru
yolu engellemez).

**Ham koşu (düzeltme öncesi bileşen, nihai 40 test):** **5 failed | 35 passed** — beşi de
gerçek kusur (1–5); iki sabitleme/olumlu kontrol testi düzeltme öncesinde de yeşildi.

**Kapı kanıtı (5/5 tek kapı mutasyonu kırmızı; her koşu orijinal dosyadan başladı;
geri yükleme sha256 `30911186f1b3ea27aa6a242f1a9a49f86c2d17b9c6c6945e76c7321189324f59`
birebir):** M1 taslak koruması kaldırıldı (1), M2 düğme metni paylaşılan `busy`ye bağlandı
(1), M3 sürükle-bırak kilidi kaldırıldı (**2**), M4 seçim kapısı kaldırıldı (1),
M5 `beginWork` ref'i işaretlemiyor (**2**).

**Ölçüm:** `tsc --noEmit` temiz · `vitest` **1033/1033** (60 dosya; 1026 → +7) ·
`npm run build` temiz (**583,40 kB**, `index-DGEEpNJD.js`, gzip **157,40 kB**; CSS
`index-CPW4QqlF.css`). Rust değişmedi; rustfmt gerekmedi (Rust dosyası yok).

**Dürüst sınırlar:** jsdom **tarayıcı değil** — gerçek Tauri penceresi, gerçek işaretçi
sürüklemesi, gerçek dosya seçicisi ve **görsel QA yok**; sürükle-bırak olayı elle
tetiklenir (gerçek OS olayı değil). `api` mock'lu olduğu için `case_create` /
`document_import` SQL'i ve Rust **koşmaz**. Kilit **arayüz düzeyinde**: doğrudan IPC
`busy`/`workingRef` kapılarını atlar. `busy` tek bayrak — aynı anda tek yazma; kilit
**kuyruk değil**, uçuştaki ikinci istek reddedilir. `sameDraft` yalnız formda düzenlenen
dört alanı karşılaştırır (diğer alanlar formda değiştirilemez).

**Açık kayıt:** (a) uçuşta yazılan taslak korunur ama "önceki dosya oluşturuldu" bildirimi
ayrıca gösterilmez — seçim yeni dosyaya geçer, form açık kalır; (b) çoklu dosya bırakılırsa
yalnız **ilk** yol alınır (tasarım: tek dosya; seçici de `multiple: false`); (c)
`E_DROP_BUSY` arayüzün yerel kodu (`E_DIALOG` ile aynı sınıf); (d) görsel QA + gerçek Tauri
penceresi **insan bekliyor**.

## Kontrol listesi ekranı — uçuş yolları: dosya nesli, taslak koruması, kilit devri (2026-11-04)

Bu ekranın 15 testi **kararları** (kural kapısı, sürüm taşıma, sözlük dışı durum,
bayat bağ) ve **dosya değişimini** (INV-05) ölçüyordu; ölçülmemiş olan, isteğin
**uçuşta olduğu** pencereydi: aynı dosya içinde yanıt sırası, yazma sürerken dosya
değişimi ve tazelemenin kullanıcı girdisini ezmesi. Tarama **11 gerçek kusur** buldu.

**ÖLÇÜLEN KUSUR 1 (geç liste yanıtı, en ağırı):** `load` hiçbir nesil kapısı
taşımıyordu → p1 yüklenirken p2'ye geçilince p1'in **geç** yanıtı p2'nin maddelerini,
kataloğunu, belgelerini ve taslaklarını eziyordu (p2 seçiliyken ekranda p1'in
maddeleri; "Kaydet" p1'in satırını p2 görünümünden yazabilirdi).

**ÖLÇÜLEN KUSUR 2 (geç hata):** aynı kapı hata yolunda da yoktu → okunamayan eski
dosyanın `E_DB`'si yeni dosyanın ekranına kırmızı bant olarak düşüyordu.

**ÖLÇÜLEN KUSUR 3 (kopyalamada çapraz yazım):** `copyTemplate` yanıtı dosya kimliği
taşımıyordu → kopyalama uçuşta iken dosya değişirse "kopyalandı" bildirimi **ve**
p1'in tazelenmiş listesi yeni dosyanın ekranına yazılıyordu.

**ÖLÇÜLEN KUSUR 4 (kopyalama hatası):** aynı yolun hata dalı da kapısızdı → eski
dosyanın `E_COPY`'si yeni dosyada görünüyordu.

**ÖLÇÜLEN KUSUR 5 (kaydetmede çapraz tazeleme):** `save` başarısı `load(caseId)`ı
**tıklama anındaki** dosya kimliğiyle koşuyordu → uçuşta dosya değişince eski dosyanın
listesi yeni görünüme yazılıyordu (boşuna çekirdek okuması da yapılıyordu).

**ÖLÇÜLEN KUSUR 6 (kaydetme hatası):** geç `E_ROW_VERSION` yeni dosyaya yazılıyor,
ayrıca **"Güncel kaydı yükle" düğmesi** yeni dosyada açılıyordu (o dosyada çakışma
yokken).

**ÖLÇÜLEN KUSUR 7 (geç bildirim):** `save` yanıtı tazeleme bittikten sonra bildirimi
koşulsuz yazıyordu → tazeleme sürerken dosya değişirse "«…» güncellendi." satırı yeni
dosyada görünüyordu. **Dürüst:** bu kusur ilk mutasyon turunda **yeşil kaldı** (M7) —
senaryosu yoktu; test eklendi.

**ÖLÇÜLEN KUSUR 8 (sessiz kayıp):** tazeleme `setDrafts(Object.fromEntries(...))` ile
**bütün** taslakları sunucudan yeniden yazıyordu → bir madde kaydedilirken **başka**
maddeye yazılan (henüz kaydedilmemiş) not uçuş bitince siliniyordu.

**ÖLÇÜLEN KUSUR 9 (dosya değişiminde kilit devri yok):** `busy` tek bayrağı dosya
değişiminde bırakılmıyordu → yeni dosyanın "Kaydet"/"Kopyala" düğmeleri eski isteğin
dönmesini bekliyordu.

**ÖLÇÜLEN KUSUR 10 (erken açılan kilit, iki yol):** eski yazmanın `finally`si
koşulsuz `setBusy(false)` çağırıyordu → yeni dosyada başlatılan **yeni** yazmanın
kilidini erken açıyordu (düğme "Kaydet"e dönüyor, ikinci yazma kapıyı atlıyordu).
Kopyalama ve kaydetme için ayrı ayrı ölçüldü.

**ÖLÇÜLEN KUSUR 11 (dosya seçimi kalkınca askıdaki okuma):** effect `if (!caseId)
return;` ile erken çıkıyordu → dosya listesi boşaltılıp seçim kalkarsa askıdaki okuma
hâlâ yazabiliyordu.

**Düzeltme (`Checklists.tsx` +75/−16):** `loadSeq` nesli (başarı **ve** hata kapılı;
seçim kalkınca sayaç artar), `caseRef` (yanıt anında "hangi dosya için başladı"
karşılaştırması) + `copyTemplate`/`save` için **üç** kapı (yazma sonrası, tazeleme
sonrası bildirim), `busySeq` + `finally` kapısı (eski yazma yeni kilidi açmaz), dosya
değişiminde kilit devri, taslak koruması (`itemsRef` taban satırına göre "kirli"
kararı; kirli taslak tazelenmez) ve "Güncel kaydı yükle" için bilinçli istisna
(`keepLocalEdits=false`).

**Testler — `src/screens/Checklists.test.tsx` (+12 test; 15 → 27):** mevcut harness
(`deferred<T>()`, `itemRowOf`, `catalogRowOf`, `byId`) korundu; `caseSelected()`
yardımcısı, `COPY`/p2 fikstürleri (`DOC_P2`, `TPL_P2`, `ITEM_P2`) eklendi. Sabitlenenler:
geç liste yanıtı yeni dosyayı ezmez; geç hata yeni dosyaya yazılmaz; kopyalama
uçuşta dosya değişirse yanıtı/hatası yeni dosyaya gitmez; kaydetme uçuşta dosya
değişirse bildirim ve tazeleme taşınmaz; kaydetme hatası yeni dosyada çakışma kapısı
açmaz; kopyalama tazelemesi sürerken dosya değişirse bildirim yazılmaz; arka plan
tazelemesi uçuşta yazılan taslağı silmez; değişmemiş taslak sunucu değeriyle yenilenir
(sabitleme); dosya değişimi kilidi devreder; eski kopyalamanın/kaydetmenin kapanışı
yeni dosyadaki kilidi erken açmaz.

**Ham koşu (düzeltme öncesi bileşen, nihai 27 test):** **11 failed | 16 passed** —
on biri de gerçek kusur; "değişmemiş taslak sunucudan tazelenir" testi düzeltme
öncesinde de yeşil (sabitleme).

**Kapı kanıtı (12/12 tek kapı mutasyonu kırmızı; her mutasyon tek başına, dosya her
koşudan sonra birebir geri yüklendi; geri yükleme sha256
`1f53bee83da4b16157d3d141d519ab3a97e81c2a848a165c4bfeef69bde9f1f0` birebir):**
M1 `load` başarı kapısı (**2** test), M2 `load` hata kapısı (1), M3 kopyalama başarı
kapısı (**2**), M4 kopyalama hata kapısı (1), M5 kaydetme yanıt kapısı (**2**),
M6 kaydetme hata kapısı (1), M7 kaydetme bildirim kapısı (1), M8 taslak koruması
(**2**), M9 taban satır karşılaştırması (1), M10 kopyalama `finally` kapısı (1),
M11 kaydetme `finally` kapısı (1), M12 çakışma tazelemesinin yerel düzenlemeyi
bırakması (1). **Dürüst iki not:** (a) ilk turda M7 ve M12 **yeşil kaldı** (senaryoları
yoktu) → iki test eklendi, 12/12. (b) İlk yazımda dosya değişiminde `busySeq.current
+= 1` de vardı; **M10 adayı yeşil kaldı** çünkü `finally` kapısı varken sayaç artışı
ölü koddur (yeni yazma kendi sayacını zaten artırır) → **koddan çıkarıldı**, yedekli
kapı bırakılmadı.

**Ölçüm:** `tsc --noEmit` temiz · `vitest` **1019/1019** (60 dosya; 1007 → +12) ·
`vite build` temiz (**582,80 kB**, `index-BwwNHVo3.js`, gzip **157,17 kB**; CSS
`index-CPW4QqlF.css`). Rust değişmedi; rustfmt iki manifestte `--check` temiz.

**Commit/CI (ölçüldü):** kod `53df425` (2 dosya, +516/−17; `Checklists.tsx` +75/−16,
test +441/−1) → **`41822979143` 7/7 YEŞİL** (`arayüz` günlüğü **60 dosya / 1019 test**,
aynı paket `index-BwwNHVo3.js` 582,80 kB / gzip 157,17 kB → yerel/CI **birebir**;
`rust (macos-15)`, `rust (ubuntu-latest)`, `masaüstü kabuk`, `belge worker'ı`, `SBOM`,
`sözleşmeler`).

**Dürüst sınırlar:** jsdom **tarayıcı değil** — gerçek Tauri penceresi, gerçek dosya
seçici ve **görsel QA yok**; `api` mock'lu olduğu için `checklist_copy`,
`checklist_item_state`, `checklist_items` SQL'i ve Rust **koşmaz**. Testler yanıt
**sırasını** (elle çözülen sözler) denetler, gerçek gecikmeyi değil. Kapılar **arayüz
düzeyinde**: doğrudan IPC `caseRef`/`busySeq` kapılarını atlar. `busy` tek bayrak:
aynı dosyada kopyalama ile kaydetme paralel koşmaz (düğmeler kapalı). Taslak koruması
**arayüz sezgisidir**: "kirli" kararı taslağın türediği satıra göre verilir; sunucu
**aynı alanı** değiştirdiyse kullanıcının metni korunur ve kaydetme `E_ROW_VERSION`
alır (kullanıcı kendi metnini görür, sunucununkini değil).

**Açık kayıt (bu turda kapatılmadı):** (a) tazelemede sunucudan **silinmiş** maddenin
taslağı düşer (satır da gittiği için görünür kayıp yok, ama kullanıcı notu uçar);
(b) dosya değişiminde uçuştaki yazmanın **başarı bildirimi** bilinçli olarak atılır
(yazma gerçekleşmiş olabilir, kullanıcı yeni dosyada görmez); (c) kopyalama
başarısından sonra tazeleme düşerse yeşil bildirim **ve** kırmızı hata birlikte
görünür (ikisi de doğru); (d) gerçek Tauri penceresi + görsel QA **insan bekliyor**.

## Dosyalar ekranı — eşzamanlı okumalar, çift yazma ve sessiz kayıp (2026-11-04)

Önceki dosyalar turu **dosya kimliği** kapılarını kapatmıştı (`caseGen`, `docsSeq`);
açık kalan kayıt **aynı dosya içindeki eşzamanlılıktı**: liste ve kaynak okumalarında
yanıt **sırası** yoktu, etiket yazımlarında uçuş kilidi yoktu ve dosya seçicinin
reddi hiçbir yere yazılmıyordu.

**Yazılanlar — `src/screens/Cases.test.tsx` (+10 test; 23 → 33):** mevcut harness
(jsdom + RTL, `lib/api` kısmi mock) korundu; `deferred<T>()` (elle çözülen söz) ve
`leftPicker()` (okuyucunun sol panelindeki sürüm seçicisi) yardımcıları eklendi,
`ANCHOR_B` fikstürü (farklı sürüm + farklı alıntı) tanımlandı. Sabitlenenler:
(1) kapsam değişirken geç gelen eski liste yeni kapsamın listesini ezmez;
(2) geç gelen eski kapsam **hatası** yeni kapsamın listesini boşaltmaz;
(3) iki kaynağa hızlı tıklamada geç yanıt son tıklananı ezmez;
(4) geç "kayıt bulunamadı" hükmü sonradan açılan kaynağı düşürmez;
(5) geç gelen kaynak **hatası** açılmış okuyucunun üstüne yazılmaz;
(6) toplu ayrıştırma sürerken belge Ayrıştır/OCR düğmeleri kapalı (okuma serbest);
(7) etiket ekleme uçuşta yazılan yeni etiketi silmez;
(8) etiket ekleme çift Enter'da tek yazma gönderir;
(9) etiket kaldırma çift tıkta tek yazma gönderir;
(10) dosya seçici açılamazsa görünür hata yazılır ve içe aktarma denenmez.

**Ölçülen kusurlar — ham koşu (düzeltme öncesi bileşen, nihai 33 test):
10 failed | 23 passed.** Onu da gerçek kusur; mevcut 23 test düzeltme öncesinde
de yeşildi (yani eski kod kendi testlerini geçiyor, kapı yeni testler).
- **Liste sırası (en ağırı):** `load` hiçbir sıra kapısı taşımıyordu → "Arşiv"
  kapsamı işaretlenirken askıdaki **aktif** okuma geç dönünce listeyi eziyor,
  alt satır "1 dosya · Arşiv" yazarken listede **aktif** dosya görünüyordu.
- **Liste hatası:** aynı kapı hata yolunda da yoktu → eski kapsamın `E_DB`'si
  yeni kapsamın listesini boşaltıyordu.
- **Kaynak açma:** `openAnchor` sıra taşımıyordu → iki kaynağa hızlı tıklanınca
  **ilk** tıklamanın geç yanıtı okuyucuyu ona çeviriyordu (kullanıcı B'ye
  basmışken A açılıyordu). "Kayıt yok" ve hata yolları da kapısızdı: geç
  `E_ANCHOR_MISSING`/`E_DB`, sonradan açılan kaynağın ekranında beliriyordu.
- **Toplu ayrıştırma ↔ tekil ayrıştırma:** belge satırındaki Ayrıştır/OCR
  düğmeleri yalnız `busy`ye bakıyordu; **toplu** ayrıştırma `batchBusy` tutarken
  açık kalıyorlardı → aynı sürüm çekirdekte ikinci kez ayrıştırılabiliyor,
  tek bayrak ilk biten yanıtla erken açılıyordu.
- **Etikette sessiz kayıp:** `addTag` başarısı `setTagDrafts(...: "")` ile girişi
  **koşulsuz** temizliyordu → uçuşta yazılan yeni etiket siliniyordu.
- **Etikette çift yazma:** `addTag` (Enter) ve `removeTag` (×) uçuş kilidi
  taşımıyordu → çift tık iki `document_tag_add/remove` gönderiyor, ikincisi
  `E_NOT_FOUND` ile **başarılı** işlemin üstüne kırmızı yazıyordu.
- **Sessiz seçici hatası:** `@tauri-apps/plugin-dialog` `open()` reddederse
  ne hata ne istek oluyordu — "Belge ekle"ye basıp hiçbir şey olmaması.

**Düzeltme (`Cases.tsx` +51/−15, `i18n.ts` +1):** `listSeq` (liste okuması;
**başarı ve hata** yolu kapılı, `setError(null)` yanıt anına taşındı),
`anchorSeq` (kaynak açma; başarı / "kayıt yok" / hata üçü de kapılı),
belge başına `tagBusy` kilidi (`Set<string>`; farklı belgeler birbirini
beklemez), etiket girişi yalnız **gönderilen değer hâlâ yazılıysa** temizlenir
(`trim` karşılaştırması), Ayrıştır/OCR `batchBusy` ile kapalı, seçici hatası
`E_DIALOG` + yeni `cases.pickFailed` anahtarı.

**Kapı kanıtı (10/10 tek kapı mutasyonu kırmızı; her mutasyon tek başına
uygulandı, dosya her koşudan sonra birebir geri yüklendi; geri yükleme sha256
`9f23130980754682206c8a5923496bb8a21c3eafaa00de8a7b273c04b83d493b` birebir):**
M1 `load` başarı kapısı (1), M2 `load` hata kapısı (1), M3 `anchorSeq` artışı
(**3**), M4 kaynak yanıt kapısı (**2**), M5 kaynak hata kapısı (1), M6 etiket
ekleme kilidi (1), M7 etiket kaldırma kilidi (1), M8 koşulsuz giriş temizliği
(1), M9 seçici hatası sessiz (1), M10 toplu ayrıştırma kilidi (1).
**Dürüst:** M5 (kaynak **hata** kapısı) ilk turda **YEŞİL kaldı** — geç hata
yolunu ölçen test yoktu → test eklendi (33. test), M5 kırmızı verdi; 10/10.
Mutasyonlar **biriktirilmedi**: her koşu orijinal metinden başladı ve betik
`occurrences` sayısını doğruladı (M10 iki düğmede de uygulandı).

**Ölçüm:** `tsc --noEmit` temiz · `vitest` **1007/1007** (60 dosya; 997 → +10) ·
`pnpm build` temiz (**582,18 kB**, `index-C2xX04qG.js`, gzip **156,98 kB**;
CSS `index-CPW4QqlF.css`). Rust değişmedi.

**CI (ölçüldü):** kod `1a8bb71` (3 dosya, +347/−15) → **`41814150648` 7/7 YEŞİL**
(`arayüz` günlüğü **60 dosya / 1007 test** ve aynı paket `index-C2xX04qG.js`
582,18 kB / gzip 156,98 kB → yerel/CI **birebir**; `rust (macos-15)`,
`rust (ubuntu-latest)`, `masaüstü kabuk`, `belge worker'ı`, `SBOM`, `sözleşmeler`).
**Dürüst ortam notu:** ilk `git push` GitHub'dan `Internal Server Error` aldı,
ikinci deneme SSH kimlik hatası verdi; üçüncü denemede `c44cc60..1a8bb71` geçti.

**Dürüst sınırlar:** jsdom **tarayıcı değil** — gerçek Tauri penceresi, gerçek
yerel dosya seçicisi ve **görsel QA yok**; `api` mock'lu olduğu için
`case_list`, `anchor_locate`, `document_tag_add/remove`,
`documents_parse_pending` SQL'i ve Rust **koşmaz**. Testler yanıt **sırasını**
(elle çözülen sözler) denetler, gerçek gecikmeyi değil. Kapılar **arayüz
düzeyindedir**: doğrudan IPC çağrısı `batchBusy`/`tagBusy` kapılarını atlar.
`tagBusy` bir **kilit**tir, kuyruk değildir: uçuşta ikinci Enter sessizce
yok sayılır (metin ekranda kalır, kullanıcı tekrar basabilir). Sekme/dosya
değişiminde `tagBusy` temizlenmez (yazma çekirdekte bitmiştir).

**Açık kayıt (bu turda kapatılmadı):** (a) `create()` başarısı formu kapatıp
`setForm(EMPTY_FORM)` yapar — uçuşta **başka** bir dosya başlığı yazıldıysa o
metin kaybolur (aynı "sessiz kayıp" sınıfı; ölçülmedi); (b) sürükle-bırak yolu
(`onDragDropEvent` → `importFromPath`) `busy` kapısını **atlar** — ayrıştırma
sürerken bırakılan dosya paralel içe aktarılır ve ilk biten yanıt kilidi erken
açabilir (ölçülmedi); (c) dosya seçicisi gerçek Tauri'de **modal** olduğu için
çift tıklama yarışı ölçülmedi (yalnız reddi ölçüldü); (d) görsel QA + gerçek
Tauri penceresi **insan bekliyor**.

## Dosyalar ekranı — uçuştaki yazmalar ve bayat hata (2026-11-03)

Önceki tur `screens/Cases.tsx`te dosya değişiminde bayat **veriyi** kapatmıştı
(`[selected?.id]` effect'i); açık kalan kayıt **yazma yollarıydı**: `create`,
`importFromPath`, `addTag`, `removeTag`, `mutate` başında önceki kırmızı hata
silinmiyordu ve işlem sürerken dosya değişirse yanıt **yeni dosyanın** ekranına
yazılabiliyordu.

**Yazılanlar — `src/screens/Cases.test.tsx` (+10 test; 13 → 23):** mevcut harness
(jsdom + RTL, `lib/api` kısmi mock) korundu; `listen` seçeneği eklendi — gerçek
Tauri olayı yok, `parse-progress` işleyicisi testten çağrılıyor. Sabitlenenler:
(1) düşen içe aktarmadan sonra başarılı **etiket ekleme** kırmızıyı siler;
(2) düşen etiket eklemeden sonra başarılı **içe aktarma** siler; (3) düşen içe
aktarmadan sonra başarılı **etiket kaldırma** siler; (4) içe aktarma uçuşta dosya
değişirse sonuç (bildirim + belge listesi) yeni dosyaya yazılmaz ve belge listesi
yeniden istenmez; (5) ayrıştırma özeti, (6) toplu ayrıştırma sonucu aynı nesil
kapısından geçer; (7) eski sürümün ilerleme olayı yeni dosyanın altında çizilmez;
(8) arşivleme uçuşta dosya değişirse yeni dosyanın seçimi kapanmaz; (9) arşiv
kapsamı okunamazsa önceki kapsamın dosyaları liste gibi gösterilmez;
(10) düşen arşivlemeden sonra başarılı oluşturma — bu test **düzeltme öncesinde
de yeşildi** (aşağıdaki dürüst kayda bakınız).

**Ölçülen kusurlar — ham koşu (düzeltme öncesi bileşen): 9 failed | 1 passed |
13 skipped.**
- **Bayat kırmızı hata (üç yol):** `importFromPath`, `addTag`, `removeTag`
  başında `setError(null)` yoktu; düşen bir işlemden sonra başarılı işlem
  **kırmızı `E_DOC`/`E_TAG`** bildirimini ekranda bırakıyordu (aynı ekranda
  "içe aktarıldı" yeşil satırı + eski kırmızı hata).
- **Çapraz dosya yazımı (INV-05, en ağırı):** `importFromPath` uçuştayken dosya
  değişince `await loadDocs(selected.id)` **önceki dosyanın** belge listesini yeni
  dosyanın kartına yazıyor, "içe aktarıldı" bildirimi yeni dosyanın altında
  görünüyordu. Aynı kapı eksikliği `parseDocument` (özet), `parsePending` (toplu
  sonuç) ve `openAnchor` (okuyucu hedefi / hata) içinde de vardı.
- **Geç ilerleme olayı:** dosya değişince `activeParseVersion` kapatılmıyordu;
  eski sürümün `parse-progress` çerçevesi yeni dosyanın altında ilerleme çubuğu
  çiziyordu.
- **Seçim kapanması:** `mutate` yanıtı, işlem sürerken başka dosya seçilmiş olsa
  da `setSelected(null)` yapıyordu — kullanıcının yeni seçimi kapanıyordu.
- **Kapsam etiketi yalanı:** `load` hatasında liste korunuyordu; "Arşiv" kapsamı
  işaretlenip okuma düşünce alt satır **"N dosya · Arşiv"** yazıyor ama listede
  **aktif** dosyalar duruyordu.

**Düzeltme (`Cases.tsx` +74/−16):** dosya kimliği **nesli** (`caseGen` ref; seçim
değişince artar, artış bütün yükleme effect'lerinden **önce** koşar) ve belge
listesi **sıra numarası** (`docsSeq`) eklendi; altı asenkron yol (içe aktarma,
etiket ekleme/kaldırma, ayrıştırma, toplu ayrıştırma, arşivleme, kaynağa dönüş)
yanıtı yalnız kendi nesli için yazar. `load` hatasında liste boşaltılır. Dosya
değişiminde `activeParseVersion` kapatılır; eşzamanlı ikinci ayrıştırma varsa
birincinin `finally`'si onun sürüm kapısını kapatmaz. Üç yazma yoluna
`setError(null)` eklendi.

**Kapı kanıtı (9 mutasyon; her biri `1 failed | 22 skipped`; geri alma sha256
`daaa9f91800f370396660cb6c043508465b7a7400512e5e5f563c0403492b82c` birebir):**
`load` hatasında `setRows([])`; içe aktarma nesil kapısı; içe aktarmada
`setError(null)`; `addTag`/`removeTag` `setError(null)`; ayrıştırma ve toplu
ayrıştırma nesil kapıları; dosya değişiminde sürüm kapısını kapatma; arşivlemede
seçim kapısı. **Dürüst:** `create` ve `mutate` başına eklenen `setError(null)`
**kapı kanıtı taşımıyor** — başarılı oluşturma/arşivleme sonunda `load()` zaten
hatayı siliyor, bu yüzden onuncu test düzeltme öncesinde de yeşildi; iki satır
yedekli savunma olarak duruyor ve "ölçülen kusur" sayılmadı.

**Ölçüm:** `tsc --noEmit` temiz · `vitest` **798/798** (55 dosya; 788 → **+10**) ·
`pnpm build` temiz (yerel **574,80 kB**, `index-BuXOz30Y.js`, gzip **154,81 kB**).

**CI (ölçüldü):** `49a9054` → koşu **`41546874411` 7/7 YEŞİL**: `arayüz`
**55 dosya / 798 test** (yerel/CI **birebir**), aynı paket `index-BuXOz30Y.js`
574,80 kB (gzip 154,81 kB), `rust (macos-15)`, `rust (ubuntu-latest)`,
`masaüstü kabuk`, `belge worker'ı`, `SBOM`, `sözleşmeler` yeşil.

**Dürüst sınırlar:** jsdom **tarayıcı değil** — CSS, gerçek Tauri penceresi,
gerçek dosya seçici/sürükle-bırak ve **görsel QA yok**; `api` mock'lu olduğu için
`document_import`, `document_tag_*`, `document_parse` ve `case_*` SQL'i, Rust
tarafı **koşmaz**. Kapsam dışı: sürükle-bırak işleyicisinin kendisi (aynı
`importFromPath`e gider, ayrı ölçülmedi), aynı anda iki ayrıştırmanın gerçek
zamanlaması, klavye gezinmesi, Windows.

**Açık kayıt:** (a) `tagDrafts` dosya değişiminde temizlenmiyor — belge kimliğine
bağlı olduğu için görünmez, ama state'te kalıyor; (b) `Precedents` alıntı metni
değişince eski doğrulama sonucu hâlâ silinmiyor; (c) `DualReader` bölge işareti
akışı (`markCreateRegion`) kapsam dışı; (d) görsel QA ve gerçek Tauri penceresi
insan bekliyor.

## Kasa kapısı davranış testi — `screens/Unlock.tsx` (2026-11-02)

Sıradaki aday listesinin başındaydı — kalan **tek** render edilmemiş ekran.
`src/screens/Unlock.tsx` (**216 satır**) ürünün ilk yüzüdür: kasa oluşturma,
mevcut kasayı açma, kurtarma anahtarıyla açma ve **bir kez gösterilen** kurtarma
anahtarının onaylatılması. `lib/vault-input` testleri yalnız parola kurallarını
doğruluyordu; ekran hiç render edilmemişti.

**Yazılanlar — `src/screens/Unlock.test.tsx` (14 test, jsdom + RTL):** `lib/api`
kısmi mock (3 fonksiyon: `createVault`, `openVault`, `openWithRecovery`); `t()` ve
`lib/vault-input` **gerçek**. Sabitlenenler: (1) varsayılan kip "Yeni kasa", kip
düğmeleri seçili kipi `aria-pressed` ile bildirir, boş parolayla istek gitmez;
(2) parola politikası ve eşleşme gerekçesi yazılır, geçerli parola + eşleşme
düğmeyi açar; (3) boş/yalnız boşluk kasa konumu istek üretmez (kırpılır);
(4) oluşturma kırpılmış yol + parolayla **tek** istek, istek sürerken üç kip
düğmesi ve dört alan kilitli, yanıt kurtarma anahtarı ekranını açar;
(5) onay kutusu işaretlenmeden "Kasayı aç" kapalı, işaretlenince `onUnlocked`
çağrılır; (6) "Geri" anahtarı tek tıkla düşürmez — iki adımlı uyarı, "Vazgeç"
anahtarı korur, "Kaydetmeden devam et" forma döner ve parola/eşleşme alanları
temiz gelir; (7) açma kırpılmış parolayla tek istek, başarıda parola temizlenir;
(8) düşen açma hata kodu + ileti + `yeniden denenebilir` sonekini yazar, parolayı
korur, düğmeyi yeniden açar; (9) kip değişince önceki kipin hatası kalkar;
(10) kurtarma kipinde yalnız anahtar alanı vardır, boşluklu anahtar kırpılarak
gider (tire/boşluk normalizasyonu çekirdeğin işi), başarıda alan temizlenir;
(11) düşen kurtarma anahtarı korur; (12) düşen oluşturma anahtar ekranını
açmaz, parolayı korur; (13) faz kartı çalışan içe aktarmayı "henüz yok" diye
yazmaz; (14) anahtar ekranı üst bileşenin tuttuğu anahtardan çizilir, bileşen
yeniden bağlansa da kaybolmaz. Ayrıca `src/lock-behavior.test.tsx`te **1 App
düzeyi test**: gerçek `App` ile kasa oluşturulur, yan menüden başka ekrana gidip
dönülür, anahtar **ekranda kalır**.

**ÖLÇÜLEN KUSUR 1 (yanlış bilgi):** faz kartı "Belge içe aktarma — **henüz
yok** (F05)" yazıyordu; oysa F05 ✅ ve `document_import` (blob tekilleştirme +
yinelenen algılama) gerçek, `Cases.tsx`te düğme ve sürükle-bırak bağlı. İlk ekran
kullanıcıya çalışan bir yeteneğin olmadığını söylüyordu. Satır artık
"sürükle-bırak veya dosya seç" + **gerçek** rozeti; `unlock.badgePhase` ("F05")
sözlükten kaldırıldı.

**ÖLÇÜLEN KUSUR 2 (tek kopya sessiz kayıp):** kurtarma anahtarı ekranındaki
"Geri" onay sormadan `createdKey`i sıfırlıyordu. Anahtar **bir daha
gösterilmez** (ekranın kendi sözü); parola unutulursa kasa açılamaz. Tek tıkla,
uyarısız. Düzeltme: iki adımlı uyarı — "Kurtarma anahtarı bir daha gösterilmez…"
+ **Vazgeç** / **Kaydetmeden devam et**.

**ÖLÇÜLEN KUSUR 3 (gezinme anahtarı yok ediyordu):** anahtar `Unlock`un içinde
tutuluyordu; yan menüden başka ekrana gidip dönmek bileşeni yeniden bağlıyor ve
**tek kopya** anahtarı siliyordu. Düzeltme: anahtarın sahibi `App`
(`pendingKey`); `Unlock` yalnız çizer, `onKeyCreated`/`onKeyDismissed` ile
bildirir. `refresh` artık başarı döndürür: durum okunamazsa anahtar ekranı açık
kalır (başarısız tazeleme anahtarı düşürmez). **M9** eski davranışı (anahtar
bileşen state'inde) yeniden kurdu: App testi **110. satırda**, yani gezinmeden
**sonra** düştü — anahtar oluşturma sonrası görünüyor, ekran değiştirip dönünce
yok oluyor.

**ÖLÇÜLEN KUSUR 4 (yanıt başka kipe yazılabiliyordu):** istek sürerken üç kip
düğmesi, kasa konumu, parola, eşleşme ve kurtarma alanları açıktı. Kasa
oluşturma (Argon2id) sürerken "Mevcut kasayı aç" sekmesine geçilebiliyor, yanıt
geldiğinde anahtar ekranı ekranda görünen kipten bağımsız açılıyordu. Düzeltme:
`busy` sırasında kip düğmeleri ve dört alan kilitli (create uçuşunda ölçüldü).

**ÖLÇÜLEN KUSUR 5 (bayat hata):** düşen "aç" isteğinin kırmızı bildirimi kip
değişince ekranda kalıyordu — "Yeni kasa" formunun altında `E_VAULT_NOT_FOUND`.
Düzeltme: `changeMode` hatayı siler.

**ÖLÇÜLEN KUSUR 6 (erişilebilirlik):** seçili kip yalnız `btn primary` sınıfıyla
belirtiliyordu; ekran okuyucu hangi kipin açık olduğunu okuyamıyordu. Üç düğmeye
`aria-pressed` eklendi.

**Kapı kanıtı (9 mutasyon; her biri kendi testini düşürdü; geri alma sha256
birebir `Unlock.tsx=02837824…`, `App.tsx=c4e1b133…`, `i18n.ts=2289d46b…`):**
M1 "henüz yok" geri (1 failed); M2 "Geri" tek tıkla düşürür (1); M3 App anahtarı
saklamaz (1); M4 kip düğmeleri açık (1); M5 konum alanı açık (1); M6
`changeMode`daki `setError(null)` yok (1); M7 `aria-pressed` yok (2); M8 onay
kapısı yok (1); M9 eski davranış — anahtar bileşen state'inde (1, App testi
110. satır). **Dürüst:** testler düzeltmeyle birlikte yazıldı; "düzeltme öncesi
ham koşu" yerine her kusurun **eski davranışı geri kurularak** kırmızı verdiği
ölçüldü.

**Ölçüm:** `tsc --noEmit` temiz · `vitest` **771/771** (54 dosya; 756 → **+15**) ·
`pnpm build` temiz (yerel macOS **573,58 kB**, `index-etJAUFLZ.js`, gzip 154,48 kB,
88 modül; CI linux **573,57 kB**, `index-DP8i7b_c.js`, gzip 154,47 kB — aynı kaynak,
farklı chunk hash'i).

**CI (ölçüldü):** `3052135` (5 dosya, +528/−26) → koşu **`41523031374` 7/7
YEŞİL**: `arayüz` **54 dosya / 771 test** (yerel/CI **birebir**), `rust
(macos-15)` 4 dk 19 s, `rust (ubuntu-latest)` 9 dk 01 s, `masaüstü kabuk` 56 s,
`belge worker'ı` 1 dk 45 s, `SBOM` 30 s, `sözleşmeler` 49 s.

**Dürüst sınırlar:** jsdom **tarayıcı değil** — CSS, gerçek Tauri penceresi, OS
dosya seçici/anahtarlık ve **görsel QA yok**; `api` mock'lu olduğu için Argon2id
KDF süresi, gerçek dosya yazımı, SQLCipher başlığı ve Rust tarafı **koşmaz**.
Onay kutusunun/`aria-pressed`in gerçek ekran okuyucuyla okunması denenmedi
(VoiceOver turu insan işi).

**Açık kayıt (ölçüldü, değiştirilmedi):** (a) kasa oluşturulduktan sonra
uygulama durumu "kilitli" kalır — anahtar ekranı açıkken yan menü "Kasa kilitli"
gösterir ve başka ekranlar kapalıdır; "Kasayı aç" deyince tazelenir (kabul edilen
akış: kullanıcı anahtarı onaylamadan çalışma alanına geçmez); (b) `refresh`
başarısızsa anahtar ekranı açık kalır ve "Kasayı aç" yeniden denenebilir;
(c) `lib/vault-input.ts`teki `normalizeRecoveryInput` arayüzde kullanılmıyor —
normalizasyon çekirdekte (`normalize_recovery_key`); (d) kasa konumu boşken
düğme kapalı ama gerekçe yazılmıyor.

## Notlar bileşeni davranış testi (2026-11-02)

Sıradaki aday listesinin başındaydı. `components/Notes.tsx` (**782 satır**) F07-T10'un
(not oluşturma, kaynak alıntıya bağlama, **kasada tutulan taslak**, satır sürümüyle
düzenleme, geri/ileri al, sürüm geçmişi, çakışmada fark) kullanıcıya görünen yüzü.
`lib/notes.test.ts` yalnız **saf** yardımcıları (durum etiketi, satır farkı, çakışma
özeti, "kirli" karşılaştırması) doğruluyordu; bileşen `Cases.tsx` içinde dolaylı
çiziliyordu ama **tek bir davranışı bile ölçülmemişti** (`Cases.test.tsx`te `notes.*`
geçmiyor).

**Ortam:** `@vitest-environment jsdom` + `@testing-library/react`. `lib/api` kısmi mock
(11 fonksiyon: `noteList/Get/Create/Update/Delete`, `noteDraftGet/Save/Clear`,
`noteUndo/Redo`, `noteRevisions`); `t()`, `lib/notes` ve `lib/format` **gerçek**.
Besteci taslağı 900 ms sonra yazıldığı için sahte zamanlayıcı (`vi.useFakeTimers`)
kullanılır; `waitFor`/`findBy` yerine mikro görev boşaltması (`flush`) var.

**Yazılanlar — `src/components/Notes.test.tsx` (23 test):** (1) notlar sunucudan,
künye (zaman · sürüm), başlıksız not etiketi ve alt satır sayısı **listeden**;
(2) kaynak alıntı yoksa dürüst boş durum, varsa alıntı 140 karakterde kırpılır;
(3) boş gövde çekirdeğe **gönderilmez** (`E_NOTE`); (4) geçerli not kırpılarak tam
sözleşmeyle gider, besteci temizlenir, kasadaki taslak silinir, liste tazelenir;
(5) besteci taslağı 900 ms sonra yazılır (`baseRowVersion: null`), içerik boşalınca
silinir; (6) açılışta kasadaki **gerçek** taslak geri yüklenir (metin + çapalar +
durum + saat); (7) düzenleme paneli notu alanlara yükler, kasadaki farklı taslak
bildirilir, **eski sürüme dayanıyorsa söylenir**, "Taslağı yükle" uygular;
(8) "Kaydet" yalnız gerçek değişiklikte açılır ve **okunan `rowVersion`ı** taşır;
(9) çakışmada not ezilmez: fark, satır sayıları, güncel sürüm yazılır ve "Güncel
metni koru" çekirdeğin metnine döner, **ikinci yazma yapmaz**; (10) "Benim metnimi
kaydet" **güncel** sürüm numarasıyla yazar; (11) geri al yalnız kayıt yokken ve
kirli değilken açıktır, `E_NOTE_HISTORY` kırmızı hata değil ayrı bilgi satırıdır;
(12) sürüm geçmişi satırları kaynaktan, boş geçmiş ve bilinmeyen kaynak uydurulmaz;
(13) "Sil" çekirdeğe gider, listeyi tazeler, düzenlenen not silinirse panel kapanır.

**ÖLÇÜLEN KUSUR A (INV-05, en ağırı — iki yol):** dosya değişince liste
**temizlenmiyordu**. Yeni dosyanın isteği askıdayken **önceki dosyanın notları** yeni
dosyanın künyesi altında duruyor; okuma düşerse kırmızı `E_DB` ile birlikte süresiz
kalıyordu. Kırmızı: `expected <strong>Tapu incelemesi</strong> to be null` (askıda ve
düşen okumada iki ayrı test).

**ÖLÇÜLEN KUSUR A2 (yanıt sırası):** liste okumaları sıraya bağlı değildi; geç gelen
**eski** yanıt yeni dosyanın listesini eziyordu (seçili dosya `c2`, listede `c1`
notları). Kırmızı: `Unable to find … "Ceza dosyası notu"`.

**ÖLÇÜLEN KUSUR A3 (düşen tazeleme):** işlem **başarılı olduktan sonra** düşen
tazeleme hiçbir alan yazmıyordu → silinmiş sayılan not ekranda kalıyordu. Kırmızı:
aynı `to be null`.

**ÖLÇÜLEN KUSUR B (INV-05, yazma yolu — bu turun asıl bulgusu):** dosya değişince
düzenleme paneli, çakışma ve bekleyen taslak **kapanmıyordu**; `editNote` eski dosyanın
notunu taşıdığı için "Kaydet" **önceki dosyanın notunu yeni dosya açıkken**
yazabiliyor, düzenleme taslağı `note_draft_save(yeni dosya, eski not kimliği)` olarak
kasa içine gidebiliyordu. Kırmızı: `expected <strong>Notu düzenle</strong> to be null`
+ mutasyonda `noteDraftSave` çağrısı.

**ÖLÇÜLEN KUSUR B2:** dosya değişince besteci **önceki dosyanın metnini** taşıyordu;
yeni dosyanın taslağı gelene kadar (veya okuma düşerse süresiz) o metin "bu dosyanın
taslağı" gibi okunuyor ve "Notu ekle" ile **yanlış dosyaya** yazılabiliyordu.
Kırmızı: `expected 'Eski dosyanın gözlemi' to be ''`.

**ÖLÇÜLEN KUSUR C (bayat hata):** başarılı tazeleme kırmızı hatayı silmiyordu →
liste düzeldikten sonra sayfa kalıcı `E_IO`/`E_DB` ile kalıyordu. Kırmızı:
`expected <div class="notice danger"> to be null`.

**ÖLÇÜLEN KUSUR D (taslak okuma yarışı):** bir notun taslağı yavaş dönerse, sonradan
açılan **başka** notun panelinde görünüyor; "Taslağı yükle" onun metnini öteki nota
taşıyordu (yazma yoluyla birleşince **yanlış notun içeriği**). Kırmızı:
`expected <span>Kasadaki taslak bu nottan farklı …</span> to be null`.

**ÖLÇÜLEN KUSUR E (uçuştaki taslak yazımı — iki yol):** `note_draft_save` uçuşta
kalırken not eklendiğinde ("Notu ekle") veya taslak silindiğinde ("Taslağı sil"),
temizleme yazmadan **önce** koşuyor, geç dönen yazma taslağı **geri getiriyordu**:
sonraki açılışta aynı metin yeniden beliriyor ve kullanıcı **aynı notu ikinci kez**
ekleyebiliyordu. Kırmızı: kasa durumu `null` yerine `{ body: "Yeni gözlem" }`.

**Düzeltme (`Notes.tsx` +68/−5):** `load` başında hata silinir, sıra numarası taşır,
düşen okuma listeyi boşaltır; dosya değişimi **18 türetilmiş alanı** istekten önce
temizler (not listesi, hata, besteci metni/çapaları/durumu, düzenleme paneli, çakışma,
geçmiş, bekleyen taslak, taban sürüm); `openEdit` sıra kapısına bağlanır; düzenleme
taslağı yazımı `editNote.caseId !== caseId` iken **hiç koşmaz**; besteci yazımları
tek bir zincire (`draftSaveChain`) bağlanır ve `addNote`/`discardComposerDraft`
temizlemeden önce uçuştaki yazmayı **bekler**; geç yanıtların durum yazması dosya
kuşağıyla (`caseGen`) engellenir; `closeEdit` bekleyen `openEdit`i geçersiz kılar.

**Kapı kanıtı (9 mutasyon; her biri **kendi** testini düşürdü; geri alma sha256
`17eaa542c84ea4ca176581f5d5d9058d87bb0089c010ce621aab83b0023e41d1` birebir):**
M1 `load` hatasında `setRows([])` → "işlem sonrası düşen tazeleme…"; M2 dosya
değişiminde `setRows([])` → "önceki dosyanın notları hemen kalkar"; M3 `load` sıra
kapısı → "geç gelen eski liste…"; M4 `setEditNote(null)` → "düzenleme paneli kapanır";
M5 besteci temizliği (`setTitle/setBody`) → "besteci… metnini taşımaz"; M6 `load`
başındaki `setError(null)` → "başarılı tazeleme önceki hatayı siler"; M7 `openEdit`
sıra kapısı → "geç gelen taslak okuması…"; M8 `addNote`'taki `await
draftSaveChain.current` → "not eklendikten sonra…"; M9 aynısı `discardComposerDraft`
için → "'Taslağı sil' de…". **Dürüst:** ilk koşuda **M1 yeşil kaldı** — dosya
değişimi listeyi zaten boşalttığı için düşen **tazeleme** yolunu hiçbir test
ölçmüyordu; bu test (silme sonrası düşen tazeleme) eklendikten sonra M1 de kırmızı
verdi.

**İlk ham koşu:** **9 failed | 13 passed**; dokuzu da **gerçek kusurdu** (A, A2, A3,
B, B2, C, D, E×2). Testin kendi üç hatası da düzeltildi: `noAnchors` iki yerde
bekleniyordu (düzenleme paneli açık değilken bir tane), çakışma fark satırı `<textarea>`
değeriyle çakıştı (`getAllByText`), ve "geç gelen eski liste" testinde kırmızıyı ilk
sandığım satır aslında doğruydu (bayat yanıt gerçekten eziyordu).

**Ölçüm:** `tsc --noEmit` temiz · `vitest` **756/756** (53 dosya; 733 → **+23**) ·
`pnpm build` temiz (**572,62 kB**, `index-CDjAHAkj.js`, gzip **154,28 kB**, 88 modül;
Vite 500 kB uyarısı sürüyor). **Ortam notu (ölçüldü):** yerel Node **v25** ile
`Settings.test.tsx` **17/17 kırmızı** veriyor (`localStorage.clear is not a function`
— Node 25'in deneysel `localStorage`'ı jsdom'u gölgeliyor); CI ile aynı **node 22.23.1**
(`~/.n-node22`) + `TZ=UTC` ile **756/756** yeşil. Bu, depoda bilinen "lokal ≠ CI"
farkının yeni vakası; kod kusuru değil.

**CI (ölçüldü):** `70e212a` (2 dosya, +837/−5) → koşu **`41510555199` 7/7 YEŞİL**:
`arayüz` **53 dosya / 756 test** (yerel/CI **birebir**), aynı paket
`index-CDjAHAkj.js` 572,62 kB (gzip 154,28 kB), `rust (macos-15)` 4 dk 35 s,
`rust (ubuntu-latest)` 8 dk 59 s, `masaüstü kabuk` 50 s, `belge worker'ı` 45 s,
`SBOM` 26 s, `sözleşmeler` 6 s.

**Dürüst sınırlar:** jsdom **tarayıcı değil** — CSS, gerçek Tauri penceresi, `invoke`/IPC
ve **görsel QA yok** (notlar panelinin yoğun satır düzeni hiç görülmedi); `api` mock'lu
olduğu için çekirdeğin gerçek yolu (`note_create`/`note_update` SQL'i, `row_version`
denetimi, `note_draft_*` tablosu, revizyon zinciri, Rust) **koşmaz**. Sahte zamanlayıcı
900 ms'lik gecikmenin **davranışını** ölçer, gerçek zamanlamasını değil. Kapsam dışı:
`noteCreateFromSelection` (okuyucu seçiminden not), çoklu pencere eşzamanlı düzenleme,
klavye gezinmesi, Windows.

**Açık kayıt (ölçülmedi, değiştirilmedi):** (a) besteci taslağı açılışta geri
yüklendiğinde 900 ms sonra **aynı içerik yeniden yazılır** (gereksiz yazma, davranış
bozulmuyor); (b) yalnız çapa seçilip metin yazılmayan taslak "boş" sayılır ve açılışta
geri yüklenmez; (c) `openConflict` notu bulamazsa `E_NOT_FOUND` yazıp listeyi tazeliyor
ama düzenleme paneli açık kalıyor (ikinci "Kaydet" yine `E_NOT_FOUND` verir);
(d) "Sil" onay istemez (çekirdek geri dönüşümlü silme uygular); (e) `Cases.tsx`
bayat-hata deseni ve `Precedents` alıntı metni temizliği hâlâ açık.

**Sıradaki aday:** `screens/Unlock.tsx` (216 — kalan en büyük render edilmemiş ekran),
ardından `components/Notes.tsx`in `noteCreateFromSelection` yolu ve kalan `lib`
yardımcıları. İnsan/donanım bekleyenler aynı: F17 Windows ARM64, F02 Windows MSI,
F12 gerçek tarama/eğim, F10 Antigravity hesabı, F16 notarization/updater anahtarı,
F15 100k kapasite, pilot + VoiceOver.

## İş kuyruğu/bütçe kartı ve çalışma alanı davranış testleri (2026-11-02)

Sıradaki aday listesinin başındaydı. `components/JobQueueCard.tsx` (283) F03-T07/T08'in,
`components/WorkerBudgetCard.tsx` (109) §17.3'ün kullanıcıya görünen yüzü; `lib/jobs` ve
`lib/budget` testleri yalnız **saf** yardımcıları doğruluyordu ve iki kart bugüne dek yalnız
**kilit/açık** durumuyla (Ayarlar turunda) ölçülmüştü — hangi düğmenin hangi çekirdek komutunu
çağırdığı, kartın kendini ne zaman tazelediği ve bir istek düştüğünde ekranda ne kaldığı
ölçülmemişti. `screens/Workspace.tsx` (49) ise kasa künyesini sunucudan yazan görünüm.

**Ortam:** `@vitest-environment jsdom` + `@testing-library/react`. `lib/api` kısmi mock
(`jobQueueStatus/Recover/Cancel/Retry/Run/Unblock`, `workerBudgets`); `t()`, `lib/jobs`,
`lib/parseProgress`, `lib/budget` ve `lib/format` **gerçek**. Kuyruk kartında sahte zamanlayıcı
(`vi.useFakeTimers`) kullanılır: kartın 1,2 sn'lik canlı tazelemesi ve yanıt sırası ancak böyle
deterministik ölçülür; `waitFor`/`findBy` yerine mikro görev boşaltması (`flush`) var.

**Yazılanlar — 33 test / 3 dosya:**

- `components/JobQueueCard.test.tsx` (**20 test**): (1) kasa kilitliyken kuyruk **okunmaz**,
  düğmeler kapalı; (2) okuma düşerse sahte özet/tablo yok, kod+ileti yazılır; (3) özet satırı,
  dikkat uyarısı, satır künyesi (tür/durum rozeti/deneme+hata kodu+engel nedeni/zaman), canlı
  sayaç satırı ve `progressbar` (`aria-valuenow`, `aria-label`) **sunucudan**; (4) boş kuyruk
  dürüst boş durum, kurtarma düğmesi durur; (5) "İptal et" `job_cancel`u çağırır, sonuç cümlesi
  çekirdeğin `outcome`/`workerStopped` alanından yazılır (`cancelStopped` ≠ "iptal tamam");
  (6) yeniden denemesi **başlayan** iş terminal olana kadar izlenir (satır `queued` görünürken
  donmaz); (7) "Başlat" yalnız `queued` **parse_document** işinde ve `job_run`u çağırır —
  yürütücüsü olmayan türde düğme yok; (8) "Engeli kaldır" `job_unblock`u çağırır; (9) işlem
  sürerken satır düğmeleri ve "Yenile" kilitli; (10) canlı iş yokken kart tazelenmez, varken
  sessiz tazeleme düğmeleri **kilitlemez** ve sayacı günceller; (11) kurtarma `job_queue_recover`
  + rapor satırı; (12) "Yenile" çekirdekten yeniden okur; (13) toplam yoksa ilerleme **çubuğu**
  çizilmez, yalnız sayılan birim yazılır.
- `components/WorkerBudgetCard.test.tsx` (**7 test**): kilit; altı sütun ve hücreler birebir
  (`120 sn`, `256 MiB`, `64 MiB`, `64`, `300 sn`); her profil için tek satırlık sınır özeti;
  sıfır sınır uydurulmaz (CPU `0 → "uygulanmaz"`, bellek `0 → "0 MiB"`); okuma sürerken
  "okunuyor" ile boş liste "bulunamadı" **karıştırılmaz**; düşen okuma sahte profil üretmez;
  "Yenile" çekirdeği yeniden okur ve eski profiller ekranda kalmaz.
- `screens/Workspace.test.tsx` (**4 test**): kurulum adımları (`aria-label`, 2 tamam + 1 etkin),
  kasa kimliği/konumu **status**tan, eksikte boş hücre değil "—", şifreleme/kurtarma/"Sıradaki"
  metinleri sözlükten.

**ÖLÇÜLEN KUSUR 1 — hata, verinin yerine geçiyordu (A + C).** `error` dalı bütün kartı
değiştiriyordu (`) : error ? (` önceliği). İki ayrı kullanıcı yolu bundan etkileniyordu:

- **(A) Arka plan tazelemesi:** iş yürürken kart 1,2 sn'de bir sessizce tazelenir; tek bir okuma
  hatası **çalışan işin ilerlemesini ve tabloyu** ekrandan siliyor, yerine yalnız kırmızı bant
  kalıyordu (1,2 sn sonra geri gelse de kullanıcı "kuyruk kayboldu" görür). Kırmızı ölçüm:
  `getByRole("table")` **bulunamadı**, `alert` vardı. SQLite'ta iş yazarken geçici `BUSY`
  gerçekçidir.
- **(C) İşlem sonrası tazeleme:** iptal/başlatma **başarılı olduktan sonra** atılan
  `job_queue_status` düşerse, `setMessage(...)` yazılmış olmasına rağmen sonuç satırı hiç
  çizilmiyordu — iş gerçekten yapılmış, kullanıcı yalnız `E_DB` görüyordu. Kırmızı ölçüm:
  `getByText(t("jobs.cancelRequested"))` **bulunamadı**; DOM dökümünde yalnız `notice danger`.

Düzeltme: hata artık **uyarı bandı**dır; son okunan kuyruk, satırlar ve işlemin bildirimi
ekranda kalır (view yoksa davranış değişmedi: yalnız hata yazılır). `recover`/`act` içindeki
liste tazelemesi `refetch`e ayrıldı; `refetch` hatası eylemin bildirimini silmez.

**ÖLÇÜLEN KUSUR 2 — yanıt sırası yoktu (B, B2–B5).** Üç asenkron yazma yolu (sessiz tazeleme,
elle tazeleme, eylem sonrası tazeleme) hiçbir sıra kapısı taşımıyordu. Yavaş kalan **eski**
yanıt sonra gelince daha yeni durumu eziyordu; beş ayrı çakışma ölçüldü: (B) iki sessiz tazeleme
→ ilerleme `%70`ten `%30`a düştü; (B2) askıdaki sessiz tazeleme, elle "Yenile"nin biten iş
bilgisini ezdi; (B3) askıdaki sessiz tazeleme, iptal sonrası tazelemenin "İptal ediliyor"
durumunu "Yürüyor"a geri çevirdi; (B4) askıda kalan elle tazeleme daha yeni sayacı ezdi;
(B5) askıda kalan eylem sonrası tazeleme iptal istemini geri aldı. Düzeltme: tek `seqRef`
sayacı; her yanıt **yalnız kendisi en son istenen** ise yazar (üç yol da kapıdan geçer).
Kırmızı ölçüm örneği: `expected <span class="muted small"></span> to be null` (eski `3 / 10`
satırı ekranda).

**ÖLÇÜLEN KUSUR 3 — kasa kilitlenince durum taşınıyordu (D).** `refresh` kilitliyken yalnız
`setView(null)` yapıyordu; önceki oturumun başarı bildirimi ve izlenen iş kimliği duruyordu.
Kasa kilitlenip yeniden açıldığında eski bir sonuç ("İş iptal edildi…") yeni oturumda "az önce
oldu" gibi okunuyor, izleme de eski iş kimliğine bağlı kalıyordu. Kırmızı ölçüm:
`expected <div class="notice ok"></div> to be null`. Düzeltme: kilitli dalda görünüm, hata,
bildirim ve izleme birlikte temizlenir.

**Kapı kanıtı (7 mutasyon; her biri **kendi** testini düşürdü; geri alma sha256 birebir):**

| Mutasyon | Düşen test |
|---|---|
| M1 `loadQuiet` sıra kapısı kaldırıldı | B, B2, B3 |
| M2 `refresh` sıra kapısı kaldırıldı | B4 |
| M3 hata önceliği eski hâline döndü (`!error && view`) | A |
| M4 kilitte bildirim temizliği kaldırıldı | D |
| M5 `refetch` sıra kapısı kaldırıldı | B5 |
| M6 bütçe tablosunda bellek sütunu çıktı baytına bağlandı | 2 test |
| M7 `vaultId ?? "—"` yerine `?? ""` | "eksik kimlik/konum" testi |

**Dürüst:** ilk kapı koşusunda M2/M5 **yeşil** göründü — mutasyon betiği 2. eşleşmeyi değil
dosya sonunu değiştiriyordu (1 tabanlı sıra hatası); betik düzeltilip yeniden ölçüldü, sonuç
yukarıdaki gibidir. Düzeltme öncesi **ham koşu** (son 22 testlik küme, eski bileşen):
**8 failed | 14 passed** — A, B, B2, B3, B4, B5, C, D. Testlerin kendi hataları da düzeltildi:
`—` hücresi iki satırda birden geçiyordu (`getByText` çoklu eşleşme) → hücre indeksiyle
ölçüldü; "8,0 MiB" beklentim yanlıştı (`formatDecimal` gereksiz sıfırı atar → "8 MiB").

**Ölçüm:** `tsc --noEmit` temiz · `vitest` **733/733** (52 dosya; 700 → **+33**) ·
`pnpm build` temiz (**571,87 kB**, `index-nL005tGL.js`, gzip 154,02 kB, 88 modül; Vite 500 kB
uyarısı sürüyor).

**CI (ölçüldü):** `18dd9a5` (4 dosya, +1099/−115) → koşu **`41498778041` 7/7 YEŞİL**:
`arayüz` **52 dosya / 733 test** (yerel/CI **birebir**), aynı bundle `index-nL005tGL.js`
571,87 kB (gzip 154,02 kB), `rust (macos-15)` 4 dk 31 s, `rust (ubuntu-latest)` 9 dk 04 s,
`masaüstü kabuk` 33 s, `belge worker'ı` 36 s, `SBOM` 21 s, `sözleşmeler` 6 s.

**Dürüst sınırlar:** jsdom **tarayıcı değil** — CSS, gerçek Tauri penceresi ve **görsel QA yok**;
`api` mock'lu olduğu için çekirdeğin gerçek yolu (`job_queue_status` SQL'i, `job_cancel`ın
süreç sinyali, `job_retry`nin yürütücüyü sahiplenmesi, `worker_budgets` tablosu, Rust) bu
testlerde **koşmaz**. Sahte zamanlayıcı gerçek 1,2 sn'lik aralığın **davranışını** ölçer,
gerçek zamanlamasını değil. Kapsam dışı: kuyruk gecikmesi ölçümü, çok kasa, Windows, klavye
gezinmesi, ekran okuyucu.

**Açık kayıt (ölçülmedi, değiştirilmedi):** (a) `WorkerBudgetCard` duvar saati sütunu
`budget.seconds` ile `0 → "0 sn"` yazar, CPU sütunu ise `secondsText` ile `0 → "uygulanmaz"`;
çekirdeğin 0'ı "sınırsız" mı yoksa "sıfır" mı saydığı koddan doğrulanmadı — **davranış
değiştirilmedi**. (b) `LIVE_REFRESH_MS` aralığı, okuma 1,2 sn'den uzun sürerse istekleri
biriktirir (yazmalar artık sıralı, ama uçuşta birden çok istek olabilir; tek uçuşlu kapı yok).
(c) Görünüm hiç okunamadıysa "Kurtar" düğmesi çizilmez (kuyruk okunamazken kurtarma anlamsız —
bilinçli). (d) Elle "Yenile" önceki işlem bildirimini silmez (sonuç satırı bilinçli korunur).
(e) `jobProgressPercent` `JobQueueCard`ta kullanılmıyor (ölü import; davranış değil).
(f) `Cases.tsx` bayat-hata deseni ve `Precedents` alıntı temizliği hâlâ açık.

**Sıradaki aday:** `components/Notes.tsx` (**782** — kalan en büyük render edilmemiş bileşen;
`lib/notes` testleri yalnız metin yardımcılarını doğruluyor), ardından `screens/Unlock.tsx`
(216). İnsan/donanım bekleyenler aynı: F17 Windows ARM64, F02 Windows MSI, F12 gerçek
tarama/eğim, F10 Antigravity hesabı, F16 notarization/updater anahtarı, F15 100k kapasite,
pilot + VoiceOver.

## Maskeleme ekranı davranış testi — `screens/Redaction.tsx` (2026-11-02)

Önceki turun sıradaki aday listesinin başındaydı. Ekran, F13'ün (terim/bölge ile **gerçek**
maskeleme, sayfa önizlemesi, bağımsız doğrulama sonucu) ve §13.5'in ("maskeleme planı özgün
sürüme bağlanır; **farklı sürüme kendiliğinden uygulanmaz**") kullanıcıya görünen yüzüdür ve
bugüne dek **hiç render edilmemişti**; `lib/parseProgress` testleri yalnız sayaç biçimini
doğruluyordu (hangi sürümün olayının kabul edildiğini, bölge koordinatlarını veya düğme
kapılarını değil).

**Ortam:** `@vitest-environment jsdom` + `@testing-library/react`. `lib/api` kısmen mock
(5 fonksiyon: `caseList`, `documentList`, `documentPagePreview`, `documentRedact`,
`documentRedactRegions`); `@tauri-apps/api/event`in `listen`ı sahte — yakalanan işleyiciye
`redact-progress` çerçevesi testten gönderilir; `t()` ve `lib/parseProgress` **gerçek**.

**Sabitlenen 20 davranış (özet):**

1. Dosya listesi `caseList(false)`, ilk dosya ve ilk **sürümlü** belge seçilir; sürümsüz belge
   seçeneklere girmez (maskelenecek sürüm yok), sürümlü belgesi olmayan dosyada bütün maskeleme
   düğmeleri kapalıdır.
2. Boş/yalnız ayırıcıdan oluşan terim listesi çekirdeğe **gitmez** (`E_TERMS`).
3. Terimler satır/virgülle ayrılır, kırpılır, boşlar atılır ve çekirdeğe tam listeyle gider;
   çalışırken düğme “Maskeleniyor…” olur.
4. Sonuç künyesi **yanıttan** yazılır: yeni belge, sürüm no, isabet, kalan terim (yoksa “yok”),
   motorlar, akışlar, açılamayan akış (kırmızı), gizli nesne temizliği (yalnız >0), OCR durumu,
   uyarılar ve plan kimliği; sıfır değerler için satır uydurulmaz.
5. Düşen maskeleme önceki yeşil sonucu bırakmaz; başarılı koşu önceki kırmızı hatayı siler.
6. Sayfa önizlemesi istenen sürüm/sayfa için istenir, dönüş `dpi`si taşınır; görüntü **hangi
   sayfaya aitse** onunla etiketlenir (görünür alt yazı + `alt`).
7. Sayfa getirme **maskeleme değildir**: “Sayfa getiriliyor…” yazar, maskeleme düğmesi/ilerleme
   satırı çizilmez.
8. Sayfa alanı değiştirilip yeniden yüklenmeden eski görüntü **yeni sayfa gibi etiketlenmez**;
   düşen yeniden yükleme de etiketi değiştirmez.
9. Sürükleme punto koordinatına çevrilir (`72 / dpi`); görüntüdeki kutu `dpi / 72` ile çizilir;
   2 puntodan küçük seçim bölge üretmez.
10. Bölge, **görüntünün ait olduğu sayfaya** yazılır; sayfa alanı sonradan değişse bile seçim
    yeni sayfaya taşınmaz (yanlış sayfa maskelenmez).
11. Belge (sürüm) değişince önceki sürümün sonucu, önizlemesi ve bölgeleri kalkar; sayfa 0'a
    döner (§13.5).
12. Dosya değişince önceki dosyanın sonucu, önizlemesi ve bölgeleri kalkar; belgeler/sürüm yeni
    dosyadan gelir (INV-05).
13. Geç gelen **eski** `documentList` yanıtı yeni dosyanın belgelerini/sürümünü ezmez; düşen
    istek önceki dosyanın belgelerini bırakmaz.
14. Maskeleme sürerken dosya/belge hedefi değiştirilemez (sonuç başka dosyanın künyesi altına
    yazılmaz); ilerleme olayı yalnız **çalışan sürüm** için yazılır, olay yoksa sayaç
    uydurulmaz (“Maskeleme hazırlanıyor…”), olay varsa aşama/sayı/% çizilir.
15. Dosya listesi düşerse dürüst hata yazılır, sahte liste üretilmez ve belge isteği gitmez.
16. Terim yer tutucusu sözlükten gelir (`redaction.termsPlaceholder`).

**ÖLÇÜLEN KUSUR (A, INV-05, en ağırı):** `[caseId]` effect'i yalnız `documentList` çağırıyordu →
`result`/`preview`/`regions`/`error`/`progress` **temizlenmiyordu**. A dosyasında maskeli kopya
üretilip önizleme açıldıktan sonra B'ye geçildiğinde **A'nın “Maskeli kopya hazır” paneli** ve
**A'nın sayfa görüntüsü** B'nin künyesi altında duruyordu; B'nin belge listesi askıdayken
“Seçimleri temizle (1)” **A'nın bölgesini** taşıyordu. Kırmızı: `expected <h2></h2> to be null`.

**ÖLÇÜLEN KUSUR (B, §13.5):** `rd-doc` `onChange`'i yalnız `setVersionId` yapıyordu → **bölgeler,
önizleme ve sonuç sürümle birlikte taşınıyordu**. Kullanıcı A sürümünde bölge seçip B sürümüne
geçtiğinde “Seçili 1 bölgeyi maskele” **B sürümüne A'nın koordinatlarını** gönderiyordu —
spesifikasyonun açıkça yasakladığı “planı farklı sürüme kendiliğinden uygulama”. Kırmızı:
`expected 'Seçili 0 bölgeyi maskele' button to be disabled` yerine “Seçili 1 bölgeyi maskele”.

**ÖLÇÜLEN KUSUR (C):** önizleme **yüklendiği sayfaya bağlı değildi**. Sayfa alanı 0 → 4
değiştirilip “Sayfayı getir”e basılmadan (veya istek düşerken) eski görüntü ekranda kalıyor,
`alt` **“Sayfa 5 önizleme”** diyor ve görüntü üzerine çizilen bölge `pageIndex: 4` ile
kaydediliyordu → **sayfa 5'in yanlış alanı maskelenir**. Kırmızı: `Unable to find alt “Sayfa 1
önizleme”`; `documentRedactRegions("v1", [{pageIndex: 0, …}])` beklenirken `pageIndex: 4`.

**ÖLÇÜLEN KUSUR (D):** sayfa getirme paylaşılan `busy` bayrağını kullanıyordu → yalnız önizleme
yüklenirken **“Maskeleniyor…”** düğmesi ve **“Maskeleme hazırlanıyor…”** ilerleme satırı
çiziliyordu (yapılmayan işlem varmış gibi). Kırmızı: “Sayfa getiriliyor…” düğmesi bulunamadı;
`redaction.masking` metni ekranda.

**ÖLÇÜLEN KUSUR (E):** `documentList` yanıtları sıraya bağlı değildi → hızlı dosya değişiminde
**eski dosyanın yanıtı sonra gelince** belgeleri ve `versionId`yi eziyordu: seçili dosya p1,
belge listesi p2'nin belgeleri, `versionId` p2'nin sürümü → maskeleme **başka dosyanın
belgesine** gidebilirdi. Kırmızı: `expected 'v9' to be 'v1'`.

**ÖLÇÜLEN KUSUR (F):** düşen `documentList` hiçbir alan yazmıyordu → önceki dosyanın belgeleri
yeni dosyanın kırmızı `E_DB` hatasıyla birlikte ekranda kalıyordu. Kırmızı: belge seçiminde
`[<option value></option>, …(2)]` (3 seçenek) beklenen 1 yerine.

**ÖLÇÜLEN KUSUR (G):** maskeleme sürerken dosya/belge seçimleri açıktı → kullanıcı hedefi
değiştirebiliyor, dönen sonuç yeni seçimin altında görünüyordu. Düzeltme: iki seçim `busy`
sırasında kilitli (uçuştaki yanıt ayrıca `gen` kapısından geçer). Kırmızı: `expected false to
be true` (`caseSelect().disabled`).

**ÖLÇÜLEN KUSUR (H, yerelleştirme sızıntısı):** terim yer tutucusu TSX'te gömülüydü
(`"Ahmet Yilmaz\n00000000000"`). Metinde Türkçe harf olmadığı için **harf kapısı görmedi** —
bilinen sınırın yeni vakası; ayrıca ad yanlış yazılıydı (“Yilmaz”). Sözlüğe
`redaction.termsPlaceholder` olarak taşındı (“Ahmet Yılmaz”).

**Düzeltme (`Redaction.tsx` +139/−60, `i18n.ts` +4):** `[caseId]` effect'i yedi durumu
**istekten önce** temizler; belge listesi `gen` sayacıyla sıraya bağlanır ve düşen istekte liste
boşalır; sürüm değişimi bölge/önizleme/sonuç/sayfayı temizler; önizleme `pageIndex` taşır ve
`alt`/görünür alt yazı/bölge hedefi **görüntünün sayfasından** gelir; sayfa getirme ayrı
`pageBusy` durumu ve “Sayfa getiriliyor…” etiketi kullanır (maskeleme ilerlemesi çizilmez);
maskeleme sürerken dosya/belge seçimleri kilitlidir; iki async maskeleme yolu `gen` kapısından
geçer; yer tutucu sözlükten gelir.

**Kapı kanıtı (8 mutasyon; her biri kendi testini düşürdü, geri alma sha256
`d39cab2ebb523e58ffec4cfc7dfd2316c4fbb842f959866cf21ca3c2e7494cd6` birebir):**
(A) dosya değişiminde `setResult(null)`; (E) `documentList` `gen` kapısı; (B) sürüm değişiminde
`setRegions([])`; (D) `loadPage`in `pageBusy`/`setBusy` ayrımı; (C) `endDrag`de
`preview.pageIndex`; (C) önizleme `alt`inde `preview.pageIndex + 1`; (G) `rd-case` `disabled={busy}`;
(H) yer tutucunun sözlükten okunması. **Dürüst:** düşen istekteki `setDocs([])`/`setVersionId("")`
tek başına kaldırılınca test düşmüyor (effect zaten istekten önce boşaltıyor) — ayrı mutasyon
sayılmadı; `run`/`applyRegions` içindeki `gen` kapıları seçim kilidi yüzünden arayüzden
ulaşılamıyor (savunma amaçlı, ölçülmedi).

**İlk ham koşu:** **13 failed | 7 passed** → 5'i testin kendi hatasıydı (jsdom `PointerEvent`
üretmiyor → `MouseEvent` ile `clientX` taşındı; önizleme ipucu yalnız bölge kipinde çiziliyor;
akış satırı kırmızı `<span>` ile bölünüyor), kalan **8 ölçüm** gerçek kusurları/yeni davranışı
gösterdi.

**Ölçüm:** `tsc --noEmit` temiz · `vitest` **700/700** (49 dosya; 680 → **+20**) ·
`pnpm build` temiz (**571,52 kB**, `index-CJUSTW6s.js`, gzip 153,95 kB, 88 modül; Vite 500 kB
uyarısı sürüyor).

**CI (ölçüldü):** `3221b6c` (3 dosya, +816/−60) → koşu **`41463838555` 7/7 YEŞİL**:
`arayüz` **49 dosya / 700 test** (yerel/CI **birebir**), aynı bundle
`index-CJUSTW6s.js` 571,52 kB (gzip 153,95 kB), `rust (macos-15)` 3 dk 25 s,
`rust (ubuntu-latest)` 8 dk 25 s, `masaüstü kabuk` 26 s, `belge worker'ı` 51 s, `SBOM` 27 s,
`sözleşmeler` 17 s.

**Dürüst sınırlar:** jsdom **tarayıcı değil** — CSS, gerçek Tauri penceresi (sayfa görüntüsü hiç
görülmedi), gerçek işaretçi/sürükleme cihazı ve **görsel QA yok**; `api` mock'lu olduğu için
çekirdeğin gerçek yolu (kasadan PDF çözme, worker'da gerçek maskeleme, ZIP/plan kaydı, yeniden
açma doğrulaması, Rust) **koşmaz**. Kapsam dışı: gerçek `redact-progress` zamanlaması, iptal
düğmesi (ekranda yok — iş kuyruğundan), çok sayfalı birikimli bölge seçimi, dokunmatik
cihazlar, klavye gezinmesi, Windows.

**Açık kayıt (ölçülmedi, değiştirilmedi):** başarılı maskelemeden sonra belge listesi
tazelenmiyor (yeni sürüm bu ekranın seçiminde hemen görünmez; sonuç paneli yolu yazar);
`loadPage` hatasında önceki görüntü korunur (artık doğru etiketle — bilinçli, yeniden deneme
için); maskeleme sürerken sayfa numarası alanı açıktır (yalnız görünüm); `Cases.tsx` bayat-hata
deseni ve `Precedents` alıntı temizliği hâlâ açık.

**Sıradaki aday:** `screens/Workspace.tsx` (49) davranış testi; ardından
**`components/JobQueueCard` (283) / `WorkerBudgetCard` (109)** kendi davranış testleri.
İnsan/donanım bekleyenler aynı: F17 Windows ARM64, F02 Windows MSI, F12 gerçek tarama/eğim,
F10 Antigravity hesabı, F16 notarization/updater anahtarı, F15 100k kapasite, pilot + VoiceOver.

## Çıktılar ekranı davranış testi — `screens/Exports.tsx` (2026-11-02)

Önceki turun sıradaki aday listesinin başındaydı. Ekran, F11-T06'nın (kasadan okunan
kapsam, dört biçimde dışa aktarma, devir paketi) kullanıcıya görünen yüzü ve bugüne dek
**hiç render edilmemişti**; `lib/export-coverage` testleri yalnız metin yardımcılarını
doğruluyordu (sayıların nereden geldiğini, düğme kapılarını veya yarışları değil).

**Ortam:** `@vitest-environment jsdom` + `@testing-library/react`. `lib/api` kısmen mock
(7 fonksiyon: `caseList`, `caseCoverage`, `exportJson`, `exportCsv`, `exportDocx`,
`exportPdf`, `exportPackage`); `@tauri-apps/plugin-dialog` (`save` + `open`) sahtelendi;
`t()`, `lib/export-coverage`, `lib/filename` **gerçek**.

**Sabitlenen 22 davranış (özet):**

1. Dosya listesi `caseList(false)` ile gelir, ilk dosya seçilir, kapsam **o dosya** için
   istenir; rozet + tek satır özet + on satır + cümle sunucudan yazılır, arayüz sayı üretmez.
2. Kısmi kapsamda “Kapsam kısmi”, uyarı listesi ve “incelenmedi ≠ temiz” cümlesi; belgesiz
   dosyada “Kapsam yok” + dürüst uyarı.
3. Dosya yokken kapsam isteği **gitmez**, altı düğmenin hepsi kapalı.
4. Kaydet diyaloğu adı dosya **başlığından** üretir (`fileStem`), uzantı/filtre seçilen biçim;
   çekirdeğe `(caseId, hedef yol)` gider, öteki biçim çağrılmaz.
5. Sonuç künyesi tür + yol + bayt + sha256'nın ilk 16 karakteri + **yanıttan gelen** kapsamın
   gömüldüğü yeri yazar.
6. İptal edilen diyalog istek üretmez, “Yazılıyor…” durumu kalmaz.
7. Düşen dışa aktarma önceki yeşil sonucu bırakmaz.
8. Yazarken düğme “Yazılıyor…” olur; öteki üç çıktı, paket ve tazeleme düğmeleri kilitlenir.
9. Kapsam tazeleme yeni değerleri yazar; düşen tazelemenin kırmızısı **sonraki başarılı
   tazelemede** silinir (eski hata kalıcı değil).
10. Devir paketi klasör ister; parola **10 karakterden kısaysa gönderilmez** (açık metin
    klasör), eşik aşılırsa olduğu gibi gider.
11. Paket künyesi yol + dosya sayısı + manifest öneki + varsa şifreli `.dimpak` yolunu yazar.
12. İptal edilen klasör seçimi paket isteği üretmez; düşen paket isteği önceki paket satırını
    bırakmaz.
13. **(A)** Paket başarısından sonra parola alanı temizlenir (düz metin bellekte/DOM'da kalmaz).
14. **(B, INV-05)** Dosya değişince önceki dosyanın kapsamı, çıktı satırı **ve** paket satırı
    kalkar; yeni dosyanın isteği askıdayken “Kapsam okunuyor…” yazar.
15. Dosya değişince önceki dosyanın **hatası** da kalkar (bayat kırmızı bildirim taşınmaz).
16. **(C)** Düşen kapsam isteği önceki dosyanın kapsamını “okunmuş” gibi bırakmaz.
17. **(D)** Kapsam okunurken “Kapsam okunamadı” yazılmaz — okunmadı ≠ okunamadı.
18. Uçuştaki dışa aktarma dosya değişince yeni dosyanın altına “yazıldı” satırı yazmaz.
19. Uçuştaki kapsam tazeleme dosya değişince yeni dosyanın kapsamını ezmez.
20. Geç gelen **eski** dosya kapsamı yeni dosyanın kapsamını ezmez.
21. Dosya listesi düşerse dürüst hata yazılır, sahte liste/`Dosya yok` uydurulmaz.
22. Sözlükten gelen metinler (`exports.*`, `common.*`) kullanılır; yeni `exports.coverageLoading`
    anahtarı eklendi.

**ÖLÇÜLEN KUSUR (B) — dosya değişiminde bayat kapsam ve çıktı (en ağırı, INV-05):**
`caseId` effect'i yalnız kapsamı yeniden istiyordu; `result`/`pkg`/`coverage` **temizlenmiyordu**.
A dosyasında JSON çıktısı alıp B dosyasına geçildiğinde, B'nin kapsam isteği askıdayken ekranda
**A'nın kapsamı ve “JSON yazıldı: …/A.json” satırı** duruyordu; bunlar B'nin künyesi altında
“güncel sonuç” gibi okunuyor. Kırmızı: `expected <div class="notice ok">…(3)</div> to be null`,
`expected <span class="muted"></span> to be null`.

**ÖLÇÜLEN KUSUR (C) — düşen kapsam isteği bayat kapsamı bırakıyordu:** effect hata dalında
hiçbir alan yazmıyordu; A'nın kapsamı B'nin kırmızı `E_DB` hatasıyla birlikte ekranda kalıyordu.
Kırmızı: `expected <span class="muted"></span> to be null`.

**ÖLÇÜLEN KUSUR (D) — “okunamadı” ile “okunuyor” karışıyordu:** `coverage === null` tek dal
olduğu için ilk yükleme sırasında ve dosya değişiminde “Kapsam okunamadı; dışa aktarma yine
kapsamı yazar.” yazıyordu (henüz okunmadı). Kırmızı: `expected <p class="hint">…</p> to be null`.

**ÖLÇÜLEN KUSUR (A) — paket parolası başarıdan sonra ekranda kalıyordu:** `runPackage` parolayı
temizlemiyordu; `.dimpak` üretildikten sonra bile düz metin parola `value` olarak duruyordu.
Kırmızı: `expected 'cok-guclu-parola' to be ''`.

**ÖLÇÜLEN KUSUR (E) — tazeleme hatası kalıcıydı:** `refreshCoverage` başında `setError(null)`
yoktu → bir kez düşen tazelemenin kırmızısı, sonraki **başarılı** tazelemeden sonra da ekranda
kalıyordu. Kırmızı: `expected <div class="notice danger">…</div> to be null`.

**Yarışlar (bu turda kapatıldı):** kapsam **effect**'i eski kodda da `alive` ile korunuyordu
(yani ilk yükleme yarışı zaten kapalıydı — test bunu kilitliyor), ama iki yol **korunmuyordu**:
dosya değişikliğinden önce başlamış bir **tazeleme** yanıtı yeni dosyanın kapsamını ezebiliyor,
uçuştaki bir **dışa aktarma** yanıtı yeni dosyanın künyesi altına “yazıldı” satırı yazabiliyordu
(ikisi de mutasyonla kanıtlandı: M7, M8). Tek `seqRef` sayacı dosya değişimini, tazelemeyi ve
dışa aktarmayı sıraya bağlar.

**Düzeltme (`Exports.tsx` +62/−15, `i18n.ts` +1):** effect dosya değişiminde `result`/`pkg`/
`coverage`/`error`ı **istekten önce** temizler; `coverageLoading` ile dürüst yükleme metni;
tazeleme başında hata silinir; paket başarısında parola temizlenir; dört async yol `seqRef`
kapısından geçer. Kullanıcı girdisi (parola) yalnız **başarıdan sonra** silinir — dosya
değişiminde kullanıcının yazdığı değer korunur.

**Kapı kanıtı (9 mutasyon; her biri kendi testini düşürdü, geri alma sha256
`f1d5271b9f6eef625d924f0c0c0dda9ccfa63d761b87181eff1644d5a579d108` birebir):**
effect'teki `setResult(null)` → 1 failed (B); `setPkg(null)` → 1 failed (B); `setCoverage(null)`
→ 2 failed (B + C); `setError(null)` → 1 failed (bayat hata); `refreshCoverage`'daki
`setError(null)` → 1 failed (tazeleme); `setPackagePassword("")` → 1 failed (A);
`run` içindeki seq kapısı → 1 failed (uçuştaki dışa aktarma); `refreshCoverage` içindeki seq
kapısı → 1 failed (uçuştaki tazeleme); yükleme metni dalı → 2 failed (B + D).
**Dürüst:** effect'teki `alive` bayrağı ile `seq` kapısı birlikte durur — `alive` unmount
sonrası yazmayı, `seq` sıra dışı yanıtı engeller; `alive`'ın tek başına kaldırılması **ayrı**
bir test düşürmez (bu yüzden ayrı mutasyon olarak sayılmadı).

**Ölçüm:** `tsc --noEmit` temiz · `vitest` **680/680** (48 dosya; 658 → **+22**) ·
`pnpm build` temiz (**570,15 kB**, `index-J7C4gi0z.js`, gzip 153,62 kB, 88 modül;
Vite 500 kB uyarısı sürüyor). İlk ham koşu **10 failed | 9 passed**ti: 5'i gerçek kusur,
5'i testin kendi sorgu/mock hatasıydı (bildirim metni `<strong>` ile bölünüyor → düğüm olarak
aranmalı; dört export mock'u varsayılan `undefined` döndürüyordu) — düzeltildi, kalan
**5 failed** gerçek kusurları gösterdi.

**CI (ölçüldü):** `ec082a2` (3 dosya, +625/−15) → koşu **`41451261859` 7/7 YEŞİL**:
`arayüz` **48 dosya / 680 test** (yerel/CI **birebir**), aynı derleme özeti
`index-J7C4gi0z.js` 570,15 kB (gzip 153,62 kB), `rust (macos-15)` 4 dk 37 s,
`rust (ubuntu-latest)` 8 dk 50 s, `masaüstü kabuk` 39 s, `belge worker'ı` 49 s,
`SBOM` 19 s, `sözleşmeler` 5 s.

**Dürüst sınırlar:** jsdom **tarayıcı değil** — CSS, gerçek Tauri penceresi, `invoke`/IPC,
dosya/klasör seçici diyaloğu ve **görsel QA yok**; `api` mock'lu olduğu için çekirdeğin gerçek
yolu (SQL kapsam sorgusu, JSON/CSV/DOCX/PDF yazımı, ZIP + Argon2id + AES-256-GCM paketleme,
`exports` kaydı, Rust) **koşmaz**. Kapsam dışı: gerçek `.dimpak` şifrelemesi ve parola
doğrulaması, çok büyük dosyalarda ilerleme/iptal, klavye gezinmesi, Windows.

**Açık kayıt (ölçülmedi, değiştirilmedi):** `busy` kilidi diyalog açıldıktan **sonra**
kurulur — diyalog açıkken ikinci tıklama ikinci diyalog açabilir (dosya seçici modal olduğu
için pratikte engellenir, ölçülmedi); dışa aktarma başarılı olup kapsam yanıttan yazıldıktan
sonra ayrıca tazelenmez (bilinçli: dosyaya yazılan blok esastır); `Cases.tsx` bayat-hata
deseni ve `Precedents` alıntı metni temizliği hâlâ açık.

## Ayarlar ekranı davranış testi — `screens/Settings.tsx` (2026-11-02)

Önceki turun sıradaki aday listesinin başındaydı: “`screens/Settings.tsx` (624) davranış
testi”. Ekran, F16'nın (güncelleme öncesi yedek, doğrulanmış geri dönüş, yedek/geri
yükleme/GC/parola) kullanıcıya görünen yüzü ve bugüne dek **hiç render edilmemişti**;
`lib/rollback.test.ts`, `lib/backup-schedule.test.ts` ve `i18n-bindings` yalnız kural ve
metin düzeyini doğruluyordu. Ekranın altındaki `JobQueueCard` + `WorkerBudgetCard` de
böylece ilk kez ana ekranla birlikte çizildi.

**Ortam:** `@vitest-environment jsdom` + `@testing-library/react`. `lib/api` kısmen mock
(9 fonksiyon: `status`, `vaultPreUpdateBackups`, `vaultRollbackPreUpdate`, `vaultBackup`,
`vaultGc`, `vaultRestore`, `vaultChangePassword`, `jobQueueStatus`, `workerBudgets`);
`@tauri-apps/plugin-dialog` sahtelendi; `t()`, `lib/rollback`, `lib/format`,
`lib/backup-schedule` ve `package.json` sürümü **gerçek**.

**Sabitlenen 17 davranış (özet):**

1. Kasa kilitliyken künye “—/bilinmiyor”, geri dönüş/kuyruk/bütçe kartları kilitli yazar;
   yedek taraması **istenmez** (`vaultPreUpdateBackups` çağrılmaz), yedek alma düğmesi kapalı.
2. Açık kasa künyesi sunucudan; **sürüm `package.json`tan** (`versionValue`), gömülü “0.2.0”
   ekranda yok. Yedek listesi kendiliğinden taranır, **ilk kullanılabilir** yedek seçilir.
3. Yedek satırı: doğrulanmış sürüm rozeti (`v21`), durum cümlesi, tarih/boyut, ad uyuşmazlığı
   uyarısı; tarih yoksa “tarih bilinmiyor”. Kullanılamayan yedeğin **nedeni** yazılır, radyosu kapalı.
4. Geri dönüş kapısı: belirteç birebir yazılmadan düğme açılmaz, gerekçe düğmenin altında;
   seçilebilir yedek yokken gerekçe “önce bir yedek seçin” ve doğru belirteç yazılsa da istek gitmez.
5. Geri dönüş **seçilen dosya ve onayla** gider; kasa durumu + liste tazelenir, onay alanı temizlenir.
6. Yedek alma: klasör seçilmezse istek **yok**; sonuç künyesi (dosya sayısı, boyut, 16 karakter
   manifest hash'i) ve varsa “tek dosya” arşiv yolu yazılır.
7. Otomatik yedek: klasör/aralık/son yedek yerel kayıttan okunur; “kapat” yalnız klasör anahtarını,
   “sıfırla” yalnız son-yedek anahtarını siler (diğerine dokunmaz).
8. GC: tarama `dryRun=true` ile koşar, aday sayısı+boyutu yazılır; aday yokken “Temizle” kapalı;
   silme `dryRun=false` ile gider, silinen kayıt/boşalan boyut ve **eksik dosya uyarısı** yazılır.
9. Geri yükleme: hedef konum boş/boşlukken kapalı, hedef **kırpılarak** ve seçilen yedekle gider;
   iptal edilen seçim istek üretmez ve “seçilen yedek” satırı çizilmez.
10. Sonuç: doğrulanan dosya sayısı/boyut/süre yazılır; sayılmayan dosyalar **ilk 5 + “…”**
    (6. ad gizlenir ama sayı tamdır).
11. Parola: mevcut parola boş veya yeni parola 10 karakterden kısa ise düğme kapalı; eşleşmeyen
    parola **çekirdeğe gitmez** (`E_PASSWORD_MISMATCH` yerelde yazılır); başarı alanları temizler
    ve yeşil bildirim yazar; **düşen** değişim yazılanları korur ve hata kodunu gösterir.
12. Geri dönüş düşerse hata yazılır, başarı paneli kalmaz, kasa durumu **yeniden okunur**; kasa
    kilitliye düştüyse yedek listesi ve onay metni temizlenir.

**ÖLÇÜLEN KUSUR (A) — sonuç paneli yedek listesine bağlıydı (en ağırı):** “Geri dönüş
tamamlandı” paneli `preUpdate.length > 0` bloğunun **içinde** çiziliyordu. Geri dönüş sonrası
kod, kasa durumunu ve yedek listesini tazeliyor; çekirdek kullanılan yedeği listeden düşürünce
liste boşalıyor ve **işlem gerçekten olmuş olsa da kullanıcı hiçbir onay görmüyordu** (panel
DOM'dan kalkıyor, ekranda yalnız “güncelleme öncesi yedek yok” kalıyordu). Kırmızı:
`expected '' to contain 'Geri dönüş tamamlandı.'`. Düzeltme: panel listenin **dışına** alındı.

**ÖLÇÜLEN KUSUR (B) — düşen yedek alma önceki yeşil sonucu bırakıyordu:** `runBackup` başında
`setBackup(null)` yoktu → `E_DISK_FULL` kırmızı bildirimi ile birlikte **“Yedek hazır: <önceki
yol> · 12 dosya …”** satırı ekranda kalıyor, kullanıcı yeni yedeğin alındığını sanabiliyordu.
Kırmızı: `expected 'E_DISK_FULL — Disk dolu.\nYedek hazır…' not to contain 'Yedek hazır:'`.

**ÖLÇÜLEN KUSUR (C) — düşen GC önceki tarama/silme bildirimini bırakıyordu:** `runGc` başında
`setGc(null)` yoktu → silme düşünce kırmızı `E_IO` ile birlikte **“2 aday · 1,5 MiB”** satırı
“güncel sonuç” gibi duruyordu. Kırmızı: `expected 'E_IO — …\n2 aday · 1,5 MiB' not to contain '2 aday · 1,5 MiB'`.

**ÖLÇÜLEN KUSUR (D) — düşen geri yükleme önceki tamamlanma panelini bırakıyordu:** yeni hedef
seçilip `vaultRestore` düşünce **önceki** başarılı geri yüklemenin “Geri yükleme tamamlandı:
<eski yol>” paneli (doğrulanan dosya/boyut/süre ile) ekranda kalıyordu. Kırmızı:
`expected 'E_BACKUP_VERIFY — …' not to contain 'Geri yükleme tamamlandı:'`. Düzeltme: yeni hedef
seçilirken `restored`/`restoreInfo` temizlenir.

**ÖLÇÜLEN KUSUR (E) — başarılı parola değişimi sonrası bayat yeşil bildirim:** `changePassword`
içindeki `setPasswordChanged(false)` **eşleşme denetiminden sonra** çağrılıyordu; erken dönüş
yolunda çalışmıyordu → başarılı değişimden sonra eşleşmeyen yeni parola denemesinde kırmızı
`E_PASSWORD_MISMATCH` ile birlikte **“Parola değiştirildi. Kurtarma anahtarınız hâlâ geçerli.”**
satırı ekranda kalıyordu (kullanıcı parolanın iki kez değiştiğini sanabilir). Kırmızı:
`expected 'E_PASSWORD_MISMATCH — …' not to contain 'Parola değiştirildi…'`. Düzeltme: temizlik
denetimden **önce**.

**Düzeltme (`Settings.tsx` +36/−18):** sonuç paneli liste koşulunun dışına; `runBackup`/`runGc`
başında önceki sonuç silinir; `runRestore` yeni hedef seçildiğinde `restored`/`restoreInfo`
temizlenir; `changePassword` başında `setPasswordChanged(false)`.

**Kapı kanıtı (5 mutasyon; her biri kendi testini düşürdü; geri alma sha256
`b75eccb9d7a5cfd6ff2b4c5921a2d92e48e553d6f72a5f33df8601673477db61` birebir):**
(1) panel koşulu `rollbackDone && preUpdate.length > 0` → 1 failed; (2) `setBackup(null)` silindi →
1 failed; (3) `setGc(null)` silindi → 1 failed; (4) `setRestored(null)`/`setRestoreInfo(null)`
silindi → 1 failed; (5) `setPasswordChanged(false)` erken satırı silindi → 1 failed.

**Ölçüm:** `tsc --noEmit` temiz · `vitest` **641/641** (46 dosya; 624 → **+17**) ·
`pnpm build` temiz (**569,31 kB**, `index-Bu-cAWPd.js`, 88 modül; Vite 500 kB uyarısı sürüyor).

**CI (ölçüldü):** `3905d47` (2 dosya, +837/−18) → koşu **`41428118037` 7/7 YEŞİL**:
`arayüz` **46 dosya / 641 test** (yerel/CI **birebir**), aynı derleme özeti `index-Bu-cAWPd.js`
569,31 kB (gzip 153,40 kB), `rust (macos-15)` 4 dk 37 s, `rust (ubuntu-latest)` 9 dk 13 s,
`masaüstü kabuk` 38 s, `belge worker'ı` 32 s, `SBOM` 22 s, `sözleşmeler` 6 s.

**Dürüst sınırlar:** jsdom **tarayıcı değil** — CSS yerleşimi, gerçek Tauri penceresi,
`invoke`/IPC, dosya seçici diyaloğu ve **görsel QA yok**; `api` mock'lu olduğu için çekirdeğin
gerçek yolu (manifest doğrulama, `E_DB_ROLLBACK_REOPEN` sonrası kasa durumu, GC fiziksel silme,
parola yuvası yeniden sarma, Rust) bu testte **koşmaz**. Kapsam dışı: `localStorage` yazımının
`saveBackupSettings` ile gerçek zamanlamaya bağlanması, otomatik yedek zamanlayıcısının koşması,
`restoreInfo.unlistedBlobs` sırası, Windows.

**Açık kayıt (ölçülmedi, değiştirilmedi):** `runRollback` başarılı olup **liste tazelemesi
düşerse** yeşil sonuç paneli ile kırmızı hata birlikte görünür (geri dönüş gerçekten yapıldı;
liste bayat) — bilinçli olarak korundu: kullanıcı yeniden tarayabilir. `refreshPreUpdate`
düşerse önceki liste ekranda kalır (hata yazılır). Kasa kilitliyken GC “Tara” düğmesi açıktır;
istek çekirdekten hata döner ve hata kodu gösterilir (düğme kapatılmadı).

## Görevler ekranı davranış testi — `screens/Tasks.tsx` (2026-11-02)

Önceki turun sıradaki aday listesinin başındaydı: “`screens/Tasks.tsx` (299) davranış
testi”. Ekran, F08-T10'un (kullanıcı tarihi, **açık onay**, yerel hatırlatıcı kuyruğu) ve
görev yaşam döngüsünün kullanıcıya görünen yüzü ve bugüne dek **hiç render edilmemişti**;
`lib/reminders.test.ts` yalnız metin/saat yardımcılarını doğruluyordu.

**Ortam:** `@vitest-environment jsdom` + `@testing-library/react`. `lib/api` kısmen mock
(8 fonksiyon: `caseList`, `taskList`, `taskCreate`, `taskConfirmDate`, `taskComplete`,
`taskDelete`, `taskReminders`, `taskRemindersEnqueue`); `t()` ve `lib/reminders` **gerçek**.

**Sabitlenen 17 davranış:**

1. Dosya listesi (`caseList(false)`), ilk dosya seçimi; görevler `taskList(p1, false)` ve
   hatırlatıcılar **bugünün yerel günü** ile istenir (`localIsoDay()`).
2. Satır künyesi sunucudan: tarih, “onay bekliyor”/“onaylı” rozeti, “açık”/“tamamlandı”;
   tarihsiz görevde “tarih yok” yazılır ve onay rozeti **uydurulmaz**.
3. Düğme kapıları: “Tarihi onayla” yalnız **açık + tarihli + onaysız** görevde, “Bitti”
   yalnız açık görevde, “Sil” her görevde.
4. Dosya yokken dürüst boş durum; görev/hatırlatıcı isteği **gitmez**, kuyruk düğmesi kapalı.
5. Boş/boşluktan oluşan başlık çekirdeğe **gitmez** (`E_TITLE`).
6. Geçerli başlık **kırpılarak** tam sözleşmeyle gider (`userDueDate:null`,
   `dateTimezone:"Europe/Istanbul"`, `assigneeLabel:null`, `reminderPolicy:"none"`), form
   temizlenir ve liste tazelenir; **Enter** de ekler.
7. Hatırlatma seçimi tarih ister: tarih yokken kapalı, tarih seçilince açılır; seçilen
   politika ve tarih sözleşmeye taşınır.
8. “Tarihi onayla” çekirdeğe gider ve listeyi tazeler (tarih yazmak onay değildir).
9. “Bitti”/“Sil” çekirdeğe gider, liste tazelenir.
10. Hatırlatıcı kuyruğu sonucu **0 / N** için ayrı cümlelerle yazılır, liste tazelenir;
    önceki bildirim yenisinin yerine geçer.
11. Hatırlatıcı satırı sözlükten etiket + tarih + görev başlığını yazar; listede olmayan
    görev “görev” der, bilinmeyen politika “kapalı” sayılır (ham anahtar sızmaz).
12. **Ölçülen kusur (D):** başarılı işlem önceki kırmızı hatayı ekranda bırakmaz.
13. **Ölçülen kusur (E):** düşen kuyruk isteği önceki yeşil “N hatırlatıcı yazıldı” satırını
    bırakmaz.
14. **Ölçülen kusur (A, INV-05):** dosya değişince önceki dosyanın görevleri, hatırlatıcıları
    ve bildirimi kalkar; askıdaki istek sırasında eski veri görünmez.
15. **Ölçülen kusur (B):** düşen yükleme önceki listeyi göstermez — hem dosya değişiminde hem
    de **başarılı işlemden sonraki tazeleme** düştüğünde.
16. **Ölçülen kusur (C):** geç gelen **eski** dosya yanıtı yeni dosyanın listesini ezmez.
17. **Ölçülen kusur (F, G):** tarih silinince hatırlatma politikası “none”a döner ve tarihsiz
    göreve taşınmaz; dosya seçili değilken “Ekle” başlık değil **dosya** gerekçesi yazar.

**ÖLÇÜLEN KUSUR (A — dosya değişiminde bayat veri, INV-05):** `[caseId]` effect'i yalnız
`load(caseId, includeDone)` çağırıyordu → `rows`/`reminders`/`reminderNote` **temizlenmiyordu**.
Yeni dosyanın isteği askıdayken (ya da düşerken) **önceki dosyanın görevleri** yeni dosyanın
altında görünüyor; satırdaki “Bitti”/“Sil” düğmeleri **önceki dosyanın görev kimliğiyle**
çalışıyordu. Kırmızı: `expected <span …(1)> to be null` (eski görev başlığı).

**ÖLÇÜLEN KUSUR (B — düşen yükleme listeyi bırakıyordu):** `load` hatasında hiçbir alan
yazılmıyordu; effect de temizlemediği için **önceki dosyanın listesi** kırmızı hatayla birlikte
ekranda kalıyordu. Aynı sınıf **başarılı işlemden sonraki tazeleme** düştüğünde de vardı:
“Bitti” çekirdekte işlenmiş olmasına rağmen satır hâlâ “açık” listesinde duruyordu.

**ÖLÇÜLEN KUSUR (C — istek sırası korunmuyordu):** `load` yanıtları sıraya bağlı değildi;
kullanıcı hızla dosya değiştirip **eski** dosyanın yanıtı sonra gelince liste eskisiyle
eziliyordu (ekranda seçili dosya p2, listede p1'in görevleri). Kırmızı: `Unable to find an
element with the text: Ceza dosyası görevi.` (yeni dosyanın satırı kayboldu).

**ÖLÇÜLEN KUSUR (D — başarılı işlem bayat kırmızı bırakıyordu):** `add`/`confirmDate`/
`complete`/`remove`/`enqueueReminders` başında `setError(null)` yoktu → `E_TITLE` kırmızı
bildirimi **başarılı eklemeden sonra** da ekranda kalıyordu. Kırmızı: `expected <strong></strong>
to be null`.

**ÖLÇÜLEN KUSUR (E — düşen kuyruk isteği bayat yeşil bırakıyordu):** `enqueueReminders`
başında `setReminderNote("")` yoktu → başarılı “1 hatırlatıcı yerel bildirim kuyruğuna yazıldı.”
satırı, sonraki **düşen** isteğin kırmızı hatasıyla birlikte “güncel sonuç” gibi duruyordu.

**ÖLÇÜLEN KUSUR (F — tarihsiz göreve sessiz hatırlatma politikası):** tarih seçilip politika
atandıktan sonra tarih silinince `<select>` **kapalı kalıyor ama değeri korunuyordu**; “Ekle”
`userDueDate:null` ile birlikte `reminderPolicy:"day_before"` gönderiyordu. Çekirdek bu
kombinasyonu kabul ediyor (`tasks.rs` yalnız politikayı doğrular) ama hatırlatıcı sorgusu
`user_due_date IS NOT NULL` istediği için **hiçbir zaman kurulamaz** — kullanıcı hatırlatma
kurduğunu sanıyordu. Kırmızı: `expected 'day_before' to be 'none'`. Düzeltme: tarih
temizlenince politika “none”a döner (tek kaynak, arayüzde **görünen** değer).

**ÖLÇÜLEN KUSUR (G — yanlış gerekçe):** `if (!caseId || title.trim().length === 0)` tek dala
bağlıydı → dosya seçili değilken “Ekle” **“Görev başlığı zorunlu.”** (`E_TITLE`) yazıyordu;
eksik olan başlık değil dosyaydı. Düzeltme: ayrı `E_NO_CASE` + `tasks.caseRequired`
(“Önce bir dosya seçin.”) — sözlüğe eklendi.

**Düzeltme (`Tasks.tsx` +42/−3, `i18n.ts` +1):** effect dosya/süzgeç değişiminde `rows`,
`reminders`, `reminderNote`, `error`ı **istekten önce** temizler; `load` bir sıra numarası
(`useRef`) taşır ve **geç gelen** yanıtı yok sayar, hatasında listeyi boşaltır; `add`/
`confirmDate`/`complete`/`remove`/`enqueueReminders` başında hata (kuyrukta ayrıca bildirim)
silinir; tarih alanı boşaltılınca politika “none”; dosya yokken ayrı gerekçe. Kullanıcı
girdisi (başlık/tarih/politika) hata durumunda **korunur** — önceki turların kararıyla aynı.

**Kapı kanıtı (7 mutasyon; her biri kendi testini düşürdü; geri alma sha256
`b0818b5fac5113cd60a4a8f54619dcdf506eaa1c7b43c0d4c27b00051481b1cf` birebir):**
(1) effect temizliği silindi → 1 failed (`dosya değişince…`); (2) `load` hatasındaki
`setRows([])`/`setReminders([])` silindi → 1 failed (`başarılı işlemden sonra düşen tazeleme…`);
(3) `if (seq !== loadSeq.current) return;` silindi → 1 failed (`geç gelen eski dosya…`);
(4) `add`teki `setError(null)` silindi → 1 failed (`başarılı işlem önceki kırmızı hatayı…`);
(5) `enqueueReminders`taki `setReminderNote("")` silindi → 1 failed (`düşen kuyruk isteği…`);
(6) tarih alanındaki `setPolicy("none")` silindi → 1 failed (`tarih silinince…`);
(7) `E_NO_CASE` dalı eski tek koşula geri alındı → 1 failed (`dosya seçili değilken…`).

**İlk ham koşu (düzeltme öncesi): 8 failed | 8 passed.** Beşi gerçek kusurdu (A, C, D, F, G);
üçü testin kendi sorgu hatasıydı (bildirim metni `<strong>` ile aynı `<div>` içinde **metin
düğümü** olduğu için `getByText` bulamıyordu → `role="alert"` + `textContent` ile ölçüldü).
Sorgular düzeltildikten sonra B ve E'nin kırmızısı **kapı mutasyonlarıyla** (2 ve 5) kanıtlandı.

**Ölçüm:** `tsc --noEmit` temiz · `vitest` **658/658** (47 dosya; 641 → **+17**) ·
`pnpm build` temiz (**569,69 kB**, `index-Dzfk3wVy.js`, gzip 153,51 kB, 88 modül;
Vite 500 kB uyarısı sürüyor).

**CI (ölçüldü):** `106a95b` (3 dosya, +553/−3) → koşu **`41439211687` 7/7 YEŞİL**:
`arayüz` **47 dosya / 658 test** (yerel/CI **birebir**), aynı derleme özeti
`index-Dzfk3wVy.js` 569,69 kB (gzip 153,51 kB), `rust (macos-15)` 4 dk 27 s,
`rust (ubuntu-latest)` 8 dk 45 s, `masaüstü kabuk` 34 s, `belge worker'ı` 32 s,
`SBOM` 22 s, `sözleşmeler` 7 s.

**Dürüst sınırlar:** jsdom **tarayıcı değil** — CSS yerleşimi, gerçek Tauri penceresi,
`invoke`/IPC ve **görsel QA yok**; `api` mock'lu olduğu için çekirdeğin gerçek yolu (SQL,
`task_reminders` sorgusu, yerel bildirim kuyruğu, Rust) bu testte **koşmaz**. Kapsam dışı:
otomatik yedek/hatırlatıcı **zamanlayıcısı**, gerçek işletim sistemi bildirimi, klavye
gezinmesi, Windows.

**Açık kayıt (ölçülmedi, değiştirilmedi):** `complete`/`remove` `busy` kilidi kullanmaz
(çift tıklama ikinci isteği gönderir; ikincisi çekirdekten `E_NOT_FOUND` alır); `add`
başarılı olup **tazeleme düşerse** form temizlenmiş olur, liste boşalır ve hata yazılır
(görev gerçekten oluştu). `Cases.tsx` bayat-hata deseni ve `Precedents` alıntı metni
temizliği hâlâ açık.

## Kontrol listesi ekranı davranış testi — `screens/Checklists.test.tsx` (2026-11-02)

Önceki turun sıradaki aday listesinin başındaydı: “`screens/Checklists.tsx` (517) davranış
testi”. Ekran, F04/F07 kararlarının (lisanslı şablonun sürüm/kaynak künyesiyle dosyaya
kopyalanması, madde durumu, belge bağı, “incelenen kapsam” gerekçesi) kullanıcıya görünen yüzü
ve bugüne dek **hiç render edilmemişti**; `lib/checklist.test.ts` (13 test) yalnız kural/özet
metinlerini doğruluyordu.

**Ortam:** `@vitest-environment jsdom` + `@testing-library/react`. `lib/api` kısmen mock
(6 fonksiyon: `caseList`, `documentList`, `checklistTemplates`, `checklistItems`,
`checklistCopy`, `checklistItemState`); `t()` ve `lib/checklist` **gerçek**. Tauri gerekmez.

**Sabitlenen 15 davranış:**

1. Dosya listesi (`caseList(false)`), belgeler, şablon kataloğu ve maddeler sunucudan yüklenir;
   ilk dosya seçilir.
2. Özet ve rozet sayıları **sunucu listesinden** hesaplanır; katalog künyesi (alan, lisans,
   sürüm, gözden geçirme tarihi, 12 karakterlik içerik hash'i, kaynak URL) birebir yazılır.
3. Eksik alan **uydurulmaz**: `practiceArea`/`licenseId` yoksa “alan/lisans belirtilmemiş”,
   `sourceUrl` yoksa kaynak etiketi hiç çizilmez; kopya rozeti ve “Kopyayı doğrula” etiketi
   `copiedItemCount`tan gelir.
4. Madde künyesi (sıra numarası + kategori, şablon sürümü/lisansı/hash'i) sunucudan; şablon
   künyesi olmayan maddede “şablon künyesi yok (kopya metni korunuyor)” yazar.
5. Sözlükte olmayan durum **uydurulmaz**: “Açık” gösterilir, ham anahtar ekrana sızmaz, durum
   seçimi yalnız dört bilinen değeri sunar.
6. “Bulundu” kuralı belge seçmeden “Kaydet”i kapatır; kural metni düğme `title`ında da taşınır,
   seçim kapıyı açar; belge listesi yalnız “Bulundu” maddesinde çizilir.
7. Durum “Bulundu”dan çıkınca belge bağları **temizlenir**; “İncelenen kapsamda bulunamadı” ve
   “Uygulanamaz” gerekçe ister, etiket/yer tutucu duruma göre değişir.
8. Kaydetme, kaydın **okunduğu `rowVersion`ı** taşır ve tam sözleşmeyle gider
   (`checklistItemState(id, state, links, note, rowVersion)`), listeyi tazeler ve bildirimi
   madde metniyle yazar; tazelenen rozet sunucunun yeni durumunu gösterir.
9. Şablon kopyalama (`checklistCopy(caseId, templateId)`) sürerken düğmeler kilitlenir;
   `created:true` bildirimi başlık/sürüm/öğe sayısı/lisans taşır ve katalog tazelenir.
10. `created:false` “yinelenen öğe eklenmedi” der; liste yine tazelenir.
11. Listede görünmeyen belge bağı **adıyla** dürüstçe gösterilir; “kaldır” bağı düşürür ve kural
    yeniden devreye girer; kalan belgeyle kaydetme o belgeyle gider.
12. Dosya yokken dürüst boş durum yazar, yükleme isteği **atılmaz** (`documentList` çağrılmaz).
13. Çakışmada (`E_ROW_VERSION`) “Güncel kaydı yükle” çıkar, tazeleme sunucunun yeni kaydını
    gösterir **ve hatayı siler**.
14. Başarısız kayıt/kopyalama, önceki **yeşil** “güncellendi/kopyalandı” bildirimini ekranda
    bırakmaz.
15. Dosya değişince önceki dosyanın maddeleri, kataloğu, belgeleri ve bildirimi **kalkar**; geri
    dönüşte kendiliğinden geri gelmez; düşen yükleme de önceki veriyi bırakmaz (INV-05).

**Ölçülen dört kusur (düzeltildi, `Checklists.tsx` +18/−1):**

1. **INV-05 (en ağırı):** `[caseId]` effect'i yalnız `load(caseId)` çağırıyordu →
   `documents`/`templates`/`items`/`drafts`/`notice`/`conflictItem` temizlenmiyordu. Yeni dosyanın
   isteği askıdayken **önceki dosyanın maddeleri** yeni dosyanın altında görünüyor, “Kaydet” o
   dosyanın maddesini yeni dosya seçiliyken yazabiliyor, özet/rozetler eski listeyi sayıyordu;
   “kopyalandı” bildirimi de dosya değişince ekranda kalıyordu. Kırmızı:
   `expected <div style="margin-top: 2px;"></div> to be null` + eski bildirim ekranda.
2. **Düşen yükleme:** `Promise.all` düşünce `load` hiçbir alanı yazmıyor, effect de temizlemediği
   için önceki dosyanın maddeleri/kataloğu kırmızı `E_DOC` ile birlikte ekranda kalıyordu.
3. **Bayat hata:** `load` `setError(null)` yapmıyordu → çakışma sonrası “Güncel kaydı yükle”
   başarılı olsa da kırmızı `E_ROW_VERSION` ekranda kalıyordu (düğme de yalnız hataya bağlı
   çizildiği için yanıltıcıydı).
4. **Bayat başarı bildirimi:** `save`/`copyTemplate` başında `setNotice("")` yoktu → başarısız
   kayıt/kopyalama sonrası **yeşil** “«…» güncellendi.” / “… kopyalandı” satırı kırmızı hatanın
   yanında duruyordu.

**Düzeltme:** `[caseId]` effect'i altı durumu **istekten önce** temizler; `load` başında
`setError(null)`; `save` ve `copyTemplate` başında `setNotice("")`. Kullanıcı girdisi (madde
taslakları) yalnız dosya değişiminde sıfırlanır.

**Kapı kanıtı (5 mutasyon; her biri kendi testini düşürdü; geri alma sha256
`b5f6b083079de717ac6178c8e56152bf345182aa719295467f14019a08f59fc5` birebir):** `load`daki
`setError(null)` → 1 failed (çakışma); effect temizlik bloğu → 2 failed (INV-05 + düşen yükleme);
effectteki `setNotice("")` → 1 failed; `save`deki `setNotice("")` → 1 failed; `copyTemplate`teki
`setNotice("")` → 1 failed. İlk ham koşu **7 failed | 7 passed**ti: **4'ü gerçek kusurdu**, 3'ü
testin kendi sorgu hatasıydı (rozet ile `<select>` `<option>` aynı metni taşıyor → “Found multiple
elements”; bilinmeyen durumda “Kaydet kapalı” beklentisi yanlıştı — taslak “açık” olduğu için
kirli sayılıyor).

**Ölçüm:** `tsc --noEmit` temiz · `vitest` **624/624** (45 dosya; 609 → +15) · `vite build` temiz
(**569,28 kB**, `index-da5BOp93.js`, 88 modül). Yerel/CI **birebir** (aşağıdaki koşu).

**CI — ilk koşu kırmızı, sebep bu turun kodu değildi:** `703bd82` → koşu **`41415448789`**: 6 iş
yeşil, `arayüz` **1 failed** — bir önceki turun testi `Timeline.test.tsx:285` (`E_TITLE`). Kök
neden **hazır olma yarışı**: “Henüz tarihli olay yok” boş durumu **yükleme öncesinde de** çizildiği
için `findByText` dosya yüklenmeden dönüyor; hemen tıklanan “Olay ekle”nin `E_TITLE` hatası,
dosya yüklenince çalışan `[caseId]` temizliğiyle siliniyordu. Yerelde **deterministik üretildi**:
`caseList` 50 ms geciktirilince bariyersiz test **1 failed | 14 passed**, aynı gecikmeyle bariyer
(`eventList("p1")` çağrısını bekler) **15/15 passed**. Düzeltme `eb6ebfd` (yalnız test dosyası,
+14): üç testte `caseLoaded()` bariyeri. `703bd82`'nin kod kapsamı (TS) bu hatadan **bağımsız**;
koşu yine de kırmızı sayılır ve öyle kaydedilir.

**CI — düzeltme sonrası:** `eb6ebfd` → koşu **`41417020026` 7/7 YEŞİL**: `arayüz` **45 dosya /
624 test** (50 s; yerel/CI **birebir**), aynı derleme özeti `index-da5BOp93.js` 569,28 kB
(gzip 153,39 kB), `rust (macos-15)` 5 dk 11 s, `rust (ubuntu-latest)` 6 dk 27 s,
`masaüstü kabuk` 36 s, `belge worker'ı` 63 s, `SBOM` 21 s, `sözleşmeler` 5 s.

**Dürüst sınırlar:**

- jsdom **tarayıcı değil** — CSS yerleşimi, gerçek Tauri penceresi, `invoke`/IPC ve **görsel QA
  yok**; `api` mock'lu olduğu için çekirdeğin gerçek yolu (SQL, `row_version` denetimi,
  `checklist_copy` şablon sürümü, Rust) bu testte **koşmaz**.
- Kapsam dışı: gerçek şablon içe aktarma/paketleme (katalog sunucudan geldiği varsayılır), çoklu
  maddenin eşzamanlı düzenlenmesi, klavye gezinmesi, Windows.
- **Açık kayıt (ölçülmedi, değiştirilmedi):** kayıt başarılı olup **tazeleme düşerse** yeşil
  “güncellendi” bildirimi yine yazılır (kayıt gerçekten yapıldı; liste bayat); `copyTemplate` aynı
  desende; `conflictItem` yalnız başarılı `load`da temizlenir (düşen yeniden yüklemede “Güncel
  kaydı yükle” düğmesi görünür kalır — yeniden deneme için yararlı).

## Kronoloji ekranı davranış testi — `screens/Timeline.test.tsx` (2026-11-02)

Önceki turun sıradaki aday listesinin başındaydı: “**`screens/Timeline.tsx` (504 satır)** ve
`Checklists.tsx` (517) davranış testi yok.” Kronoloji, F05 kararlarının (olay/delil tarihleri,
tarihli–tarihsiz ayrımı, onay, kaynak bağlama, satır sürümüyle düzenleme) kullanıcıya görünen
yüzü ve bugüne dek **hiç render edilmemişti**; `i18n-bindings` testleri yalnız metin parçalarını
doğruluyordu.

**Ortam:** `@vitest-environment jsdom` + `@testing-library/react`. `lib/api` kısmen mock
(10 fonksiyon: `caseList`, `eventList/Create/Update/Confirm/Delete`,
`eventSources/LinkSource/UnlinkSource`, `anchorList`); `t()` **gerçek**. Tauri gerekmez.

**Sabitlenen 15 davranış:**

1. Dosya listesi sunucudan (`caseList(false)`), ilk dosya seçilir, olaylar o dosyadan istenir.
2. Olaylar **tarihli/tarihsiz** iki bölüme ayrılır; bölüm sayıları sunucu listesinden hesaplanır,
   künye satırı tür/kesinlik ve **ham tarih** notuyla birlikte yazılır.
3. Sözlükte karşılığı olmayan tarih türü/kesinliği **uydurulmaz**, sunucunun ham anahtarı görünür;
   tarihsiz olay yoksa ikinci bölüm hiç çizilmez; tarihli olay yoksa dürüst boş durum yazılır.
4. Boş başlıkla olay **gönderilmez** (`E_TITLE`); geçerli kayıt kırpılarak **tam sözleşmeyle**
   gider (`assertionKind:"user"`), taslak temizlenir ve liste tazelenir.
5. "Kesinlik bilinmiyor" seçilince tarih alanı kapanır; gönderimde `dateValue` ve `dateRaw` null.
6. "Onayla" yalnız **taslak** olayda çıkar; onay çekirdeğe gider ve liste tazelenir.
7. "Sil" çekirdeğe gider ve liste tazelenir.
8. Düzenleme, kaydın **okunduğu `rowVersion`ı** taşır (ipucu "Kayıt sürümü 3"); kaydetme
   `eventUpdate(id, 3, …)` ile gider ve panel kapanır.
9. Düzenlemede boş başlık gönderilmez; panel açık kalır.
10. Çakışan düzenleme kaydı **ezmez**: tek `eventUpdate`, panel kapanır, sunucunun taze kaydı
    görünür ve `E_CONFLICT` yazılır.
11. Kaynak paneli: çapa yokken dürüst boş durum, "Anchor yok" seçeneği ve **kapalı** "Bağla";
    çapa varsa ilk çapa seçilir, uzun alıntı 60 karakterde kırpılır, ilişki taşınır, bağlama
    sonrası liste tazelenir, "Kaldır" çekirdeğe gider.
12. Dosya değişince önceki dosyanın olayları ve açık panelleri kalkar; geri dönüldüğünde panel
    kendiliğinden açılmaz.

**Ölçülen dört kusur (hepsi kırmızı ölçümle, düzeltme sonrası yeşil):**

- **Kusur #1 (INV-05, en ağırı):** `[caseId]` effect'i yalnız `load(caseId)` çağırıyordu →
  `events`/`editing`/`linkFor`/`anchors`/`links`/`linkAnchor` **temizlenmiyordu**. Yeni dosyanın
  isteği askıdayken **önceki dosyanın olayları** yeni dosyanın altında görünüyordu; geri
  dönüldüğünde açık kaynak paneli **kendiliğinden** yeniden açılıyor ve elde kalan çapa ile
  "Bağla" **önceki dosyanın olayını önceki dosyanın çapasına** yazabiliyordu (çapraz dosya
  bağı). Kırmızı: `expected <button class="btn ghost"></button> to be null` (geri dönüşte
  "Kaynakları kapat") + askıda istek sırasında eski olay başlığı ekranda.
- **Kusur #2 (bayat kaynak):** `openLink` yalnız `linkFor`u değiştiriyordu; `anchors`/`links`/
  `linkAnchor` duruyordu → düşen (veya askıdaki) kaynak isteğinde yeni olayın panelinde
  **önceki olayın bağlantısı** görünüyor, "Bağla" **önceki olayın çapasıyla açık** kalıyordu.
  Kırmızı: `expected <li class="muted small">…</li> to be null`.
- **Kusur #3 (bayat hata):** başarılı `add`/`confirm`/`remove`/kaynak işlemleri `setError(null)`
  yapmıyordu → `E_TITLE` kırmızı bildirimi **başarılı kayıttan sonra** ekranda kalıyordu
  (çelişkili ekran). Kırmızı: `expected <strong></strong> to be null`.
- **Kusur #4 (metin):** bağlantı rozeti `{link.relation}` yazıyordu → kullanıcı **"contradicts"**
  görüyordu; oysa aynı ekranın seçiminde sözlükten **"çelişir"** var. Kırmızı:
  `expected 'contradictsanchor-1…Kaldır' to contain 'çelişir'`.

**Düzeltme (`Timeline.tsx` +53/−8):** `[caseId]` effect'i `events`/`editing`/`linkFor`/`anchors`/
`links`/`linkAnchor`/`error`ı **istekten önce** temizler; `openLink` kapalıyken isteği hiç
yapmaz, açarken dört durumu temizler; `add`/`saveEdit`/`confirm`/`remove`/`attach`/`detach`
başında `setError(null)`; düzenleme "Vazgeç"i de hatayı siler; `RELATION_LABEL` haritası rozet ve
seçim için **tek kaynak** (bilinmeyen ilişki ham yazılır). Kullanıcı girdisi (olay taslağı)
silinmez — önceki turların kararıyla aynı.

**Kapı kanıtı (4 mutasyon; her biri `1 failed | 14 skipped`; geri alma sha256
`e506f7f3adbee67af14cbc8ff15752f8089a74ee020a21d080850a4bb969c7cc` birebir):** dosya değişimi
temizliği, `openLink` temizliği, `add`teki `setError(null)`, rozetteki `RELATION_LABEL` — her
biri **kendi** testini düşürdü.

**Doğrulama:** `tsc --noEmit` temiz · `vitest` **609/609** (44 dosya; 594 → **+15**) ·
`vite build` temiz (**569,21 kB**, `index-CPCOSByz.js`, 88 modül; Vite 500 kB uyarısı sürüyor).

**CI (ölçüldü):** `7d3ad03` → koşu **`41407111388` 7/7 YEŞİL**: `arayüz` **44 dosya / 609 test**
(yerel/CI **birebir**), aynı derleme özeti `index-CPCOSByz.js` 569,21 kB (gzip 153,36 kB) ·
`rust (macos-15)` 4 dk 00 s · `rust (ubuntu-latest)` 5 dk 29 s · `masaüstü kabuk` 27 s ·
`belge worker'ı` 44 s · `SBOM` 18 s · `sözleşmeler` 8 s.

**Dürüst sınırlar:** jsdom **tarayıcı değil** — CSS, gerçek Tauri penceresi, `invoke`/IPC ve
**görsel QA yok**; `api` mock'lu olduğu için çekirdeğin gerçek yolu (SQL, olay sıralaması,
`row_version` denetimi, tarih ayrıştırma/`sortable_date`, Rust tarafı) bu testte **koşmaz**.
Kapsam dışı: gerçek çakışma yarışı, kaynak seçicide arama, klavye gezinmesi, Windows. Açık kayıt:
kesinlik "bilinmiyor"a çevrilince tarih alanı kapanıyor ama daha önce yazılmış tarih `dateRaw`
olarak gönderilmeye devam ediyor (çekirdek kabul ediyor; künyede "ham: …" görünür) — kod
incelemesiyle görüldü, davranış değiştirilmedi.

## AI ekranı davranış testi — `screens/Ai.test.tsx` (2026-11-01)

Önceki turun dürüst sınırı “**`screens/Ai.tsx` (604 satır) davranış testi yok**”tu. Ekran
F11 (aday üretimi: aktarım onayı, çalıştırma, aday doğrulama, incelemeye gönderim)
kararlarının kullanıcıya görünen yüzü ve bugüne dek **hiç render edilmemişti**;
`lib/candidate` ve `lib/transferScope` testleri yalnız metin parçalarını doğruluyordu.

**Ortam:** `@vitest-environment jsdom` + `@testing-library/react`. `lib/api` kısmen mock
(12 fonksiyon); `t()`, `lib/candidate`, `lib/transferScope` **gerçek**. Tauri gerekmez.

**Sabitlenen 20 davranış:**

1. Dosya listesi sunucudan (`caseList(false)`), ilk dosya seçilir, özet o dosyadan istenir;
   sağlayıcı satırı `adapterId (providerType)`.
2. Yalnız `off` sağlayıcı varken hiçbir içerik gönderilemez (`E_AI_OFF`, iki düğme kapalı).
3. Özet gelmeden kapsam **uydurulmaz** (“bilinmiyor”); sağlayıcı bilinmiyorken “AI kapalı”
   uyarısı da yazılmaz.
4. Aktarım onayı **somut belge kümesine** bağlanır: önizleme ve onay kaydı aynı kimlik
   listesiyle gider, amaç seçimi taşınır (`purpose`).
5. Onay yokken “Çalıştır” kapalı; çalıştırma **onay kimliğiyle** koşar (`aiRunExecute`,
   `summarize`), belge listesi yeniden verilmez, özet tazelenir.
6. Önizleme: kapsam dışı belgeler sayılır, boş örnek yerine dürüst cümle yazılır.
7. Onay iptali çekirdeğe gider, onay satırı kalkar ve “Çalıştır” yeniden kapanır.
8. Çalıştırma seçimi adayları **o** çalıştırmadan ister; düğme “Seçili”ye döner.
9. Doğrulama kapıları: çalıştırma seçilmeden ve JSON bozukken iki düğme de kapalı.
10. “Doğrula” **kaydetmez**; “Doğrula ve kaydet” kaydeder, adayları tazeler ve bildirimi
    **hesaplanan** duruma göre yazar (geçerli/kısmi/geçersiz).
11. Aday türü değişimi raporu ve taslağı tazeler.
12. Rapor: alıntı tablosu (konum/tekrar/metin), model sayfa uyuşmazlığı notu, sorunlar
    (alan · kod — ayrıntı), notlar ve doğrulamanın sınırları.
13. Aday tablosu: şema/doğrulama/alıntı rozetleri, “denetlenmemiş”, alıntı/sorun açılırları,
    **engel gerekçesi** düğmeyi kapatır.
14. Yeniden doğrulama satırı **yerinde** tazeler (satır sayısı değişmez).
15. İncelemeye gönderim dosya kimliğiyle gider ve bildirim yazar.

**Ölçülen dört kusur (hepsi kırmızı ölçümle, düzeltme sonrası yeşil):**

- **Kusur #1 (INV-05, en ağırı):** `[caseId]` effect'i yalnız `overview`ı tazeliyordu →
  dosya değişince **önceki dosyanın aktarım onayı, önizlemesi, adayları, seçili çalıştırması
  ve doğrulama raporu** ekranda kalıyordu. Sonuç yalnız görsel değil: “Çalıştır” **A
  dosyasının onay kimliğiyle B dosyasında** çalıştırma başlatabiliyor
  (`aiRunExecute(B, provider, consent_A)`), “İncelemeye gönder” **A dosyasının adayını B
  dosyasının kuyruğuna** yazabiliyordu. Kırmızı: `expected <h3></h3> to be null` (önizleme
  kartı) + “Çalıştır” açık kalıyordu.
- **Kusur #2:** `selectRun` aday listesini temizlemiyordu → düşen seçimde **önceki
  çalıştırmanın adayları** yeni çalıştırmanın adayı gibi okunuyordu (satır eylemleri o
  adaylara gidiyordu).
- **Kusur #3:** `validateDraft` raporu temizlemiyordu → düşen doğrulamadan sonra **önceki
  yeşil rapor** (“geçerli” rozeti, “2 alıntıdan 1 birebir”) kırmızı hatayla birlikte ekranda
  kalıyordu. Kırmızı: `expected <span class="badge plain"></span> to be null`.
- **Kusur #4 (sessiz yutma):** “Gönderilecek içeriği göster” isteği düşünce `catch {}` boştu →
  kullanıcı düğmeye basıyor, **hiçbir şey olmuyordu** (ne önizleme ne hata). Aynı ekrandaki
  onay yolu hatayı gösterirken bu yol göstermiyordu.

**Düzeltme (`Ai.tsx` +20/−1):** `[caseId]` effect'i `overview`/`consent`/`preview`/
`candidates`/`runId`/`report`/`notice`/`error`ı **istekten önce** temizler; `selectRun`
`setCandidates([])`; `validateDraft` `setReport(null)`; önizleme `catch`i hatayı yazar.
Kullanıcı girdisi (**taslak JSON**, aday türü, amaç) silinmez — yeni dosyada açıkça
çalıştırılır (Review turundaki kararla aynı).

**Kapı kanıtı (5 mutasyon; her biri `1 failed | 19 skipped`; geri alma sha256
`b285a54abdba…` birebir):** `setConsent(null)`, `setOverview(null)`, `selectRun`daki
`setCandidates([])`, `validateDraft`taki `setReport(null)`, sessiz `catch` — her biri
**kendi** testini düşürdü.

**Doğrulama:** `tsc --noEmit` temiz · `vitest` **594/594** (43 dosya; 574 → **+20**) ·
`vite build` temiz (**569,11 kB**, `index-DjlOCbaz.js`, 88 modül; Vite 500 kB uyarısı sürüyor).

**CI (ölçüldü):** `edd171c` → koşu **`41344436231` 7/7 YEŞİL**: `arayüz` **43 dosya / 594 test**
(yerel/CI **birebir**), aynı derleme özeti `index-DjlOCbaz.js` 569,11 kB (gzip 153,29 kB) ·
`rust (macos-15)` 3 dk 30 s · `rust (ubuntu-latest)` 5 dk 56 s · `masaüstü kabuk` 27 s ·
`belge worker'ı` 42 s · `SBOM` 21 s · `sözleşmeler` 11 s.

**Dürüst sınırlar:** jsdom **tarayıcı değil** — CSS, gerçek Tauri penceresi, `invoke`/IPC ve
**görsel QA yok**; `api` mock'lu olduğu için çekirdeğin gerçek yolu (onay kaydı, sağlayıcı
HTTP çağrısı, SHA-256 manifest, Rust tarafı) bu testte **koşmaz**. Kapsam dışı: aktarım
onayının süre dolumu, gerçek `ai_run_execute` süresi/iptali, aday yükünün gerçek şema
doğrulaması (çekirdekte), klavye gezinmesi, Windows.

## Sağlayıcılar ekranı davranış testi — `screens/Providers.test.tsx` (2026-11-01)

Önceki turun dürüst sınırı “**`screens/Providers.tsx` (1340 satır) davranış testi yok**”tu.
Ekran F10 (izinli argümanlarla CLI yürütme) ve F06/F09 (sağlayıcı profili, yoklama,
yetenek kapısı, saldırı sınaması) kararlarının kullanıcıya görünen yüzü ve bugüne dek
**hiç render edilmemişti**; `providers`/`arch`/`attack`/`package` lib testleri yalnız metin
parçalarını doğruluyordu.

**Ortam:** `@vitest-environment jsdom` + `@testing-library/react`. `lib/api` kısmen mock
(12 fonksiyon: liste, yoklama, iptal, profil kaydı, matris, saldırı, mimari, paket, kalıntı
tarama/ölçüm/temizlik, süpürme); `t()` ve dört yardımcı lib **gerçek** çalışır — yani test
sözlükten gelen gerçek etiketlerle sorgular. Tauri gerekmez (ekran doğrudan render edilir).

**Sabitlenen 17 davranış (hepsi ürün kararı):**

1. API profili iki alan dolmadan **kaydedilmez**; kaydetme tam sözleşmeyle gider; hata
   sessiz yutulmaz.
2. Sağlayıcı satırları **sunucudan** yazılır; eksik sürüm/yol/mimari/argüman **uydurulmaz**
   (“bilinmiyor”, “PATH'te değil”).
3. Yoklama kapısı: kurulu olmayan ve toplu çağrısı yasak satırda “Yokla” **kapalı**, nedeni
   yazılı.
4. Yoklama çalışırken **yalnız o satır** kilitlenir; “Vazgeç” çekirdeğe gider ve sonucu
   (signalled / nothing) yazar.
5. Yoklama sonucu **kapsam kanıtıyla** yazılır: komut, ortam anahtarları, izin kipi, `HOME`
   politikası, stdin boyutu, kum havuzu dosyaları, çıktı akışları; çıktı yoksa açıkça söylenir.
6. **Ölçülen kusur:** başarısız yoklama, önceki **başarılı** yoklamanın sonucunu ekranda
   bırakıyordu (aynı satırda yeşil sonuç + kırmızı hata).
7. **Ölçülen kusur:** “Yenile” hatası başarılı tazelemeden sonra silinmiyordu (sayfa kalıcı
   kırmızı bildirimle kalıyordu).
8. Yetenek matrisi çekirdekten gelir: sürüm/yardım komutu, satır durumları, kapı ve en kötü
   bağ, sınırlar listesi; koşu sırasında diğer CLI koşuları kilitlidir.
9. **Ölçülen kusur:** matris koşusu düşerse önceki matris raporu ekranda kalıyordu.
10. **Ölçülen kusur (aynı sınıf):** sınama, mimari ve paket koşuları düşünce de önceki rapor
    ekranda kalıyordu.
11. Paket raporu: doğrulama sayaçları, sorunlar/fazlalıklar, roller, tesseract ve sınırlar;
    `found=false` hata değil, geliştirme kipi olarak yazılır.
12. Saldırı sınaması: fixture kanıtı, ürün yapılandırması, isabet/atlandı rozetleri, vektör
    hükümleri ve kapatma bayrakları.
13. Mimari raporu: biçim, mimari karşılaştırması, yorumlayıcı, neden ve başlık baytları
    (0 ise “bilinmiyor”).
14. Kalıntı taraması: kök, toplam, kalıcılık ve **satır başına** yol/durum/yaş/not.
15. Kalıntı ölçümü **açık onay** ister; temizlik yalnız ölçümde oluşan dosyaları hedefler ve
    sonrası yeniden taranır.
16. Eski kum havuzu süpürmesi özetlenir; atlananlar gizlenmez.
17. **Ölçülen kusur:** adaptör değişince kalıntı panelinin önceki hata bildirimi ekranda
    kalıyordu; ayrıca düşen **ölçüm** eski temizlik hedeflerini, düşen **süpürme** eski özeti
    bırakıyordu.

**Ölçülen kusur #1 (bayat yeşil sonuç):** `runProbe` yalnız hata kaydını siliyordu; önceki
`results[adapterId]` duruyordu → başarısız ikinci yoklamadan sonra kartta **hem** yeşil
“başarılı” rozeti/komut satırı **hem** kırmızı `E_CLI_PROBE` görünüyordu. Kırmızı ölçüm:
`expected <dd …> to be null`.

**Ölçülen kusur #2 (kalıcı hata):** `refresh` hatayı yalnız `catch`te yazıyor, başarılı
tazelemede temizlemiyordu → liste düzeldikten sonra sayfa kalıcı kırmızı bildirimle kalıyordu.
Kırmızı ölçüm: `expected <div class="notice danger">…</div> to be null`.

**Ölçülen kusur #3 (bayat rapor sınıfı):** `runMatrix`, `runAttack`, `runArch`,
`runPackage` hata kaydını yazıp **önceki raporu** bırakıyordu → düşen koşudan sonra ekranda
“güncel” gibi okunan eski rapor + kırmızı hata birlikte duruyordu (matris, sınama, mimari,
paket). Kırmızı ölçüm: `expected <h3>Claude Code (matris)</h3> to be null`.

**Ölçülen kusur #4 (kalıntı paneli):** adaptör `select`i `scan`/`measure`/`cleanup`/
`confirmHome` alanlarını temizliyor ama **`failure`ı** temizlemiyordu → önceki adaptörün
`E_CLI_RESIDUE` hatası yeni seçimin hatası gibi okunuyordu. Aynı sınıf `runMeasure` (eski
temizlik hedefleri) ve `runSweep` (eski süpürme özeti) içinde de vardı. Kırmızı ölçüm:
`expected <strong>E_CLI_RESIDUE</strong> to be null`.

**Ölçülen kusur #5 (metin):** bayrak listesi boş olan “eksik yetenek” satırı için uyarı
`probe.warnFlagMissing` ile kuruluyordu → cümle “**… yardım metninde  yok.**” (çift boşluk)
oluyor ve **hangi bayrağın** eksik olduğunu yazmıyordu. Düzeltme: bayraksız satır için ayrı,
tam cümle (`probe.warnCapabilityMissing` = “{label}: kurulu sürümün yardım metninde
bildirilmedi.”).

**Düzeltme:** `Providers.tsx` **+26 satır** (yoklama başında o satırın sonucu+hatası silinir;
`refresh` başında `setError(null)`; dört rapor koşusunda rapor istekten **önce** temizlenir;
kalıntı panelinde `setMeasure`/`setSweep`/adaptör değişiminde `setFailure`); `lib/providers.ts`
**+8/−1** (bayraksız uyarı dalı); `lib/i18n.ts` **+1 anahtar**.

**Kapı kanıtı (8 mutasyon; her biri `1 failed | 16 skipped`, geri alma sha256 birebir):**

| Mutasyon | Düşen test |
|---|---|
| `refresh`ten `setError(null)` silindi | “yenileme hatası başarılı yenilemeden sonra silinir” |
| `runProbe`tan `setResults` temizliği silindi | “başarısız yoklama önceki başarılı sonucu ekranda bırakmaz” |
| `runMatrix`ten `setMatrix(null)` silindi | “matris koşusu başarısız olursa önceki matris ekranda kalmaz” |
| `runAttack`tan `setAttack(null)` silindi | “sınama, mimari ve paket koşusu düşerse önceki rapor ekranda kalmaz” |
| kalıntı `onChange`inden `setFailure(null)` silindi | “adaptör değişince kalıntı panelinin önceki hatası ekranda kalmaz” |
| `runMeasure`dan `setMeasure(null)` silindi | aynı test (temizlik düğmesi bayat hedefle açık kalır) |
| `runSweep`ten `setSweep(null)` silindi | aynı test (eski süpürme özeti kalır) |
| `capabilityWarnings` bayraksız dalı eski tek satıra çevrildi | “eksik yetenek uyarısı bayraksız satırda tam cümle kurar” (`lib/providers.test.ts`) |

**Ölçüm:** `tsc --noEmit` temiz · `vitest` **574/574** (42 dosya; 556 → **+18**:
17 ekran testi + 1 lib testi) · `vite build` temiz (**569,03 kB**, `index-DqyWISYC.js`,
88 modül; Vite 500 kB uyarısı sürüyor).

**CI (ölçüldü):** `16e1a4a` → **`41336347311` 7/7 YEŞİL**; `f9c2d0f` → **`41337733321`
7/7 YEŞİL** (`arayüz` **42 dosya / 574 test**, aynı derleme özeti `index-DqyWISYC.js`
569,03 kB — yerel/CI birebir; `rust (macos-15)` 5 dk 17 s, `rust (ubuntu-latest)` 8 dk 44 s,
`masaüstü kabuk` 34 s, `belge worker'ı` 30 s, `SBOM` 22 s, `sözleşmeler` 7 s).

**Dürüst sınırlar:** jsdom **tarayıcı değil** — CSS yerleşimi, gerçek Tauri penceresi,
`invoke`/IPC ve **görsel QA yok**; `api` mock'lu olduğu için çekirdeğin gerçek CLI süreç
yolu (allowlist ortam, kum havuzu, sinyaller, Rust tarafı) bu testte **koşmaz**. Kapsam
dışı: klavye gezinmesi, gerçek `cli_*` komutlarının süreleri, Windows. Açık kayıt:
`providerApiProfileSave` hatası `toApiError`dan geçmiyor (kod alanı yok, ham ileti yazılıyor);
`probeCanRun`/`probeScopeLines` metinleri lib testleriyle korunuyor.

## Okuyucu davranış testi — `components/DualReader.test.tsx` (2026-10-31)

Önceki turun dürüst sınırı şuydu: “**`DualReader` render/etkileşim testi yok** (eşitlik
lib düzeyinde + JSX'te birebir taşımayla sağlandı)”. Depoda tek bileşen davranış testi
`src/lock-behavior.test.tsx`ti; paylaşılan okuyucu (1640 satır, `Search.tsx` + `Cases.tsx`
tarafından kullanılıyor) hiç render edilmiyordu. Bu turda kapatıldı.

**Ortam:** `@vitest-environment jsdom` + `@testing-library/react` (ikisi de depoda vardı).
`lib/api` modülü kısmen mock'lanır (`documentPages`, `marksForVersion`, `anchorLocate`,
`documentPagePreview`, `documentInventory`); `t()` ve saf yardımcılar **gerçek** çalışır —
yani test, sözlükten gelen gerçek etiketlerle sorgular (metin kopyası yok).

**Ölçülen altı davranış (hepsi ürün kararı):**

1. İki panel **kendi** belgesini açar, kendi sayfa metnini gösterir; her panel yalnız kendi
   sürümü için `documentPages` çağırır (çapraz istek yok, seçiciler `v1`/`v2` ile doğru).
2. Bir panelde sayfa değişince **diğer panel yerinde kalır** (sayfa 2’ye geçen sol panel,
   sağda sayfa 1’i bırakır).
3. **Yakınlaştırma panel başınadır**: iki tık `100% → 125% → 150%` (mevcut değerden
   ilerler, sabit kademeye dönmez), bir geri `150% → 125%`; sağ panel `100%` kalır.
4. **Sayfa haritası yalnız gerçek blok kutusu varken** çizilir: `bbox` taşıyan sayfada
   `role="img"` + `pageMap.aria` etiketi; bloksuz sayfada hiç `img` yok.
5. **Sayfa ölçüsü yoksa harita çizilmez** (`width/height` null + blok kutusu olsa bile) —
   “konum uydurulmaz” kuralının render düzeyinde kanıtı.
6. **Boş panel, diğer panelde açık sürümü seçmez**: `documents` listesinde ilk sırada
   diğer panelin belgesi olsa bile boş panel öteki sürümü değil, kalan belgeyi açar
   (`pickInitialVersion(documents, otherVersionId)`).

**Kapı kanıtı (kırmızı→yeşil, ölçüldü).** Testin süs olmadığı üç mutasyonla ölçüldü;
her mutasyon **1 failed | 5 passed**, geri alma `shasum -a 256` ile **birebir**:

| Mutasyon | Düşen test | Ölçülen hata |
|---|---|---|
| `pickInitialVersion(documents, otherVersionId)` → `(documents, null)` | “boş panel diğer panelde açık sürümü seçmez” | `expected 'v2' to be 'v1'` |
| `PageMap`: `page.width ?? 0` / `page.height ?? 0` → `?? 600` / `?? 800` | “sayfa ölçüsü yoksa … harita çizilmez” | beklenmeyen `role="img"` bulundu |
| `goToPage`: gövde `setView((state) => state)` | “bir panelde sayfa değişince diğer panel yerinde kalır” | `Unable to find … /Sol belge ikinci sayfa/` |

**Ölçülen bir sınır (dürüst):** yalnız `width` mutasyonu (`?? 600`, `height` 0 kalırken)
testi **düşürmedi**, çünkü `PageMap` iki boyutu birlikte istiyor (`width <= 0 || height <= 0`
→ null). Yani kapı iki ölçünün **birlikte** uydurulmasını yakalar; tek boyut zaten
çizilmiyor. Bu, testin değil davranışın sınırı; raporda böyle yazıldı.

**Ölçüm:** `tsc --noEmit` temiz · `vitest` **510/510** (37 dosya; 504 → **+6**) ·
`vite build` temiz (**568,50 kB**, 88 modül — önceki turla aynı; sözlük/JSX değişmedi).

**Dürüst sınırlar:** jsdom **tarayıcı değildir** — CSS yerleşimi, gerçek `Tauri` penceresi,
`invoke`/IPC ve görsel QA hâlâ yok; `api` mock'lu olduğu için çekirdek komut yolu bu testte
koşmaz (o yol Rust testlerinde). 1640 satırlık bileşenin yalnız altı davranışı sabitlendi:
klavye gezinmesi (`Alt`+ok/`PageUp`), metin seçimi → bağ/işaret/not oluşturma, bölge
işaretleme, görüntü önizlemesi ve envanter paneli bu turda **kapsam dışı** (ayrı dilimler).
Windows'ta koşulmadı.

## Ölçülen kusur — “Fiziksel sayfa” etiketi **iki kaynaktı** (2026-10-31)

Okuyucu testi yazılırken ölçüldü: `lib/reader.ts` içinde kullanıcıya görünen sayfa etiketi
**gömülü** üretiliyordu (`` `Fiziksel sayfa ${page.pageIndex + 1}` ``), oysa sözlükte
`readerUi.physicalPage` **zaten vardı** ve `DualReader.tsx` sayfa düğmelerinde onu
kullanıyordu. Yani aynı etiket iki kaynaktan geliyordu: sözlük değişse sayfa düğmeleri
güncellenir, **rozetler/`aria-label`/not kaynağı satırı eski metni göstermeye devam ederdi**
(sessiz ayrışma). Harf kapısı bunu göremez: “Fiziksel sayfa” Türkçeye özgü harf
(`ığüşöç`) taşımaz — bilinen sınırın yeni bir vakası.

**Düzeltme:** `pageLabelInfo` artık `t("readerUi.physicalPage", { page: … })` kullanıyor;
üretilen metin **bayt düzeyinde aynı** (mevcut `reader` 62 testi değişmeden geçti).

**Yeni kapı (2 kural, `i18n-bindings.test.ts`):**

1. **Bağ:** `pageLabelInfo({pageIndex})` çıktısı `t("readerUi.physicalPage")` ile birebir
   (`pageIndex` 0, 3, 40).
2. **Kaynak taraması:** `lib/reader.ts`te `t("readerUi.physicalPage"` **var** ve yorumlar
   ayıklandıktan sonra `Fiziksel sayfa` gömülü **yok** — geri gömme sessizce yeşil kalamaz.

**Kırmızı→yeşil (ölçüldü):** etiket şablon literaline geri gömüldüğünde
`i18n-bindings` **1 failed | 53 passed**; geri alma `shasum -a 256` **birebir**
(`4b10db0c…`). Dürüst kayıt: kırmızıyı `toContain('t("readerUi.physicalPage"')` kuralı
verdi; literal taraması, `t()` çağrısı yerinde kalıp metin başka bir satıra kopyalanırsa
devreye giren **yedek** kuraldır.

**Ölçüm (bu adımdan sonra):** `tsc --noEmit` temiz · `vitest` **511/511** (37 dosya) ·
`vite build` temiz (**568,52 kB**, `index-D3zDHRzL.js`, 88 modül).

**CI `41189990335` — 7/7 YEŞİL (ölçüldü):** `arayüz` **37 dosya / 511 test** (30 s;
tsc + vitest + build — yerel/CI **birebir**), `rust (macos-15)` 3 dk 36 s,
`rust (ubuntu-latest)` 8 dk 55 s, `masaüstü kabuk` 40 s, `belge worker'ı` 52 s,
`SBOM` 22 s, `sözleşmeler` 5 s. Koşu **iki commit'i birlikte** kapsıyor
(`4db4eb1` davranış testi + `f2e0b19` etiket düzeltmesi).


## Arama ekranı davranış testi — `screens/Search.test.tsx` (2026-11-01)

`Review` diliminin dürüst sınırı “**diğer ekranların (Search/Cases) davranış testi yok**”
idi. Arama ekranı (720 satır) F07'nin kullanıcıya görünen yüzü: sorgu, kapsam, filtre,
kip, sayfalama ve toplam sayımı buradan yönetiliyor. `api` kısmen mock'landı
(`caseList`, `documentList`, `caseTags`, `searchPage`, `searchTotal`, `precedentSearch`);
`t()`, `lib/search` ve `lib/search-scope` **gerçek** çalışır — test, sözlükten gelen
gerçek etiketlerle sorgular.

**Ölçülen on davranış (hepsi ürün kararı):**

1. **Boş sorguda arama kapalı**; sorgu yazılınca açılır ve Enter aramayı başlatır.
   İstek sunucu sözleşmesine **tam** gider: `includeTotal: false` (toplam sayı sayfayı
   bekletmez, F15), `limit: 25`, `cursor: null`, `mode: "auto"`.
2. **İlk arama taslak filtrelerle koşar** (`ocrStatus: "any"` arayüzde), sonuç ekranda
   **sunucunun döndürdüğü** filtrelerle etiketlenir (`ocrStatus: null`) ve toplam
   **aynı** filtrelerle ayrı istekte istenir — iki kaynak aynı anda gösterilmez.
3. **Bayatlık iki ayrı kapı**: filtre değişimi ve kip değişimi ayrı ayrı uyarı üretir;
   “yeni ayarlarla ara” **yeni** filtreyle koşar (eski sonuç yeni filtreyle gösterilmez).
4. **“Daha fazla” yalnız sunucunun imleciyle** çağrılır (`cursor: "cur-1"`); gelen sayfa
   öncekiyle **tekilleştirilerek** birleşir (aynı `segmentId` iki kez görünmez).
5. **Kapsam değişince öteki kapsamın sonuçları silinir**; emsal kütüphanesi araması ayrı
   yoldan gider (`precedentSearch({text, mode, limit})`) ve **sayfalanmaz**.
6. **Dosya değişince** önceki dosyanın sonuçları ve aranan metin temizlenir; sayım
   yeniden istenmez (eski sayı yeni dosyaya taşınmaz).
7. **Toplam sayımı başarısız olursa sayı uydurulmaz**: gerçek hata metni yazılır.
8. **Sürümü olmayan sonuç açılamaz** (`disabled`) ve **vurgu aranan metne bağlı kalır**:
   kutu değişse de eski sonuç eski sorguya ait kalır (canlı kutuya bağlanmaz).
9. **Başarısız yeni arama önceki sonuçları bırakmaz** (dosya kapsamı — bu turda ölçülen
   kusur, aşağıda).
10. **Başarısız kütüphane araması önceki kütüphane sonucunu bırakmaz**.

**Kapı kanıtı (kırmızı→yeşil, ölçüldü).** Testin süs olmadığı **dokuz mutasyonla**
ölçüldü; her mutasyon **1 failed | 7 skipped**, geri alma `sha256` ile **birebir**
(`Search.tsx=6b1bd79af0ff…`, `search.ts=4efe9f1af4c1…`):

| Mutasyon | Düşen test | Ölçülen sonuç |
|---|---|---|
| `includeTotal: false` → `true` | “boş sorguda arama kapalıdır…” | 1 failed \| 7 skipped |
| `requestTotal(..., next.filters, ...)` → `appliedFilters` | “ilk arama taslak filtreyle koşar…” | 1 failed \| 7 skipped |
| `filtersStale` → `return false` | “filtre/kip değişince bayat uyarısı…” | 1 failed \| 7 skipped |
| `mergeHits` → düz `[...page.hits, ...next.hits]` | “daha fazla sonuç imleçle istenir…” | 1 failed \| 7 skipped |
| kapsam effect'inden `setPage(null)` kaldırıldı | “kapsam değişince önceki sonuçlar silinir” | 1 failed \| 7 skipped |
| dosya effect'inden `setPage(null)` kaldırıldı | “dosya değişince önceki dosyanın sonuçları…” | 1 failed \| 7 skipped |
| sayım hatası → `TOTAL_PROBE_IDLE` | “toplam sayımı başarısız olursa…” | 1 failed \| 7 skipped |
| `disabled={!hit.documentVersionId}` → `false` (iki düğme) | “sürümü olmayan sonuç açılamaz…” | 1 failed \| 7 skipped |
| vurgu `searchedQuery` → canlı `query` | “sürümü olmayan sonuç açılamaz…” | 1 failed \| 7 skipped |

## Ölçülen kusur — başarısız yeni arama **önceki sorgunun sonuçlarını** ekranda bırakıyordu (2026-11-01)

`run("fresh")` hatasında `page` (ve kütüphane dalında `libraryPage`) temizlenmiyordu.
Sonuç kartı hangi sorguya ait olduğunu yazmadığı için kullanıcı, “ödeme” araması hata
verdiğinde ekranda **“kira” aramasının** sonuçlarını görüyor ve bunları yeni sorgunun
sonucu sanabiliyordu. Kırmızı ölçüm (iki test): `expected <h2></h2> to be null`.

**Düzeltme (`screens/Search.tsx`, +8 satır):** dosya kapsamında catch yalnız
`kind === "fresh"`te `setPage(null)` + `setSearchedQuery("")` yapar; **“daha fazla”
hatasında sayfa korunur** (kullanıcı elde ettiği sonuçları kaybetmez). Kütüphane dalında
`setLibraryPage(null)` + `setSearchedQuery("")`.

**Ölçüm (bu adımdan sonra):** `tsc --noEmit` temiz · `vitest` **528/528** (39 dosya) ·
`vite build` temiz (**568,60 kB**, `index-CcOd0w6z.js`; Vite 500 kB uyarısı sürüyor).

**CI `41245447103` — 7/7 YEŞİL (ölçüldü):** `arayüz` **39 dosya / 528 test** (34 s;
tsc + vitest + build — yerel/CI **birebir**, aynı derleme özeti `index-CcOd0w6z.js`),
`rust (macos-15)` 4 dk 58 s, `rust (ubuntu-latest)` 8 dk 32 s, `masaüstü kabuk` 36 s,
`belge worker'ı` 44 s, `SBOM` 19 s, `sözleşmeler` 7 s.

**Dürüst sınırlar:** jsdom **tarayıcı değil** — CSS yerleşimi, gerçek Tauri penceresi,
`invoke`/IPC ve **görsel QA yok**; `api` mock'lu olduğu için çekirdek SQL/arama motoru bu
testte koşmaz. Kapsam dışı: sonucu `DualReader`da açma (hedefin kendi sürümü — lib
düzeyinde `reader` testleri var), panoya kopyalama, vurgu kaydırma/uzun metin kırpma,
klavye gezinmesi, kütüphane notları. Windows denenmedi.

## Arama ekranında uçuş yarışları (2026-11-03)

`Search` beş api çağrısı yapar (`caseList`, `documentList`+`caseTags`, `searchPage`,
`searchTotal`, `precedentSearch`) ve **hepsi asenkron**. 2026-11-01'deki 10 test yalnız
"istek gitti / sonuç geldi" sırasını ölçüyordu; yanıtın **hangi aramaya, hangi dosyaya,
hangi kapsama** yazıldığı hiç ölçülmemişti. Bu turda eklenen **10 test** (dosya 510 → 804
satır) yanıtları testin denetiminde bitirir (`deferred<T>()`) ve uçuşta bağlam değişimini
ölçer.

**ÖLÇÜLEN KUSUR 1 (geç yanıt, en ağırı):** `run` hiçbir sıra kapısı taşımıyordu. Düğme
uçuşta kapalı ama **Enter** aramayı başlatmaya devam ediyor; A araması askıdayken B
başlatılıp B önce dönerse A'nın yanıtı `page`/`searchedQuery`/`searchedMode`/
`appliedFilters` alanlarını eziyordu — kullanıcı B'yi aradığını sanırken A'nın sonuçlarını
(vurgu ve "solda aç" hedefi dâhil) görüyordu. Kırmızı: `expected <span class="muted small">… to be null`.

**ÖLÇÜLEN KUSUR 2 (kilit erken açılıyor):** `finally` koşulsuz `setBusy(false)` +
`setLoadingMore(false)` yapıyordu; iki arama uçuştayken **ilk biten** yanıt kilidi açıyor,
"Aranıyor…" kayboluyor ve ikinci arama hâlâ uçuştayken düğme yeniden açılıyordu. Kırmızı:
`Unable to find an accessible element with the role "button" and name "Aranıyor…"`.

**ÖLÇÜLEN KUSUR 3 (INV-05, dosya):** arama uçuşta iken dosya değişince yanıt yine de
`setPage` yapıyordu → önceki dosyanın sonuçları yeni dosyanın seçicisi altında çiziliyordu.

**ÖLÇÜLEN KUSUR 4 (kapsam):** aynı kapı kapsam için de yoktu; arama uçuşta iken kapsam
değişince **dosya sonuçları kütüphane kapsamında** görünüyordu (bileşenin kendi kuralı
"karışık liste gösterilmez"). İkisi de kırmızı: `expected <h2></h2> to be null`.

**ÖLÇÜLEN KUSUR 5 (düşen belge listesi):** `documentList`/`caseTags` düştüğünde hiçbir alan
yazılmıyordu → `c2` seçiliyken filtre menüsü hâlâ `c1`in belge türünü (`pdf`), etiket
şeridi hâlâ `c1`in etiketini gösteriyordu. Kırmızı: `filter-type` 2 seçenek (beklenen 1).

**ÖLÇÜLEN KUSUR 6 ("daha fazla"):** `run("more")` da sıra kapısı taşımıyordu; imleç isteği
uçuşta iken dosya değişince birleşik sayfa yeni dosyaya yazılıyordu.

**Düzeltme (`screens/Search.tsx`, +33/−4):** tek `searchSeq` sayacı. Dosya ve kapsam
effect'leri sayacı **artırır** (uçuştaki yanıt artık hiçbir bağlama yazılmaz) ve kilidi
bırakır; `run` içinde hem belge hem kütüphane dalında başarı, hata ve `finally` yolları
`seq === searchSeq.current` kapısından geçer — **kilit yalnız en son arama tarafından**
bırakılır. Düşen belge okuması `docs`/`caseTags` temizler.

**Kapı kanıtı (10 mutasyon; her biri en az bir testi düşürdü; geri alma sha256
`460ad2c14285febcb92615fb2b79f8e89f9280834177176c0eb2b9ad8447e375` birebir):**
M1 belge başarı kapısı (**4** kırmızı), M2 belge hata kapısı, M3 belge `finally` kapısı,
M4 kütüphane başarı kapısı, M5 kütüphane hata kapısı, M6 kütüphane `finally` kapısı,
M7 dosya effect'i sayaç artışı (**3** kırmızı), M8 kapsam effect'i sayaç artışı (**2**
kırmızı), M9 `setDocs([])`, M10 `setCaseTags([])`. **Dürüst:** ilk koşuda M6 **yeşil
kaldı** — kütüphane dalında "eski yanıt ikinci arama sürerken gelir" testi yoktu; test
eklendikten sonra 10/10 kırmızı verdi.

**Ölçüm:** `tsc --noEmit` temiz · `vitest` **866/866** (57 dosya; 856 → **+10**) ·
`vite build` temiz (yerel **577,99 kB**, `index-BIUEIfhR.js`, gzip **155,82 kB**).

**Dürüst sınırlar:** jsdom **tarayıcı değil** — CSS, gerçek Tauri penceresi, gerçek
`invoke`/SQLite/FTS ve **görsel QA yok**; `api` mock'lu olduğu için `search_page`,
`search_total`, `precedent_search`, `case_tags`, `document_list` SQL'i ve Rust **koşmaz**.
Testler yanıt **sırasını** denetler (elle çözülen sözler), gerçek gecikme/ağ zamanlamasını
değil. Kapsam dışı: klavye gezinmesi, `copySnippet` panosu, Windows.

**Açık kayıt:** (a) `busy` tek bayrak — dosya araması sürerken kapsam değişip kütüphane
aramasi başlatılırsa iki istek yine paralel koşar (kapılar ikisini de doğru yazar, ama
"tek uçuş" garantisi yok); (b) `copiedHit` yalnız kapsam değişiminde temizlenir — yeni
kütüphane aramasında aynı sürüm yeniden listelenirse "Kopyalandı" etiketi kalır;
(c) `requestTotal` gecikmesi gerçek `requestAnimationFrame` ile ölçülmedi; (d) `PageMap.tsx`
(111) o turda testsizdi — **aynı gün kapatıldı** (aşağıdaki "Sayfa haritası" bölümü);
(e) görsel QA + gerçek Tauri penceresi **insan bekliyor**.

## Sayfa haritası: künye çizilen kutuları sayar, vurgu hedef sayfada kalır (2026-11-03)

`components/PageMap.tsx` (111 satır) **saf** bir çizim yüzeyi: ayrıştırıcının gerçekten
ürettiği blok kutularını, kalıcı bölge işaretlerini ve arama/kaynak vurgusunu sayfa
uzayından görünen uzaya çevirip SVG olarak çizer. Bugüne dek yalnız `DualReader.test.tsx`
içinde "harita var mı / yok mu" ölçülmüştü; **hangi kutunun nereye** çizildiği, döndürme
eşlemesi, katmanlar, birim ve künye hiç ölçülmemişti.

**Yazılanlar — yeni `components/PageMap.test.tsx` (10 test, jsdom + RTL; `t()` ve
`lib/reader` gerçek):** ölçüsüz sayfada (genişlik/yükseklik yok, 0 veya negatif) harita
**hiç** çizilmez; gerçek blok kutuları birebir (x/y/genişlik/yükseklik, ince çizgi, dolgu
yok); `bbox` taşımayan blok çizilmez; katmanlar karışmaz (blok `--line-strong`, bölge
kesikli `3 2` `--warn`, vurgu `--accent-soft` dolgu + `--accent`); 90/180/270 döndürmede
viewBox takas edilir ve kutu `mapRectForDisplay` ile çevrilir; 450° → 90° normalize
edilir; künye ölçüyü **döndürme öncesi** boyuttan yuvarlar, birimi koordinat uzayından
seçer (`image_pixels` → piksel, diğerleri → punto), döndürme yokken/360°'de ibare
yazmaz; sıfır alanlı kutu en az 0,5 birim. `DualReader.test.tsx` **+2 test**.

**ÖLÇÜLEN KUSUR 1 (künye/aria çelişkisi):** künye ve erişilebilir ad `page.blocks.length`
sayıyordu; `bbox` taşımayan bloklar da sayıya giriyordu → haritada **2 kutu** varken künye
"**3 blok**" yazıyor, "harita = gerçekten üretilen kutular" sözüyle çelişiyordu. Kırmızı:
`Fiziksel sayfa 1 konum haritası: 3 metin bloğu` (beklenen 2).

**ÖLÇÜLEN KUSUR 2 (ham döndürme):** künye `rotation` prop'unu olduğu gibi yazıyordu;
`displayPageSize`/`mapRectForDisplay` 450°'yi 90°'ye normalize ederken künye
"**450° döndürülmüş**" diyordu (görünür harita 90°). 360°'de ise "0° döndürülmüş"
yazacaktı. Kırmızı: künye `450° döndürülmüş` içeriyor (beklenen `90° döndürülmüş`).

**ÖLÇÜLEN KUSUR 3 (çapraz sayfa vurgusu, `DualReader`):** `highlightQuads` hedefin
quad'larını **sayfa kapısı olmadan** kullanıyordu → hedef 1. sayfadayken 2. sayfaya
geçilince hedefin koordinatları yeni sayfanın haritasına çiziliyordu. Kırmızı: 2. sayfanın
haritasında `rect[fill="var(--accent-soft)"]` **1** (beklenen 0).

**ÖLÇÜLEN KUSUR 4 (vurgusuz hedefte tüm kutular isabet):** hedefte ne quad ne aralık
varken `blocksForRange(blocks, null)` **bütün** kutuları döndürüyordu → harita her kutuyu
arama isabeti gibi boyuyordu (kırmızı: haritada 2 `rect`, biri aksan dolgulu; beklenen 1).

**Düzeltme:** `PageMap.tsx` — `drawnBlocks = page.blocks.filter((b) => b.bbox).length`
(aria + künye) ve `displayRotation = normalizeRotation(rotation)` (ibare + kapı).
`DualReader.tsx` — `highlightQuads` yalnız `current && page === targetPage` iken hesaplanır:
quad varsa o, gerçek aralık varsa blok kutuları, yoksa boş.

**Kapı kanıtı (8 mutasyon; her biri en az bir testi düşürdü; geri alma sha256
`PageMap c52f963a…7cae`, `DualReader 0e71590b…b0b9` birebir):** P1 aria sayısı, P2 künye
sayısı, P3 ham döndürme, P4 künye kapısı, P5 normalize yok (**2** test), D1 sayfa kapısı,
D2 aralık kapısı, D3 quad yolu. **Dürüst:** D3 ilk koşuda **yeşil kaldı** — testteki
quad'lar blok kutusuyla aynıydı, iki yol ayırt edilemiyordu; quad'lar farklılaştırılıp
geometri assert edildi, sonra 8/8 kırmızı.

**Ölçüm:** `tsc --noEmit` temiz · `vitest` **878/878** (58 dosya; 866 → **+12**) ·
`pnpm build` temiz (yerel **578,01 kB**, `index-Dg5Hesal.js`, gzip **155,83 kB**).

**Dürüst sınırlar:** jsdom **tarayıcı değil** — CSS, gerçek Tauri penceresi, gerçek SVG
rasterleştirmesi ve **görsel QA yok**; `api` mock'lu olduğu için blok `bbox`'ları gerçek
ayrıştırıcıdan gelmez, koordinat uzayı dönüşümü çekirdekte koşmaz. Testler bileşenin
verilen kutuları nasıl çizdiğini ölçer, tarayıcının ölçeklemesini değil.

**Açık kayıt:** (a) `PageMap` negatif alanlı (`x1 < x0`) kutuyu `x0`ta 0,5 birim çizer —
gerçek ayrıştırıcı böyle kutu üretmediği için ölçülmedi; (b) `rotation` 45° gibi ara
değerler `normalizeRotation` ile 90°'ye yuvarlanır (harita ve künye aynı kuralı kullanır);
(c) `DualReader`da `regions` zaten `pageId` ile süzülüyor — bu turda değişmedi; (d) görsel
QA + gerçek Tauri penceresi **insan bekliyor**.

## Kabuk: otomatik kilit ve yedek — fail-closed ve zamanlayıcı kapıları (2026-11-03)

`App.tsx` (316 satır) kasanın güvenlik kabuğu: kilit durumu, gezinme kapısı, otomatik
kilit (10 dk hareketsizlik) ve otomatik yedek. `lib/autolock` / `lib/backup-schedule`
testleri yalnız **saf** karar fonksiyonlarını, `lock-behavior.test.tsx` üç App
davranışını gerçek zamanlayıcıyla ölçüyordu; **zamanlayıcıların kendisi** (30 sn / 1 saat),
yanıt düşünce arayüzün ne yaptığı ve yedeğin gerçekten koşup koşmadığı hiç ölçülmemişti.

**Yazılanlar — yeni `src/app-shell.test.tsx` (16 test, jsdom + RTL + sahte saat):**
`api` kısmi mock; `t()`, `lib/autolock`, `lib/backup-schedule` gerçek. Sabitlenenler:
(1) 10 dk hareketsizlik kilitler, açık dosya içeriği DOM'dan kalkar; (2) kilitliyken
istek yok; (3) `pointerdown` sayacı sıfırlar; (4) otomatik kilit düşerse hata görünür
ve **30 sn sonraki** kontrolde yeniden denenir; (5) kilit başarılı + durum okuması
düşükse arayüz kilitli kalır; (6) elle kilitte aynı kural; (7) çift tık tek istek;
(8) kilidin uçuşta olduğu 10. dakikada zamanlayıcı ikinci istek göndermez; (9) başarılı
kilit bayat kırmızı hatayı siler; (10) kasa açılır açılmaz süresi dolmuş yedek koşar ve
son tarih yazılır; (11) süre dolmamışsa / ayar yoksa / kasa kilitliyken yedek isteği yok;
(12) düşen yedek sessiz kalır ve sonraki saatlik kontrolde yeniden denenir; (13) kasa
**açıldığında** hareketsizlik sayacı sıfırlanır; (14) başlangıçta durum okunamazsa kasa
kilitli varsayılır (fail-closed) ve kilit düğmesi çizilmez.

**ÖLÇÜLEN KUSURLAR — ham koşu (düzeltme öncesi App, nihai test dosyası):
9 failed | 7 passed (16).**
- **Fail-open (en ağırı):** `lockVault` başarılı olup `refresh()` düşünce `status`
  "açık" kalıyordu → kasa kapalıyken açık dosya içeriği ve kilit düğmesi ekranda
  duruyordu (kırmızı: `Kira dosyası` hâlâ DOM'da). Aynı kök elle kilidi de vuruyordu.
- **Sessiz otomatik kilit hatası + geç yeniden deneme:** `catch(() => undefined)`
  yutuyordu; sayaç istekten **önce** sıfırlandığı için ikinci deneme 10 dk sonraydı →
  kasa fark edilmeden açık kalıyordu.
- **Çift istek:** kilit düğmesinde uçuş kapısı yoktu; iki tık iki `lock_vault`
  gönderiyordu (kırmızı: 2 çağrı); kilit isteği uçuşta iken süre dolan otomatik
  kontrol de ikinci isteği gönderiyordu.
- **Bayat hata:** başarılı kilit/status okuması önceki kırmızı bandı silmiyordu.
- **Kilitliyken geçen süre sayılıyordu:** hareketsizlik sayacı uygulama açılışında
  başlıyordu; kasa açıldıktan sonraki ilk kontrolde "10 dk hareketsiz" sayılıp hemen
  yeniden kilitlenebiliyordu (kırmızı: açılıştan 2 dk sonra 1 kilit isteği).
- **Yedek hiç koşmuyordu:** montajda `unlocked.current` henüz false olduğu için ilk
  `run()` çıkıyordu; ilk gerçek deneme 1 saat sonraki kontroldeydi — uygulamayı bir
  saatten kısa açan kullanıcıda otomatik yedek **hiç** alınmıyordu.

**Düzeltme (`App.tsx` +44/−22):** tek `lockNow` kapısı (`lockingRef` + düğmede
`disabled`); başarıda durum **yerel olarak** kilitliye çekilir (durum okuması yalnız
künyeyi tazeler) → fail-closed; hata `setError` ile görünür, sayaç yalnız **başarıda**
sıfırlanır (30 sn sonra yeniden deneme); `refresh` başarısı bayat hatayı siler; kasa
açıldığında sayaç sıfırlanır; yedek effect'i `status.unlocked`a bağlı, açılışta koşar
ve kilitliyken istek göndermez.

**Kapı kanıtı (9 mutasyon; her biri en az bir testi düşürdü; geri alma sha256
`1499a98eadd1…dacc8c` birebir):** M1 yerel kilit zorlaması (**2**), M2 sayaç deneme
başında (**1**), M3 hata yutulur (**2**), M4 çift istek kapısı (**1**), M5 bayat hata
silinmez (**2**), M6 yedek eski montaj kapısı (**2**), M7 kilitliyken yedek kapısı
(**2**), M8 açılışta sayaç sıfırlanmaz (**1**), M9 kilit sonrası durum okuması yok (**4**).

**Ölçüm:** `tsc --noEmit` temiz · `vitest` **894/894** (59 dosya; 878 → **+16**) ·
`pnpm build` temiz (yerel **578,22 kB**, `index-DLz7FJJ3.js`, gzip **155,90 kB**).
rustfmt iki manifestte çalıştırıldı (Rust değişmedi, fark yok).

**Dürüst sınırlar:** jsdom **tarayıcı değil** — gerçek Tauri penceresi, gerçek
Argon2id/SQLCipher kilidi ve **görsel QA yok**; `api` mock'lu olduğu için `vault_lock`,
`vault_status`, `vault_backup` SQL/Rust tarafı **koşmaz**. Sahte saat aralığın
**davranışını** ölçer, gerçek zamanlamasını değil. Otomatik yedek yalnız açılış +
saatlik kontrol; gerçek takvim/uygulama ömrü ölçülmedi.

**Açık kayıt:** (a) ~~yedek başarısızsa sessiz kalır~~ — **2026-11-07'de kapandı:**
kabuk hâlâ modal/toast üretmez (bilinçli: saatlik yeniden deneme gürültü çıkarmasın)
ama düşen deneme `dim.backup.attempt` kaydına **neden koduyla** yazılır ve
Ayarlar → Otomatik yedek kartında "Son deneme" / "Sıradaki plan" satırları ile
kırmızı uyarıda görünür (bkz. `F14/README.md`); sonraki saatlik kontrolde yeniden
denenir, başarısız deneme tazeliği ilerletmez; (b) `locking` yalnız
düğmeyi kilitler; otomatik kilit ile elle kilit yarışı `lockingRef` ile tekilleşir
(ölçüldü); (c) süresi dolmuş yedek kasa açılışında koşarken arayüzü kilitlemez
(yedek arka planda); (d) gerçek Tauri penceresi + görsel QA **insan bekliyor**.

## Dosyalar ekranı davranış testi — `screens/Cases.test.tsx` (2026-11-01)

Sıradaki dürüst sınır “**`screens/Cases.tsx` (811 satır) davranış testi yok**”tu. Ekran
F04-T01/T02 (liste, oluşturma, arşivle/geri al/sil), F04-T07 (ayrıştırma + canlı ilerleme)
ve §17.3 toplu ayrıştırmanın kullanıcıya görünen yüzü; bugüne dek hiç render edilmemişti.

**Ortam:** `@vitest-environment jsdom` + `@testing-library/react`. `lib/api` **kısmen**
mock'lanır (17 fonksiyon); `t()`, `budgetSummary`, `DEFAULT_OCR_LANG` ve `format` **gerçek**
çalışır. Tauri sınırı üç modülle taklit edilir (`@tauri-apps/plugin-dialog`,
`@tauri-apps/api/webview`, `@tauri-apps/api/event`) — jsdom'da pencere/olay yok, ekran bu
üçünü çağırıyor.

**Ölçülen on üç davranış (hepsi ürün kararı):**

1. **Liste kapsamı:** “Arşiv” kutusu isteği `caseList(true)` yapar; alt satır sayıyı ve
   kapsamı **sunucudan gelen listeyle** yazar (1 → 0 kayıt, “yalnız aktif” → “arşiv dahil”);
   kapsam değişince öteki boş durum metni kalmaz.
2. **Oluşturma:** boş başlık **sunucuya gitmez** (`E_TITLE` + sözlük iletisi); geçerli başlık
   `trim`lenir, boş `referenceCode` **`null`** olur (boş dizgi değil), form kapanır ve yeni
   dosya seçilir.
3. **Arşivle / sil:** düğme dosyanın `status`una göre çıkar; işlem sonrası seçim kapanır ve
   liste tazelenir (`caseList` ikinci kez).
4. **Geri al:** arşivli dosyada “Geri al” çıkar, “Arşivle” **çıkmaz**.
5. **Belge satırı:** sürümü olmayan belgenin **Oku / Ayrıştır / OCR** düğmeleri kapalıdır
   (açılamayan belge için düğme sunulmaz); sürüm öneki (ilk 8 hane) ve “sürüm yok” yazılır.
6. **Ayrıştırma sözleşmesi:** `documentParse(versionId, ocr, lang, encoding, password)` —
   “Ayrıştır” `ocr=false`, “OCR” `ocr=true`; kodlama seçimden; **parola yalnız doluyken**
   ve **kırpılmadan** (boşluk parolanın parçası olabilir), boşken `undefined`.
7. **Ayrıştırma özeti:** `parseSummary` + uyarı sayısı + **worker'ın kodlama notu** +
   `budgetSummary` **birebir** birleşir (` · `).
8. **Uydurma yok:** kodlama uyarısı yoksa kodlama notu **yazılmaz**; `budget: null` ise bütçe
   satırı yazılmaz — özet tam olarak iki parçadır.
9. **Toplu ayrıştırma:** `requested: 0` → “bekleyen yok” açıkça yazılır; kısmi başarı
   `1 / 2`, `1 başarısız`, sayfa/eşzamanlılık ve **belge başına** sonuç (kod + neden) ile
   gösterilir.
10. **Etiketler:** sunucudan **belgeye göre gruplanır**; Enter ile eklenir (kırpılmış),
    sunucunun döndürdüğü liste yazılır ve giriş temizlenir; `×` ile kaldırılır.
11. **Kaynak alıntı:** metin ve `karakter 120–139` aralığı görünür; “Okuyucuda aç” gerçek
    konumu çeker ve okuyucuyu **o sürümle** açar (`documentPages(anchor.documentVersionId)`);
    kayıt yoksa okuyucu **açılmaz**, `E_ANCHOR_MISSING` yazılır.
12. **Dosya değişimi (kusur — aşağıda):** önceki dosyanın belgeleri, kaynakları, toplu
    sonucu ve bildirimi **ekranda kalmaz**; yeni dosyanın verisi gelince kart gerçekten dolar.
13. **Çelişkili ekran yok:** başarısız ayrıştırmadan sonra başarılı ayrıştırma eski
    **kırmızı hata bildirimini bırakmaz**.

**Kapı kanıtı (mutasyon, ölçüldü).** Üç mutasyon; her biri **1 failed | 12 skipped**,
geri alma `shasum -a 256` **birebir** (`Cases.tsx = 76fe4bf4…`):

| Mutasyon | Düşen test | Ölçülen hata |
|---|---|---|
| Temizlik effect'inden `setBatchResult(null)` silindi | “dosya değişince … kalmaz” | `expected [ <li>…(1)</li> ] to have a length of +0 but got 1` |
| Temizlik effect'inden `setNotice(null)` silindi | “dosya değişince … kalmaz” | `expected 'Ayrıştırma parsed: 3 sayfa, 12 metin …' to be null` |
| `parseDocument`tan `setError(null)` silindi | “başarısız ayrıştırmadan sonra …” | `expected <strong></strong> to be null` |

Mutasyon öncesi tam ölçüm de kayıtlı: düzeltme yokken **2 failed | 11 passed** (12 ve 13).

**Ölçüm:** `tsc --noEmit` temiz · `vitest` **541/541** (40 dosya; 528 → **+13**) ·
`vite build` temiz (**568,65 kB**, `index-BWvnxFq8.js`; Vite 500 kB uyarısı sürüyor) ·
`disk-guard` tur sonunda çalıştırıldı.

**Commit/CI (doğrulandı):** `85d999f` (test + düzeltme; 2 dosya, +651/−1) → CI
**`41250763361` 7/7 YEŞİL**: `arayüz` **40 dosya / 541 test** (34 s; yerel/CI **birebir**,
aynı derleme özeti `index-BWvnxFq8.js` 568,65 kB), `rust (macos-15)` 4 dk 03 s,
`rust (ubuntu-latest)` 8 dk 49 s, `masaüstü kabuk` 40 s, `belge worker'ı` 45 s,
`SBOM` 21 s, `sözleşmeler` 6 s.

**Dürüst sınırlar:** jsdom **tarayıcı değil** — CSS yerleşimi, gerçek Tauri penceresi,
`invoke`/IPC ve **görsel QA yok**; `api` mock'lu olduğu için çekirdek SQL/worker yolu bu
testte koşmaz. Kapsam dışı: dosya seçici ile içe aktarma (yalnız `openFileDialog` mock'u
var), sürükle-bırak, gerçek `parse-progress` olayı (ekranın aboneliği kurulur ama olay
gönderilmez), aynı belgenin ikinci kez eklenmesi (duplicate) bildirimi, okuyucuda seçim →
bağ/işaret/not, `Notes` paneli davranışı (kendi lib testleri var). Windows denenmedi.

## Ölçülen kusur — dosya değişince **önceki dosyanın verisi** ekranda kalıyordu (2026-11-01)

`selected` değiştiğinde ekran yalnız `reader` hedeflerini sıfırlıyordu; `docs`, `anchors`,
`tagsByDoc`, `batchResult` ve `notice` **yeni dosyanın verisi gelene kadar** (ve istek
hatalı/askıda kalırsa **süresiz**) ekranda kalıyordu. Sonuç, hukuk ürününde veri karışması:
yeni dosyanın künyesi açıkken **önceki dosyanın belge listesi, alıntıları ve “1 / 2 belge
ayrıştırıldı” özeti** görünüyordu; “Okuyucuda aç” önceki dosyanın anchor'ını yeni dosyanın
künyesi altında açabiliyordu (okuyucuya `caseId` yeni dosya, hedef sürüm eski dosya gider).
INV-05'in (“bir dosyanın verisi başka dosyanın sorgusuna örtük olarak eklenmez”) arayüz
düzeyindeki ihlali.

**Düzeltme (`Cases.tsx`, +11/−1):** `[selected?.id]` effect'i artık `reader` ile birlikte
`docs`, `anchors`, `tagsByDoc`, `batchResult`, `notice` ve `parseProgress` alanlarını da
temizler; temizlik **istekten önce** koşar, yeni veri gelince kart dolar (test bunu da
doğrular: askıdaki istek çözülünce “İhtar mektubu.pdf” görünür).

**İkinci kusur (aynı sınıf, ölçüldü):** `parseDocument` hata durumunu **temizlemiyordu** →
başarısız ayrıştırmadan sonra başarılı ayrıştırma **kırmızı hata bildirimini** ekranda
bırakıyordu (“E_PARSE” + yeşil “Ayrıştırma parsed: 3 sayfa…” aynı anda). Düzeltme:
`parseDocument` başında `setError(null)`. **Açık kayıt:** aynı desen `importFromPath`,
`addTag`, `removeTag` ve `mutate` içinde de var (başarılı işlem eski hata bildirimini
temizlemez); bu turda **ölçülmedi ve değiştirilmedi** — sıradaki turların adayı.

## Emsal ekranı davranış testi — `screens/Precedents.test.tsx` (2026-11-01)

Sıradaki dürüst sınır “**`screens/Precedents.tsx` (1453 satır) davranış testi yok**”tu.
Ekran F12-T05/T06/T10–T13'ün (tam metin, kasadan aktarım, toplu içe alma, alıntı
doğrulama, kullanım koşulları, korpus dağıtımı, atıf kontrolü) kullanıcıya görünen yüzü;
bugüne dek hiç render edilmemişti.

**Ortam:** `@vitest-environment jsdom` + `@testing-library/react`. `lib/api` **kısmen**
mock'lanır (23 fonksiyon); `t()` ve `precedents` / `precedent-terms` / `precedent-document`
yardımcıları **gerçek** çalışır. Tauri sınırı yalnız `@tauri-apps/plugin-dialog` ile
taklit edilir (dosya seç/kaydet) — ekran başka Tauri modülü çağırmıyor.

**Ölçülen on beş davranış (hepsi ürün kararı):**

1. **Kütüphane:** satır sayısı sunucudan (`{count} karar`); her satırda yeniden dağıtım
   rozeti (**izinli / izinsiz / izin bilinmiyor**) ve künye tamlığı (`complete` /
   `incomplete`) **sunucudan**; başlığı/tarihi olmayan satırda “başlıksız” / “tarih yok”
   yazılır, uydurulmaz.
2. **Karar ekleme:** boş mahkeme **gönderilmez** (`E_COURT`); künye `trim`lenir, boş
   isteğe bağlı alanlar **`null`** olur, etiketler virgülden ayrılıp boşlar atılır; liste
   tazelenir, form varsayılana döner.
3. **Kullanım koşulu:** kayıt sunucudan forma yazılır; kaydetme tam sözleşmeyle gider
   (bağlantı `trim`, boşsa `null`), liste **ve** dağıtım kapsamı tazelenir; “izinli”
   işaretlemek yazılı dayanak ister (`E_TERMS` uyarısı görünür).
4. **Korpus kapısı:** kapsam sunucudan; izinli < metinli ise kapı **kapalı** ve dışlanma
   nedenleri satır satır yazılır; “tümü” kipi kapalıyken not düşülür; hedef seçilmeden
   (dialog iptal) çekirdeğe **istek gitmez**; hiç izinli metin yoksa düğme kapalıdır.
5. **Korpus dışa aktarımı:** seçilen kip ve hedef yolla çalışır; sonuç (sayı + sha256) ve
   yazılan dosya/boyut gösterilir.
6. **Bibliyografya:** eksik alanlar, erişim tarihi ve **dayanağı** (sürüm/kayıt), tam metin
   durumu; “Künyeyi kopyala” panoya **gerçek metni** yazar ve “Kopyalandı” olur; pano
   reddederse `E_CLIPBOARD` yazılır (sessiz yutma yok).
7. **Tam metin:** yapıştırılan metin **olduğu gibi** (kırpılmadan) gider; sürümler, künye
   ve dağıtım kapsamı tazelenir; metin değişince **önceki alıntı hükmü silinir**.
8. **Alıntı doğrulama:** metinli sürüm yoksa **düğme kapalı** (“karar metni olmadan
   doğrulanamaz”), girdi boşken de kapalı; sonuç lib'in dürüst cümlesi + **tarama notu**
   (güncel/eski sürüm sayısı) ile yazılır; “Atıf kontrolü alanına taşı” hükmü `match`e
   yazar.
9. **Kasadan aktarım:** belge/sürüm yoksa **neden** yazılır ve düğme kapalı; aktarım
   seçilen sürümle gider; kısmi ayrıştırma / OCR / metinsiz sayfa / aynı-metin uyarıları
   **gizlenmez**; “yeni sürüm yazıldı” ile “yazılmadı” ayrı cümlelerdir.
10. **Toplu içe alma:** seçilen dosyalar ve varsayılanlar (mahkeme, daire, url, etiketler,
    `legalIssue: ""`) tam sözleşmeyle gider; rapor özeti, liste sha256'sı, belge başına
    sonuç ve **çakışma notu** sunucudan gelir; liste tazelenir.
11. **Atıf kontrolü:** künye ve alıntı boyutları **ayrı** rozetlerde; boş atıf gönderilmez
    (`E_CITATION`); kontrol `reasonCodes: ["text_not_checked"]` ile kaydedilir (alıntı
    “kontrol edilmedi” sessizce `match` sayılmaz), alıntı `match` ise neden kodu yazılmaz.
12. **Anlam incelemesi:** bağlam **gerçek metinden** gelir ve alıntı `<mark>` ile işaretlenir;
    bağlam yoksa nedeni yazılır, uydurulmaz; hüküm gerekçesiyle kaydedilir ve liste tazelenir.
13. **Emsal değişimi (kusur — aşağıda):** önceki emsalin notları, sürümleri, künyesi ve
    **koşul formu** ekranda kalmaz; yeni veri gelince kartlar dolar.
14. **Dosya değişimi (kusur — aşağıda):** önceki dosyanın belge sürümü seçimi ve atıf
    kontrolleri temizlenir; kaynak dosya değişince de belge/sürüm seçimi devralınmaz.
15. **Çelişkili ekran yok (kusur — aşağıda):** başarısız alıntı doğrulaması eski sonucu,
    başarılı doğrulama eski hata bildirimini bırakmaz.

**Kapı kanıtı (mutasyon, ölçüldü).** Beş mutasyon; her biri **1 failed | 14 skipped**,
geri alma `shasum -a 256` **birebir** (`Precedents.tsx = a8e0f5e8…`):

| Mutasyon | Düşen test | Ölçülen hata |
|---|---|---|
| Temizlik effect'inden `setTermsBasis("unknown")` silindi | “emsal değişince … kalmaz” | `expected 'licence' to be 'unknown'` |
| `[caseId]` effect'inden `setVersionId("")` silindi | “dosya değişince …” | `Unable to find an element with the text: E_CITATION` (kaydet **eski sürüme** gitti, `citationCheckCreate` çağrıldı) |
| `verifyQuote`tan `setVerification(null)` silindi | “başarısız alıntı …” | `expected true to be false` |
| Kaynak dosya effect'inden `setSrcDocs([])` silindi | “kasadan aktarım …” | `expected 'd1' to be ''` |
| `addCheck`ten `setError(null)` silindi | “atıf kontrolü …” | `expected <strong></strong> to be null` |

Mutasyon öncesi tam ölçüm de kayıtlı: düzeltme yokken **5 failed | 10 passed**.

**Ölçüm:** `tsc --noEmit` temiz · `vitest` **556/556** (41 dosya; 541 → **+15**) ·
`vite build` temiz (**568,76 kB**, `index-a6m76__G.js`; Vite 500 kB uyarısı sürüyor) ·
`disk-guard` tur sonunda çalıştırıldı.

**Commit/CI (doğrulandı):** `7d552a8` (test + düzeltme; 2 dosya, +1237/−10) → CI
**`41289200859` 7/7 YEŞİL**: `arayüz` **41 dosya / 556 test** (12,3 s; yerel/CI
**birebir**, aynı derleme özeti `index-a6m76__G.js` 568,76 kB), `rust (macos-15)`
3 dk 21 s, `rust (ubuntu-latest)` 6 dk 43 s, `masaüstü kabuk` 39 s, `belge worker'ı`
47 s, `SBOM` 17 s, `sözleşmeler` 5 s.

**Dürüst sınırlar:** jsdom **tarayıcı değil** — CSS yerleşimi, gerçek Tauri penceresi,
`invoke`/IPC ve **görsel QA yok**; `api` mock'lu olduğu için çekirdek SQL/worker yolu bu
testte koşmaz. Kapsam dışı: **kullanım notu ekleme** (`addNote`; yalnız notların
gösterimi ve temizliği ölçüldü), toplu içe almada **künye CSV seçimi** (`pickManifest`),
korpus dışa aktarım hatası, karar **silme/düzenleme** (ekranda yok), okuyucuya gitme
(ekran okuyucu açmıyor), klavye gezinmesi. Windows denenmedi.

## Ölçülen kusur — seçim değişince **başka kararın izin kaydı** yazılabiliyordu (2026-11-01)

`selected` değiştiğinde ekran yalnız okuyucu alanlarını (`verification`, `quoteInput`,
`srcResult`, `copied`) sıfırlıyordu; `notes`, `versions`, `bibliography`, `terms` ve
**koşul formunun dört alanı** (`termsBasis`, `termsRedistribution`, `termsUrl`,
`termsNote`) yeni emsalin verisi gelene kadar —istek hatalı/askıda kalırsa **süresiz**—
ekranda kalıyordu. Sonuç, hukuk ürününde veri karışması: yeni emsalin künyesi açıkken
önceki emsalin notları/sürümleri/künyesi görünüyor; daha ağırı, **“Koşulu kaydet” önceki
emsalin izin kaydını yeni emsale yazıyordu** (ölçüm: `p2` için `usageBasis: "licence"`,
`redistribution: "allowed"`, `termsNote: "A dayanağı"` gitti). Yeniden dağıtım izni
hukuki bir beyandır; yanlış karara yazılması “izin sessizce genişledi” sınıfındadır.

**Düzeltme (`Precedents.tsx`):** `[selected]` effect'i dört veri alanını ve koşul
formunu **istekten önce** temizler; yeni veri gelince kartlar dolar (test bunu da
doğrular).

**İkinci kusur (aynı sınıf, ölçüldü):** `[caseId]` effect'i `docs`/`versionId`/`checks`
temizlemiyordu → dosya değişince yeni belge listesi gelene kadar **eski dosyanın belge
sürümü** seçili kalıyor, `#c-doc` eski belgeyi gösteriyor ve “Kontrolü kaydet” atfı
**başka dosyanın belgesine** yazıyordu (mutasyonda `citationCheckCreate("v1")` çağrıldı).
Aynı desen **kaynak dosya** zincirinde de vardı (`srcDocs`/`srcDocId`/`srcVersions`):
“Bu belgeden tam metni aktar” yanlış dosyanın sürümüyle başlayabiliyordu. Üç effect de
artık türetilmiş durumu istekten önce temizler.

**Üçüncü kusur (çelişkili ekran, ölçüldü):** `verifyQuote` hata durumunu ve önceki hükmü
temizlemiyordu → (a) başarısız doğrulamadan sonra **başka bir alıntının** yeşil hükmü
ekranda kalıyordu, (b) başarılı doğrulamadan sonra eski kırmızı `E_QUOTE_VERIFY`
bildirimi kalıyordu. Düzeltme: `verifyQuote` başında `setError(null)` +
`setVerification(null)`. Aynı “bayat hata” deseni ekranın diğer eylemlerinde de vardı
(`add`, `addNote`, `addFullText`, `addCheck`, `reviewMeaning`, `openMeaning`,
`pickBulkFiles`, `pickManifest`, `runBulkImport`) — hepsi artık eylem başında hatayı
temizler. `runBulkImport` içindeki ölü `setVersions((prev) => prev)` satırı kaldırıldı.

**Açık kayıt (ölçülmedi, değiştirilmedi):** (a) `citationContext` isteği düşerse anlam
panelinde **“Bağlam yükleniyor…”** yazısı kalır (hata bildirimi ayrı kutuda görünür;
panel kendi hatasını göstermiyor); (b) `quoteInput` değişince önceki doğrulama sonucu
silinmiyor — yalnız yeni doğrulama başlarken siliniyor.

## İnceleme ekranı davranış testi — `screens/Review.test.tsx` (2026-10-31)

Önceki turun dürüst sınırı “**diğer ekranların (Review/Search/Cases) davranış testi yok**”
idi. İnceleme ekranı (1116 satır) ürünün amiral gemisi: kabul/ret kararları, alıntı
denetimi ve çelişki değerlendirmesi buradan yazılıyor, ama hiç render edilmemişti.
`api` kısmen mock'landı (`caseList`, `claimList`, `reviewItemList`, `anchorList`,
`documentList`, `reviewOutboxPending`, `contradictionAssessments`, `inTextQuoteCheck`,
`anchorCreate`, `reviewCommit`, `reviewDecide`, `reviewItemCreate`, `reviewSupersede`);
`t()`, `quoteCheckSummary`, `buildReviewTarget`, `canBind` **gerçek** çalışır — test,
sözlükten gelen gerçek etiketlerle sorgular.

**Ölçülen yedi davranış (hepsi ürün kararı):**

1. **Kuyruk sayımı** ek kanıt bekleyenleri “bekleyen” sayar (`pending` +
   `needs_more_evidence` = 3, karar = 2, bildirim = 1) ve **hedef kaydı üretilmiş onaylı
   öğe “yerine geç” listesine girmez**; hedef kimliği karar listesinde rozet olarak görünür.
2. **Kabul, hedef kayıt seçilmeden açılmaz**: kayıt türü yokken düğme kapalı, “iddia”
   seçilince iddia türü de istenir; seçim tamamlanınca kabul **`reviewCommit` ile tek
   işlemde** yazılır (`{kind:"claim", claimText, claimKind}`) ve `reviewDecide("accept")`
   **hiç çağrılmaz** — hedefsiz onay yoluna sessizce düşmediği ölçülür (F08-T08).
3. **Alıntı denetimi seçilen kapsamla koşar** (`documentId: null` → belge seçilince o
   belge) ve **kapsam değişince eski sonuç ekranda kalmaz** (bayat hüküm gösterilmez).
4. **“Kaynağa bağla” yalnız bağlanabilir alıntıda çıkar**: sayfa sınırını aşan eşleşmede
   düğme yerine nedeni (`intext.bindSpansPages`) yazılır; bağlama `anchorCreate`e
   **gerçek offset'lerle** gider (`segmentId`, `charStart/charEnd`, `exactQuote`) ve
   başarılı bağ rozet olarak görünür.
5. **Çelişki adayı iki farklı kaynak ister**: tek kaynakta ekleme kapalı; ikinci kaynak
   birinciye eşitlenince yeniden kapanır; iki farklı kaynakla `reviewItemCreate`
   `sourceAnchorIds: [a1, a2]` alır (tek kaynaklı “çelişki” üretilemez).
6. **Dosya değişince önceki dosyanın alıntı hükmü ve belge kapsamı temizlenir** (bu turda
   ölçülen kusur — aşağıda).
7. **Geçersiz JSON düzeltmesi gönderilmez**: `{bozuk` kaydedilince hata görünür ve
   `reviewDecide` hiç çağrılmaz (bozuk payload yazılmaz).

**Kapı kanıtı (kırmızı→yeşil, ölçüldü).** Testin süs olmadığı **dört mutasyonla**
ölçüldü; her mutasyon **1 failed | 5 passed** (o an 6 test vardı; yedinci test sonradan
eklendi), geri alma `sha256` ile **birebir** (`c5c49299…`):

| Mutasyon | Düşen test | Ölçülen sonuç |
|---|---|---|
| `api.reviewCommit(...)` → `api.reviewDecide(..., target)` | “kabul, hedef kayıt seçilmeden açılmaz…” | 1 failed \| 5 passed |
| `replaceable` filtresinden `&& !i.targetEntityId` kaldırıldı | “kuyruk sayımı … yerine geçmez” | 1 failed \| 5 passed |
| kapsam `onChange`inden `setQuoteCheck(null)` kaldırıldı | “alıntı denetimi seçilen kapsamla koşar…” | 1 failed \| 5 passed |
| `canBind(finding)` → `true` | “yalnız bağlanabilir alıntı düğme alır…” | 1 failed \| 5 passed |

## Ölçülen kusur — dosya değişince **bayat alıntı hükmü** ekranda kalıyordu (2026-10-31)

Test yazılırken ölçüldü: `caseId` değişince `load()` yeni dosyanın iddialarını/öğelerini
getiriyor ama **alıntı denetimi durumu temizlenmiyordu**. Sonuç: avukat başka dosyaya
geçtiğinde önceki dosyanın hükmü (“3 alıntı · 1 birebir … s. 3 · Kira sözleşmesi”)
**ekranda kalıyordu**; daha kötüsü `rv-qscope` seçicisi önceki dosyanın `documentId`ini
taşıdığı için yeni dosyada çalıştırılan denetim **başka dosyanın belgesine daraltılmış**
gidiyordu (`inTextQuoteCheck(caseId=yeni, documentId=eski belge)`) — yanlış kapsam, sessiz.

**Kırmızı ölçüm (düzeltmeden önce):** yeni test
`expected <strong class="small"></strong> to be null` verdi — özet düğümü DOM'da kaldı.

**Düzeltme (`screens/Review.tsx`, +11 satır):** `caseId` değişiminde `quoteCheck`,
`quoteBindings`, `quoteSource`, `quoteScope` temizlenir; **yazılan alıntı metni silinmez**
(kullanıcının girdisidir, yeni dosyada açıkça çalıştırılır). Aynı test artık yeşil ve
yeni dosyada denetimin `documentId: null` ile gittiğini doğruluyor.

**Ölçüm (bu adımdan sonra):** `tsc --noEmit` temiz · `vitest` **518/518** (38 dosya;
511 → **+7**) · `vite build` temiz (**568,57 kB**, `index-BOywGpWz.js`; Vite 500 kB
uyarısı sürüyor — kod bölme kararı **insan**).

**CI `41194857655` — 7/7 YEŞİL (ölçüldü):** `arayüz` **38 dosya / 518 test** (27 s;
tsc + vitest + build — yerel/CI **birebir**), `rust (macos-15)` 4 dk 28 s,
`rust (ubuntu-latest)` 8 dk 53 s, `masaüstü kabuk` 27 s, `belge worker'ı` 47 s,
`SBOM` 24 s, `sözleşmeler` 5 s. Tek commit: `9eb3f64` (test + düzeltme birlikte —
test düzeltme olmadan **kırmızı** olduğu için ayrılamaz).

**Dürüst sınırlar:** jsdom **tarayıcı değildir** — CSS yerleşimi, gerçek Tauri penceresi,
`invoke`/IPC ve **görsel QA yok**. `api` mock'lu olduğu için çekirdek komut yolu (SQL,
kasa, Rust) bu testte koşmaz; onlar Rust testlerinde. Kapsam dışı: kanıt bağı/iddia
ilişkisi **oluşturma** formları, çelişki değerlendirmesinin **kalıcılaşması**, “yerine geç”
eyleminin kendisi, karar geçmişi, iddia oluşturma, klavye gezinmesi. Alıntı denetimi bu
testte **worker'a gitmez** (gerçek PDF/worker uçtan uca F12 canlı testinde). Windows'ta
koşulmadı. **Açık gözlem (ölçülmedi):** `decide(..., "edit")` içinde `edited ?? undefined`
— JSON olarak `null` yazan bir düzeltme, payload'sız “edit” kararı olarak gider; bu
ölçülmedi ve bu turda değiştirilmedi.


## F04-T08 — sözlük taşıması: `components/DualReader.tsx` + `PageMap.tsx` + `lib/reader.ts` + `lib/inventory.ts` (2026-10-31, on ikinci tur)

**Önceki turun açık işi kapandı:** `b1cbb22` + `7b21d99` → CI `41153883057` ve `41154773683`
**7/7 yeşil** (önceki turda doğrulanmıştı; bu turda yeniden koşmadı).

**Neden bu dilim (ölçüldü):** kalan yüzeyin **tamamı** dört dosyadaydı: `components/DualReader.tsx`
(93 Türkçe satır) + `lib/inventory.ts` (32) + `lib/reader.ts` (8) + `components/PageMap.tsx` (3)
= **136 satır**. Import taraması: `DualReader`'ı **`Search.tsx` + `Cases.tsx`**,
`PageMap`'i yalnız `DualReader` import ediyor; **`lib/reader.ts`** ise `DualReader`, `PageMap`,
`Search.tsx` ve `Cases.tsx` tarafından — yani **zaten taşınmış iki ekranın nokta etiketi,
yakınlaştırma alt yazısı ve eski sürüm rozeti hâlâ lib'den** geliyordu (gerçek sızıntı).
`lib/inventory.ts`'i yalnız `DualReader` import ediyor. Dördü **kapalı küme** → birlikte taşındı.

**Yazılanlar**

- `lib/i18n.ts` + **5 bölüm / 200 anahtar** (`readerUi` 122, `inventory` 58, `pageMap` 7,
  `readerLib` 12, `api` 1) → sözlük **1664 → 1864** (`messageKeys()` ile ölçüldü).
  Kapı kapsamı **41 → 46** dosya.
- **Sessiz kırılganlık ölçüldü ve kaldırıldı:** `const paneKey = label === "Sol belge" ? "sol" : "sag";`
  satırı panel kimliğini **görünen metne** bağlıyordu; metin sözlüğe taşınsaydı karşılaştırma
  sessizce `"sag"`a düşecekti (form `id`'leri çakışır, iki panel aynı alanı paylaşır).
  Bu satır **Türkçe harf taşımadığı için harf kapısı onu hiç görmezdi**. Yerine `pane`
  prop'u (`"left" | "right"`) geldi; etiket `t()`den türetiliyor.
- **Etiket haritaları anahtar haritasına çevrildi:** `STRUCTURE_LABELS`/`ATTACHMENT_KIND_LABELS`
  → `STRUCTURE_KEYS`/`ATTACHMENT_KIND_KEYS` (`Record<string, MessageKey>`) + `structureLabel()`;
  `t()` **çağrı anında** çözülür (import anında donma yok). Bilinmeyen anahtar kendi adıyla yazılır.
- **Ayırıcı kararı sürüyor:** `" · "` değerlere gömülmedi; `candidateTitle`, `noteSource`,
  `viewHint` + `rotationSuffix`, `pageMap` alt yazısı, `inventorySummary`, `changeSummary`
  ve ekranın “Seçim: … · karakter …” satırı **parçalardan** kurulur (`join(" · ")` veya şablon).
  `pageButtons*`, `viewHintRest`, `keyboard*` parçaları `<strong>`/`<code>` öğeleri arasına
  `{" "}` ile yerleştirildi (JSX boşluk tuzağı).
- **Ölçülen kusur (belge düzeltmesi):** önceki turların “`api.ts`teki satır **satır sonu
  yorumu**” notu yanlıştı — `lib/api.ts`teki satır `toApiError`nun **kullanıcıya gösterilen**
  yedek iletisiydi (`"Beklenmeyen bir hata oluştu."`, `E_UI_UNKNOWN`). Sözlüğe alındı
  (`api.unexpectedError`) ve `lib/api.ts` **kapıya eklendi**; `main.tsx`teki `"kök düğüm yok"`
  ise gerçekten geliştirici iddiası (kullanıcıya render edilmez) → istisna olarak yazıldı.

**Doğrulama (ölçüldü)**

- **Kırmızı→yeşil (harf kapısı, dört dosya birlikte):** `DualReader`a `_LEAK_DR = "Okuyucu görünümü"`,
  `PageMap`e `_LEAK_PM = "konum haritası"`, `reader.ts`e `_LEAK_R = "yeni üretildi"`,
  `inventory.ts`e `_LEAK_I = "Gömülü paket"` aynı anda → `localization` **1 failed | 8 passed**,
  rapor **dördünü birlikte**:
  `["components/DualReader.tsx:1565","components/PageMap.tsx:9","lib/inventory.ts:60","lib/reader.ts:328"]`;
  geri alındı, `shasum -a 256 -c` **birebir OK** → 9/9.
- **İkinci kapı (iki vaka ayrı ayrı ölçüldü):**
  (a) `runBadge` dönüşü `t("readerLib.oldRunBadge")` yerine **harfsiz** `"eski ayristirma"` →
  `i18n-bindings` **1 failed | 51 passed** (`Expected: "eski ayrıştırma" / Received: "eski ayristirma"`)
  **ve** `localization` kırmızı (sebep harf değil, “kullanılmayan anahtar”).
  (b) `attachmentSummary` dönüşü `t("inventory.noAttachments")` yerine **birebir aynı** `"Ek yok"` →
  `i18n-bindings` **YEŞİL** kaldı (değer eşit), yalnız “kullanılmayan anahtar” kuralı yakaladı —
  bilinen sınır **yeni bir vakayla yeniden ölçüldü** (harfsiz + aynı metin iki kapının da dışında).
- **Yeni 8 test** (`i18n-bindings.test.ts`): önizleme alt yazısı + üç sürüm rozeti; yeniden bağlama
  durumunun **dört vakası**; yapı/ek etiketleri + bilinmeyen anahtarın kendi adıyla yazılması;
  envanter özetleri (ek yok / ek sayısı+boyut / üç parçalı değişiklik izi / iz yok);
  künye satırları + **sıralı** sınır uyarıları + düğme kapısı; **42 parametreli satır `{` bırakmaz**;
  dört dosyanın `t()` anahtarları sözlükte eksiksiz; `toApiError` ham hata metnini sızdırmaz.
- Mevcut `reader` **62** ve `inventory` **14** testi **birebir `.toBe`** karşılaştırıyor ve
  **değişmeden geçti** (76/76, iki test dosyasında `git diff` boş) → metinler byte düzeyinde aynı.
- `tsc --noEmit` temiz · `vitest` **504/504** (36 dosya; 496 → +8) · `vite build` temiz
  (**568,46 kB**; 559,31 → sözlük büyüdü, Vite 500 kB uyarısı sürüyor).
- Taşınmış dört dosyada yorum dışı **0** Türkçe harf satırı. Kalan yüzey: **3 dosyada 1 satır**
  (`main.tsx` geliştirici iddiası, `lib/filename.ts` dosya adı regex'i, `lib/backup-schedule.ts`
  satır sonu yorumu) + sözlüğün kendisi.

**Commit/CI:** `3545f12` (kod, 8 dosya, +791/−221) → **CI `41160138998` 7/7 YEŞİL**: `arayüz`
**36 dosya / 504 test** (tsc + vitest + build, 35 s; yerel/CI **birebir** — aynı derleme özeti
`index-DiHv4aE5.js`, 568,50 kB), `rust (macos-15)` 4 dk 29 s, `rust (ubuntu-latest)` 6 dk 52 s,
`masaüstü kabuk` 41 s, `belge worker'ı` 37 s, `SBOM` 21 s, `sözleşmeler` 5 s. `HEAD == origin/main`.

**Dürüst sınırlar:** F04-T08 kod tarafı **tamam** ama satır hâlâ **🚧**: **görsel QA yok** (Tauri
penceresi hiç açılmadı; iki panelin yeni etiketleri ekranda görülmedi), **DualReader'ın
render/etkileşim testi yok** (eşitlik lib düzeyinde + JSX'te birebir taşımayla sağlandı), Vite
**500 kB** kod bölme kararı **insan** işi, Windows denenmedi. `readerUi` metinleri tek dilde
(Türkçe) — sözlük çeviri katmanı değil, tek kaynak.

**Sıradaki aday:** kalan iş listesindeki kodla ölçülebilir maddeler (F10 izinli argümanlarla CLI,
F16 atomik geri dönüş tatbikatı, F15 benchmark harness genişletmesi) + **Vite kod bölme kararı
(insan)**; F17/F02 Windows, pilot, VoiceOver, notarization insan/donanım bekliyor.

## F04-T08 — sözlük taşıması: `screens/Review.tsx` + `lib/intext.ts` + `lib/reviewTarget.ts` (2026-10-31, on birinci tur)

**Önceki turun açık işi kapandı:** `1949cf5` + `541c962` → CI `41147576596` ve `41148242123`
**7/7 yeşil** (önceki turda doğrulanmıştı; bu turda yeniden koşmadı).

**Neden bu dilim (ölçüldü):** kalan yüzeyin en büyük **kapalı kümesi** İnceleme çevresiydi:
`screens/Review.tsx` (100 Türkçe satır) + metninin bir kısmını taşıyan `lib/intext.ts` (35) +
`lib/reviewTarget.ts` (2) = **137 satır**. Import taraması: `intext`'i **yalnız** `Review.tsx`
(kendi testi dışında) import ediyor; `reviewTarget`'ı `Review.tsx` + **`lib/api.ts`** import
ediyor ama **yalnız tip** (`import type { ReviewTargetInput }` — çalışma zamanı metni yok) →
küme **kapalı** sayıldı, üçü birlikte taşındı. `components/DualReader.tsx` (93) ve
`components/PageMap.tsx` (3) bu dilime **girmedi**: `DualReader`'ı `Search.tsx` ve `Cases.tsx`
de import ediyor (paylaşılan bileşen); ayrı dilim.

**Yazılanlar**

- `lib/i18n.ts` + **3 yeni bölüm / 158 anahtar** (`review` 109, `intext` 45, `reviewTarget` 4)
  → sözlük **1506 → 1664** (`messageKeys()` ile ölçüldü). Kapı kapsamı **38 → 41** dosya.
- **Etiket haritaları sözlükten türetildi:** ekrandaki altı harita (`CLAIM_KIND`, `RELATION`,
  `CLAIM_RELATION`, `ITEM_KIND`, `VERDICT`, `ITEM_STATE`), `intext.ts`teki
  `QUOTE_STATE_LABEL`/`MATCH_KIND_LABEL`/`TEXT_ORIGIN_LABEL` ve `reviewTarget.ts`teki
  `TARGET_KIND_LABEL` artık `t()`den kuruluyor. (Tek dilli ürün: değerler **import anında**
  çözülür, dil değiştirme yok — açık kayıt.)
- `Review.tsx`: başlık (`nav.review`), lead, dosya/iddia formu, iddia listesi + künyesi,
  delil bağı ve **iddia ilişkileri** (iki boş durum, ilişki türleri, gerekçe), **inceleme
  kuyruğu** (özet sayacı, aday formu, çelişki değerlendirmesi, hedef kayıt türü/iddia türü,
  düzenleme, yerine geçme, karar verilmiş listesi) ve **metin içi alıntı denetimi** (kapsam
  seçimi, bulgu kartı, sayfa sınırı notu, eski sürüm rozeti, bağlama düğmesi, denetim
  sınırları) — **125 `t()` çağrısı / 115 benzersiz anahtar**. Üç hata iletisi ve iki
  **denetim metni** (`kullanıcı düzeltmesi`, `kullanıcı onayı`) de sözlükten; değerler birebir.
- `lib/intext.ts`: durum/eşleşme/kaynak etiketleri, özet satırı, sayfa aralığı, bağlanamama
  nedenleri (4), eski sürüm notları (3 biçim), taranan sürüm satırı, sayılmayanlar, kapsam
  satırı — 46 çağrı / 44 anahtar.
- **Ayırıcı kararı sürüyor:** `" · "` parçaları sözlük **değerlerine gömülmedi** (kapı baş/son
  boşluk + çift boşluk yasaklıyor); `positionLabel`, `candidateLabel`, `quoteCheckSummary`,
  `versionsLabel` ve ekrandaki `` `{kapsam} · {sayfa} · {sürüm}` `` satırı `join(" · ")` ile
  **tek yerde** kurulur. Bilinçli istisna: `intext.stateExact` = "Birebir · tek konum" —
  bu bir **etiket metnidir**, ayırıcı değil.

**Doğrulama (ölçüldü)**

- **Kırmızı→yeşil (harf kapısı):** `Review.tsx`e `const _LEAK_SCREEN = "İnceleme kuyruğu";`
  **ve** `intext.ts`e `export const _LEAK_LIB = "Alıntı sayfası";` aynı anda → `localization`
  **1 failed | 8 passed**, rapor **iki dosyayı birlikte**: `["lib/intext.ts:4","screens/Review.tsx:40"]`;
  geri alındı, `shasum -c` **birebir OK** → 9/9.
- **İkinci kapı (ölçüldü):** `intext.ts`te dönüş `t("intext.bindOnlyExact")` yerine
  **Türkçe harf taşımayan** `"Sadece birebir tek konum kaynaga baglanir."` yazıldı →
  `i18n-bindings` **1 failed | 44 passed** (`Expected: "Yalnız birebir tek konum kaynağa
  bağlanır." / Received: "Sadece birebir…"`). Aynı anda `localization` de kırmızıydı ama
  sebep **harf değil**, "kullanılmayan anahtar" (`intext.bindOnlyExact`) — dürüst kayıt:
  harf kapısı harfsiz metni kaçırır, bağ kapısı yakalar.
- **Yeni 7 test** (`i18n-bindings.test.ts`): durum/eşleşme etiketleri; sayfa aralığı + özet
  satırı; konum/aday/eski sürüm satırları (parçalardan **birebir** birleşir); bağlanamama
  nedeni + kapsam + taranan sürüm + sayılmayanlar; `TARGET_KIND_LABEL` eşlemesi; **13
  parametreli satır `{` bırakmaz**; ve **ekran + iki lib'in `t()` çağrıları (175 çağrı /
  163 benzersiz anahtar; Review 125, intext 46, reviewTarget 4) hepsi sözlükte**.
- Mevcut `intext` **13** ve `reviewTarget` **8** testi **birebir `.toBe`** karşılaştırıyor ve
  **değişmeden geçti** (21/21) → metinler byte düzeyinde aynı; `reviewTarget.test.ts`te tek
  satır bile değişmedi.
- `tsc --noEmit` temiz · `vitest` **496/496** (36 dosya; 489 → +7) · `vite build` temiz
  (**559,31 kB**; 552,09 → sözlük büyüdü, Vite 500 kB uyarısı sürüyor).
- Taşınmış üç dosyada yorum dışı **0** Türkçe harf satırı (kapının mantığıyla).
  Kalan yüzey **136 Türkçe satır / 4 dosya** (`DualReader` 93, `inventory` 32, `reader` 8,
  `PageMap` 3) + 4 dosyada satır sonu yorumu (`api.ts`, `backup-schedule.ts`, `filename.ts`,
  `main.tsx`).

**Commit/CI:** `b1cbb22` (kod, 6 dosya, +623/−199) → **CI `41153883057` 7/7 YEŞİL**:
`arayüz` **36 dosya / 496 test** (tsc + vitest + build, 34 s; yerel/CI **birebir**),
`rust (macos-15)` 4 dk 46 s, `rust (ubuntu-latest)` **6 dk 08 s**, `masaüstü kabuk` 31 s,
`belge worker'ı` 37 s, `SBOM` 25 s, `sözleşmeler` 7 s. `HEAD == origin/main`.

**Disk (ölçüldü):** tur başında **4,8 G** (< 5 G eşiği) → güvenli önbellek temizliği (macOS
aerial duvar kağıdı videoları 4,1 G, Chrome `Service Worker/CacheStorage` 821 M, Google
uygulama önbelleği 116 M, cargo registry 368 M) → **10,4 G**; yalnız TS işi koştu (Rust
derlemesi yok); `disk-guard` commit sonrası temiz (**6,9 G** boş).

**Dürüst sınırlar:** `components/DualReader.tsx` (93) + `components/PageMap.tsx` (3) ve
`lib/inventory.ts` (32) + `lib/reader.ts` (8) kaldı → F04-T08 **🚧**. `DualReader` paylaşılan
bileşen (`Search.tsx` ve `Cases.tsx` de kullanıyor). Etiket haritaları **import anında**
`t()` çağırıyor (tek dilli ürün; dil değiştirme yok). Metinler birebir aynı (21 mevcut test
değişmeden geçti), ama **Review ekranının render/etkileşim testi yok** — eşitlik lib
düzeyinde ve JSX'te birebir taşımayla sağlandı; Tauri penceresi açılmadı → **görsel QA yok**;
Windows denenmedi.

**Sıradaki aday:** **`DualReader` kümesi** (`components/DualReader.tsx` 93 +
`components/PageMap.tsx` 3 + paylaştığı `lib/reader.ts` 8 = **104 satır**; `reader.ts`'i
başka ekranlar da kullanıyor — ölçülecek); sonra `lib/inventory.ts` (32). Ardından
F04-T08 kapanışı için Vite 500 kB kod bölme kararı (**insan**).


## F04-T08 — sözlük taşıması: `screens/Providers.tsx` + dört sağlayıcı lib'i (2026-10-31, onuncu tur)

**Önceki turun açık işi kapandı:** `257d3fd` + `901b26e` → CI `41139371524` ve `41140449934`
**7/7 yeşil** (doğrulandı; bu turda ek doğrulama gerekmedi).

**Neden bu dilim (ölçüldü):** kalan yüzeyde en büyük **kapalı küme** Sağlayıcılar çevresiydi:
`screens/Providers.tsx` (110 Türkçe satır) + metninin bir kısmını taşıyan dört lib —
`lib/providers.ts` (42), `lib/arch.ts` (36), `lib/package.ts` (31), `lib/attack.ts` (24) =
**243 satır**. Import taraması: `arch`, `package`, `attack` lib'lerini **yalnız**
`Providers.tsx` (kendi testleri dışında) import ediyor; `lib/providers.ts`'i ayrıca
**`lib/inventory.ts`** import ediyor — ama **yalnız `formatBytes`** (saf yeniden dışa aktarım,
metin yok) → küme **kapalı** sayıldı ve beşi birlikte taşındı. `inventory.ts` bu turda
taşınmadı (kendi metnini taşımaya devam ediyor, açık kayıt).

**Yazılanlar**

- `lib/i18n.ts` + **5 yeni bölüm / 315 anahtar** (`providers` 142, `probe` 65, `arch` 38,
  `attack` 31, `package` 39) → sözlük **1191 → 1506** (`messageKeys()` ile ölçüldü).
- **Modül sabitleri fonksiyona çevrildi:** ekrandaki `AUTH_LABEL` → `authLabel(mode)`,
  `lib/package.ts`'teki `ROLE_LABELS` → `ROLE_KEYS` + `roleLabel(role)`,
  `PROBLEM_LABELS` → `PROBLEM_KEYS` + `problemText`, `PACKAGE_LIMITS` → **`packageLimits()`**
  (sabit harita/sabit metin sözlüğü **import anında** okuyordu — Notlar/Emsal dersinin aynısı;
  `lib/arch.ts`'te 19 kodluk neden haritası da `REASON_KEYS` tablosuna çevrildi).
- `screens/Providers.tsx`: API profili kartı, başlık/lead, "AI kapalı" bildirimi, yetenek
  matrisi (kapı rozeti, `{row.label} · gerekli`, sınırlar), worker paketi (üç sayaç, roller,
  manifestle uyuşmayan/fazla dosya, Tesseract satırı, sınır cümlesi), saldırı testi (fikstür
  özeti + 4 uyarı, vektör kararları, kapatma yolu), mimari denetimi (5 `dt` + yorumlayıcı +
  neden + başlık baytı), CLI kartları (durum rozetleri, 5 `dt`, toplu kullanım yasağı,
  "Bağlantıyı sına"/"İptal", kum havuzu dosyaları, çıktılar) ve **`ResiduePanel`**
  (envanter tablosu 5 sütun, onay kutusu, ölçüm öncesi/sonrası, temizlik, süpürme).
- **Ayırıcı kararı (sürüyor):** `" · "` ve baştaki tek boşluk **değerlere gömülmedi**
  (kapı baş/son boşluk + çift boşluk yasaklıyor); birleştirme kodda tek yerde
  (`join(" · ")`, `{" "}`). Cümle içi ayırıcılar (`{at} · {pages} …`) şablonun parçası —
  metin birebir.

**Doğrulama (ölçüldü)**

- **Kırmızı→yeşil:** `Providers.tsx`e `const _LEAK_SCREEN = "Sağlayıcı profili";` **ve**
  `arch.ts`e `export const _LEAK_LIB = "mimari farklı";` aynı anda → `localization`
  **1 failed | 8 passed**, rapor **iki dosyayı birlikte**:
  `[ "lib/arch.ts:14", "screens/Providers.tsx:87" ]`; geri alındı, `shasum -c` **birebir OK**
  → 9/9.
- **Yeni 6 test** (`i18n-bindings.test.ts`): mimari (rozet/en kötü/özet/uyarı/neden/shebang),
  paket (durum/özet/rol/uyum/uyarı/sınır cümlesi), saldırı (karar/fikstür/skip/ürün/komut/en
  kötü), yoklama (durum/özet/kapsam satırları/kalıntı yaşı/ölçüm özeti/süpürme/yetenek kapısı),
  **10 parametreli satırın hiçbiri `{` bırakmaz**, ve **ekran + dört lib'in `t()` ile çağırdığı
  281 benzersiz anahtarın (295 çağrı) hepsi sözlükte** (dosya bazlı tarama).
- Mevcut `arch` (15), `attack` (26), `package` (18), `providers` (18), `capability` (8)
  testleri **birebir `.toBe`** karşılaştırması yapıyor ve **değişmeden geçti** (yalnız
  `package.test.ts`'te `PACKAGE_LIMITS` → `packageLimits()` çağrısı güncellendi) → metinler
  byte düzeyinde aynı.
- `tsc --noEmit` temiz · `vitest` **489/489** (36 dosya; 483 → +6) · `vite build` temiz
  (**552,09 kB**; 537,32 → sözlük büyüdü, Vite 500 kB uyarısı sürüyor).
- Kalan yüzey **277 Türkçe satır / 11 dosya** (kapının kendi mantığıyla; 1 satırlıklar
  satır sonu yorumu: `api.ts`, `backup-schedule.ts`, `filename.ts`, `main.tsx`).

**Commit/CI:** `1949cf5` (kod, 9 dosya, +1124/−331) · **CI `41147576596` 7/7 yeşil**:
`arayüz` **36 dosya / 489 test** (tsc + vitest + build; yerel/CI **birebir**), `rust (macos-15)`
4 dk 09 s, `rust (ubuntu-latest)` 6 dk 05 s, `masaüstü kabuk` 31 s, `belge worker'ı` 37 s,
`SBOM` 24 s, `sözleşmeler` 7 s. `HEAD == origin/main`.

**Disk:** tur başında **3,6 G** (eşik altı) → güvenli önbellek temizliği (Chrome 355 M,
cargo registry src/cache 326 M, macOS duvar kağıdı videoları 2,0 G, GeoServices/helpd 85 M)
→ **6,2 G**; yalnız TS işi koştu (Rust derlemesi yok); tur sonu `disk-guard` temiz.

**Dürüst sınırlar:** **1 ekran + 1 bileşen** kaldı (`screens/Review.tsx` 100,
`components/DualReader.tsx` 93) + **4 yardımcı lib** (`intext` 35, `inventory` 32, `reader` 8,
`reviewTarget` 2) + `PageMap` 3 → F04-T08 **🚧**. `lib/providers.ts`'i `lib/inventory.ts` de
import ediyor (yalnız `formatBytes`); `inventory.ts` kendi metnini taşımaya devam ediyor.
Tauri penceresi açılmadı → **görsel QA yok** (JSX boşlukları `{" "}` ile açıkça yazıldı ama
ekranda görülmedi). Windows denenmedi.


## F04-T08 — sözlük taşıması: `screens/Precedents.tsx` + üç künye lib'i (2026-10-31, dokuzuncu tur)

**Önceki turun açık işi kapandı:** `edf986b` → CI `41131595392` **7/7 yeşil** (doğrulandı;
macOS işleri `macos-15` migrasyonundan sonra gerçekten koşuyor).

**Neden bu dilim:** kalan yüzeyde en büyük **tek ekran Emsal (136 satır)** ve metninin
**48 satırı** üç yardımcı lib'de duruyordu: `lib/precedents.ts` (26), `lib/precedent-terms.ts`
(15), `lib/precedent-document.ts` (7). ÖLÇÜLDÜ: bu üç lib'i **yalnız** `Precedents.tsx`
(kendi testleri dışında) import ediyor → dördü **kapalı bir küme**; ekranı tek başına taşımak
“temiz görünen ama metni lib'de kalan” dört dosya üretirdi (önceki turların ölçülmüş kusur
sınıfı). Bu turda **dört dosya birlikte** taşındı.

**Yazılanlar:** `lib/i18n.ts` + **4 yeni bölüm, 247 anahtar** (`precedents` 174,
`precedentLib` 37, `terms` 26, `precedentDoc` 10) → sözlük **944 → 1191** (`messageKeys()`
ile ölçüldü). `Precedents.tsx`: sayfa başlığı/lead/üç parçalı ipucu, kütüphane kartı (10 alan
etiketi + 4 yer tutucu + satır künyesi), toplu içe alma (düğmeler, 4 alan, sütun ipucu,
çakışma notu, liste hash'i), toplu korpus dağıtımı (kip, kapı rozeti, gerekçeler, sonuç),
kaynak kullanım koşulu (7 seçenek + 3 etiket + yazılı dayanak uyarısı + sorumluluk notu),
bibliyografya, kullanım notu, tam metin + alıntı doğrulama (aktarma bloğu, 3 seçim kutusu,
uyarılar, koşu etiketi), atıf kontrolü (6 alan + 3 rozet + anlam incelemesi + bağlam) ve
dış bağlayıcılar; 11 hata/dialog metni. **Modül sabitleri fonksiyona çevrildi**
(`EMPTY` → `emptyDraft()`, `MEANING_LABEL` → `meaningLabel(value)`): sabit harita sözlüğü
**import anında** okuyordu (Notlar turundaki `EMPTY_BODY_ERROR` dersinin aynısı).

**Ayırıcı kararı (sürüyor):** `" · "` ve baştaki tek boşluk sözlük **değerlerine** gömülmedi
(sözlük baş/son boşluk ve çift boşluk yasaklıyor); birleştirme kodda tek yerde:
`parts.join(" · ")`, `` ` ${t(...)}` ``. Cümle içi ayırıcılar (`{at} · {pages} sayfa …`)
şablonun parçası olarak kaldı — metin birebir korundu.

**Kapı kapsamı:** `MIGRATED` += 4 → **33** dosya.

**Kanıt (kırmızı→yeşil, ölçüldü):** `Precedents.tsx`e `_leak = "Emsal kütüphanesi"` **ve**
`precedent-terms.ts`e `_LEAK2 = "yeniden dağıtım izinsiz"` aynı anda → `localization.test.ts`
**1 failed | 8 passed**, rapor `["lib/precedent-terms.ts:18","screens/Precedents.tsx:74"]`;
ikisi de geri alındı, `sha256sum -c` **birebir OK** → **9/9**.

**Yeni 7 test** (`i18n-bindings.test.ts`): kullanım koşulu etiketleri; kapsam satırının
**parçalardan birleşmesi** (`join(" · ")` birebir); aktarım sonucu (sayı + hash); **alıntı
durumu cümlesi** (konum + tekrar + eski sürüm eki ile birlikte kurulur); tarama/kaynak/toplu
içe alma etiketleri; kasadan aktarma metinleri (4 engel gerekçesi, özet, 4 uyarı); **ekranda
`t()` ile çağrılan 175 benzersiz anahtarın hepsi sözlükte var** (186 çağrı — bazı anahtarlar
iki yerde). Mevcut `precedents.test.ts` /
`precedent-terms.test.ts` / `precedent-document.test.ts` **birebir** karşılaştırma yapıyor ve
değişmeden geçti → metinlerin byte düzeyinde aynı olduğunun kanıtı.

**Ölçüm:** `tsc --noEmit` temiz · `vitest` **483/483** (36 dosya; 476 → +7) · `vite build`
temiz (**537,32 kB**; önceki 525,36 kB — Vite 500 kB uyarısı sürüyor). Taşınmış dört dosyada
yorum dışı **0** Türkçe harf satırı (kapının kendi mantığıyla ölçüldü).

**Commit/push:** `257d3fd` (8 dosya, +1030/−281) → `origin/main == 257d3fd`.

**CI `41139371524` — 7/7 YEŞİL (ölçüldü):** `sözleşmeler` 6 s · `arayüz`
**36 dosya / 483 test** + tsc + build (30 s) · `SBOM` 30 s · `belge worker'ı` 30 s ·
`masaüstü kabuk` 34 s · **`rust (macos-15)` 4 dk 52 s** · **`rust (ubuntu-latest)` 9 dk**.
Yerel ve CI test sayısı **birebir** (483/483, 36 dosya).

**Dürüst sınırlar:** **2 ekran + 1 bileşen** kaldı (Providers 110, Review 100,
`components/DualReader` 93) + **8 yardımcı lib** (`providers` 42, `arch` 36, `intext` 35,
`inventory` 32, `package` 31, `attack` 24, `reader` 8, `reviewTarget` 2) → F04-T08 **🚧**.
Metinler birebir aynı; Tauri penceresi açılmadı → **görsel QA yok** (JSX parçalarının
boşlukları `{" "}` ile açıkça yazıldı ama ekranda görülmedi). Windows denenmedi.


## F04-T08 — sözlük taşıması: `screens/Cases.tsx` + `lib/ocr.ts` (2026-10-31, sekizinci tur)

**Önceki turun açık işi kapandı:** `c669f53` → CI `41120779239` yalnız iki macOS işi
0 s'de düştü (brownout); bu turda **`ci.yml` `macos-14` → `macos-15`** taşındı (matris
satır 52 + `masaüstü kabuk` satır 74). Önceki turların `ci.yml`'a dokunamama gerekçesi
(başka ajanın staged değişikliği) **ortadan kalktı**: o iş `39a1adb` ile commit edildi,
çalışma ağacı temiz.

**Neden bu dilim:** kalan yüzeyde en küçük ekran **Dosyalar/Cases (60 satır)**; önceki
turlar bu dosyayı başka ajanın OCR dil işi yüzünden bilinçli atlıyordu. Ölçüldü:
`Cases.tsx` metninin bir kısmı **`lib/ocr.ts`**ten geliyor (dil adları: Türkçe/İngilizce/
Almanca/Fransızca) ve o lib'i **yalnız** `Cases.tsx` import ediyor → ikisi birlikte taşındı
(yoksa OCR ipucu taşınmış ekranın dışında Türkçe kalmaya devam ederdi).

**Yazılanlar**

- `lib/i18n.ts` + **82 anahtar** (`cases` 78, `ocrLang` 4) → sözlük **862 → 944**
  (`messageKeys()` ile ölçüldü).
- `screens/Cases.tsx`: sayfa başlığı (`nav.files`), lead (INV-05), liste başlığı/alt satırı
  (`{count} kayıt · {scope}` + `arşiv dahil`/`yalnız aktif`), arşiv onay kutusu, yeni
  dosya/vazgeç, form (başlık/tür/esas/alan + iki yer tutucu + tür seçenekleri
  `labels.caseKind.*`), boş liste (iki durum), satır künyesi (`referans yok`/`alan
  belirtilmedi`), seçili dosya künyesi (yedi `dt`), üç mutasyon düğmesi, ilerleme
  `aria-label`, kaynak alıntılar kartı (başlık/alt satır/boş durum/`title`/okuyucuda aç),
  belgeler kartı (başlık/alt satır/toplu ayrıştırma `title`/belge ekle/boş durum/etiket
  `title` + `aria-label` + yer tutucu/Oku/Ayrıştır/OCR), toplu sonuç bloğu, kodlama
  seçimi (4 seçenek + ipucu), PDF parolası (etiket + yer tutucu) ve dipnot.
  Parametreli: `{count}`, `{scope}`, `{name}`, `{version}`, `{status}`, `{pages}`,
  `{segments}`, `{peak}`, `{succeeded}`, `{requested}`, `{tag}`, `{quote}`, `{title}`,
  `{lang}`. **Ayırıcılar (`" · "`) sözlükte değil kodda**: sözlük baş/son boşluk
  yasaklıyor ve parça birleştirme `parts.join(" · ")` ile tek yerde.
- `lib/ocr.ts`: dört dil adı `ocrLang.*`ten; `DEFAULT_OCR_LANG` ("tur+eng") **kaynak
  sabiti olarak kaldı** (Rust `queue.rs` ve Python `engines.py` aynası; `ocr.test.ts`
  üçünü karşılaştırmaya devam ediyor).
- **Kapı kapsamı:** `MIGRATED` += `screens/Cases.tsx`, `lib/ocr.ts` → **29** dosya.

**Kanıt (kırmızı→yeşil, ölçüldü)**

- `Cases.tsx`e `const _leak = "İnceleme dosyaları";` **ve** `ocr.ts`e
  `export const _LEAK2 = "Türkçe";` aynı anda → `localization.test.ts`
  **1 failed | 8 passed**, rapor iki dosyayı birlikte: `["lib/ocr.ts:16",
  "screens/Cases.tsx:35"]`; ikisi de geri alındı → `sha256sum -c` **birebir OK** → **9/9**.
- **Yeni 3 test** (`i18n-bindings.test.ts`): Dosyalar satırları parametreleri doldurur
  (`listSubtitle` iki kapsamla farklı, `parseSummary`/`batchDetail`/`batchResult` yarım
  `{` bırakmaz, `imported`/`removeTagTitle`/`tagAria` birebir) · OCR ipucu dil adını
  sözlükten alır (`Taranmış sayfalar için OCR (Türkçe + İngilizce)`) · **ekranda geçen
  her `cases.*` anahtarı sözlükte var** (78 anahtar; silinen anahtar ekranı çalışma
  zamanında patlatırdı). `ocr.test.ts` dil adlarını artık `t("ocrLang.*")` ile
  karşılaştırıyor (harfsiz "OCR" sözcüğünü kapı yakalayamaz, bağ testi kapatır).
- **Kendi hatam (test yakaladı, uygulama doğruydu):** anahtar-varlık testini önce
  `t(key)` çağırarak yazdım; parametre isteyen anahtarlar bilinçli olarak hata attığı
  için test kırmızı oldu → `messageKeys()` kümesiyle karşılaştırıldı. Kod değişmedi.

**Ölçüm:** `tsc --noEmit` temiz · `vitest` **476/476** (36 dosya; 473 → +3 net) ·
`vite build` temiz (**525,36 kB**; önceki 522,08 kB — sözlük büyüdü, Vite 500 kB uyarısı
sürüyor) · taşınmış iki dosyada yorum dışı **0** Türkçe harf satırı (betikle).

**Kalan yüzey:** **3 ekran + 1 bileşen** (Precedents 136, Providers 110, Review 100,
DualReader 93) + **9 yardımcı lib** (providers 42, arch 36, intext 35, inventory 32,
package 31, precedents 26, attack 24, precedent-terms 15, precedent-document 7, reader 8)
→ F04-T08 **🚧**. Metinler birebir aynı; Tauri penceresi açılmadı → **görsel QA yok**;
Windows denenmedi.

**CI (bu tur, ölçüldü):** `1bbe35d` + `9f34ac1` → koşu **`41130514700` 7/7 YEŞİL**
(sözleşmeler 7 s · SBOM 26 s · `belge worker'ı` 31 s · `arayüz` **36 dosya / 476 test**
(34 s) · `rust (ubuntu-latest)` 5 dk · **`rust (macos-15)` 7 dk 48 s** ·
**`masaüstü kabuk (cargo check)` 2 dk 8 s**). macOS işleri **ilk kez gerçekten koştu**:
`macos-14` brownout'u (30 Eki 14:00 – 31 Eki 00:00 UTC) `macos-15`e taşınınca bitti.
Yerel/CI test sayısı **birebir** (476/476, 36 dosya) — önceki turlardaki fark başka ajanın
commit edilmemiş `ocr.test.ts` dosyasıydı, artık `39a1adb` ile depoda.

## F04-T08 — sözlük taşıması: `components/Notes.tsx` + `lib/notes.ts` + `lib/vault-input.ts` (2026-10-30, yedinci tur)

**Neden bu dilim:** kalan yüzeyde en küçük ekran **Notes (35)**; `Cases.tsx` (60) hâlâ
başka ajanın OCR dil işinde değişiklik taşıyor → çakışmamak için seçilmedi. **Ölçüldü:**
`Notes.tsx` kendi metnini taşımıyordu ama taslak/revizyon etiketleri, çakışma uyarısı ve
"bilinmeyen kaynak" **`lib/notes.ts`**ten (5 satır) geliyordu ve o lib'i **yalnız**
`Notes.tsx` import ediyor → ikisi birlikte taşındı. Aynı turda **`lib/vault-input.ts`**
(5 satır) de taşındı: o lib'i **yalnız** `screens/Unlock.tsx` import ediyor ve Unlock
**altıncı turdan beri taşınmış** — yani parola hata iletileri taşınmış ekranın dışında
kalıyordu (gerçek sızıntı, mekanik tamamlama).

**Yazılanlar**

- `lib/i18n.ts` + **54 anahtar** (`notes` 49, `vaultInput` 5) → sözlük **808 → 862**
  (`messageKeys()` ile ölçüldü).
- `components/Notes.tsx`: kart başlığı/alt satırı (`{count} not · …`), boş alıntı uyarısı,
  başlık/gövde etiketleri + yer tutucu, üç taslak durumu satırı, düğmeler (taslağı sil,
  notu ekle, düzenle, sil, kapat, taslağı yükle/koru, geri/ileri al, sürüm geçmişi,
  kaydet = `common.save`), `title` metinleri, çakışma bloğu (başlık, ipucu, sayaç,
  iki karar düğmesi, güncel sürüm satırı), revizyon geçmişi (başlık + boş durum) ve alt
  bilgi notu. Parametreli metinler `t(key,{…})`: `{count}`, `{version}`, `{revision}`,
  `{time}`, `{mine}`, `{theirs}`. **`EMPTY_BODY_ERROR` sabiti fonksiyona çevrildi**
  (`emptyBodyError()`) — modül düzeyi sabit sözlüğü import anında okuyordu, hata iletisi
  çağrı anında kurulur.
- `lib/notes.ts`: `DRAFT_STATUS_LABEL` (4) ve `REVISION_ORIGIN_LABEL` (4) sözlükten
  türetilir; `revisionOriginLabel` bilinmeyen kaynağı da sözlükten verir; `CONFLICT_HINT`
  tek kaynak.
- `lib/vault-input.ts`: beş gerekçe sözlükten; kısa parola iletisi
  `t("vaultInput.tooShort", { min: MIN_PASSWORD_LENGTH })` — **sabit metinden çıktığı
  için uzunluk artık iki yerde ayrışamaz** (önce `` `Parola en az ${MIN_PASSWORD_LENGTH} …` ``
  gömülüydü).
- **Kapı kapsamı:** `MIGRATED` += `components/Notes.tsx`, `lib/notes.ts`,
  `lib/vault-input.ts` → **27** dosya.

**Kanıt (kırmızı→yeşil, ölçüldü)**

- `components/Notes.tsx`e `<p>Gözlem notu</p>` → `localization.test.ts` **1 failed |
  8 passed**, rapor `[ "components/Notes.tsx:784" ]`; geri alındı (sha256 **birebir**) → **9/9**.
- `lib/vault-input.ts`e `_LEAK = "parola çok kısa"` → **1 failed | 8 passed**, rapor
  `[ "lib/vault-input.ts:45" ]`; geri alındı (sha256 **birebir**) → **9/9**.
- **`lib/notes.ts` — kapının sınırı bu turda ikinci kez ölçüldü:** `_LEAK = "taslak
  kaydedildi"` sızıntısı **yakalanmadı** (kapı yeşil): metinde `ığüşöçİĞÜŞÇ` yok (bilinen
  sınıf, altıncı turda da yazıldı). Türkçe harf taşıyan `"sürüm geçmişi"` ile aynı deneme
  → **1 failed | 8 passed**, rapor `[ "lib/notes.ts:150" ]`. **Harf taşımayan gömülü
  metin** için ikinci kapı ölçüldü: `idle: t("notes.draftIdle")` yerine düz
  `idle: "Taslak yok."` → `localization` **kırmızı** ("sözlükte kullanılmayan anahtar:
  `notes.draftIdle`") **ve** `i18n-bindings` **kırmızı** (`'Taslak yok.' ≠ 'Taslak yok'`).
  Yani harf kapısının kaçırdığı sınıfı bu dosyada sözlük-bağı testi kapatıyor; **birebir
  aynı metni geri gömmek** ise yalnız "kullanılmayan anahtar" kuralıyla yakalanır
  (değer eşit olduğu için bağ testi yeşil kalır) — açık kayıt.

**Yeni testler (+4):** `notes.test.ts` etiketleri artık sözlükle karşılaştırıyor
(literal metin yerine `t(key)`), `vault-input.test.ts` beş gerekçenin hepsini sözlükten
doğruluyor (parametreli ileti `{` bırakmaz, uzunluğu taşır), `i18n-bindings.test.ts`e üç
test: (1) iki modül sabit haritası + bilinmeyen kaynak + `CONFLICT_HINT` birebir sözlükten,
(2) altı parametreli Notlar satırı (`{mine}/{theirs}/{version}/{revision}/{time}/{count}`)
doluyor ve `{` kalmıyor, (3) beş parola gerekçesi sözlükten + güçlü parola kabul.

**Ölçüm:** `tsc --noEmit` temiz · `vitest` **473/473** (36 dosya; 470 → +3 net) ·
`pnpm build` temiz (**522,08 kB**; önceki 520,11 kB — sözlük büyüdü, Vite 500 kB uyarısı
sürüyor). Taşınmış üç dosyada yorum dışı **0** Türkçe harf satırı (kapının kendi
mantığıyla ölçüldü); kalan yüzey **812 → 767 satır / 25 → 22 dosya**.

**Dürüst sınırlar:** **4 ekran + 1 bileşen** taşınmadı (Precedents 136, Providers 110,
Review 100, DualReader 93, Cases 60 — sonuncusu başka ajanın dosyası) ve **9 yardımcı lib**
kendi metnini taşıyor (providers 42, arch 36, intext 35, inventory 32, package 31,
precedents 26, attack 24, precedent-terms 15, precedent-document 7, reader 8, ocr 3)
→ F04-T08 **🚧**. Metinler birebir aynı; Tauri penceresi açılmadı → **görsel QA yok**;
Windows denenmedi.

**Commit/CI:** aşağıdaki "CI" satırında ölçülen koşu.

## F04-T08 — sözlük taşıması: Ayarlar ekranı + `lib/rollback.ts` (2026-10-30, altıncı tur)

**Önceki turun açık işi kapandı:** `e036ccd` → CI **`41093744784` 7/7 yeşil** (doğrulandı).

**Neden bu dilim:** kalan yüzeyde en küçük ekranlar **Ayarlar (60)** ve **Cases (60)**;
`Cases.tsx` başka ajanın OCR dil işinde değişiklik taşıyor → çakışmamak için **Ayarlar**
seçildi. Ölçüldü: ekranın metninin **17 satırı** `lib/rollback.ts`te ve o lib'i **yalnız**
`Settings.tsx` import ediyor → ikisi birlikte taşındı (yoksa "temiz görünen ama metni
lib'de kalan" dosya kalırdı). `lib/backup-schedule.ts` **bilinçli olarak kapsam dışı**:
tek Türkçe harfi satır **sonu** yorumunda, kapı satır sonu yorumlarını ayıklamıyor.

**Yazılanlar**

- `lib/i18n.ts` + **95 anahtar** (`settings` 76, `rollback` 19) → sözlük **713 → 808**.
- `screens/Settings.tsx`: başlık/lead, Kasa kartı (rozet + kimlik/konum/şema/sürüm),
  güncelleme öncesi yedek bildirimi, geri dönüş kartı (tarama, boş durum, radyo
  rozetleri, onay etiketi, sonuç bloğu), yedek al, otomatik yedek, kullanılmayan
  veriler (GC), geri yükleme, parola, teşhis + **üç hata iletisi** + **üç klasör seçici
  başlığı**. Parametreli metinler `t(key,{…})`: `{version}`, `{count}`, `{size}`,
  `{hash}`, `{dir}`, `{days}`, `{files}`, `{ms}`, `{token}`.
- `lib/rollback.ts`: onay belirteci, rozet, durum satırı, ad uyuşmazlığı uyarısı,
  **altı sınır satırı**, dört düğme gerekçesi ve sonuç cümlesi sözlükten.
  `ROLLBACK_CONFIRMATION` artık `t("rollback.confirmToken")`den türer → arayüz
  tarafında **tek kaynak** (önceden: lib sabiti + ekran etiketi + Rust sabiti).
- **Kapı kapsamı:** `MIGRATED` += `screens/Settings.tsx`, `lib/rollback.ts` → **24** dosya.

**Ölçülen kusur #76 (yanlış sürüm etiketi):** Ayarlar "Sürüm" satırı gömülü
`0.2.0 (pre-alpha)` yazıyordu; uygulama `package.json` **0.1.0** ve kabuk `v0.1.0`
gösteriyor → aynı ürün iki sürüm yazıyordu. Düzeltme:
`import { version } from "../../package.json"` + `settings.versionValue`. Kapıya test
eklendi: Ayarlar sürümü paketten okur, gövdesinde `0.2.0` **yok**. (Kök `0.2.0` ↔
uygulama `0.1.0` uyuşmazlığı **ayrı iş** olarak duruyor; bu tur onu hizalamadı.)

**Kanıt (kırmızı→yeşil, ölçüldü)**

- `lib/rollback.ts`e `_LEAK2 = "doğrulanmadı"` → `localization.test.ts`
  **1 failed | 8 passed**, rapor `[ "lib/rollback.ts:13" ]`; geri alındı → **9/9**.
- `Settings.tsx`e `_leak = "Güncelleme öncesi yedek"` → **1 failed | 8 passed**,
  rapor `[ "screens/Settings.tsx:34" ]`; geri alındı (sha256 **birebir**) → **9/9**.
- **Kapının dürüst sınırı (ölçüldü):** aynı deneme `"Ayarlar ve yedek"` metniyle
  yapıldığında kapı **yeşil kaldı** — o metinde `ığüşöçİĞÜŞÖÇ` yok. Kapı harf tabanlı
  olduğu için Türkçe harf taşımayan gömülü metni kaçırır (bilinen sınıf; `i18n-bindings`
  yalnız **üretilen** metnin sözlükten geldiğini bağlar). Açık kayıt.

**Yeni 5 test:** rozet/durum satırı sözlükten; altı sınır + dört gerekçe + sonuç cümlesi
sözlükten (parametreler dolar, `{` kalmaz); **onay belirteci `commands.rs`teki
`ROLLBACK_CONFIRMATION` sabitiyle birebir** (test Rust dosyasını okur — sözlük kayması
geri dönüşü sessizce öldüremez); Ayarlar parametreli metinleri; Ayarlar sürümü paketten.

**Ölçüm:** `tsc --noEmit` temiz · `vitest` **470/470** (36 dosya; 465 → +5) ·
`vite build` temiz (**520,11 kB**; önceki 515,86 kB — Vite 500 kB uyarısı sürüyor).

**Dürüst sınırlar:** **4 ekran + 2 bileşen** taşınmadı (Precedents 136, Providers 110,
Review 100, DualReader 93, Cases 60, Notes 35) ve **12 yardımcı lib** kendi metnini
taşıyor (providers 42, arch 36, intext 35, inventory 32, package 31, precedents 26,
attack 24, precedent-terms 15, reader 8, precedent-document 7, vault-input 5, notes 5)
→ F04-T08 **🚧**; kalan yüzey **812 satır / 25 dosya** (bir kısmı satır sonu yorumu:
`api.ts`, `main.tsx`, `filename.ts`, `backup-schedule.ts`). Metinler birebir aynı;
Tauri penceresi açılmadı → **görsel QA yok**; Windows denenmedi.

**Commit/CI:** `5697d9e` (6 dosya, +432/−119) push edildi; `HEAD == origin/main`.

- CI **`41107936580`**: **5 iş yeşil** — `arayüz (tsc+vitest+build)` 35 dosya /
  **462 test** (yeni `i18n-bindings` **19**, `localization` **9**), `rust (ubuntu-latest)`,
  `belge worker'ı`, `SBOM`, `sözleşmeler`. **2 iş (rust macos-14 + masaüstü kabuk)
  başlamadan (0 s) düştü** — neden **GitHub macOS-14 brownout'u** (30 Eki 14:00 –
  31 Eki 00:00 UTC; imaj **2 Kasım 2026**'da emekli). Yani CI **kırmızı ama sebep
  altyapı**; bu değişikliğin kapsadığı TS işi **yeşil**. Düzeltme `macos-14` →
  `macos-15`/`macos-latest`; `ci.yml` başka ajanın staged değişikliğiyle **aynı dosyada**
  olduğu için **dokunulmadı** (TEK AJAN KURALI) → sıradaki turların ilk maddesi.
- **Yerel/CI test sayısı farkı (dürüst kayıt):** yerel 470/36 dosya, CI 462/35 dosya;
  fark **başka ajanın commit edilmemiş `src/lib/ocr.test.ts`** dosyası (8 test).

**Dokunulmayanlar:** başka ajanın **18 dosyalık** OCR dil işi (staged) aynen duruyor;
commit path-limited (yalnız bu turun 6 dosyası).

**Disk:** tur başında **5,9 G**, tur sonu **5,6 G**; `disk-guard` temiz.

## F04-T08 — sözlük taşıması: Arama ekranı + iki kapsam lib'i (2026-10-30, beşinci tur)

**Önceki turun açık işi kapandı (kırmızı CI düzeltildi):** dördüncü turun `0696aac`
commit'i CI `40989194507`'de **kırmızıydı** — `arayüz (tsc + vitest + build)` işi
`i18n-bindings.test.ts(172-174) TS2532` ile düştü: `noUncheckedIndexedAccess`
altında `rows[0].label`, `rows[rows.length-1].label` ve `COVERAGE_EMBED_TARGETS[0].label`.
Yani dördüncü turun "tsc temiz" kaydı **yanlıştı** (test dosyası yazıldıktan sonra
tsc koşulmamış). Düzeltme `c94dd30`: indeks erişimleri `?.` ile, üstüne **boş liste
kapısı** (`rows.length > 1`, `COVERAGE_EMBED_TARGETS.length > 0`) → CI
**`41091865894` 7/7 yeşil** (doğrulandı). Hata yerelde **birebir** yeniden üretildi
(`npx tsc --noEmit` → aynı üç satır) ve düzeltmeden sonra temizlendi.

**Neden bu dilim:** kalan ekranların en küçüğü **Arama** (45 Türkçe satır) ama metnin
**32 satırı** iki yardımcı lib'de: `lib/search.ts` (24) + `lib/search-scope.ts` (8).
Ölçüldü: ikisini **yalnız** `Search.tsx` import ediyor (başka ekran yok) → üçü birlikte
taşındı; yoksa "temiz görünen ama metni lib'de kalan" bir dosya kalırdı.

**Yazılanlar**

- `lib/i18n.ts` + **115 anahtar** (`searchFilters` 39, `search` 64, `searchScope` 12)
  → sözlük **598 → 713**.
- `screens/Search.tsx`: başlık `nav.search`dan; kapsam düğmeleri ve kalıcı kapsam
  uyarısı, dosya/metin/kip alanları, filtre etiketleri, etiket çipleri (ipucu dahil),
  iki boş durum, "sonuçlar önceki ayara ait" uyarısı, sonuç ve emsal kartı başlıkları,
  düğme/`title` metinleri, `E_SEARCH_VERSION` ve `E_CLIPBOARD` iletileri sözlükten.
  Parametreli metinler `t(key,{…})`: `{size}`, `{count}`, `{title}`, `{page}`,
  `{segment}`, `{version}`, `{summary}`, `{mode}`, `{query}`, `{label}`, `{position}`,
  `{date}`.
- `lib/search.ts`: tarih rolü / OCR durumu / metin kaynağı etiketleri, filtre açıklama
  satırları, sonuç özeti, ertelenmiş toplamın **dört** durumu, aday penceresi satırı,
  kip etiketleri ve kip ipuçları `t()`den.
- `lib/search-scope.ts`: kapsam etiketleri + uyarıları, künye satırı (`E.`/`K.`/tarih),
  eşleşme kaynağı, sonuç özeti ve **kopyalama metni** — üç satırlık şablon **tek**
  anahtar (`{citation}\n…{snippet}\n(kaynak: emsal kütüphanesi, sürüm {version})`).
- **Kapı kapsamı:** `MIGRATED` += `screens/Search.tsx`, `lib/search.ts`,
  `lib/search-scope.ts` → taşınmış **22** dosya taranıyor.

**Kanıt (kırmızı→yeşil, ölçüldü):** aynı anda `Search.tsx`e
`const _leak = "Arama sonuçları";` ve `search.ts`e `export const _LEAK2 = "eşleşme";`
→ `localization.test.ts` **1 failed | 7 passed**, rapor **iki dosyayı birlikte**:
`[ "lib/search.ts:16", "screens/Search.tsx:49" ]`; geri alındı → **8/8**.

**Yeni 7 test** (`i18n-bindings.test.ts`): kip/filtre etiketleri (bilinmeyen metin
kaynağı sabit metne düşer), filtre satırları (parametreler dolar, `{` kalmaz), sonuç/
toplam/doğrulama sayaç satırları (bayat sorgu sayı göstermez), aday penceresi
(kesildi/tükendi), kapsam + künye + eşleşme kaynağı, emsal özeti + kopyalama şablonu
(**üç satır** korunur), kip ipucunun otomatik çözümü.

**Ölçüm:** `tsc --noEmit` temiz · `vitest` **465/465** (36 dosya; 458 → +7) ·
`vite build` temiz (**515,86 kB**; önceki 510,43 kB — Vite'ın 500 kB uyarısı sürüyor).

**Kendi kusurlarım (testler yakaladı; uygulama doğruydu):** (a) `describeFilters`
türleri `canonicalFilters` yüzünden **sıralı** döndürür — beklentiyi sırasız yazmıştım;
(b) `SearchVerification.windows` zorunlu alanı fixture'da yoktu; (c) "Künye eksik"
vakasında yalnız mahkeme alanını boşaltmıştım, künye numaraları dolu kaldığı için satır
yine yazıldı. Üçü de **test literali** hatasıydı, kod değişmedi.

**Kendi hatam (kayıt):** kanıt için yedek alırken `/tmp/Search.bak` ile `/tmp/search.bak`
macOS'un **büyük/küçük harf duyarsız** biriminde **aynı dosya** oldu → `Search.tsx`
`search.ts` içeriğiyle ezildi. Dosya `git show HEAD:`dan geri alındı ve **39 parça**
birebir (her parça "tam 1 kez bulundu" kapısıyla) yeniden uygulandı; sonuç `tsc`,
`vitest` ve Türkçe harf sayımıyla yeniden doğrulandı. Ders: yedek adı **ayırt edici**
olmalı (`SearchScreen.bak` / `searchLib.bak`).

**Dürüst sınırlar:** hâlâ **5 ekran + 2 bileşen** taşınmadı (Precedents 136, Providers 110,
Review 100, DualReader 93, Cases 60, Settings 60, Notes 35) ve **8 yardımcı lib**
(`providers` 42, `arch` 36, `intext` 35, `inventory` 32, `package` 31, `precedents` 26,
`attack` 24, `rollback` 17) kendi metnini taşıyor → F04-T08 **🚧**. Kalan yüzey
**966 → 889** Türkçe satır (`i18n.ts` hariç, kapının kendi mantığıyla). Metinler
**birebir aynı**; ayırıcılar (`" · "`, `{" "}`) JSX'te kaldı. Tauri penceresi açılmadı →
**görsel QA yok**; Windows denenmedi. `t()` **import anında** çözülür (tek dilli ürün
kararı). `search-scope` kopyalama şablonundaki `\n` sözlük değerinde; test üç satırı
doğruluyor.


## F04-T08 — sözlük taşıması: iş kuyruğu/bütçe kartları + beş yardımcı lib (2026-10-30, dördüncü tur)

**Neden:** önceki turun sıradaki adayı "Search (45) / Settings (60) / Cases (60)" ya da
"küçük aile" idi. Küçük aile seçildi çünkü asıl açık, **taşınmış ekranların metni hâlâ
yardımcı lib'lerden almasıydı**: `Exports.tsx` kapsam cümlelerini `lib/export-coverage.ts`ten,
`Tasks.tsx` hatırlatıcı etiketlerini `lib/reminders.ts`ten, `Redaction.tsx` ilerleme
aşamalarını `lib/parseProgress.ts`ten okuyordu — kapı bu dosyaları taramıyordu.

**Ölçüm (kapının kendi mantığı, yorumlar ayıklanmış):** kalan toplam **1079** Türkçe satır /
37 dosya. Bu dilimin yüzeyi: `lib/jobs.ts` **42**, `components/JobQueueCard.tsx` **19**,
`lib/export-coverage.ts` **17**, `components/WorkerBudgetCard.tsx` **13**, `lib/budget.ts`
**8**, `lib/parseProgress.ts` **7**, `lib/reminders.ts` **7** = **113**.

**Bağ (ölçüldü, varsayılmadı):** `lib/jobs.ts` yalnız `JobQueueCard`'ı besliyor;
`lib/parseProgress.ts` → `jobs.ts` + **`Redaction.tsx`** (taşınmış) + `Cases.tsx`;
`lib/budget.ts` → `WorkerBudgetCard` + `Cases.tsx`; `lib/export-coverage.ts` → `Exports.tsx`;
`lib/reminders.ts` → `Tasks.tsx`. Yani beş lib birlikte taşınınca **üç taşınmış ekranın**
metin kaynağı da sözlüğe girdi.

**Yazılanlar**

- `lib/i18n.ts` + **179 anahtar**: `jobs` (76), `exportCoverage` (30), `budget` (21),
  `jobQueue` (17), `workerBudget` (16), `parseProgress` (12), `reminders` (7).
  Sözlük **419 → 598** anahtar.
- `lib/jobs.ts`: 14 durum etiketi (`succeeded`/`cancelled`/`leased` eski adları dahil),
  **küçük harfli** özet biçimleri (`stateLower` — `toLocaleLowerCase("tr")` çağrısı kalktı,
  biçim sözlükte), tür/engel/eylem etiketleri, iptal·dikkat·kurtarma·yeniden deneme
  cümleleri `t()`den.
- `lib/parseProgress.ts`: 9 aşama etiketi + "Ayrıştırılıyor" + sayaç satırı.
- `lib/budget.ts`: MiB/sn/ms metinleri `t()`den; **ondalık biçimi artık
  `lib/format.ts`** (`formatDecimal`, gruplamasız) — burada `replace(".", ",")` kalmadı.
- `lib/export-coverage.ts`: 10 satır etiketi, özet, 3 rozet + ayrıntı, gömme hedefleri.
- `lib/reminders.ts`: bildirim gövdesi + ilke/etiket haritaları.
- `components/JobQueueCard.tsx`, `components/WorkerBudgetCard.tsx`: tüm başlık, alt yazı,
  tablo başlığı, düğme, boş durum, sınır paragrafı ve `aria-label` sözlükten (JSX içindeki
  `<code>` parçaları korundu; cümle parçaları `subLead/subTail`, `limitLead/Middle/Tail`).
- **Kapı kapsamı:** `MIGRATED` += 7 dosya → taşınmış **19** dosya taranıyor. Ayrıca yeni
  `lib/i18n-bindings.test.ts` (**8 test**): üretilen metnin **birebir sözlükten** geldiğini
  doğrular (kapı yalnız Türkçe *harf* aradığı için `bellek`, `dosya`, `OCR` gibi harfsiz
  sözcükler kaçardı).

**Kanıt (kırmızı→yeşil, ölçüldü)**

- Aynı anda `JobQueueCard.tsx`e `const _leak = "Kuyruk okunamadı";` ve `lib/budget.ts`e
  `export const _LEAK2 = "Bütçe aşıldı";` → `localization.test.ts` **1 failed | 7 passed**,
  rapor iki dosyayı birlikte gösterdi: `[ "components/JobQueueCard.tsx:28", "lib/budget.ts:17" ]`;
  satırlar geri alındı → **8/8**.
- **Kendi kusurum (test yakaladı):** `profileLimits` içindeki "süre" satırından birimi
  (`sn`) düşürmüştüm → `budget.test.ts` **kırmızı** (`"süre 300 sn"` beklenirken
  `"süre 300"`). Sözlük değeri `süre {value} sn` yapıldı → yeşil. Metin taşırken birim
  kaybı sınıfı: **sözlük bağı testi** bunu kalıcı olarak yakalıyor.
- **Ölçüm:** `tsc --noEmit` temiz · `vitest` **458/458** (36 dosya; 450 → +8) ·
  `vite build` temiz (**510,43 kB**; önceki 502,48 kB) · taşınmış 7 dosyada yorum dışı
  **0** Türkçe harf satırı (betikle; toplam kalan **1079 → 966**).

**Dürüst sınırlar:** hâlâ **6 ekran + 2 bileşen** taşınmadı (Precedents 136, Providers 110,
Review 100, DualReader 93, Cases 60, Settings 60, Search 45, Notes 35) → F04-T08 **🚧**.
`lib/providers.ts` (42), `lib/arch.ts` (36), `lib/intext.ts` (35), `lib/inventory.ts` (32),
`lib/package.ts` (31) taşınmış ekranların bazı satırlarını hâlâ besliyor ve kapı o dosyaları
taramıyor. Metinler **birebir aynı** (yalnız kaynak değişti; JSX'teki `<code>` parçaları
korundu, cümle parçaları ayrı anahtarlarda). `formatDecimal` yeni: MiB satırının ondalık
biçimi artık `Intl` üzerinden (önce `String(...).replace(".", ",")`); **100 MiB ve üstünde
tam sayı** kuralı korundu. Sözlük modül düzeyinde kurulduğu için `t()` **import anında**
çözülür (tek dilli ürün kararı). Tauri penceresi açılmadı → **görsel QA yok**; Windows
denenmedi. Vite'ın **500 kB** chunk uyarısı sürüyor (hata değil; kod bölme insan kararı).


## F04-T08 — sözlük taşıması: AI ekranı + aday/kapsam yardımcıları (2026-10-30, üçüncü tur)

**Neden:** kalan iş listesindeki diğer maddeler insan/donanım bekliyor (F17/F02 Windows,
Kimi/Antigravity hesabı, notarization, pilot). Kodla ölçülebilir tek sınıf F04-T08'di.
Sıradaki en küçük ekran **AI** ölçüldü (578 satır / **51** Türkçe satır) ama ekran tek
başına taşınsaydı metnin çoğu iki yardımcı lib'de kalırdı: `lib/candidate.ts` **38**,
`lib/transferScope.ts` **7** Türkçe satır — ikisi de yalnız bu ekran tarafından
kullanılıyor (ölçüldü: başka ekran import etmiyor). Üçü birlikte taşındı.

**Yazılanlar**

- `lib/i18n.ts` + **121 yeni anahtar**: `ai` (63), `candidate` (51), `transferScope` (7).
  Sözlük toplamı **298 → 419** anahtar.
- `screens/Ai.tsx`: başlık `nav.aiReview`dan; tüm alan etiketi, düğme, tablo başlığı,
  uyarı, boş durum, bildirim ve "doğrulamanın sınırları" metni sözlükten. Parametreli
  metinler `t(key,{…})`: `{count}`, `{page}`, `{documents}`, `{segments}`, `{bytes}`,
  `{state}`, `{id}`, `{provider}`.
- `lib/candidate.ts`: durum/etiket/konum/özet/engel metinleri `t()`den;
  `CANDIDATE_KINDS` (tür etiketi + ipucu + **örnek JSON şablonu**) modül düzeyinde
  sözlükten kurulur.
- `lib/transferScope.ts`: kapsam dışı neden etiketleri, "Gönderilmeyen N belge: …" ve
  onay kapsamı satırı sözlükten (`formatSize` çağrısı korunur — biçim tek katmanda).
- **Kapı kapsamı:** `localization.test.ts` `MIGRATED` += `screens/Ai.tsx`,
  `lib/candidate.ts`, `lib/transferScope.ts` → taşınmış **12** dosya taranıyor.

**Kanıt (kırmızı→yeşil, ölçüldü)**

- Aynı anda `Ai.tsx`e `const _leak = "Aday doğrulama paneli";` ve `candidate.ts`e
  `export const _LEAK2 = "geçerli oldu";` → `localization.test.ts` **1 failed | 7 passed**,
  rapor iki dosyayı birlikte gösterdi: `[ "lib/candidate.ts:80", "screens/Ai.tsx:34" ]`;
  satırlar geri alındı → **8/8**.
- Yeni **3 test** (toplam +5 assert grubu): (a) `candidate.ts` etiket/ipucu/şablon
  metinlerinin **birebir sözlükten** geldiği (metin lib'e geri gömülürse kırmızı),
  (b) `transferScope.ts` neden etiketleri + parametreli satırlarda `{` kalmadığı,
  (c) modül düzeyi sabitlerin (`CANDIDATE_KINDS`) sözlükten kurulduğu.

**Test/derleme:** `tsc --noEmit` temiz · `vitest run` **450/450** (35 dosya; 445 → +5) ·
`vite build` temiz (**502,48 kB**; önceki 497,44 kB — sözlük büyüdü, Vite'ın 500 kB
uyarısı **artık tetikleniyor**, hata değil). Taşınmış **12** dosyanın tümünde yorum dışı
**0** Türkçe harf satırı (betikle sayıldı: 12/12).

**Dürüst sınırlar**

- **6 ekran + 4 yardımcı bileşen taşınmadı:** Dosyalar/Cases (60 Türkçe satır), Arama (45),
  İnceleme (100), Emsal (136), Sağlayıcılar (110), Ayarlar (60); `components/DualReader.tsx`
  (93), `Notes.tsx` (35), `JobQueueCard.tsx` (19), `WorkerBudgetCard.tsx` (13). F04-T08
  **🚧 kaldı**. (Ölçüm: yorumlar ayıklanıp Türkçe harf taşıyan **yorum dışı** satır sayıldı;
  önceki turların sayıları ham `grep`ten geldiği için daha yüksekti.)
- Yardımcı lib metinleri hâlâ kendi dosyalarında: `lib/jobs.ts` (42), `lib/providers.ts` (42),
  `lib/reader.ts` (8 — diğer 76 satır yorum), `lib/search.ts` (24), `lib/arch.ts` (36),
  `lib/intext.ts` (35), `lib/reminders.ts` (7), `lib/export-coverage.ts` (17), `lib/attack.ts`
  (24), `lib/rollback.ts` (17) → taşınmış ekranların bazı satırları hâlâ oradan geliyor ve
  kapı o dosyaları taramıyor.
- Metinler **birebir aynı** (yalnız kaynak değişti); tek istisna `AI kapalı.` uyarısının
  JSX bölünmesi (ayırıcı nokta/boşluk JSX'te, cümle sözlükte) — görünür metin aynı.
- Tauri penceresi açılmadı → **görsel QA yok**; Windows denenmedi.
- `CANDIDATE_KINDS` modül düzeyinde kurulduğu için `t()` **import anında** çözülür (sözlük
  `as const`, dil değiştirme yok — tek dilli ürün kararı sürüyor).


## F04-T08 — sözlük taşıması: Kronoloji + Kontrol listesi (+ `lib/checklist.ts`) (2026-10-30, ikinci tur)

**Neden:** önceki turun açık kaydı "9 ekran taşınmadı"ydı. Sıradaki en küçük iki ekran
(Kronoloji 494 satır/37 Türkçe satır, Kontrol listesi 498/33) seçildi; Kontrol listesi
**kendi metnini taşımayan** bir yardımcıya (`lib/checklist.ts`, 23 satır) bağlı olduğu için
o dosya da taşındı — yoksa ekran "temiz" görünürken etiketler lib'de kalırdı.

**Yazılanlar**

- `lib/i18n.ts` + **104 yeni anahtar**: `timeline` (50: tarih rolü 7, kesinlik 6, ilişki 4,
  düğme/etiket/ipucu 33) ve `checklists` (54: durum etiketi 4, durum yardımı 4, kural
  iletisi 5, lisans künyesi 2, katalog/öğe metinleri 39). Sözlük toplamı **298** anahtar.
- `screens/Timeline.tsx`: `DATE_ROLE_LABEL`/`PRECISION_LABEL` haritaları sözlükten türetilir
  (`t()`); başlık `nav.timeline`dan. Tüm düğme, alan etiketi, yer tutucu, uyarı ve boş
  durum metni sözlükten.
- `screens/Checklists.tsx` + **`lib/checklist.ts`**: `CHECKLIST_STATE_LABEL`,
  `CHECKLIST_STATE_HELP`, `MISSING_SCOPE_NOTE`, `validateChecklistEntry` iletileri,
  `checklistLicenseLabel` ve `copiedLabel` artık `t()` ile sözlükten okur. Böylece ekran
  metni ile **yardımcı lib metni tek yerde**.
- **Kapı kapsamı büyüdü:** `localization.test.ts` `MIGRATED` listesine
  `screens/Timeline.tsx`, `screens/Checklists.tsx`, `lib/checklist.ts` eklendi → kapı artık
  **lib dosyalarını da** tarıyor (önceki turun açık kaydı "kapı yalnız ekranları tarıyor"un
  ilk adımı).

**Ölçülen kusur (mevcut kapı yakaladı):** `i18n.test.ts` sözlükte **baş/son boşluk**
bırakmayı yasaklıyor; `checklists.noTemplateMeta` değerini `" · şablon künyesi yok …"`
diye yazmıştım → **1 failed** (`checklists.noTemplateMeta: boşluk`). Ayırıcı (`{" · "}`)
JSX'e taşındı, değer kırpıldı → yeşil. Yani kapı, "metni sözlüğe taşırken biçimi bozma"
sınıfını gerçekten yakalıyor.

**Kanıt (kırmızı→yeşil, ölçüldü)**

- `screens/Timeline.tsx`e geçici `const _leak = "Kronoloji başlığı";` →
  `localization.test.ts` **1 failed | 7 passed**, rapor:
  `expected [ 'screens/Timeline.tsx:506' ] to deeply equal []`; satır geri alındı → **8/8**.
- Aynı anda `lib/checklist.ts`e `export const _LEAK2 = "İncelenen kapsam";` →
  rapor iki dosyayı birlikte gösterdi (`lib/checklist.ts:111` + Timeline satırı) → lib
  kapsamı **ölçülerek** doğrulandı.

**Test/derleme:** `tsc --noEmit` temiz · `vitest run` **445/445** (35 dosya; +3:
sözlük bağı 2 + parametreli sayaç 1) · `vite build` temiz (**88** modül, 497,44 kB).
Dokuz taşınmış dosyanın **tümünde** (`App`, `Unlock`, `Workspace`, `Tasks`, `Exports`,
`Redaction`, `Timeline`, `Checklists`, `lib/checklist.ts`) yorum dışı **0** Türkçe harf
satırı (betikle sayıldı: 9/9 temiz).

**Dürüst sınırlar**

- **7 ekran taşınmadı:** Dosyalar/Cases, Arama, İnceleme, Emsal, AI, Sağlayıcılar, Ayarlar.
  F04-T08 **🚧 kaldı**.
- Yardımcı lib metinleri hâlâ kendi dosyalarında: `lib/jobs.ts` (80 Türkçe satır),
  `lib/reader.ts` (84), `lib/providers.ts` (77), `lib/search.ts` (61), `lib/arch.ts` (52),
  `lib/candidate.ts` (47), `lib/intext.ts` (45), `lib/precedents.ts` (41),
  `lib/attack.ts` (41), `lib/rollback.ts` (30), `lib/export-coverage.ts` (30). Yani
  taşınmış ekranların bazı satırları hâlâ bu lib'lerden geliyor; kapı onları taramıyor.
- Metinler **birebir aynı** (yalnız kaynak değişti) → görsel fark beklenmiyor; Tauri
  penceresi açılmadı → **görsel QA yok**. Windows denenmedi.
- `t()` modül yüklenirken değil **çağrı anında** çalışır; `CHECKLIST_STATE_LABEL` gibi
  modül düzeyi sabitler import anında çözülür (sözlük `as const`, dil değiştirme yok —
  tek dilli ürün kararı sürüyor).

## F04-T08 — sözlük taşıması: Görevler, Çıktılar, Maskeleme (2026-10-30)

**Neden:** F04-T08'in açık kaydı "11 ekran taşınmadı"ydı ve taşıma mekanik olduğu
için sürekli erteleniyordu. Bu turda üç ekran **birebir metinle** sözlüğe taşındı
(metinler değişmedi; yalnız kaynakları tek yere alındı).

**Yazılanlar**

- `lib/i18n.ts`: yeni `tasks` (26), `exports` (27) ve `redaction` (37) bölümleri +
  `common` içine `case/noCase/none/save/select`. Parametreli metinler
  (`{count}`, `{page}`, `{scanned}`, `{files}`) `t(key, params)` ile doldurulur —
  eksik parametre yine **hata atar** (yarım cümle gösterilmez).
- `screens/Tasks.tsx` (30 değişiklik), `screens/Exports.tsx` (29),
  `screens/Redaction.tsx` (39): tüm gömülü metin, etiket, düğme, uyarı ve hata
  iletisi sözlükten geliyor.
- **Yeni `lib/filename.ts`** (`fileStem`): dışa aktarma dosya adı gövdesi. Ekranda
  kalan **tek Türkçe harf kümesi** buydu (`/[^\w\- ığüşöçİĞÜŞÖÇ]+/g`) ve kapı onu
  "gömülü metin" sayacaktı; yardımcı saf fonksiyona taşındı, davranış birebir.
  4 birim testi (Türkçe harf korunur, izinli küme dışı karakter kalmaz, tire/alt
  çizgi/boşluk korunur, boş başlık boş gövde verir).

**Kapı genelleştirildi (ölçülen kusur sınıfı kapandı)**

- Eski kapı taşınmış ekranlarda **sabit bir metin listesi** arıyordu
  (`"Kasa açık"`, `"Kasa kilitli"`, …) → yeni bir ekranda yeni bir metin sızarsa
  **sessiz** kalırdı (aynı sınıf #62'de yorumlarda yaşanmıştı).
- Yeni kural: `MIGRATED` listesindeki her dosyada, **yorumlar ayıklandıktan sonra
  Türkçe harf (`ığüşöçİĞÜŞÖÇ`) bulunamaz**. Gömülü Türkçe metin = kırmızı; sözlük
  anahtarı (`t("tasks.listTitle")`) = temiz.
- **Kanıt (kırmızı→yeşil, ölçüldü):** `Tasks.tsx`e geçici olarak
  `const _leak = "Görev listesi";` eklendi → `localization.test.ts`
  **1 failed | 7 passed**; satır geri alındı → **8/8 yeşil**. Dedektör ayrıca
  "canary" testiyle kanıtlandı (`Görev listesi` yakalanır, `t(...)` yakalanmaz,
  yorumdaki Türkçe yakalanmaz).
- Kapsam: `App.tsx`, `Unlock.tsx`, `Workspace.tsx`, `Tasks.tsx`, `Exports.tsx`,
  `Redaction.tsx` — altısında da **0** Türkçe harf (ölçüldü).

**Test/derleme:** `tsc --noEmit` temiz · `vitest run` **442/442** (35 dosya; +5:
`filename` 4 + canary 1) · `vite build` temiz (**88** modül, 492,62 kB).

**Dürüst sınırlar**

- Sözlüğe **9 ekran taşınmadı**: Dosyalar/Cases, Arama, İnceleme, Emsal, AI,
  Sağlayıcılar, Ayarlar, Kronoloji, Kontrol listesi. F04-T08 **🚧 kaldı**.
- Yardımcı **lib metinleri** hâlâ kendi dosyalarında: `lib/reminders.ts`
  (`REMINDER_TEXT`, `REMINDER_POLICY_LABEL`, `reminderLabel`) ve
  `lib/export-coverage.ts` (kapsam satırları/uyarı cümleleri). Yani "Görevler" ve
  "Çıktılar" **ekran dosyaları** taşındı; bu iki ekranın bazı satırları hâlâ lib'den
  geliyor. Kapı bu dosyaları taramıyor (yalnız `MIGRATED` ekranları).
- Metinler **birebir aynı**: davranış değişmedi, görsel fark beklenmiyor; Tauri
  penceresi açılmadı → **görsel QA yok**. Windows denenmedi.
- `fileStem` davranışı eskisiyle aynı (Türkçe harf korunur, diğerleri `_`); dosya
  adı çakışması/uzunluk sınırı bu yardımcının işi değil.

## Ayrıştırma ayarları yeniden denemede korunur (2026-10-28, F04-T07 kapanışı — kusur #58)

**Neden:** 2026-10-28 turu F04-T07'yi "yeniden deneme gerçekten çalışıyor" diye
kapatmıştı; ama ölçülen sınır şuydu: *"yeniden deneme **varsayılan ayarlarla**
koşar (OCR kapalı, kodlama `auto`); özgün OCR/parola iş satırında saklanmaz."*
Bu, "çalışıyor gibi görünen düğme"nin daha sessiz bir biçimidir: düğme gerçekten
çalışır, **ama başka bir iş yapar**.

- **ÖLÇÜLEN KUSUR #58 (işlevsel, sessiz yanlış çıktı):** `job_retry`, `run_parse`a
  `ParseOptions { ocr: None, ocr_lang: None, text_encoding: None }` veriyordu;
  kullanıcının seçtiği ayarlar hiçbir yere yazılmıyordu. Ölçüm (gerçek kasa +
  gerçek worker + **metin katmanı olmayan** fikstür `scanned-page.pdf`, 1 sayfa):
  - OCR **açık** koşu → **1 sayfa / 1 segment**, metin `MADDE 1 / Kira
    sozlesmesi 2026 / Odeme yapilmadi.`
  - **varsayılan** (OCR kapalı) koşu → **1 sayfa / 0 segment**, metin **boş**,
    yalnız uyarı: *"sayfa 1: metin katmanı yok (OCR gerekli)"*.
  Yani taranmış bir belgede yeniden deneme, kullanıcıya "başladı" diyor ve
  **metinsiz** bir sonuç üretiyordu; iş yine `completed` görünüyordu.
- **Şema (migration 0023):** `jobs.parse_ocr`, `parse_ocr_lang`,
  `parse_text_encoding`, `parse_requires_password`. Yol **`ALTER TABLE ADD
  COLUMN`** — tablo yeniden yazılmaz (0021'de ölçülen FK/CASCADE tuzağı
  tekrarlanmaz). `parse_ocr IS NULL` = "bu işte ayar kaydı yok" (0023 öncesi
  işler); varsayılan **uydurulmaz**.
- **Parola saklanmaz:** yalnız `parse_requires_password` bayrağı yazılır.
  Parolayı iş satırında tutmak onu kasa kilidinin dışına çıkarırdı. Bayrak
  `true` ise `job_retry` işi **kendiliğinden başlatmaz**:
  `skipped="password_required"`, satır `failed` kalır (asılı `queued` yok),
  arayüz "parolayı Dosyalar ekranından girin" der.
- **Çekirdek (`crates/storage/src/queue.rs`):**
  `set_job_parse_options` / `job_parse_options`. Kapılar: iş var olmalı,
  `parse_document` türünde olmalı (`E_JOB_OPTIONS`), dil/kodlama **biçim**
  denetiminden geçer (harf/rakam/`+`/`-`/`_`, dil ≤64, kodlama ≤40) — serbest
  metin (yol, belge adı) satıra yazılmaz. Kira aranmaz: bu bir sonuç değil,
  isteğin kendi kaydıdır. `retry_failed_job` ayarları **silmez**.
- **Tauri (`apps/desktop/src-tauri/src/commands.rs`):**
  - `run_parse`, işi sahiplendikten sonra **uygulanan** ayarları (OCR, dil,
    **etkin** kodlama) satıra yazar; yazım ikincildir (düşerse ayrıştırma
    düşmez, yeniden deneme "kayıt yok" görür ve bunu söyler).
  - `plan_retry` artık `RetryPlan { job, versionId, options, skipped }` döner:
    ayarları okur, parola bayrağını **geçişten önce** denetler, denetime
    `optionsRestored` (yalnız bayrak) yazar.
  - `retry_parse_options` (**saf**) kayıtlı ayarı `ParseOptions`a çevirir;
    kayıt yoksa varsayılan + `restored=false`.
- **Arayüz:** `retryOutcomeLine` kaynağı yazar — *"kaynak: kaydedilmiş ayarlar ·
  OCR açık (tur), kodlama auto"* ya da *"kaynak: varsayılanlar (özgün ayar bu
  işte kayıtlı değil)"*; `password_required` için ayrı dürüst satır. `applied`
  tipi `restored` taşır.
- **ÖLÇÜM (gerçek kasa + gerçek Python worker + tesseract 5.5.3, M2;
  `retry_reuses_the_recorded_ocr_setting_on_a_scanned_document`, `--ignored --nocapture`;
  2026-11-06'dan beri CI'da da koşuyor):**
  `1) OCR açık: 1 sayfa / 1 segment` · `2) varsayılan (eski davranış): 1 sayfa /
  0 segment, metin ""` · `3) kayıtlı ayar (yeni davranış): 1 sayfa / 1 segment`,
  metin ilk koşuyla **aynı**.
- **Fikstür:** `fixtures/synthetic/scanned-page.pdf` (1 sayfa, **33.380 bayt**,
  yalnız görüntü; `get_text()` boş). Üretici `generate.py::build_scanned_pdf`
  — diğerlerinden farklı olarak **PyMuPDF** ister (glif çizimi + 300 dpi
  raster); dosya depoda durduğu için testler üretimi koşmaz (ADR-05).
- **Test:** `cargo test -p dim-storage` **369/369** (+3: yaz/oku + biçim kapısı
  + yeniden deneme ayarı silmez) ve entegrasyon 8/8 (5 ignored); tauri lib
  **29 geçti / 5 ignored** (+2 saf/plan testi, +1 gerçek ölçüm); Web
  `tsc --noEmit` temiz, `vitest run` **413/413** (+2 `jobs` iddiası: kaynak
  satırı ve `password_required`). Clippy `-p dim-storage --all-targets` ve tauri
  `--all-targets` `-D warnings` temiz; rustfmt iki manifest temiz.
- **Commit/CI:** `db118fb` → CI **`40724481987` 7/7 yeşil** (sözleşmeler,
  arayüz tsc+vitest+build, rust macos-14 + ubuntu-latest, masaüstü kabuk,
  belge worker'ı, SBOM).
- **Dürüst sınırlar:** 0023 öncesi işlerde ayar **kayıtlı değildir**; yeniden
  deneme varsayılanlarla koşar ve arayüz bunu yazar (sessizce "aynı iş"
  denmez). Parola ile açılmış iş **elle** yeniden ayrıştırılmalıdır. Maskeleme
  işi ayar taşımaz (uydurulmuş istek üretilmez; davranış değişmedi). Kodlama
  ayarı yalnız düz metin belgelerde etkilidir (PDF/DOCX'te `auto`ya düşer) ve
  içe aktarma bugün **UTF-8 olmayan `.txt`ü kabul etmiyor** — bu yüzden
  `windows-1254` gibi bir kodlama seçimi ürün yolunda henüz kullanılamıyor
  (ayrı iş: `detect_kind` yalnız geçerli UTF-8 metni tanıyor). Tauri penceresi
  açılmadı → yeni satırın **görsel QA'si yok**. Windows'ta denenmedi.


## Merkezi sözlük ve biçimlendirme katmanı (2026-10-28, F04-T08 — kısmi)

**Neden:** şartname F04-T08 "Türkçe metinleri merkezi sözlüğe taşı; tarih/sayı
gösterimini veri türünden ayır" diyor. Ölçüm, ikinci yarısının **hiç
yapılmadığını** ve arayüzde üç ayrı biçimin yan yana yaşadığını gösterdi.

- **ÖLÇÜLEN KUSUR #54 (tutarsız biçim):** aynı bayt değeri üç ayrı yerde üç ayrı
  biçimde yazılıyordu — `providers.ts` `"1,5 KiB"` (virgül, doğru), `Settings.tsx`
  ve `Ai.tsx` `(b/1024).toFixed(1) + " KB"` (**nokta**), `reader.ts`
  `toFixed(1) + " MB"`. Türkçede ondalık ayracı virgüldür; ayrıca 1024'e bölen
  birim `KB` değil `KiB`'dir. Aynı ekranda "1.5 KB" ile "1,5 KiB" birlikte
  görünüyordu.
- **ÖLÇÜLEN KUSUR #55 (uydurma boyut):** `reader.ts` küçük önizlemeyi
  `Math.max(1, Math.round(b/1024))` ile **1 KB tabanına** yuvarlıyordu; 20 baytlık
  bir önizleme kullanıcıya "1 KB" görünüyordu. Kullanıcıya olmayan bir boyut
  söylenmez (ürün değişmezi: "ölçülmeyen değer uydurulmaz").
- **ÖLÇÜLEN KUSUR #56 (gün kayması sınıfı):** takvim tarihi `new Date("2026-01-01")`
  ile ayrıştırılırsa **UTC** gece yarısı olur; eksi saat diliminde gün bir önce
  kayar. Ölçüm (Node 22, `America/New_York`): naif ayrıştırma **31.12.2025**,
  yerel kurulum **01.01.2026**; `Europe/Istanbul`'da ikisi de 01.01.2026 (kusur
  +03'te görünmez). Hukuki tarihte bir gün kayması kabul edilemez.
- **Kapanan kusur #57 (bayat etiket):** kenar çubuğu gömülü `"v0.1.0 · F02"`
  yazıyordu; uygulama F04'te. Artık sürüm **tek kaynaktan** (`package.json`) gelir.

**Yazılanlar**

- **`src/lib/i18n.ts` (yeni, tek sözlük):** `tr` ağacı `as const`; `MessageKey`
  yaprak anahtar birleşimi → yazım hatası **derleme hatası**. `t(key, params?)`
  `{ad}` yer tutucusunu doldurur; **eksik parametre hata atar** (ekranda yarım
  cümle görünmez). `messageKeys()` denetim/test için.
- **`src/lib/format.ts` (tek biçimlendirme katmanı):** `formatDateTime` (anlık
  zaman), **`formatLegalDate`** (takvim tarihi: `23.10.2026`, `10.2026`, `2026` —
  eksik gün uydurulmaz, zaman bileşeni taşıyan değer "tarih biçimi
  desteklenmiyor" döner), `formatUnixSeconds` (0/negatif → "—", 1970 uydurulmaz),
  `formatNumber`, `formatPercent`, **`formatSize`** (bayt/KiB/MiB, virgül),
  `formatDuration`. `formatTimestamp` geriye uyum için aynı fonksiyondur.
- **Taşınan ekranlar (tam):** `App.tsx` (gezinme + kabuk + "hazır değil" ekranı),
  `screens/Unlock.tsx` (kasa açma/oluşturma/kurtarma, 40+ metin),
  `screens/Workspace.tsx`. Etiket haritaları (`CASE_KIND_LABEL`,
  `SENSITIVITY_LABEL`, `AI_POLICY_LABEL`) artık sözlükten **türetilir**.
- **Biçimlendirme çağrı yerleri tek katmana alındı (7 dosya):** `arch.ts`,
  `precedents.ts`, `providers.ts` (`formatBytes` = `formatSize`), `reader.ts`,
  `rollback.ts`, `Ai.tsx`, `Precedents.tsx`, `Providers.tsx`, `Settings.tsx`.
  `src` altında `toLocaleString`/`new Intl`/`"tr-TR"` **yalnız** `lib/format.ts`'te.
- **`src/lib/localization.test.ts` (yeni kapı):** (a) biçimlendirme başka dosyaya
  sızarsa, (b) sözlükte kullanılmayan anahtar kalırsa, (c) taşınmış ekranlara
  gömülü metin geri gelirse, (d) kabukta gömülü sürüm etiketi olursa **kırmızı**.

**Commit/CI:** `4d5c2da` → CI **`40605471296` 7/7 yeşil** (sözleşmeler, arayüz
tsc+vitest+build, rust macos-14 + ubuntu-latest, masaüstü kabuk, belge worker'ı,
SBOM). `HEAD == origin/main`; `git status`ta yalnız iki `Cargo.lock` (başka ajanın,
dokunulmadı).

**Test**

- Web `tsc --noEmit` temiz · `vitest run` **413/413** (30 dosya; önceki 384 → +29:
  `i18n` 6, `format` 19, `localization` 4) · `vite build` temiz (83 modül, 698 ms).
- Biçim testleri **iki saat diliminde** koşuldu: `TZ=UTC` 23/23 ve
  `TZ=America/New_York` 33/33 (takvim tarihi kaymıyor).
- Ölçüm/kanıt: 20 bayt → `"20 bayt"` (eskiden "1 KB"); 1.536 bayt →
  `"1,5 KiB"`; 0 saniye → `"—"`.

**Dürüst sınırlar**

- Sözlüğe **11 ekran taşınmamıştı** (Dosyalar/Cases, Arama, İnceleme, Emsal, Maskeleme,
  Çıktılar, AI, Sağlayıcılar, Ayarlar, Kronoloji, Görevler, Kontrol listesi).
  **2026-10-30 itibarıyla 9 ekran kaldı**: Maskeleme, Çıktılar ve Görevler taşındı
  (bkz. yukarıdaki "F04-T08 — sözlük taşıması" bölümü). F04-T08 hâlâ **🚧**;
  kalan taşıma mekanik ama dosya dosya yapılmalı.
- Sözlük **tek dilli**: dil değiştirme düğmesi yok, ürün Türkçe sabit. Sözlüğün
  değeri çeviri değil, **tek kaynak + derleme zamanı anahtar denetimi**.
- `package.json`/`tauri.conf.json`/`Cargo.toml` sürümü hâlâ **0.1.0**, F04 belgesi
  `v0.3.0` diyor; sürüm yükseltmesi (updater/SBOM'u etkiler) bu turda **yapılmadı**
  — kenar çubuğu artık paket sürümünü gösterdiği için ekranda "v0.1.0" yazar.
- Tauri penceresi açılmadı → sözlükten gelen metinlerin **görsel QA'si yok**
  (metinler birebir aynı; yalnız kaynak değişti).
- `formatLegalDate` bugün **çağrılmıyor**: takvim tarihi alanları (F05+ belge
  tarihleri) geldiğinde kullanılacak; şimdilik altyapı + test.

## Yeniden deneme gerçekten çalışıyor (2026-10-28, F04-T07 kapanışı)

**Neden:** şartname F04-T07 "gerçek aşama, sayım, iptal ve **yeniden deneme**
denetimlerini sun" diyor. Önceki turun açık kaydı "arayüzde yeniden deneme
denetimi gerçek mi?" sorusuydu; **ölçüldü: değildi**.

- **ÖLÇÜLEN KUSUR #52 (işlevsel, kritik):** `job_retry` yalnız
  `retry_failed_job` + `append_audit` çağırıyordu (12 satır). Kuyrukta **arka
  plan yürütücüsü yok**: `claim_job_by_key` yalnız `document_parse`,
  `prepare_redaction` ve `documents_parse_pending` içinden çağrılıyor. Yani
  düğme `failed → queued` yazıyor, iş **sonsuza kadar "Bekliyor"** kalıyordu;
  arayüz mesajı "yeni deneme numarası açılacak" diyordu ama hiçbir deneme
  açılmıyordu — kullanıcının en çok istemediği "çalışıyor gibi görünen düğme".
- **Düzeltme — çekirdek:** yeni `Database::job_idempotency_key(job_id)`; iş
  satırı hangi girdiye ait olduğunu buradan çözer (arayüze **verilmez**).
- **Düzeltme — Tauri:** `job_retry` artık **async** ve iki aşamalı:
  - **A (`plan_retry`, kısa kilit):** `failed → queued`, deneme bütçesi sıfır,
    `parse:<sürüm>` anahtarından sürüm çözümü, denetim
    `{state, jobType, started}` (metin/ad/yol yok).
  - **B (kilitsiz):** `run_parse` `spawn_blocking` ile **gerçekten koşar**;
    arayüz iş parçacığı beklemez, ilerleme `parse-progress` olayı **ve**
    `jobs.progress_*` sütunlarından gelir.
  - **Erken düşüş kapısı:** `prepare_parse` artık gövdeyi sahiplenmeden
    **önce** okur; sürüm/blob yoksa iş `queued` kalır ve `finalize_failed_retry`
    satırı `failed` yazar — "Sırada"da asılı kalmaz. Satır `running` ise (başka
    bir yürütücü sahiplendi) **dokunulmaz**.
  - **Bilinçli sınır:** maskeleme işi otomatik **başlatılmaz**
    (`skipped="type_not_runnable"`): terimler/bölgeler iş satırında saklanmaz,
    uydurulmuş bir istekle yeniden maskelemek yanlış çıktı üretirdi.
- **Arayüz:** `JobRetryView` (`started`, `skipped`, `versionId`, `applied`);
  `retryOutcomeLine` "sıraya alındı" ile "başladı"yı **ayırır** ve uygulanan
  ayarı yazar ("OCR kapalı, kodlama auto"). `shouldPollQueue` sayesinde
  yeniden denemesi başlayan iş terminal olana kadar kart 1,2 sn'de bir tazelenir
  (`jobIsTerminal` eski `succeeded`/`cancelled` adlarını da tanır).
- **YAN BULGU #53 (ölçüldü, test kırığı):** `ParsePool::acquire_noticing`
  `Some(süre)`yı yalnız **bildirim eşiği (150 ms)** aşıldığında döndürüyordu;
  yani "sıraya girdi mi" sorusu zamanlamaya bağlıydı. Yüklü makinede
  `large_document_runs_alone` bu yüzden düştü (100 ms bekleyen büyük iş
  `None` aldı). Artık `Some` = **kapı en az bir kez kapalıydı**; test sabit
  100 ms uyku yerine "büyük iş beklemeye girdi" kapısıyla ilerliyor.
- **ÖLÇÜM (gerçek kasa + gerçek Python worker, debug, Apple M2;
  `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --lib retrying -- --ignored --nocapture`):**
  **2026-11-06'dan beri `DIM_WORKER_PYTHON` gerekmiyor** (ürün de test de depo
  venv'ini kendiliğinden bulur: `dim_ingest::worker::dev_python_for_worker`);
  `retrying_a_failed_parse_job_really_parses_the_document`
  → **4 sayfa, 4 segment, 1,21 s**, kareler `start → open → pages ×4 → store ×2`,
  iş **`completed`**, `progress_stage=store`, `attempt_count=1` (yeniden
  deneme gerçekten yeni bir denemedir).
- **Test:** `cargo test -p dim-storage --lib queue::` **28/28**; tauri lib
  **27 geçti / 4 ignored** (+3: girdi çözümü, plan, gerçek ölçüm); Web
  `tsc --noEmit` temiz, `vitest run` **384/384** (+2).
- **Dürüst sınırlar:** yeniden deneme **varsayılan ayarlarla** koşar (OCR
  kapalı, kodlama `auto`); özgün istekteki OCR/parola iş satırında saklanmaz →
  taranmış belgede OCR'sız deneme boş metin üretebilir (uyarı olarak görünür).
  Parola korumalı belge yine `blocked` olur; parola belge ekranından girilir.
  Maskeleme yeniden denemesi otomatik başlamaz. Tauri penceresi açılmadı →
  düğme/mesaj satırının **görsel QA'si yok**. Arka plan görevi pencere kapansa
  da sürer; kasaya yazma `commit_parse` kapısından geçer (kasa değiştiyse
  yazmaz). Ölçüm tek makine + kurgu belge.


## Doğrulama

`cargo test -p dim-storage --lib` — **338** test (iş kuyruğu 28, canlı sayaç 6 yeni).
`cargo test -p dim-ingest --lib` — **44** test (worker 22; ilerleme ayrıştırma/sınır 5).
`cargo test -p dim-ingest --test worker_progress` — **2** test (gerçek Python worker,
4 sayfalık kurgu PDF: `open 0/4` + `pages 1..4/4`).
`cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --lib` — **15** test
(+1: `JobProgressSink` gerçek bellek içi kasayla kuyruk satırına yazıyor).
Python `pytest workers/document/tests` — **140 passed, 1 skipped** (+7 ilerleme testi).
Web `tsc --noEmit` + `vitest run` — **362** test (+11 `parseProgress`, +3 kuyruk
sayaç satırı), `vite build` yeşil.
clippy: `-p dim-ingest` ve tauri `--all-targets -D warnings` temiz; rustfmt iki manifest temiz.

**2026-10-28 (yeniden deneme turu):** `cargo test -p dim-storage --lib queue::` **28/28**;
tauri lib **27 geçti / 4 ignored** (yeni: girdi çözümü, plan, gerçek worker ölçümü);
Web `tsc --noEmit` temiz + `vitest run` **384/384**; rustfmt iki manifest temiz.

## Canlı aşama/sayım (2026-10-27, F04-T07 kapanışı)

**Neden:** önceki turun açık kaydı "canlı aşama/sayım yok — worker tek istek/tek yanıt
çalışır, ilerleme çerçevesi göndermez; kullanıcı 'çalışıyor' görür, sayfa sayacı görmez"di.

**Protokol (geriye uyumlu):** ilerleme **ayrı çerçevedir**, yanıt değildir:

```json
{"v":1,"id":"req-1","progress":{"stage":"pages","done":12,"total":40}}
```

- `ok`/`result` alanı yoktur; istemci bunu sonuç sanmaz. Aşamalar: `start` (Tauri),
  `open` (belge açıldı, toplam biliniyor), `pages` (her sayfa bitti), `store`
  (kasaya yazma: 0 → N).
- Çerçeve belge metni, dosya adı, yol veya kasa bilgisi taşımaz (denetim sınırıyla aynı).
- Eski worker ilerleme göndermezse istemci yalnız `start` gösterir: **sayaç uydurulmaz**.

**Yapılan:**

- `workers/document/dim_worker/protocol.py`: `progress_frame()`; `engines.extract_pdf` /
  `extract_image` sayfa başına `notify(stage, done, total)` çağırır (geri çağrı yoksa
  hiçbir şey yapılmaz — sonuç değişmez); `worker.serve` ilerlemeyi yazar, yazma düşerse
  ayrıştırma düşmez.
- `crates/ingest/src/worker.rs`: yeni `ParseProgress`, `parse_progress()` (tutarsız sayaç
  — ör. 5 / 3 — **protokol hatası**, sessizce gösterilmez), `read_response` ilerleme
  çerçevelerini ayırır (kimlik kapısı + `MAX_PROGRESS_FRAMES = 10_000` sınırı; sonsuz
  akıtan süreç isteği kilitleyemez), yeni `extract_text_with_progress()`
  (`extract_text` aynı yolu geri çağrısız kullanır).
- Tauri `document_parse`: `parse-progress` olayı yayımlar; `start` olayı **kasadan
  okuma başlamadan** gider, worker çerçeveleri aynen iletilir; olay kaybı ayrıştırmayı
  etkilemez. `ParseProgressEvent` **o tarihte** 4 alan taşıyordu; **2026-11-06'dan
  beri 5 alan** (`runId` eklendi — çalıştırma kimliği; aşağıdaki "İlerleme olayı
  çalıştırma kimliği" bölümü). Test alan sayısını hâlâ tutuyor (5).
- Arayüz (Dosyalar → belge satırı): ayrıştırma sürerken "Sayfalar okunuyor: 12 / 40 · %30"
  satırı + `role="progressbar"`; olay yalnız **etkin sürüm** için gösterilir; toplam
  yoksa yüzde yazılmaz, toplamı aşan sayaç toplamda kırpılır. `lib/parseProgress.ts`
  4 saf yardımcı + 11 test.

**Ölçüm (bu tur, gerçek worker):**

- 4 sayfalık kurgu fikstür (`fixtures/synthetic/progress-pages.pdf`, 1.431 bayt):
  `open 0/4` → `pages 1/4 … 4/4`, toplam **93,5 ms** (süreç başlatma + ayrıştırma).
- Yalnız worker (bellek içi, 120 sayfa): **121** ilerleme çerçevesi; `open` **0,5 ms**,
  sayfa 1 **4,1 ms**, sayfa 30 **7,8 ms**, sayfa 60 **11,6 ms**, sayfa 120 **19,3 ms**,
  yanıt **20,5 ms** — çerçeveler gerçekten **artımlı**, sonuçla birlikte toplu değil.

**CI'ın yakaladığı kusurlar (#47):** ilk koşu `40409362853` **kırmızı** (5/7) iki ayrı
sebeple:

1. `arayüz`: `parseProgress.test.ts` içinde bir beklenti hâlâ `ocr` etiketini arıyordu
   (etiket kaldırılmıştı) → 359 testte 1 kırmızı. Düzeltildi (`store` etiketi).
2. `belge worker'ı`: **duman testi** (`tests/smoke/worker_smoke.py`) tek satır okuyup
   yanıt sanıyordu; artık ilk satır `progress` çerçevesi → `KeyError: 'ok'` ve süreç
   `shutdown` alamayınca 10 sn zaman aşımına düştü. Bu gerçek bir istemci kusuruydu:
   duman testi ve `scripts/verify-worker-offline.py` ilerleme çerçevelerini **atlar**
   (yanıt değildir); duman testi ayrıca `open 0/1` + `pages 1/1` çerçevelerini doğrular.

**Dürüst sınırlar:**

- Tauri penceresi açılmadı: sayacın **görsel** QA'sı yok; kanıt protokol testleri +
  gerçek worker ölçümü + arayüz birim testleri.
- `store` aşaması 0 → N tek çağrıda yazıldığı için **ara değer yok**; okuma aşaması
  kadar akıcı değil.
- İlerleme yalnız **ayrıştırma** yolunda; kuyruktaki diğer iş türleri yürütücüsüz.
  Aynı kareler artık kuyruk satırına da yazılır (aşağıdaki 0022 bölümü) — kuyruk
  kartındaki sayaç ayrıştırma sırasında **canlı** güncellenir.
- OCR aşaması ayrı ad olarak yayımlanmaz: OCR'lı görüntüde de `pages` sayacı kullanılır.
- İlerleme çerçevesi kaybı ayrıştırmayı etkilemez ama sayaç donabilir; sonuç yine
  döner (olay bilgilendiricidir).

## Kuyruk satırında canlı sayaç (2026-10-27, migration 0022)

**Neden:** önceki turun açık kaydı "`jobs.progress` sütunu güncellenmiyor — kuyruk
kartındaki sayı değişmez"di. Ayrıştırma sırasında sayaç yalnız arayüz olayında
(`parse-progress`) yaşıyordu; kasa kapanıp açıldığında ya da başka bir ekran
kuyruğa baktığında "hangi aşamada, kaç sayfa" bilgisi **kayıptı**.

**Şema (migration 0022):** `jobs.progress_stage TEXT`, `jobs.progress_done INTEGER`,
`jobs.progress_total INTEGER`. Yol **`ALTER TABLE ADD COLUMN`** — tablo yeniden
yazılmaz, 0021'de ölçülen FK/CASCADE tuzağı tekrarlanmaz. Sütunlar arası kural kodda:
`done <= total`, `total > 0`, toplam yoksa `done = 0`.

**Çekirdek (`crates/storage/src/queue.rs`):**

- `update_job_progress(job_id, owner, stage, done, total, now)` — yalnız **kira
  sahibi** yazar (`E_JOB_LEASE`); yalnız `running|validating` iş sayar; iş bu arada
  iptal/engel/bitiş olduysa `Ok(None)` (geç gelen sayaç terminal satırı bozmaz).
  Oran (`progress`) sayaçtan **türetilir** — ayrı hesaplanmaz.
- `ProgressCounts::new` — tutarsız sayaç **reddedilir** (`E_JOB_PROGRESS`): `5/3`,
  `total=0`, toplam yokken sayı. Aşama adı protokol adıdır (küçük harf/rakam/alt
  çizgi, ≤24); serbest metin (dosya adı, yol) sütuna sızamaz.
- `claim_jobs` / `claim_job_by_key` / `retry_failed_job` / kurtarma yeniden sıraya
  alma yolları sayacı **sıfırlar**: yeni denemede "12/40" kalıntısı görünmez.
- `ProgressGate` (saf kural) — arayüz olayı her karede gider, **veritabanı yazımı
  seyrekleştirilir**: ilk kare, aşama değişimi, sayacın 0'a dönüşü ve toplamı bulma
  her zaman yazılır; aradakiler yalnız 300 ms dolunca.

**Tauri (`document_parse`):** yeni `JobProgressSink` olayı ve yazımı tek yerden
yürütür: olay **önce** yayımlanır (arayüz DB'yi beklemez), yazım düşerse ayrıştırma
**düşmez** ama sessizce yutulmaz — yazılan/atlanan/başarısız sayıları
`document_parse`/`progress` denetim kaydına geçer (yalnız sayı, metin/ad/yol yok).

**Arayüz:** Ayarlar → İş kuyruğu kartında yeni **İlerleme** sütunu
("Sayfalar okunuyor: 12 / 40 · %30" + `role="progressbar"`). Biçim ayrıştırma
satırıyla **aynı** kaynaktan gelir (`lib/parseProgress.ts`); iki yerde farklı dil
olmaz. Kart, yürüyen iş varken 1,2 sn'de bir **sessiz** tazelenir (düğmeler
kilitlenmez) ve iş bitince kendiliğinden durur. Bitmiş işte sayaç gösterilmez —
önceki denemenin kalıntısı yanıltıcı olurdu.

**Test:** storage **338** (+6: yazım/oran, terminal kapısı, sayaç doğrulama, kira
kapısı, yeniden sahiplenme sıfırlaması, kapı kuralı), tauri **15** (+1: gerçek
bellek içi kasa + gerçek kuyruk satırı ile sink), Web **362** (+3 `jobs`).

**Dürüst sınırlar:**

- Ölçüm "tek yazım maliyeti" düzeyinde; gerçek pencerede uçtan uca süre ölçülmedi.
- Çok kısa belgede (kareler 300 ms'den hızlı) sayaç 0 → %100 atlar: kapı sayaç
  yazımını zamana bağlar, "her sayfa" garantisi vermez.
- `store` aşaması hâlâ tek çağrıda yazıldığı için ara değer yok (0 → N).
- Sayaç yalnız `parse_document` yolunda yazılır; kuyruktaki diğer iş türlerinin
  yürütücüsü yok.
- Kartın görsel QA'sı hâlâ yok (Tauri penceresi açılmadı).

## Maskeleme kuyruk işi olarak koşar (2026-10-28, F04-T07 genişletmesi)

**Neden:** maskeleme `state.lock()` altında çalışıyordu — uzun maskede bütün arayüz
kilitleniyor, iptal düğmesine basılamıyordu. Ayrıca kuyrukta `parse_document` dışında
yürütücüsü olan iş türü yoktu.

**Yapılan (üç aşamalı `run_redaction`):** (A) kilit altında sürüm + blob + iş satırı
(`prepare_redaction`), (B) **kilit yokken** worker süreci ve doğrulama, (C) kilit altında
çıktı/denetim yazımı (`commit_redaction`). Yeni iş türü `redaction` (idempotent anahtar
`redact:<sürüm>:<parmak izi>`, aynı niyet ikinci kez `E_REDACT_BUSY`), iptal yuvası artık
iş türü taşır (`RunningParse` → `RunningWorker` + `kind`), yeni `redact-progress` olayı;
`redaction` / `redaction_regions` komutları async (`spawn_blocking`).

### ÖLÇÜLEN KUSUR #50 — ürün zarfı OCR'ı çökertiyordu (kritik, işlevsel)

`worker_env()` yalnız `PATH/LANG/LC_ALL` veriyordu; `TMPDIR` yoktu. Bu makinede
`/tmp` bir **sembolik bağ**tır ve pytesseract geçici çıktıyı okuyamıyor:

| zarf | sonuç |
|---|---|
| `PATH/LANG/LC_ALL` (ürün) | **`UnicodeDecodeError`** (`byte 0x89`, PNG imzası) |
| `+ HOME` | aynı hata (çözüm değil) |
| `+ TMPDIR=/tmp` | **aynı hata** (sembolik bağ) |
| `+ TMPDIR=/private/tmp` | ✅ `Sayfa 2 kurgu` |
| `+ TMPDIR=<gerçek dizin>` | ✅ |

Eski kodda doğrulayıcı istisnası **sızıntı** sayılıyordu (aşağıdaki #51) → ürün
`E_REDACT_VERIFY` veriyor ve **maskeli dosya hiç kaydedilmiyordu**. Yani tesseract
kurulu bir makinede maskeleme ürün yolunda sessizce çalışmıyordu; önceki turlar bunu
görmedi çünkü testler tam ortamla (`spawn_dev`) koşuyordu.

**Düzeltme:** `worker_env()` artık `TMPDIR/TMP/TEMP` verir; değer kabuk ortamından
devralınmaz, `std::env::temp_dir()`in **çözülmüş** yoludur (`/tmp` → `/private/tmp`).
Regresyon testi: `worker_env_hands_a_real_temp_directory` (mutlak + var + sembolik bağ
değil + üç ad aynı değer).

### ÖLÇÜLEN KUSUR #51 — doğrulayıcı çökmesi "sızıntı" diye raporlanıyordu

`_verify_with_pypdf`, `_verify_with_ocr`, `_region_ocr_leaks` istisna yolunda
`list(terms)` dönüyordu: doğrulayıcı hatası "terim hâlâ var" gibi görünüyordu. Artık
üçlü döner — `(bulunan, çalıştı_mı, hata)`; çökme `remaining`e **girmez**, uyarı olarak
yazılır ("pypdf/OCR doğrulaması yapılamadı"), `engines` listesine o doğrulayıcı eklenmez
ve `ocr_verified=false` kalır. Bölge maskesinde "bölgede metin kaldı" ile "doğrulanamadı"
ayrıldı; "OCR ile doğrulandı" uyarısı yalnız OCR gerçekten koştuysa yazılır.

### ÖLÇÜM (gerçek worker + gerçek kasa, debug, Apple M2)

`redaction_runs_off_the_vault_lock_and_reports_pages` (4 sayfalık fikstür, 3 koşu):
maskeleme **5,27 / 2,91 / 3,00 s** (ilki soğuk), **en uzun kasa kilidi beklemesi
15,4 / 47,5 / 40,6 ms** (eşik 150 ms), kareler birebir
`start → redact 0..4 → pack 0..1 → verify 0..4 → scan 0..1`, iş satırı `completed`,
son aşama `scan`. `redaction_cancel_stops_the_worker_and_writes_nothing`
(120 sayfa, `fixtures/synthetic/cancel-pages.pdf`): iptal **153 / 211 ms**'de döndü,
hata `E_WORKER_CANCELED`, iş `canceled`, **hiçbir belge yazılmadı**.

**Fikstür:** `fixtures/synthetic/cancel-pages.pdf` (120 sayfa, 33.144 bayt) —
`fixtures/synthetic/generate.py` üretir (`build_cancel_pdf`). Test **süreç başlatmaz**
(ADR-05); ölçüm her koşuda aynı belgeyi kullanır.

**Test:** `cargo test -p dim-ingest --lib` **67** (+1 ortam testi, 1 ignored);
tauri `--lib` **25** (+2 iş testi, 3 ignored); ignored ölçüm **2/2**; Python
`pytest workers/document/tests` **147 passed, 1 skipped** (+3 doğrulayıcı dürüstlüğü;
pymupdf 1.24.14 / pypdf 5.1.0 / pytesseract 0.3.13 — CI pinleriyle);
Web `tsc --noEmit` temiz, `vitest run` **382/382**. clippy `-p dim-ingest` ve tauri
`--all-targets -D warnings` temiz; rustfmt iki manifest temiz.

**Dürüst sınırlar:**

- Takas bilinçli: doğrulayıcı çökerse dosya **kaydedilir** ama uyarı + `ocr_verified=false`
  ile; eskiden her şeyi reddediyordu (ürün fiilen çalışmıyordu). Uyarı arayüzde
  "Doğrulama notları" altında görünür.
- OCR doğrulaması yalnız tesseract **kuruluysa** koşar (bu makinede 5.5.3; ürün
  paketinde tesseract dağıtımı ayrı iş — F01-T02).
- Kilit beklemesi örnekleyen bir yoklamayla ölçüldü (2 ms aralık), garanti değil;
  ölçüm **debug** derleme, tek makine, 4 ve 120 sayfalık kurgu belgeler.
- `TMPDIR` düzeltmesi macOS'ta ölçüldü; Windows'ta `TMP/TEMP` verilir ama **denenmedi**.
- Tauri penceresi açılmadı → aşama satırının ve iptal düğmesinin **görsel QA'si yok**.

**Commit/CI:** `7ebc21b` → CI `40583920367` **7/7 yeşil** (sözleşmeler, arayüz
tsc+vitest+build, rust macos-14 + ubuntu-latest — `cargo clippy --workspace
--all-targets -D warnings` dahil, masaüstü kabuk — tauri clippy `-D warnings` dahil,
belge worker'ı pytest+duman, SBOM). `HEAD == origin/main`; `git status`ta yalnız iki
`Cargo.lock` (başka ajanın, **dokunulmadı**).

## İş kuyruğu iptali (2026-10-26, F04-T07)

**Ölçülen kusur (#43):** `job_cancel` yürüyen ayrıştırmaya yalnız `canceling` işareti
yazıyordu. Süreç çalışmaya devam ediyor, `document_parse` sayfaları ve
`finish_parse_run("succeeded")` kaydını yazıyor, **sonra** iş satırı `canceled`
oluyordu: kullanıcı "iptal edildi" görürken çıktı kasadaydı (şartname §17.2
`canceled`: "tamamlanmamış çıktı uygulanmadı"). Ayrıca `document_parse` senkron
komuttu; ayrıştırma boyunca arayüz kilitlendiği için **iptal düğmesine basılamıyordu**.

**Düzeltme:**

- `crates/ingest/src/worker.rs`: `WorkerKiller` — çocuk süreç `Arc<Mutex<Child>>`
  olarak paylaşılır, iptal bayrağı `AtomicBool`. `cancel()` süreci öldürür ve
  toplar (zombi bırakmaz); "iptali ben başlattım" bilgisi bayraktan gelir, çünkü
  ölmüş süreçte `kill()` de başarılı görünür. Yeni `WorkerError::Canceled`
  (`E_WORKER_CANCELED`, `retryable=false`): kopma ve zaman aşımından ayrı kod.
- `apps/desktop/src-tauri/src/state.rs`: `AppState.vault` `Arc<Mutex<…>>` oldu
  (uzun komutlar `spawn_blocking` içinde kilidi tutar); yeni `AppState.parse`
  yuvası süren ayrıştırmanın iptal tutamağını taşır; `ParseSlotGuard` yuvayı
  hata/panik yolunda da temizler.
- `commands.rs`: `document_parse` **async** + `spawn_blocking` (arayüz iş
  parçacığı beklemez). İptal, çıktı yazılmadan **önce** denetlenir; yakalanırsa
  koşu `cancelled` kapanır ve hiçbir sayfa yazılmaz. İptal yolu kuyrukta
  `running → canceling → canceled` olarak biter (`fail_job` iptal isteğini öne alır).
  `job_cancel` **önce** süreci durdurur (kasa kilidini beklemeden), sonra kuyruk
  kaydını yazar ve `workerStopped` alanıyla gerçekleşen sonucu bildirir.
- Arayüz: `cancelOutcomeLine` — süreç durdurulduysa "bekleniyor", durmadıysa
  "durduruldu" denmez; `E_WORKER_CANCELED` mesajı "yarım çıktı kasaya yazılmadı".

**Ölçüm:** iptal, 30 sn zaman aşımını beklemeden **197,8 ms**'de döndü (öldürme →
`E_WORKER_CANCELED`; `worker::tests::cancel_kills_the_running_worker_and_reports_canceled`).

**CI'ın yakaladığı kusur (#45):** aynı test **Ubuntu'da 30,0001 sn** sürdü —
`sh` torun süreç bırakınca borunun yazma ucu açık kalıyor, okuyucu EOF görmüyordu.
Bekleme **50 ms dilimlere** bölündü (`recv_frame`): iptal artık EOF'tan bağımsız
fark edilir. Yeni regresyon testi torun süreci taklit eder
(`cancel_does_not_wait_for_eof_when_a_grandchild_holds_the_pipe`, iptal < 2 sn).

**Yan bulgu (#44):** `E_DISK_FULL` otomatik tekrar listesindeydi; §17.4 "disk
yetersizliği otomatik tekrar döngüsüne girmez" — listeden çıkarıldı.

**Dürüst sınırlar:**

- Tauri penceresi açılmadı: **arayüzün kilitlenmediği görsel olarak doğrulanmadı**;
  kanıt komutun async olması + `spawn_blocking` + derleme/clippy/test.
- Canlı **aşama/sayım** yok: worker tek istek/tek yanıt çalışır, ilerleme çerçevesi
  göndermez; kullanıcı "çalışıyor" görür, sayfa sayacı görmez.
- İptal yalnız **ayrıştırma** yolunda gerçek; CLI sınama iptali ayrı bayrakla
  çalışır (F10). Kuyruktaki diğer iş türleri için yürütücü yok.
- Öldürme `SIGKILL` (çocuk süreç): worker'a graceful "dur" isteği gönderilmez;
  worker'ın bellek içi yarım çıktısı zaten kasaya yazılmadığı için veri kalıntısı
  oluşmaz, ama worker geçici dosya yazdıysa temizlenmez.
- Windows'ta iptal testleri koşmaz (`#[cfg(unix)]`, `/bin/sh` vekil süreç);
  Windows'ta süreç öldürme yolu denenmedi.

## §17.3 belge worker paralelliği (2026-10-27)

**Neden:** şartname §17.3 "aynı anda **en fazla iki** belge worker işi; büyük
dosyada **bir** iş" diyor. Kuyruk yürütücüsü seriydi ve `document_parse` kasa
kilidini **bütün** ayrıştırma boyunca tutuyordu: iki belge paralel istense bile
ikincisi kilidi beklerdi. Yani "iki worker" yalnız kâğıt üzerinde vardı.

**Yapılan (dikey dilim):**

- **`parse_pool.rs` (yeni):** eşzamanlılık kapısı. Normal iş **2** eşzamanlı,
  `LARGE_DOCUMENT_BYTES` (32 MiB) üstü iş **tek başına** koşar. Küçük iş büyük
  işi beklemez; sonsuz açlığa karşı `LARGE_FAIRNESS_WAIT` (2 sn) sonrası yeni
  küçük iş alınmaz. `QUEUE_NOTICE_WAIT` (150 ms) aşılırsa arayüze **`queued`**
  karesi gider (sessiz bekleyiş yok).
- **Üç aşamalı ayrıştırma (`run_parse`):** (A) kilit altında sürüm + kuyruk
  sahiplenmesi + blob çözümü; (B) **kilit yokken** worker süreci; (C) kilit
  altında koşu/sayfa/segment yazımı. Kasa kilidi artık ayrıştırma boyunca
  tutulmuyor → iki belge **gerçekten** paralel.
- **Tek yazıcı korunur:** ilerleme yazımları kilit dışında **kısa** kilitlerle,
  sonuç yazımı zaten kilit altında; iki ayrıştırma aynı anda yazmaz.
- **Kira sahibi tekil:** `parse-<pid>-<sıra>`; iki iş aynı sahibi taşısaydı
  kuyruk "kim kiraladı" ayrımını kaybederdi.
- **§17.5 uyumu:** `vault_lock` artık **önce** süren ayrıştırmaları durdurur
  (kilit bırakılarak çalışıldığı için gerekli oldu). `job_cancel` iş kimliğiyle
  eşleşen süreci durdurur; diğer paralel ayrıştırma etkilenmez. Yazma aşamasında
  iş "bizim + `running`" değilse **çıktı yazılmaz** (§17.2 `canceled`).
- **Toplu ayrıştırma:** `documents_pending_parse` (güncel sürümü var, başarılı
  ayrıştırması yok) + `documents_parse_pending` (en fazla 4 belge, havuz 2).
  Arayüz: **Belgeler → "Bekleyenleri ayrıştır"** düğmesi; sonuç kartı belge
  başına gerçek sonucu, sayfayı ve **gözlenen eşzamanlılık tepesini** yazar.
  `jobs` tarafında toplu iş için tek denetim satırı (yalnız sayılar).

**ÖLÇÜM (gerçek kasa + gerçek Python worker, debug derleme, Apple M2):**
`two_parses_run_concurrently_on_a_real_vault` (2026-11-06'dan beri CI'da
`scripts/desktop_test_gate.py --ignored` ile; elle: `--ignored --nocapture`),
iki belge (`progress-pages.pdf` 4 sayfa, `redaction-hidden.pdf` 1 sayfa),
ısınma koşusundan sonra:

| Koşu | Duvar saati (1. ölçüm) | Duvar saati (2. ölçüm) | Not |
|---|---|---|---|
| Seri (2 belge sırayla) | 1,235 s | 1,233 s | belge başına ≈ 0,62 s |
| Paralel (2 worker) | **0,721 s** | **0,699 s** | **1,71× / 1,76×** |
| Çakışma | 0,720 s | 0,698 s | iki aralık neredeyse tamamen kesişiyor |

Ayrıştırma süresinin baskın kısmı **süreç başlatma + PyMuPDF importu** (≈ 0,4 s);
belge 4 sayfa olduğu için kazanç üst sınırı süreç sayısıyla sınırlı. Küçük
belgede iki worker **daha yavaş değil**, ama kazanç 2× değil: ölçülen 1,71×.

**İlk ölçüm tuzağı (kayda değer):** ilk denemede paralel koşu **önce**, seri
koşu **sonra** yapıldı ve paralel 1,816 s / seri 1,389 s çıktı — yani "paralel
daha yavaş" göründü. Sebep paralellik değil **soğuk önbellekti** (ilk iki süreç
PyMuPDF'i diskten okuyor). Isınma koşusu eklendikten sonra sıra tersine döndü.
A/B sırası ısınma olmadan ölçümü yanıltıyor.

**Test:** tauri **21** (+5 `parse_pool`: iki iş sınırı, büyük iş tek başına,
açlık önleyici, kuyruk bildirimi, boş havuz; +1 gerçek kasa/worker ölçümü
`#[ignore]`), storage **339** (+1 `documents_pending_parse`), Web **363**
(+1 `queued` etiketi). clippy tauri `--all-targets -D warnings` ve
`-p dim-storage --all-targets -D warnings` temiz; rustfmt iki manifest temiz.

**Dürüst sınırlar:**

- Ölçüm **debug** derleme ve **küçük** belgelerle; release ve büyük belgede
  kazanç daha yüksek olabilir — **ölçülmedi** (türetilmiyor).
- `LARGE_DOCUMENT_BYTES` = 32 MiB **seçilmiş** bir eşik; gerçek büyük belgeyle
  "tek başına koşma" davranışı ölçülmedi (birim testte 1 byte'lık sınırla
  doğrulanıyor).
- Toplu ayrıştırma **arayüzde görsel QA edilmedi** (Tauri penceresi açılmadı);
  komut katmanı ve havuz testlerle doğrulandı.
- Toplu ayrıştırma **kullanıcı seçimlerini** (OCR, parola, kodlama) taşımaz:
  varsayılanlarla çalışır. Parola korumalı belge `blocked` olur, kullanıcı tek
  belge akışından açar.
- Windows'ta süreç/paralellik yolu denenmedi.

## §17.3 worker kaynak bütçeleri (2026-10-27)

**Neden:** şartname §17.3 "süreç başına CPU/bellek/çıktı bütçesi; salt bir
timeout değeri bütün belgeler için kullanılmaz; bütçe aşımı **ayrı hata kodu**
taşır" diyor. Önceki durum tek bir `DEFAULT_TIMEOUT` (30 sn) idi: render,
ayrıştırma, OCR, redaksiyon ve AI çağrısı aynı sınırı paylaşıyordu, bellek/çıktı
sınırı yoktu ve aşım `E_WORKER_TIMEOUT` (transport arızası gibi, **tekrar
denenebilir**) olarak raporlanıyordu.

**Yapılan (dikey dilim):**

- **`crates/ingest/src/budget.rs` (yeni):** beş profil — `render`, `extract`,
  `ocr`, `redaction`, `ai` — × beş sınır: CPU saniyesi, bellek, yanıt/çıktı
  baytı, açık dosya, duvar saati. Profiller **birbirinin yerine geçmez** (test
  ağırlık sırasını ve AI profilinde CPU sınırının bilinçli yokluğunu tutuyor).
- **Sınır uygulama yolu:** POSIX `sh` zarfı (`ulimit -t`, `ulimit -n` +
  `exec "$0" "$@"`). Argümanlar kabuk tarafından **yorumlanmaz** (konumsal
  parametre): `$(whoami)`, `a b`, `tek'tırnak` birebir geçiyor (test). `ulimit`
  uygulanamazsa zarf `exit 126` verir → `E_WORKER_LIMIT` ("bütçeli" görünen
  sınırsız süreç yok).
- **Ayrı hata kodları:** `WorkerError::Budget` → **`E_WORKER_BUDGET`**,
  `retryable=false` (§17.4: bütçe aşımı otomatik tekrar döngüsüne girmez);
  sınır uygulanamadı → `E_WORKER_LIMIT`. Duvar saati aşımı bütçeli işte
  `E_WORKER_TIMEOUT` **değil** `E_WORKER_BUDGET(Time)`; bütçesiz istemcide eski
  davranış korunur (protokol testleri).
- **Ölçüm yolu:** çıktı sayacı okuyucu iş parçacığında (istek başına sıfırlanır,
  parçalı yanıtta parçalar toplanır); bellek gözcüsü RSS örnekler (macOS
  `ps -o rss=`, Linux `/proc/<pid>/status`; `libproc` `unsafe` ister, kullanılmaz)
  ve sınır aşılınca süreci öldürür; `SIGXCPU`(24)/`SIGXFSZ`(25) sinyal yolu da
  ihlali rapora yazar (`BudgetUsage::mark_violation` — ilk neden korunur).
- **Tauri:** `spawn_worker(kind)`; 8 çağrı yeri gerçek türle bağlandı
  (önizleme/rapor → `render`, ayrıştırma OCR açıksa `ocr` değilse `extract`,
  redaksiyon → `redaction`, envanter/toplu içe aktarma → `extract`).
  `ParseResultView.budget` iş sonrası **uygulanan** profili ve gözlenen tepe
  değerleri taşır; yeni `worker_budgets` komutu profilleri çekirdekten okur
  (arayüz kendi sabitini yazmaz).
- **Arayüz:** Ayarlar → **"Kaynak bütçeleri"** kartı (beş profil × beş sınır,
  tablo + tek satır özet), ayrıştırma sonuç satırında gerçek tepe bellek/yanıt/
  süre. `lib/budget.ts` 10 saf yardımcı + 8 vitest.
- **Bulunan ve düzeltilen üç kusur (bu tur):**
  1. **Sinyal yolundan gelen ihlal rapora yazılmıyordu** (`violated: None` iken
     hata `Cpu`) → `mark_violation`.
  2. **Kısa işte "tepe bellek 0 MiB"** raporlanıyordu: gözcü 500 ms'de bir
     uyanıyor, 433 ms'lik iş hiç örnek almıyordu. Düzeltme: gözcü **ilk örneği
     hemen** alır + `budget_report()` rapor anında son örneği alır (`note_peak`;
     süreç yaşıyorsa, `try_wait` ile toplanmış pid'e örnek alınmaz). Regresyon
     testi: `report_samples_peak_memory_even_when_the_job_ends_before_the_watchdog_wakes`
     (bellek bütçesi kapalı → gözcü koşmaz, tek örnek rapor anındadır).
  3. **Linux'ta CPU bütçesi yanlış kodla raporlanıyordu (CI yakaladı).**
     `ulimit -t N` soft **ve** hard tavanı birlikte N yapar; Linux çekirdeği bu
     durumda `SIGXCPU` yerine **doğrudan `SIGKILL`** gönderir → süreç sinyalle
     ayırt edilemez, iş `E_WORKER_DISCONNECTED` (**retryable** — §17.4 ihlali)
     olarak kapanır. macOS'ta aynı kod `SIGXCPU` verdiği için kusur yerelde
     görünmüyordu. Düzeltme: zarf önce **hard** tavanı indirir (`ulimit -H -t
     soft+5`), sonra **soft** tavanı (`ulimit -S -t N`) — `SIGXCPU` garanti,
     SIGXCPU'yu yok sayan süreç için 5 sn sonra `SIGKILL` geri çekilmesi.
     `SIGXFSZ` (25) eşlemesi **kaldırıldı** (`RLIMIT_FSIZE` uygulanmıyor; "çıktı
     bütçesi aşıldı" demek yanlış olurdu). Kanıt: aynı zarf Ubuntu 24.04
     (dash, Docker) içinde — **eski** biçim `ulimit -t 1` → çıkış **137**
     (`SIGKILL`); **yeni** biçim → çıkış **152** (`128+24`, `SIGXCPU`). Regresyon
     testleri: `cpu_hard_limit_stays_above_the_soft_limit`,
     `a_worker_killed_by_the_cpu_signal_reports_the_cpu_budget`.

**ÖLÇÜM (gerçek Python worker + PyMuPDF, `progress-pages.pdf` 4 sayfa, debug,
Apple M2, bu turda yeniden koşuldu):** süreç süresi **115,9 ms**, tepe bellek
**57 MiB**, yanıt **1.431 B**, ihlal **yok**; `extract` profili (120 sn CPU,
1024 MiB bellek, 32 MiB çıktı, 256 dosya, 300 sn) aşılmıyor → bellek tavanının
~%5,6'sı kullanılıyor. Bütçe sınırları sınama yoluyla doğrulandı: sonsuz döngü
`SIGXCPU` ile ~1 sn'de durdu, 200 MiB ayıran süreç 64 MiB sınırında
`Budget(Memory)` verdi, 200 KB yanıt 64 KiB çıktı bütçesinde reddedildi, 1 sn
duvar saati `E_WORKER_BUDGET(Time)` döndü.

**Test:** `dim-ingest` lib **65 geçti / 1 ignored** (+9 `budget`: profil
sıralaması, sınır arama, zarf metni/hard-soft sırası, sayaç/ilk-neden, sıfırlama;
+7 worker: CPU, CPU sinyal eşlemesi, bellek, çıktı, duvar saati, rapor-anı
örneklemesi), tauri **23 geçti / 1 ignored** (+2: bütçe görünümü çekirdek
raporuyla birebir, beş profil çekirdekten gelir); arayüz `budget.ts` üzerinde
**39 gerçek assert** (vitest'siz node tip-sıyırma koşucusu; `node_modules` yok).
clippy `-p dim-ingest --all-targets -D warnings` temiz, tauri clippy
`--all-targets -D warnings` temiz, rustfmt iki manifest temiz.

**Dürüst sınırlar:**

- `sh`/`ulimit` **yalnız POSIX**: Windows'ta CPU ve açık dosya sınırı
  **uygulanmaz** (süre ve çıktı bütçesi uygulanır). Windows'ta denenmedi.
- Bellek gözcüsü **aralıklı** örnekler (500 ms): süreç örnekler arasında sınırı
  aşabilir; aşım bayrağı yazılır ama "hiç aşmadı" garantisi yoktur. macOS'ta her
  örnek bir `ps` süreci başlatır (bütçe yoksa gözcü hiç koşmaz).
- **Hard CPU tavanı "en iyi çaba"**: kısıtlı ortamda `ulimit -H` indirilemezse
  yalnız soft sınır uygulanır (`SIGXCPU` yine gelir; süreç sinyali yok sayarsa
  duvar saati bütçesi devreye girer). Süreç `SIGKILL` ile ölürse neden
  **atfedilmez** — iş `E_WORKER_DISCONNECTED` olarak raporlanır (sinyalden neden
  uydurulmaz).
- **AI profili süreç değil:** CPU/dosya sınırı yok, yalnız duvar saati ve yanıt
  boyutu ölçülür; modelin bellek kullanımı bu bütçeye girmez.
- Profil değerleri **başlangıç ayarları** (ölçümle gerekçelendirilmiş ama tek
  belge/tek makine): büyük ve taranmış belgelerde tavanlar F15 ölçümüyle
  güncellenmeli.
- Bütçe aşımı işi `failed` yapar; **kısmi çıktı uygulanmaz** (worker zaten
  kasaya yazmaz) ama yarım ayrıştırma raporlanmaz — kullanıcı yeniden başlatır.
- Arayüzün **görsel QA'si yok** (Tauri penceresi açılmadı); kartın okunabilirliği
  ve tablo taşması denenmedi.

## F04-T08 — sözlükte markdown vurgu işareti sızıntısı (2026-11-29)

**Ölçülen kusur.** Merkezi sözlükte (`lib/i18n.ts`) **11** değer, düz metin
olarak çizilen yardım/açıklama satırlarında markdown vurgusu (`**…**`) taşıyordu
— `ai.contextSub`, `ai.contextNote`, `ai.transferSub`, `ai.answerSub`,
`ai.attackSub`, `ai.attackFakeSourceLine`, `ai.qualitySub`, `ai.qualityNote`,
`ai.limits`, `precedentLib.quoteElided`, `precedentLib.librarySub`. Bu değerler
`<p className="card-sub">{t(…)}</p>` gibi **doğrudan** çizilir; uygulamada
markdown çözen bir katman (`dangerouslySetInnerHTML`, markdown renderer, `**`
ayrıştıran yardımcı) **yoktur** (tarandı) — kullanıcı ekranda vurguyu değil
**iki yıldızı** görüyordu. Aynı temizlikte `quoteDecomposed` metnindeki noktalı
virgülden sonra büyük harf yazımı (`; Birebir değil`) da düzeltildi
(`; birebir değil`) — T14af turunda not edilen kozmetik kusur.

**Kural.** Sözlük değeri ekranda **düz metindir**; vurgu biçimi sözlük metnine
yazılmaz. 11 değerden `**` kaldırıldı; cümleler, yer tutucular ve anahtarlar
değişmedi. Geri tepmeyi önlemek için sözlük **kapısı** eklendi: yeni test
`lib/i18n.test.ts` içinde bütün yaprak değerleri gezer ve değerinde `**` geçen
anahtarları listeler; liste boş değilse test düşer.

**Kırmızı-önce.** Yeni kapı testi düzeltme öncesi **1/1 KIRMIZI**
(`scratch/dim-t14aj-red.log`): `+ Array ["ai.contextSub", … "precedentLib.librarySub"]`
— tam 11 anahtar. Düzeltmeden sonra aynı dosya **7/7 yeşil**
(`scratch/dim-t14aj-green.log`). **Kapı mutantı** (`scratch/dim-t14aj-gate.py`,
log `dim-t14aj-gate.log`): `ai.contextSub` değerine `**` geri konunca test
**KIRMIZI** (`expected [ 'ai.contextSub' ] to deeply equal []`), geri yazımda
kaynak sha256 **birebir** (`7b559719…`).

**Testler.** Eski beklentiyi güncelleyen tek test: `lib/precedents.test.ts`
`ayrışmış Türkçe harfle bulunan alıntıyı ayrı ve zayıf bir eşleşme olarak yazar`
— `toContain("Birebir değil")` yazım hatasını **pinliyordu**, yeni metne göre
`toContain("birebir değil")` oldu (davranış aynı). Yerel: i18n **7/7**; etkilenen
dört dosya (Ai + Precedents + `i18n-bindings` + `localization`) **266/266**;
**tam arayüz paketi 67 dosya / 1507 test yeşil** (node 22.23.1, TZ=UTC;
`scratch/dim-t14aj-ui-full-v2.log`); `tsc --noEmit` temiz.

**CI (ölçüldü).** Kod `c535e01` (3 dosya, **+32/−13**) → run
**`46190338059` 10/10 YEŞİL** — `arayüz` **67 dosya / 1504 test** (1503 + bu
dilimin 1 kapı testi), paket `index-_Ix-o2Fc.js` **734,80 kB** / gzip
**194,88 kB** (önce 734,84/194,93; −0,04 kB, `**` temizliği); Rust kodu
değişmedi — `dim-storage` **878** iki OS'ta (`1 ignored`): macos-15 **648,73 s**
/ ubuntu-latest **1.724,27 s**; masaüstü kabuk, windows güvenli depo, SBOM,
sözleşmeler, belge worker'ı, sürüm paketi manifesti, kaynak arşivi yeşil.

**Dürüst sınırlar.** (a) Kapı yalnız `**` işaretini yasaklar — başka markdown
kalıntıları (ör. `##`, `__`) için ayrı kapı yok (tarandı: sözlükte yok);
(b) ters tırnak (`` ` ``) kullanımı **bilinçli** düz metin geleneğidir
(`.dimpak`, `E_DISK_FULL` gibi teknik adlar) ve kaldırılmadı; (c) değişiklik
yalnız metindir — anahtar, yer tutucu ve davranış aynı; (d) vurgu gerektiren
yerlerde biçimlendirme gerekirse ayrı iş (renderer) — bu dilim onu eklemez;
(e) görsel QA **insan bekliyor** (Tauri penceresi açılmadı).

## F04-T08 — JSX metni sözlük kapısı: `· karakter` künyesi (2026-11-29)

**Ölçülen kusur.** `screens/Cases.tsx` kaynak alıntı kartında künye satırı
`{formatTimestamp(…)} · karakter {start}–{end}` idi: kullanıcıya görünen Türkçe
“karakter” sözcüğü **sözlük dışında**, JSX metin düğümünde gömülüydü. Mevcut iki
kapı da bunu göremez: harf kapısı Türkçeye özgü harf arar (“karakter” tamamen
ASCII), `literalLeaks` yalnız **dize literaline** bakar (JSX metin düğümü dize
değildir). Aynı tarama `screens/Exports.tsx`te `· sha256` ile yedi ekranda klavye
tuşu/kod/ortam değişkeni metinlerini de buldu — bunlar çevrilmez, **teknik
belirteçtir**.

**Kural ve düzeltme.** Yeni kapı `jsxTextLeaks` (`lib/localization.test.ts`):
TSX dosyasını TypeScript ayrıştırıcısıyla gezer; **JSX metin düğümü** ile metin
taşıyan öznitelikler (`aria-label`, `aria-description`, `placeholder`, `title`,
`alt`) ya `t()` ifadesidir ya da **kapalı teknik belirteç listesindedir**
(klavye tuşu, ortam değişkeni, kod/hata adı, biçim kalıbı; baştaki `· `/`• `
ayırıcısı atılır, tireye dokunulmaz). `cases.anchorMeta = "{at} · karakter
{start}–{end}"` sözlüğe eklendi; künye `t("cases.anchorMeta", …)` ile çizilir —
**görünen metin birebir aynı**. Kapsam pratikte bütün arayüz TSX'idir: `MIGRATED`
dışında yalnız belgelenmiş istisna `main.tsx` var.

**Kırmızı-önce.** Kapı düzeltme öncesi **1/1 KIRMIZI**
(`scratch/dim-t14ak-red.log`): tam bir ihlal — `screens/Cases.tsx:807: · karakter`.
Dürüst ara adım: ilk yazımda `bareToken` tireyi de kırpıyordu ve `--help` teknik
belirteci yanlış pozitif verdi; ayırıcı yalnız `·`/`•`/boşluk olacak şekilde
daraltıldı, **ilk koşunun hükmü kanıt sayılmadı**.

**Testler.** Canary: `<span>Kaydet</span>` ve `title="Kaydet"` yakalanır;
`{t(…)}`, `Alt` ve `· Alt` temiz. Yerel: `localization` **11/11**, i18n üçlüsü
**72/72**, `Cases` **44/44**; **tam arayüz paketi 67 dosya / 1508 test yeşil**
(node 22.23.1, TZ=UTC; `scratch/dim-t14ak-ui-full.log`; ağaçta başka ajanın
commit’siz 3 testi → CI 1505); `tsc --noEmit` temiz.

**CI (ölçüldü).** Kod `5d95b47` (3 dosya, **+94/−1**) → run
**`46200693297` 10/10 YEŞİL** — `arayüz` **67 dosya / 1505 test** (1504 + bu
dilimin 1 kapı testi), paket `index-D8CGj5n5.js` **734,85 kB** / gzip
**194,88 kB** (önce 734,80/194,88; +0,05 kB); Rust kodu değişmedi — `dim-storage`
**878** iki OS'ta (`1 ignored`): macos-15 **753,72 s** / ubuntu-latest
**1.150,21 s**; masaüstü kabuk, windows güvenli depo, SBOM, sözleşmeler, belge
worker'ı, sürüm paketi manifesti, kaynak arşivi yeşil.

**Dürüst sınırlar.** (a) Teknik belirteç listesi **kapalıdır** — yeni bir tuş/kod
adı eklemek bilinçli bir diff üretir; (b) kapı yalnız **literal** JSX metnini
denetler: değişkenden gelen metin (`{label}`) `t()` dışında üretilmiş olabilir;
(c) `dangerouslySetInnerHTML`/özel renderer yolu yok (tarandı) — bu dilim onu
eklemez; (d) sözlük **markdown** kapısı ayrı (önceki dilim), bu kapı yalnız gömülü
JSX metnini hedefler; (e) görsel QA **insan bekliyor** (Tauri penceresi
açılmadı).

## F04-T08 — Arama sonucu belge durumu rozeti: ham enum yerine sözlük etiketi (2026-11-29)

**Ölçülen kusur.** `screens/Search.tsx` sonuç kartında belge durumu rozeti
`{hit.documentStatus}` ile **ham çekirdek enum'unu** yazıyordu. `documents.status`
kapalı kümedir (`active`/`archived`/`deleted`/`quarantined`, `0001_init.sql`);
rozet yalnız etkin olmayan durumu gösterdiği için Türkçe arayüzde kullanıcı
İngilizce `archived` / `quarantined` token'ı görüyordu. Mevcut kapılar bunu
göremez: `jsxTextLeaks` yalnız **literal** JSX metnini denetler, değişkenden
gelen metin (`{hit.documentStatus}`) onun dürüst sınırı (b)'dir; `literalLeaks`
dize literaline bakar; Türkçe harf kapısı İngilizce token'da harf bulamaz.

**Kural ve düzeltme.** `lib/search.ts`e `DOCUMENT_STATUS_LABELS` +
`documentStatusLabel(status)` eklendi — `textOriginLabel`/`OCR_STATUS_LABELS`
ile aynı desen: etiketler `t()`ten türetilir, **bilinmeyen değer gizlenmez**,
olduğu gibi döner (çekirdek yeni bir durum eklerse veri kaybolmaz). Sözlüğe
`searchFilters.documentStatus.{active,archived,deleted,quarantined}` eklendi
("Etkin", "Arşivlenmiş", "Silinmiş", "Karantinada"). Rozetin görünme koşulu
değişmedi: yalnız `status !== "active"` (istisna rozeti). Belge **türü** rozeti
(`pdf`/`docx`/`udf`/`text`/`image`) bilinçli olarak ham kaldı — dosya biçimi
teknik belirteçtir, çevrilmez.

**Kırmızı-önce.** Ekran testi (`Search.test.tsx`) düzeltme öncesi **1/1
KIRMIZI** (`Arşivlenmiş` bulunamadı; 45 test atlandı, `dim-t14al-red.log`).
Düzeltmeden sonra hedefli beş dosya **146/146 yeşil**; **tam arayüz paketi
67 dosya / 1511 test yeşil** (node 22.23.1, TZ=UTC; 1508 + bu dilimin 3 testi:
2 birim + 1 ekran; `scratch/dim-t14al-ui-full.log`); `tsc --noEmit` temiz.

**Testler.** Birim (`lib/search.test.ts`): dört bilinen durum Türkçe etikete
çevrilir; bilinmeyen `legacy_state` olduğu gibi döner. Ekran: arşivli belgede
`Arşivlenmiş` görünür, ham `archived` ekrana yazılmaz, bilinmeyen değer
görünür kalır, etkin belgede rozet çıkmaz.

**CI (ölçüldü).** Kod `07a763a` (5 dosya, **+80/−1**) → run
**`46208725335` 10/10 YEŞİL** (iş iş doğrulandı) — `arayüz` 67 dosya / **1508**
test (yerel 1511: ağaçtaki başka ajanın 3 testi), paket
`index-EyllhAkd.js` **735,21 kB** / gzip **194,99 kB**; `dim-storage` **878**
iki OS'ta (`1 ignored`): macos-15 **593,80 s** / ubuntu-latest **1.712,79 s**;
kalan sekiz iş yeşil.

**Dürüst sınırlar.** (a) Kapalı küme **`documents.status`tur** — çekirdek yeni
bir durum eklerse etiketi bilinçli diff ister (o zamana dek ham token görünür,
gizlenmez); (b) aynı sınıf `screens/Cases.tsx:701/873`ta sürüyor (dosya/kasa
durumu ham; o dosya başka ajanın commit'siz işi — **dokunulmadı**); (c) bu
dilim yeni bir **kapı** eklemez: değişkenden gelen enum metnini statik olarak
yakalamak alan-kapalı bir liste ister, ayrı iş; (d) `screens/Providers.tsx`
kalıntı `path.kind` rozeti **bilinçli** ham: Rust `ResidueKind::as_str` yorumu
"Arayüzde ve denetimde bu etiket kullanılır" der, teknik belirteçtir —
doğrulandı, değiştirilmedi; (e) görsel QA **insan bekliyor** (Tauri penceresi
açılmadı).

## F04-T08 — Dışa aktarma dosya adı: şapkalı Türkçe harf korunur, Windows aygıt adı çakışmaz (2026-11-29)

**Ölçülen kusur (düzeltme öncesi gerçek çıktı).** `lib/filename.ts` `fileStem`
izinli kümeyi `\w`, tire, boşluk ve Türkçe harflerle (`ığüşöçİĞÜŞÖÇ`) sınırlıyordu;
Türkçe yazımın parçası olan **şapkalı harfler** (`â Â î Î û Û`) kümede yoktu.
Dışa aktarma diyaloğunun önerdiği ad bu yüzden harfi alt çizgiye çeviriyordu —
ölçüm: `Kâr Payı Alacağı` → `K_r Payı Alacağı`, `Resmî Gazete İlanı` →
`Resm_ Gazete İlanı`, `Hâkim raporu` → `H_kim raporu`. Aynı yardımcı iki sessiz
işletim sistemi tuzağını da kapatmıyordu: (1) ad **sonundaki boşluk** Windows
tarafından kırpılır → önerilen ad ile yazılan ad farklı olur; (2) **aygıt adları**
(`CON`, `PRN`, `AUX`, `NUL`, `COM1`–`COM9`, `LPT1`–`LPT9`) uzantıdan bağımsız
olarak aygıt sayılır → `CON.pdf` Windows'ta oluşturulamaz.

**Kural.** İzinli harf kümesi şapkalıları da içerir; ad baş/son boşluktan
kırpılır; gövde (uzantı eklenmeden önce) Windows aygıt adıysa sonuna `_` eklenir
(`CON_.pdf`). Diğer karakterler eskisi gibi `_` olur; harf büyüklüğü korunur;
gereksiz sonek yok (`CONS`, `COM10`, `CON 2`, `con-2` dokunulmaz). Nokta zaten
`_`ye çevrildiği için `CON.pdf` → `CON_pdf` (aygıt adı kalmaz).

**Kırmızı-önce.** Dört yeni test düzeltme öncesi **4/4 KIRMIZI** (iki dosyada
72 testin 4'ü; `scratch/dim-t14am-red.log`): `K_r Payı` ≠ `Kâr Payı`,
`"Duruşma notu  "` kırpılmıyor, `CON` → `CON_` değil, ekran yolunda
`defaultPath: "K_r Payı Alacağı.json"`.

**Testler.** `lib/filename.test.ts` **+3** test (şapkalı harf ailesi; baş/son
boşluk; aygıt adı ailesi + altı negatif); `screens/Exports.test.tsx` **+1** ekran
testi: kaydet diyaloğuna giden `defaultPath` **birebir** `Kâr Payı Alacağı.json`
(eski test yardımcıyı `fileStem` ile karşılaştırdığı için tautolojikti; yenisi
literali pinler). Düzeltmeden sonra iki dosya **72/72**; **tam arayüz paketi
67 dosya / 1515 test yeşil** (node 22.23.1, TZ=UTC; 1511 + bu dilimin 4 testi;
`scratch/dim-t14am-ui-full.log`); `tsc --noEmit` temiz.

**Kapı (`scratch/dim-t14am-gate.py`, log `dim-t14am-gate.log`).** Taban yeşil;
**6/6 KANIT · EŞLEŞMEDİ 0** — M1 şapkalılar kümeden çıkar, M2 kırpma kalkar,
M3 yalnız baştaki kırpılır, M4 aygıt kapısı kalkar, M5 desen genişletilir
(`^con` her `CON*`), M6 harf duyarsızlığı kalkar; her satırda hedef test adı,
geri yazım sha256 `0a8608bc…` **birebir**.

**CI (ölçüldü).** Kod `b0afe3d` (3 dosya, **+60/−4**) → run
**`46261547199` 10/10 YEŞİL** (iş iş doğrulandı) — `arayüz` 67 dosya / **1512**
test (yerel 1515: ağaçtaki başka ajanın 3 testi), paket
`index-CbamUktf.js` **735,31 kB** / gzip **195,07 kB**; `dim-storage` **878**
iki OS'ta (`1 ignored`): ubuntu-latest **690,70 s** / macos-15 **663,71 s**;
kalan sekiz iş yeşil. Aynı koşu, concurrency'nin iptal ettiği belge commit'i
`e772132`yi de kapsar (ağaç ikisini birlikte taşır).

**Dürüst sınırlar.** (a) Ad **öneridir** — kullanıcı diyalogda değiştirebilir;
yazma çekirdekte yapılır, bu yardımcı yalnız `defaultPath` üretir; (b) aygıt adı
listesi **kapalı**: `COM0`/`LPT0` ve üst simge varyantları (`COM¹`) kapsam dışı —
Windows'un tam listesi bu dilimde alınmadı; (c) şapka dışındaki Türkçe-dışı
harfler (`é`, `ñ`) hâlâ `_` olur; (d) uzunluk sınırı yok — başlık ≤200 olsa da
derin klasörde Windows `MAX_PATH` aşılabilir, diyalog yolu uzatabilir;
(e) kesme işareti (`'`, `’`) `_` olur (noktalama arındırması, bilinçli);
(f) gerçek Windows kaydet diyaloğu ve MSI **insan/ortam bekliyor** — davranış
birim + jsdom testiyle ölçüldü, Windows'ta denenmedi; (g) görsel QA insan
bekliyor.

## Bilinen sınırlar

- Erişilebilirlik (klavye/ekran okuyucu) tam denetimi F15'te.
- Çoklu pencere yok; tek yazıcı kuralı korunur.

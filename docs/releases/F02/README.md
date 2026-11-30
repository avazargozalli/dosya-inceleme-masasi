# F02 — Repository, derleme ve masaüstü iskeleti

- **Sürüm etiketi:** `v0.1.0`
- **Durum:** Tamam — Windows ARM64 F17'de upstream engelli
- **Tarih:** 2026-10-23

| İş | Durum | Kanıt |
|---|---|---|
| F02-T01 | ✅ | `apps/`, `crates/`, `workers/`, `packages/`, `fixtures/`, `tests/` |
| F02-T02 | ✅ | `packages/contracts/schemas` → TS üretimi + drift kontrolü |
| F02-T03 | ✅ | komutlar alan işlemleriyle sınırlı; genel SQL/shell yok |
| F02-T04 | ✅ | CSP + `capabilities/default.json` (core + dialog) |
| F02-T05 | ✅ | `ApiError { code, message, retryable }`, tek hata biçimi |
| F02-T06 | ✅ | CI: Linux/macOS test + macOS Tauri check + Windows ayrı iş |
| F02-T07 | ✅ | PyInstaller onedir `.app` içinde; `ping`/`capabilities` kanıtı. Tesseract ikilisi pakete gömülmedi — sistemde kurulu olmalı |
| F02-T08 | ✅ | Windows x64 MSI üretiliyor **ve belge worker'ını taşıyor** (2026-11-06: worker Windows'ta da paketleniyor; MSI 6,5 MB → 41,1 MB); WebView2'yi Tauri bootstrapper yönetir |
| F02-T09 | ✅ | **Gerçek kurulum/kaldırma tatbikatı (2026-11-06):** sessiz kurulum çıkış 0, ARP kaydı, 122 dosya / 94,4 MB, kurulan worker `pong`+`pdf 1.24.14`, kaldırma çıkış 0 ve iz bırakmıyor. Kod imzası kapsam dışı (ADR-0012) |
| F02-T10 | ✅ | teşhis yalnız sürüm/platform; log içerik taşımaz |
| F02-T11 | ✅ | `CONTRIBUTING.md`, `SECURITY.md`, `docs/dev-setup.md`, `AGENTS.md` |
| F02-T12 | ✅ | `tests/smoke/worker_smoke.py` gerçek PDF ile |

## Windows MSI (imzasız) — F02-T08/T09

`desktop-build` → `windows-binary (x86_64-pc-windows-msvc, x64)` **gerçek üretim**
ile doğrulandı (run `40058501597`, commit `08d82c3`):

- Dosya: `Dosya İnceleme Masası_0.1.0_x64_tr-TR.msi`
- Boyut: **6.537.216** bayt
- SHA-256: `46504e297900ae942265782d38942eaa0e5f6e0f0cc948e4492c96e62c002b0b`
- Artefakt: `dim-windows-x64` (MSI + `.exe`), iş **success**.

Türkçe ürün adı/açıklaması WiX'in varsayılan kod sayfasında (1252) hata
veriyordu (`LGHT0311`); `bundle.windows.wix.language = "tr-TR"` ile kod sayfası
1254 yapıldı.

**Sınırlamalar:** paket **imzasız** (ADR-0012). WebView2 kurulum modu Tauri
varsayılanında (`downloadBootstrapper`); çevrimdışı kurulum ve kullanıcı düzeyi
kaldırma denenmedi. ARM64 paket üretilemiyor → `docs/releases/F17/README.md`.

## Kurulum tatbikatı ve worker'ın Windows paketine girmesi (2026-11-06, F02-T08/T09)

**Ölçülen kusur (paket, gerçek):** `windows-binary` MSI'yi üretiyordu ama
**belge worker'ını hiç paketlemiyordu** — `scripts/build-worker.sh` yalnız macOS
`bundle` işinde çağrılıyordu. Önceki koşunun (`42181755831`) `dim-paket-msi-x64`
artefaktı indirilip MSI'nin dosya tablosuna bakıldı: `resources/worker` altında
yalnız **`.gitkeep` + `README.md`** var, `dim-worker.exe` **yok**. Kurulum
tatbikatı aynı paketi kurduğunda hedefte **4 dosya / 22.694.396 bayt** vardı —
yani kurulan uygulama hiçbir belgeyi açamazdı (`E_WORKER_MISSING`). Paket
"başarılı" görünürken ürünün çekirdeği eksikti.

**Düzeltme (`scripts/build-worker.sh`, `scripts/worker_manifest.py`, `desktop-build.yml`):**

- `build-worker.sh` artık Windows'ta da koşar: venv düzeni (`Scripts/python.exe`),
  çıktı adı (`dim-worker.exe`), `-m PyInstaller`, ve **yerel Python'a geçen her yol
  `cygpath -w` ile çevrilir** (git-bash `/d/a/...` yolunu Windows Python çözemez).
- Betik "üretildi" ile "çalışıyor"u ayırır: kopyalanan ikiliye **gerçek `ping`**
  gönderir; `pong` gelmezse düşer (içi boş onedir yeşil görünmesin).
- `worker_manifest.py` platform etiketini tek yerden üretir (`windows-AMD64` →
  `windows-x86_64`) ve **konsolu UTF-8'e sabitler**: Windows konsolu cp1252
  olduğu için ilk Windows koşusu tam bu satırda `UnicodeEncodeError` ile düştü
  (ölçüldü, düzeltildi — eski sürüm cp1252'de çöküyor, yenisi yazıyor).
- `windows-binary` işi: `setup-python` + `bash scripts/build-worker.sh` + paket
  içi worker kapısı (dosya sayısı > 50 ve gerçek `ping`).

**Ölçüm (koşu `42191355696`, Windows x64):** worker manifesti **117 dosya /
71.698.329 bayt / 0 bağ**, `verify` → *"doğrulanan 117 · sorun 0 · fazla 0"*;
paket dizininde **120 dosya**; MSI **41.115.800 bayt** (39,21 MiB), sha256
`549fb7b2…cda01e` (worker'sız hâli 8.290.304 bayt / `d4fe2445…`).

**Kurulum tatbikatı (`msi-install-drill.yml`, koşu `42193217878`):**

- Sessiz kurulum (`msiexec /i … /qn /norestart`) **çıkış 0**.
- ARP: `Dosya İnceleme Masası 0.1.0 → C:\Program Files\Dosya İnceleme Masası\`.
- Kurulan ağaç: **122 dosya / 94.421.532 bayt**.
- `resources\worker\dim-worker.exe` **5.945.161 bayt** — kurulum dizininden
  konuşturuldu: `{"pong":true,"workerVersion":"0.1.0"}` ve `capabilities`:
  `pdf 1.24.14 · docx 1.1.2 · udf 1 · image 10.4.0 · text` (`ocr`: **yok**,
  çalıştırıcıda tesseract kurulu değil).
- Kaldırma **çıkış 0**; uygulama ikilisi ve ARP kaydı kalmıyor.
- **Negatif kontrol:** aynı tatbikat **eski** MSI'ye (`42181755831`) karşı
  koşuldu → kurulum yine çıkış 0, ama 4 dosya ve **`kurulan pakette belge worker
  yok`** ile **kırmızı** (`42193554800`). Yani kapı gerçekten kusuru yakalıyor.
- **Tam hat yeşil:** `desktop-build` `42194554840` — `bundle` (macOS arm64 + x86_64),
  `windows-binary (x64)`, `manifest` ve tatbikat (`workflow_call` ile) **success**;
  yalnız Windows **ARM64** deneysel işi kırmızı (`continue-on-error`, F17).

**Ölçülen nüans (iddia edilmiyor):** kurulan `dim-desktop.exe` **aynı boyutta**
(22.692.864 bayt) ama sha256 **farklı** (`d7501397…` ≠ derlenen `f985cd88…`) —
Tauri paketleme sırasında ikiliyi yeniden yazıyor. Bu yüzden kimlik iddiası
**sürüm bilgisi** (`ProductVersion`/`FileVersion` = `0.1.0`) **+ MSI özeti**
üzerinden kurulur; "kurulan ikili derlenenle bayt bayt aynı" **denmez**.

**Koşular arası tekrarlanabilirlik (ölçüldü, iddia edilmiyor):** ikinci tam hat
koşusu (`42194554840`) aynı commit'te MSI'yi **41.107.608 bayt** / `9aeb78bf…`
üretti (ilki 41.115.800 / `549fb7b2…`); derlenen `.exe` özeti de koşular arasında
değişiyor (`2d467745…` ↔ `f985cd88…`). Yani **paket bit-tekrarlanabilir değil**
(`.dmg`de de aynı durum). Buna karşılık **kurulan ağaç iki koşuda da birebir**:
122 dosya / 94.421.532 bayt, worker 5.945.161 bayt. Karşılaştırma manifest
üzerinden yapılır, koşular arası dosya özeti üzerinden değil.

**Tatbikatın kendisi yeniden koşulabilir:** `msi-install-drill.yml` ayrı bir
yeniden kullanılabilir iş akışı; `desktop-build` onu `workflow_call` ile çağırır,
elle `artifact_run_id` verilerek **25 dakikalık yeniden derleme beklemeden**
herhangi bir koşunun MSI'sine karşı koşulabilir. (Ders: çağıran iş
`permissions: actions: read` vermezse GitHub iş akışını `startup_failure` ile
reddediyor — ölçüldü ve düzeltildi.)

**Dürüst sınırlar:** (a) OCR Windows paketinde **yok** (tesseract gömülmedi —
F02-T07 kararı); (b) kurulum **GUI açmıyor**: gerçek Tauri penceresi, WebView2
indirme yolu ve görsel QA ölçülmedi; (c) paket **imzasız** (ADR-0012);
(d) ARM64 MSI üretilemiyor (F17); (e) tatbikat `windows-latest` üzerinde
yönetici oturumunda koşar — son kullanıcı makinesindeki UAC/elevation deneyimi
ölçülmedi; (f) kaldırma ürün verisini (`%APPDATA%`) silmez (kasıtlı).

## Doğrulama

GitHub Actions `ci`: 6/6 iş yeşil (sözleşme, arayüz, rust ×2, masaüstü, python).
`desktop-build` imzasız `.app` artefaktı üretir (F16'da imzalanacak) ve Windows
x64 MSI'yi yukarıdaki kanıtla üretir.

## Açık

- WebView2 **indirme yolu** (çevrimdışı kurulum, UAC/elevation) ölçülmedi; kurulum/kaldırma
  tatbikatı artık CI'da (yukarıdaki bölüm) ama gerçek Tauri penceresi açılmıyor.
- Windows testleri ayrı işte (`windows güvenli depo`); her push'ta koşmaz.

## Worker'ın pakete gömülmesi (F02-T07)

- `scripts/build-worker.sh`: PyInstaller **onedir** (`dim-worker.spec`), `workers/document[all]`
  bağımlılıkları venv'e kurulur, çıktı `apps/desktop/src-tauri/resources/worker/` altına kopyalanır.
- `tauri.conf.json` `bundle.resources: ["resources/worker/**/*"]` — macOS'ta
  `Contents/Resources/resources/worker/` altına düşer.
- `bundled_worker_exe()` bu çift `resources` yolunu da arar (önceki hâlde yalnız
  `Contents/Resources/worker` aranıyordu → paketli uygulamada `E_WORKER_MISSING`).
- NPM paketleri yayınlanan sürümlere sabitlendi (`@tauri-apps/api|cli 2.12.4`,
  `plugin-dialog 2.8.3`); `pnpm-lock.yaml` manifest ile eşitlendi.

### Gerçek doğrulama (macOS arm64, imzasız paket)

`dim-aarch64-apple-darwin.zip` indirildi, `.app` açıldı, paket içindeki ikili
doğrudan NDJSON ile konuşturuldu:

```
$ printf '{"v":1,"id":"1","method":"ping","params":{}}\n' | .../worker/dim-worker
{"v":1,"id":"1","ok":true,"result":{"pong":true,"workerVersion":"0.1.0"}}

$ ... capabilities
pdf 1.24.14 · docx 1.1.2 · udf 1 · image 10.4.0 · ocr eng+osd · maxPages 2000
```

### Kalan

- **Tesseract ikilisi pakete gömülmedi**; OCR için sistemde kurulu olmalı, yoksa
  `E_OCR_MISSING`. Dil verisi (`tur`) de paketlenmiyor. (Windows kurulumunda da
  aynı: kurulan worker `ocr.available=false` bildirir — ölçüldü 2026-11-06.)
- Windows paketi **worker'ı taşıyor** (2026-11-06); MSI 41,1 MB ve kurulum tatbikatı CI'da
  (`msi-install-drill.yml`).
- `.app` imzasız; Gatekeeper uyarısı F16'da çözülecek.

## Windows çalışma alanı testleri — sınama betiği kapısı (2026-11-30)

**Ölçülen kusur (gerçek CI, 5 hafta):** `windows-check` (haftalık + elle;
`cargo check --workspace --all-targets` + `cargo test --workspace --all-targets`,
`windows-latest`) eklendiği 2026-10-23'ten beri **hiç yeşil olmadı**. İlk koşudan
(2026-10-26, run `40292849553`) bu yana aynı hata: `crates/cli-adapters/src/probe.rs`
sınama yardımcısı `std::os::unix::fs::PermissionsExt` + `Permissions::from_mode`
kullanıyor, `#[cfg(unix)]` yok → Windows'ta `E0433` + `E0599`,
`dim-cli-adapters` `lib test` derlenmiyor. Hata cli-adapters'ta durduğu için
Windows'ta **hiçbir** çalışma alanı testi koşmuyordu (beş ardışık kırmızı koşu:
26 Eki, 2/9/16/23 Kas).

**Düzeltme (yalnız sınama kodu; ürün davranışı değişmedi):** `script` yardımcısı
(`#!/bin/sh` + `0755`) ve ona bağlı üç test `#[cfg(unix)]` ile kapılandı
(`probe_runs_real_process_in_isolated_dir`,
`cancelled_probe_reports_cancelled_without_waiting`,
`interactive_only_adapter_never_runs`); `RunStatus` importu da Unix'e bağlı.
Platform nötr iki test (`probe_request_uses_only_version_args_and_safe_env`,
`sandbox_is_empty_isolated_and_removed`) Windows'ta da derlenir ve koşar.
Gerekçe: Windows'ta `std::os::unix` yok; betiğin Windows muadili
(cmd.exe/PowerShell) sınanan şeyi değiştirirdi — susmak yerine açıkça kapılandı
(diğer modüller `hardening`, `sandbox`, `exec` aynı deseni kullanıyor).

**Kanıt (kırmızı-önce, yerel gerçek Windows hedefi):** `cargo check
-p dim-cli-adapters --all-targets --target x86_64-pc-windows-msvc` →
`E0433`/`E0599` (`scratch/dim-t18-red-win.log`, EXIT=101); düzeltmeden sonra aynı
komut **EXIT=0** (`scratch/dim-t18-green-win.log`; yalnız `capability.rs`te iki
mevcut kullanılmayan-import uyarısı — bu dilimde dokunulmadı). Host: `cargo test
-p dim-cli-adapters --all-targets` **186 lib + 5 entegrasyon geçti** (1+1
yoksayıldı); `clippy -D warnings` + `cargo fmt --all -- --check` temiz.

**CI (ölçüldü, iş iş):** kod `79a4ebf` → `ci.yml` run **`46380892060` 10/10
YEŞİL**: `dim-storage` **896** iki OS'ta (`1 ignored`): macos-15 **842,68 s** /
ubuntu-latest **1.737,78 s**; `arayüz` 67 dosya / **1514** test, paket
`index-CmXiKRxt.js` **736,70 kB** / gzip **195,36 kB** (değişmedi — arayüz kodu
değişmedi); `masaüstü kabuk` **54 koştu · 0 düştü · 5 yoksayıldı** + gerçek
worker testleri 5/5. `windows-check` run **`46380952742`**: **Derleme (cargo
check --workspace --all-targets) artık YEŞİL** — ardından `Testler` **121 geçti
· 7 düştü**: `arch::tests::script_*` (2 — shebang yorumlayıcı yolu Unix `/`
bekliyor), `attack::tests::*` (3 — fikstür `sh` ile betik çalıştırıyor; Windows
`\\?\` yolunu bash açamıyor, çıkış 127), `residue::tests::*` (2 — sembolik
bağ/izin semantiği POSIX). Yani derleme kapısı açıldı; Windows'ta testlerin
**anlamlı** hâle gelmesi bu 7 platform varsayımının ayrı dilimde kapatılmasına
bağlı.

**Dürüst sınırlar:** (a) bu dilim Windows'ta **derlemeyi** açar; testlerin
tamamını yeşile çevirmez — 7 Unix varsayımı **ölçüldü, düzeltilmedi**; (b)
`windows-check` hâlâ haftalık/elle, push kapısı değil; (c) `attack` fikstürü ürün
komutu (`cli_attack_fixture`) tarafından da kullanılıyor → Windows'ta bu
kendini-sınama düşebilir (ölçülen 3 test); düzeltmesi ayrı dilim/insan kararı;
(d) ARM64 (F17) ve MSI (F02-T08/T09) bu dilimin kapsamı dışında; (e) tam
çalışma alanı testi yerelde koşulmadı (CI kapsar).

## Windows test varsayımları — 7 kırmızıdan 1'e (2026-11-30)

Önceki bölüm 7 Unix varsayımını **ölçmüş, düzeltmemişti**. Aynı gün üç dilim
kapandı — `3d22f9e` ve `ec4de6f` kendi `ci.yml` koşularında, `e2351d0` ise
birleşik `911183e` ağacında ölçüldü (`ci.yml` **`46430382092` 10/10 YEŞİL**:
`dim-storage` **896** iki OS'ta (`1 ignored`; macos-15 **678,40 s** /
ubuntu-latest **1.323,18 s**), `arayüz` 67 dosya / **1514** test). `e2351d0`in
kendi koşusu sonraki push tarafından iptal edildi (concurrency) — ayrı "yeşil"
iddiası yok.

**1) `3d22f9e` — cli-adapters (3 dosya, +152/−8):**
- `arch.rs` shebang tanıma iki ayırıcıyı bilir: `command_basename`
  (`/usr/bin/env` → `env`, `C:\Windows\System32\env.exe` → `env`), `has_path_separator`
  (POSIX'te yalnız `/`, Windows'ta `/` + `\`), `is_env_assignment` (`FOO=C:\x`
  komut değildir). Üretim davranışı: Windows biçimli shebang artık tanınır;
  POSIX'te davranış aynı. 3 yeni platformdan bağımsız test.
- `attack.rs` fikstür yolu: Windows `canonicalize` `\\?\` (verbatim) öneki ekliyor
  ve MSYS `sh` bu yolu açamıyordu (ölçülen çıkış 127). `strip_verbatim_prefix` +
  `plain_path` öneki kaldırır (`\\?\UNC\` → `\\`), `shell_path` kabuğa `/`
  ayırıcılı yol verir. 2 platformdan bağımsız + 1 Windows'ta koşan test.
- `residue.rs` iki sembolik bağ testi `#[cfg(unix)]`: Windows'ta bağ kurmak
  ayrıcalık ister; bağ kurulmadan test boş konumda geçerdi (yanlış güven).

**2) `ec4de6f` — dim-storage lib (2 dosya, +6):** `backup_retention` ve `blob_disk`
sembolik bağ testleri `#[cfg(unix)]` (aynı gerekçe).

**3) `e2351d0` — bench_scale rapor yolu testi (1 dosya, +40/−5):** iki platform
varsayımı: (a) `contains("crates/storage/../..")` Windows'ta düşüyordu — yol
doğruydu (`D:\…\crates\storage\..\..\docs\…`), ayırıcı `\` olduğu için dizge
aramıyordu; (b) `"/tmp/ornek.json"` Windows'ta **mutlak değildir** (sürücü öneki
yok) → göreli sayılıp depo köküne eklenirdi. Artık depo kökü **bağımsız** kurulur
(`manifest_dir.parent().parent()`) ve çözülen yol `lexical_normalize` ile bileşen
bazında karşılaştırılır; mutlak yol örneği `std::env::temp_dir()`den gelir. Host:
`cargo test -p dim-storage --test bench_scale` **3 geçti · 1 yoksayıldı**;
`rustfmt --check` temiz. Windows hedefiyle yerel derleme **denenmedi**: openssl-src
çapraz derlemesi perl ister (F17'deki aynı upstream engel) → kanıt CI.

**Ölçülen (windows-check `46405778632`, `ec4de6f`):** Derleme **YEŞİL**; Testler
**1.164 geçti · 1 düştü · 5 yoksayıldı** — düşen tek test yukarıdaki `bench_scale`
iddiasıydı; `dim-storage` lib **895 geçti**, cli-adapters **131** (7 varsayımın
tamamı Windows'ta yeşil). Dürüst: `cargo test` fail-fast ilk düşen ikilide durduğu
için `dim-storage`ın kalan dokuz entegrasyon ikilisi (`crash_recovery`,
`disk_full`, `intext_real_layout`, `plaintext`, `queue_latency`, `rollback_drill`,
`scope_guard_cost`, `search_cost_bench`, `search_scan_bench`) ve `dim-vault`
testleri o koşuda **hiç koşmadı**; `e2351d0` koşusu bunları da ölçer.

**Tanı iyileştirmesi:** `windows-check.yml` Testler adımı artık
`cargo test --workspace --all-targets --no-fail-fast` koşar — kapı gevşemez (tek
düşen test işi yine kırmızı yapar), ama kalan ikililerdeki varsayımlar tek koşuda
görünür olur; ilk düşende durmak 2026-11-30'da dokuz ikiliyi görünmez kılmıştı.

**Ölçülen — ilk tam yeşil (`windows-check` `46430413352`, `911183e`, `--no-fail-fast`):**
Derleme **YEŞİL**; Testler **1.207 geçti · 0 düştü · 18 yoksayıldı** (39 paket,
`running 896` lib → **895 geçti · 1 yoksayıldı**, **2.237,04 s** = 37 dk 17 s).
Bu, `windows-check`in **ilk tam yeşil koşusudur** (2026-10-23'te eklendi; 26 Eki,
2/9/16/23/30 Kas ardışık kırmızılar). Önceki koşuda hiç koşmayan `dim-storage`
entegrasyon ikililerinin **dokuzu da** Windows'ta geçti: `crash_recovery`,
`disk_full`, `intext_real_layout`, `plaintext`, `queue_latency`, `rollback_drill`,
`scope_guard_cost`, `search_cost_bench`, `search_scan_bench`; `dim-vault`
(lib + `package` + `password_change`), `dim-ingest` (worker/OCR/temizlik),
`dim-cli-adapters` (131 lib + 6 örnek) ve kalan altı kasa da yeşil. Panik yok,
`test result: FAILED` satırı yok. Sınır: bu bir Windows **test** kanıtıdır —
gerçek Tauri penceresi/MSI kurulumu **insan/ortam bekliyor**.

**Durum:** `ci.yml` `46435532800` (`af37297`) **10/10 yeşil (ölçüldü)**;
`windows-check` `46430413352` (`911183e`, `--no-fail-fast`) **tam yeşil
(ölçüldü)**. `windows-check` hâlâ haftalık/elle, push kapısı değil; ARM64 (F17)
ve MSI (F02-T08/T09) kapsam dışı — MSI doğrulaması insan/ortam bekliyor.

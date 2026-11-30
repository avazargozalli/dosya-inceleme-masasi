# F17 — Windows ARM64 paketleme

- **Durum:** **ENGELLİ (upstream)** — kod tarafı hazır, derleme SQLCipher/OpenSSL
  yüzünden aarch64 Windows'ta tamamlanmıyor. **2026-12-01 güncellemesi:** native
  `windows-11-arm` koşucusunda imzasız ARM64 MSI **üretildi** (elle sonda;
  §"Native windows-11-arm ölçümü"). Yayın matrisi hâlâ değişmedi.
- **Tarih:** 2026-10-24 (ölçüm güncellemesi: 2026-12-01)

## Ne yapıldı

`desktop-build` işi matrise ayrıldı: `x86_64-pc-windows-msvc` (x64) ve
`aarch64-pc-windows-msvc` (arm64). Her hedef kendi `--target`'ıyla
`tauri build --bundles msi` çalıştırır, MSI'nin varlığını **boyut + sha256** ile
kanıtlar ve artefakta koyar (`if-no-files-found: error`).

## Neden ARM64 üretilemiyor

Run `40058501597` (commit `08d82c3`):

- **x64: BAŞARILI** — `Dosya İnceleme Masası_0.1.0_x64_tr-TR.msi`,
  6.537.216 bayt,
  sha256 `46504e297900ae942265782d38942eaa0e5f6e0f0cc948e4492c96e62c002b0b`.
- **arm64: BAŞARISIZ** — `openssl-sys v0.9.117` / `openssl-src` vendored OpenSSL
  derlemesi `HostX64\arm64\nmake.exe` altında düşüyor:
  `fatal error C1083: Cannot open compiler generated file: ''` →
  `NMAKE : fatal error U1077` → `error: failed to build custom build command for openssl-sys`.

Sebep bizim kodumuz değil: `rusqlite` `bundled-sqlcipher-vendored-openssl`
özelliği SQLCipher'ı OpenSSL ile statik derliyor; `openssl-src` Windows ARM64
çapraz derlemesini desteklemiyor.

## Karar

- ARM64 işi **deneysel** (`continue-on-error`) olarak matriste kalır: kırılınca
  ana hattı kırmızıya çevirmez ama durum görünür kalır.
- ARM64 MSI **üretilmedi**; "destekleniyor" denmez.
- Çözüm yolları (upstream bekliyor): `openssl-src` ARM64 düzeltmesi, SQLCipher'ı
  sistem OpenSSL'iyle bağlamak veya Windows ARM64'te farklı şifreleme sağlayıcısı.
  Üçü de mimari karar gerektirir; insan onayı olmadan değiştirilmedi.

## Doğrulama

- `gh run view 40058501597` → `windows-binary (x86_64…, x64)` **success**,
  `(aarch64…, arm64)` **failure** (yukarıdaki OpenSSL hatası).
- macOS `bundle` işleri (aarch64 + x86_64 .app) aynı koşuda **success**.

## Native `windows-11-arm` ölçümü (2026-11-30 / 12-01)

Çapraz derleme engelinin native ARM64 koşucuda sürüp sürmediği iki elle sondayla ölçüldü
(`workflow_dispatch`; yayın hattı değil):

1. **Rust/SQLCipher sondası** — `f17-arm64-probe.yml`, run `46445352981` (commit
   `a93df1a`): `windows-11-arm` üzerinde `cargo check -p dim-storage --all-targets`
   **başarılı**, `Finished dev profile … in 11m 18s`. 2026-10-24'teki
   `HostX64\arm64\nmake.exe` hatası native koşucuda yok; vendored OpenSSL/SQLCipher
   ARM64'te derleniyor.
2. **MSI sondası (aynı gün)** — `f17-arm64-msi-probe.yml`, run `46448003964` (commit
   `547119c`): Rust aşamasına gelmeden **belge worker'ı** düştü: `pymupdf==1.24.14`
   Windows ARM64 tekerleği yayımlamıyor (yalnız `win32`/`win_amd64`); pip kaynaktan
   derlemeye geçip Visual Studio aradı (`Exception: Unable to find Visual Studio`) —
   koşucuda VS yok.

### Tekerlek ölçümü ve düzeltme

- PyPI (2026-12-01): `pymupdf` için **tek** `win_arm64` tekerleği `1.28.2`
  (`pymupdf-1.28.2-cp310-abi3-win_arm64.whl`, 2026-08-06). `Pillow 10.4.0` ve
  `PyInstaller 6.11.1` zaten `win_arm64` tekerleği taşıyor.
- Pin `1.24.14 → 1.28.2` yükseltildi (`workers/document/pyproject.toml`); üçüncü taraf
  bildirimi yeniden üretildi: yeni üstveri serbest metni
  `Dual Licensed - GNU AFFERO GPL 3.0 or Artifex Commercial License` →
  `AGPL-3.0-only` (ürün AGPL dalı; COPYING tek satır, "any later version" yok).
  Eşleme `scripts/third_party_notices.py` içinde kendi kendine testle pinlendi.
- Yerel kanıt: worker testleri **158/158** + uçtan uca duman (ping/capabilities/PDF
  metni/shutdown) yeşil; PyInstaller paketi **117 dosya / 88.847.300 bayt**, manifest
  doğrulaması **sorun 0** (macOS arm64).

### Yeni sonda sonucu (ARM64 MSI üretildi)

`f17-arm64-msi-probe.yml`, run `46531533520` (commit `c992107`, `windows-11-arm`):
**başarılı**.

- Belge worker'ı paketlendi: **116 dosya**, paket içi `ping` → `"pong":true`.
- `tauri build --bundles msi` **15 dk 22 s**.
- MSI: `Dosya İnceleme Masası_0.1.0_arm64_tr-TR.msi`,
  **43.806.283 bayt**, sha256
  `d294434ab351fdbf09d549f2795f5325975fc7ec4d6fc09b3bea80f06d62bc29`;
  artefakt `f17-arm64-msi-probe` (id `15431414198`, 43.399.981 bayt).
- `ci.yml` run `46531522321` (aynı commit) **10/10 yeşil** (worker pytest + duman,
  SBOM/bildirim kapısı dâhil).

### Dürüst sınırlar

- Bu bir **ölçüm sondasıdır**: `desktop-build.yml` yayın matrisi hâlâ x64 koşucuda
  çapraz derleme yapıyor ve ARM64 işi `continue-on-error`; matrisi değiştirmek ayrı karar.
- MSI **imzasız** (ADR-0012 kapsamı) ve **gerçek ARM64 Windows makinede kurulup
  çalıştırılmadı** — kurulum/açılış/worker testi insan bekliyor.
- `windows-11-arm` koşucusu yayın hattında kullanılmıyor; sonda elle tetiklendi.
- PyMuPDF 1.28.2 yükseltmesi metin çıkarımı/karartma davranışını değiştirebilir; 158
  worker testi + duman yeşil, ancak gerçek müvekkil benzeri PDF korpusuyla uçtan uca
  karşılaştırma **insan bekliyor**.


//! F12-T06 — emsal **toplu içe alma**.
//!
//! Akış: kullanıcı birden çok karar dosyası ve isteğe bağlı bir künye listesi
//! (CSV) seçer. Metin çıkarma belge worker'ında yapılır (çağıran katman);
//! bu modül **yalnız** künye/metin eşlemesini ve kasaya yazımı yönetir.
//!
//! Kurallar:
//! - Aynı künye + **aynı** metin: yeni sürüm açılmaz (`duplicate`).
//! - Aynı künye + **farklı** metin: sessiz birleştirme yok; yeni nüsha
//!   `identity_conflict=1` ile eklenir ve incelemeye sunulur (`conflict`).
//! - Farklı mahkeme/daire aynı numarayı kullansa bile ayrı emsaldir.
//! - Künye listesindeki bir dosya adı iki kez geçerse içe alma **durmaz**,
//!   liste reddedilir: hangi satırın geçerli olduğu tahmin edilmez.
//! - `dosya` değeri **yol** olarak yazılabilir (`C:\Davalar\ihtar.pdf`,
//!   `/Users/av/Davalar/ihtar.pdf`); yol **kimliktir**: eşleşme, seçilen
//!   dosyanın yolu aynı bileşenlerle bitiyorsa yapılır. Sonu ayırıcıyla biten
//!   değer klasör yoludur ve hiçbir dosyayla eşleşmez. Yalnız dosya **adı**
//!   yazan satır aynı adlı birden çok dosyaya uyarsa hiçbirine uygulanmaz:
//!   hangi dosyaya ait olduğu tahmin edilmez, raporlanır (F12-T06
//!   genişletmesi 5).
//! - Künye listesi virgül, noktalı virgül (Türkçe Excel) veya sekme ile
//!   ayrılmış olabilir; kodlama UTF-8 ya da Windows-1254'tür (Excel'in
//!   Türkçe Windows'taki "CSV" varsayılanı).

use std::borrow::Cow;

use rusqlite::OptionalExtension;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::parsing::{compose_precomposed_owned, turkish_lower};
use crate::{now_iso, Database, NewPrecedent, PrecedentVersionRow, StorageError};

/// Künye listesi üst sınırı. Daha büyük dosya bir avukatın elle hazırladığı
/// liste değildir; sessizce kırpmak yerine açıkça reddedilir.
pub const MANIFEST_MAX_BYTES: usize = 4 * 1024 * 1024;

/// Künye listesindeki bir satır. Yalnız `file` zorunludur; boş alanlar
/// varsayılan künyeden tamamlanır.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ManifestRow {
    /// Dosya adı ya da **yol** (`C:\Davalar\ihtar.pdf`,
    /// `/Users/av/Davalar/ihtar.pdf`, `2024/ihtar.pdf`). Yol yazılmışsa
    /// eşleşme yalnız **son parça** (dosya adı) üzerinden yapılır; ayırıcı
    /// yoksa değer dosya adı sayılır (F12-T06 genişletmesi 4). Eşleşme
    /// **Türkçe** büyük/küçük harf duyarsızdır (`İ`↔`i`, `I`↔`ı`, F12-T07);
    /// ayrışmış (NFD) Türkçe harf birleşik biçimiyle eşleşir.
    pub file: String,
    pub court: Option<String>,
    pub chamber: Option<String>,
    pub docket_no: Option<String>,
    pub decision_no: Option<String>,
    pub decision_date: Option<String>,
    pub title: Option<String>,
    pub source_url: Option<String>,
    pub user_tags: Vec<String>,
    pub legal_issue: Option<String>,
}

/// Dosya adı ve künye kimliği karşılaştırma anahtarı (F12-T07, F12-T06 gen 13):
/// önce ayrışmış harfleri birleştirir (`İ` = `I` + U+0307, `Ş` = `S` + U+0327,
/// `é` = `e` + U+0301), sonra Türkçe küçük harfe indirir (`İ`→`i`, `I`→`ı`).
/// Tek kaynak: `parsing` (`compose_precomposed_owned` + `turkish_lower`) —
/// ikinci harf tablosu yok. F12-T14aq: birleştirme ailesi Latin-1 + Latin
/// Extended-A'dır; macOS/HFS ayrışmış dosya adı (`cafe\u{0301}.pdf`) birleşik
/// adla eşleşir. Latin Extended-B ve sonrası birleştirilmez (kapalı aile).
fn name_key(raw: &str) -> String {
    turkish_lower(&compose_precomposed_owned(raw))
}

/// Değer sonu ayırıcıyla bitiyor mu (klasör yolu)? Böyle bir satır hiçbir
/// dosyayla eşleşmez: kullanıcı dosya değil klasör yazmıştır, tahmin yok.
fn is_folder_value(raw: &str) -> bool {
    let trimmed = raw.trim();
    trimmed.ends_with('/') || trimmed.ends_with('\\')
}

/// Yol bileşenleri (F12-T06 genişletmesi 5): hem Windows (`\`) hem POSIX (`/`)
/// ayırıcısı, ikisi karışık yazılsa da; boş bileşenler atılır. Ayırıcı
/// içermeyen değer **tek** bileşendir (dosya adı) — kimlik bilgisi taşımaz.
fn path_components(raw: &str) -> Vec<&str> {
    raw.trim()
        .split(['/', '\\'])
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .collect()
}

/// Tek bileşen eşleşmesi: tam ad ya da uzantısız gövde (Türkçe harf duyarsız).
/// `listed` künye satırındaki bileşen, `actual` dosya yolundaki bileşendir.
fn component_name_matches(listed: &str, actual: &str) -> bool {
    let listed_key = name_key(listed);
    if listed_key.is_empty() {
        return false;
    }
    if listed_key == name_key(actual) {
        return true;
    }
    let stem = actual.rsplit_once('.').map_or(actual, |(base, _)| base);
    !stem.is_empty() && listed_key == name_key(stem)
}

/// İki `dosya` değeri **aynı dosyayı** hedefleyebilir mi? Bileşenlerden biri
/// diğerinin soneki ise evet (`ihtar.pdf` ↔ `C:\Davalar\ihtar.pdf`); farklı
/// klasörlerdeki aynı ad (`C:\a\ihtar.pdf` ↔ `D:\b\ihtar.pdf`) artık ayrı
/// dosyalardır (F12-T06 genişletmesi 5). Klasör yolu (sonu ayırıcı) hedefsizdir.
fn values_may_target_same_file(a: &str, b: &str) -> bool {
    if is_folder_value(a) || is_folder_value(b) {
        return false;
    }
    let a = path_components(a);
    let b = path_components(b);
    if a.is_empty() || b.is_empty() {
        return false;
    }
    let (long, short) = if a.len() >= b.len() {
        (&a, &b)
    } else {
        (&b, &a)
    };
    let (long_last, long_dirs) = long.split_last().expect("boş değil");
    let (short_last, short_dirs) = short.split_last().expect("boş değil");
    let tail = &long_dirs[long_dirs.len() - short_dirs.len()..];
    if !short_dirs
        .iter()
        .zip(tail)
        .all(|(x, y)| name_key(x) == name_key(y))
    {
        return false;
    }
    component_name_matches(short_last, long_last) || component_name_matches(long_last, short_last)
}

/// Seçilen dosya: raporda görünen **ad** ve kullanıcının seçtiği **mutlak
/// yol** (kimlik). Çekirdek yolu yalnız eşleştirmede kullanır; kalıcı yazma
/// yoktur.
#[derive(Debug, Clone, Copy)]
pub struct SelectedFile<'a> {
    pub name: &'a str,
    pub path: &'a str,
}

impl ManifestRow {
    /// **Ad** düzeyinde eşleşme (F12-T06 genişletmesi 5 öncesi tek kural):
    /// son bileşen dosya adı ya da uzantısız gövdeyle eşleşir. Yol taşıyan
    /// satırda da son bileşen aranır; kimlik ayrımı `matches_path`tedir.
    fn matches_name(&self, file_name: &str) -> bool {
        if is_folder_value(&self.file) {
            return false;
        }
        let listed = path_components(&self.file);
        let Some(last) = listed.last() else {
            return false;
        };
        component_name_matches(last, file_name)
    }

    /// **Yol kimliği** (F12-T06 genişletmesi 5): satırda klasör bileşeni varsa
    /// eşleşme yalnız seçilen dosyanın yolu aynı bileşenlerle bitiyorsa olur
    /// (`C:\Davalar\2024\ihtar.pdf` ↛ `/x/2023/ihtar.pdf`). Ad satırı (tek
    /// bileşen) burada eşleşmez — kimlik bilgisi taşımaz; onu `matches_name`
    /// çözer. Klasör yolu hiçbir dosyayla eşleşmez.
    fn matches_path(&self, file_path: &str) -> bool {
        if is_folder_value(&self.file) {
            return false;
        }
        let listed = path_components(&self.file);
        if listed.len() < 2 {
            return false;
        }
        let file = path_components(file_path);
        if file.len() < listed.len() {
            return false;
        }
        let (listed_last, listed_dirs) = listed.split_last().expect("boş değil");
        let (file_last, file_dirs) = file.split_last().expect("boş değil");
        if !component_name_matches(listed_last, file_last) {
            return false;
        }
        let tail = &file_dirs[file_dirs.len() - listed_dirs.len()..];
        listed_dirs
            .iter()
            .zip(tail)
            .all(|(listed, actual)| name_key(listed) == name_key(actual))
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Manifest {
    /// Listenin (çözülmüş metnin) SHA-256'sı; hangi listenin kullanıldığı
    /// denetimde izlenir. Kodlama çözümü (ör. Windows-1254) hash'i etkilemez:
    /// aynı metin aynı hash'i verir.
    pub hash: String,
    pub rows: Vec<ManifestRow>,
    /// Yorumlanamayan ama içe almayı durdurmayan satırlar (ör. boş dosya adı).
    pub warnings: Vec<String>,
}

/// Künye listesinin seçilen dosyalara uygulanması (F12-T06 genişletmesi 5).
/// Tek karşılaştırma kaynağı: `Manifest::resolve`.
#[derive(Debug)]
pub struct ManifestResolution<'a> {
    rows: Vec<Option<&'a ManifestRow>>,
    ambiguous: Vec<bool>,
    /// Birden çok dosyaya uyan ve bu yüzden **hiçbirine uygulanmayan** satırlar.
    pub ambiguous_rows: Vec<String>,
    /// Uygulanmayan satırlar (hiçbir dosyaya uymadı ya da dosyası başka
    /// satırla eşleşti). Sıra listenin sırasıdır.
    pub unused_rows: Vec<String>,
}

impl<'a> ManifestResolution<'a> {
    /// `file_index` sırasındaki (seçim sırası) dosyaya uygulanacak satır.
    #[must_use]
    pub fn row_for(&self, file_index: usize) -> Option<&'a ManifestRow> {
        self.rows.get(file_index).copied().flatten()
    }

    /// `file_index` sırasındaki dosyanın **adı** listede birden çok dosyaya
    /// uydu mu? `true` ise satır uygulanmaz; künye varsayılandan gelir ve
    /// arayüz bunu söyler.
    #[must_use]
    pub fn is_ambiguous(&self, file_index: usize) -> bool {
        self.ambiguous.get(file_index).copied().unwrap_or(false)
    }
}

impl Manifest {
    /// Satırları seçilen dosyalara **tek turda** çözer. Kural:
    /// - Satırda klasör bileşeni varsa yalnız **yol soneki** uyan dosyalar
    ///   adaydır (kimlik); ad satırı için ad eşleşmesi adaydır.
    /// - Aday **tek** dosya ise satır ona uygulanır; **birden çok** dosya ise
    ///   satır hiçbirine uygulanmaz ve `ambiguous_rows`ta adıyla görünür
    ///   (yanlış künye yazmaktansa varsayılan + uyarı).
    /// - Aday yoksa ya da dosyası başka satırla eşleşmişse `unused_rows`ta
    ///   görünür.
    #[must_use]
    pub fn resolve<'a>(&'a self, files: &[SelectedFile<'_>]) -> ManifestResolution<'a> {
        let mut rows: Vec<Option<&'a ManifestRow>> = vec![None; files.len()];
        let mut ambiguous = vec![false; files.len()];
        let mut ambiguous_rows = Vec::new();
        let mut unused_rows = Vec::new();
        for row in &self.rows {
            // Yol taşıyan satır **kimliktir**: yalnız yol soneki uyan dosyalar
            // adaydır; ad benzerliğiyle eşleşmez (yanlış klasör = eşleşme yok,
            // satır kullanılmamış olarak raporlanır). Ad satırı ise adla aranır.
            let is_path_row = path_components(&row.file).len() >= 2;
            let candidates: Vec<usize> = if is_path_row {
                files
                    .iter()
                    .enumerate()
                    .filter(|(_, file)| row.matches_path(file.path))
                    .map(|(index, _)| index)
                    .collect()
            } else {
                files
                    .iter()
                    .enumerate()
                    .filter(|(_, file)| row.matches_name(file.name))
                    .map(|(index, _)| index)
                    .collect()
            };
            match candidates.as_slice() {
                [] => unused_rows.push(row.file.clone()),
                [only] => {
                    if rows[*only].is_some() {
                        unused_rows.push(row.file.clone());
                    } else {
                        rows[*only] = Some(row);
                    }
                }
                several => {
                    ambiguous_rows.push(row.file.clone());
                    for index in several {
                        ambiguous[*index] = true;
                    }
                }
            }
        }
        ManifestResolution {
            rows,
            ambiguous,
            ambiguous_rows,
            unused_rows,
        }
    }

    /// Tek dosya **adı** için satır (kimlik bilgisi yok → yol satırı
    /// eşleşmez). `resolve`ün ince sarmalayıcısıdır; ikinci karşılaştırma yok.
    #[must_use]
    pub fn row_for(&self, file_name: &str) -> Option<&ManifestRow> {
        let files = [SelectedFile {
            name: file_name,
            path: "",
        }];
        self.resolve(&files).row_for(0)
    }

    /// Seçilen dosya **adlarıyla** hiç eşleşmeyen satırların `dosya` değerleri
    /// (yol satırları kimlik doğrulanamadığı için kullanılmamış sayılır;
    /// komut katmanı `resolve` ile tam yolları geçirir).
    #[must_use]
    pub fn unused_rows(&self, file_names: &[&str]) -> Vec<String> {
        let files: Vec<SelectedFile<'_>> = file_names
            .iter()
            .map(|name| SelectedFile { name, path: "" })
            .collect();
        self.resolve(&files).unused_rows
    }
}

fn manifest_error(message: impl Into<String>) -> StorageError {
    StorageError::Manifest(message.into())
}

/// Başlık eşleştirme anahtarı (F12-T06 genişletmesi 6): BOM/boşluk kırpılır,
/// Unicode küçük harfe inilir, **ayrışmış (NFD) yazım birleştirilir**.
/// `İ` küçük harfte iki kod noktası üretir (`i` + `U+0307`); birleştirme
/// tablosu bunu `i`ye indirir — aksi hâlde `DAİRE`/`TARİH` gibi büyük harfli
/// Türkçe Excel başlıkları eşleşmez ve içe alma `E_MANIFEST` ile düşerdi.
/// Aynı tablo macOS panosunun ayrışmış başlığını da (`S` + `U+0327` → `ş`)
/// birleştirir. `I` ASCII `i` olur (İngilizce `ISSUE` korunur): başlık
/// **etiket**tir, dosya adı gibi kimlik değil — `name_key`nin Türkçe `I`→`ı`
/// kuralı buraya uygulanmaz. Türkçe `BAŞLIK` bu yüzden `başlik`e iner;
/// `column_for` iki yazımı da (`ı`/`i`) tanır.
///
/// Genişletme 8: başlık bir **etiket**tir; **iç boşluk koşusu** tek boşluğa
/// katlanır ve **sondaki nokta/iki nokta** atılır. Avukat Excel'de
/// `ESAS NO.` / `KARAR NO.:` yazar, hücreye Alt+Enter ile satır sonu (ya da
/// Word'den NBSP) bırakır — bunlar sütunun anlamını değiştirmez, katlanmazsa
/// liste tümden `E_MANIFEST` ile düşüyordu. Kural **kapalıdır**: yalnız
/// boşluk koşusu ve `.`/`:` soneki; başka noktalama (`ESAS NO-`) ve
/// tanınmayan sözcük (`OKUL.`) açık hatadır.
fn header_key(raw: &str) -> String {
    let lowered = raw
        .trim()
        .trim_start_matches('\u{feff}')
        .trim()
        .to_lowercase();
    let composed = compose_precomposed_owned(&lowered);
    let mut key = String::with_capacity(composed.len());
    let mut pending_space = false;
    for ch in composed.chars() {
        if ch.is_whitespace() {
            pending_space = !key.is_empty();
            continue;
        }
        if pending_space {
            key.push(' ');
            pending_space = false;
        }
        key.push(ch);
    }
    let stripped = key.trim_end_matches(['.', ':']);
    if stripped.is_empty() {
        // Yalnız nokta/iki noktadan oluşan başlık sessizce yutulmaz: ham
        // anahtar döner, `column_for` tanımaz ve açık hata verir.
        key
    } else {
        stripped.to_string()
    }
}

/// Ayırıcının insan okunur adı (uyarı ve hata metinleri için).
fn delimiter_name(delimiter: char) -> &'static str {
    match delimiter {
        ';' => "noktalı virgül",
        ',' => "virgül",
        '\t' => "sekme",
        _ => "bilinmeyen",
    }
}

/// Excel/LibreOffice'in **`sep=` sihirli satırı** (F12-T06 genişletmesi 11).
///
/// CSV'yi kaydeden araç ayırıcıyı bildirmek için ilk satıra `sep=;` (ya da
/// `sep=,`, `sep=<sekme>`) yazar. Satır **veri değildir**; ayrıştırıcı onu
/// başlık sanınca liste tümden `E_MANIFEST` “bilinmeyen sütun “sep=”” ile
/// düşüyordu — avukatın Excel'den kaydettiği liste hiç kullanılamıyordu.
///
/// Kural **kapalıdır**: yönerge yalnızca **ilk satırdır** (başındaki BOM ve
/// boşluklar kırpılır; `sep=` büyük/küçük harf duyarsızdır) ve yalnız üç
/// bilinen ayırıcıyı bildirebilir. Başka ayırıcı sessizce yorumlanmaz —
/// açık hatadır; böylece desteklenmeyen bir yönerge, veri sanılıp yanlış
/// ayrıştırılmaz. Yönerge ayırıcıyı **belirler**: başlıktan sezgiye dönülmez;
/// yönerge içerikle çelişirse açık `E_MANIFEST` döner (tahmin yok).
///
/// Dönüş: ayırıcı + gövdenin başladığı bayt konumu (yönerge satırı ve satır
/// sonu atlanır). Satır sonu `\r\n`, `\n` veya yalnız `\r` olabilir.
fn separator_directive(text: &str) -> Result<Option<(char, usize)>, StorageError> {
    let body = text.strip_prefix('\u{feff}').unwrap_or(text);
    let bom_len = text.len() - body.len();
    let line_len = body.find(['\n', '\r']).unwrap_or(body.len());
    let line = body[..line_len].trim_start_matches([' ', '\t']);
    if !line.to_ascii_lowercase().starts_with("sep=") {
        return Ok(None);
    }
    // `line` "sep=" ile başlıyor: ilk dört bayt ASCII, dilim güvenli.
    let rest = line[4..].trim_end_matches(' ');
    let delimiter = match rest {
        ";" => ';',
        "," => ',',
        "\t" => '\t',
        "" => {
            return Err(manifest_error(
                "künye listesinin ilk satırındaki “sep=” yönergesinde ayırıcı yok",
            ))
        }
        other => {
            return Err(manifest_error(format!(
                "künye listesinin ilk satırındaki “sep={other}” yönergesinde desteklenmeyen \
                 ayırıcı; virgül, noktalı virgül veya sekme olmalı"
            )))
        }
    };
    let after = bom_len + line_len;
    let body_start = if text[after..].starts_with("\r\n") {
        after + 2
    } else if text[after..].starts_with(['\n', '\r']) {
        after + 1
    } else {
        after
    };
    Ok(Some((delimiter, body_start)))
}

/// Ayırıcı seçimi: **başlık kaydında** tırnak dışında görülen aday.
/// Tek aday varsa o kullanılır; hiç yoksa virgül (tek sütunlu liste).
/// Birden çok aday görülürse hangisinin kastedildiği **tahmin edilmez** —
/// yanlış ayırıcı sessiz veri kayması üretirdi, açık hata döner.
fn detect_delimiter(text: &str) -> Result<char, StorageError> {
    const CANDIDATES: [char; 3] = [',', ';', '\t'];
    let mut in_quotes = false;
    let mut seen: Vec<char> = Vec::new();
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '"' => {
                if in_quotes && chars.peek() == Some(&'"') {
                    chars.next();
                } else {
                    in_quotes = !in_quotes;
                }
            }
            '\n' | '\r' if !in_quotes => break,
            _ if !in_quotes && CANDIDATES.contains(&ch) && !seen.contains(&ch) => {
                seen.push(ch);
            }
            _ => {}
        }
    }
    match seen.as_slice() {
        [] => Ok(','),
        [only] => Ok(*only),
        _ => {
            let names: Vec<&str> = seen
                .iter()
                .map(|c| match c {
                    ',' => "virgül",
                    ';' => "noktalı virgül",
                    '\t' => "sekme",
                    _ => "bilinmeyen",
                })
                .collect();
            Err(manifest_error(format!(
                "künye listesinin başlığında birden çok ayırıcı var ({}); \
                 hangisinin kastedildiği tahmin edilmez",
                names.join(", ")
            )))
        }
    }
}

/// RFC 4180'e yakın, bağımlılıksız CSV ayrıştırıcı: tırnaklı alan, kaçırılmış
/// tırnak (`""`), alan içinde satır sonu, CRLF. **Ayırıcı** başlıktan seçilir
/// (`detect_delimiter`): virgül, noktalı virgül (Türkçe Excel) veya sekme.
/// Yorum satırı desteklenmez ve sessizce yorumlanmaz.
fn parse_records(text: &str, delimiter: char) -> Result<Vec<Vec<String>>, StorageError> {
    let mut records: Vec<Vec<String>> = Vec::new();
    let mut record: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut in_quotes = false;
    let mut quoted_field = false;
    let mut line = 1usize;
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '"' if in_quotes => {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    field.push('"');
                } else {
                    in_quotes = false;
                }
            }
            '"' => {
                // Tırnak yalnız alanın başında anlamlıdır; ortada ise düz karakter.
                if field.trim().is_empty() {
                    field.clear();
                    in_quotes = true;
                    quoted_field = true;
                } else {
                    field.push('"');
                }
            }
            c if c == delimiter && !in_quotes => {
                record.push(std::mem::take(&mut field));
                quoted_field = false;
            }
            // Satır sonu: LF, CRLF ve **yalnız CR** (klasik Mac / Excel for
            // Mac "CSV (Macintosh)", F12-T06 genişletmesi 9). CRLF tek satır
            // sonudur; tırnak içindeki CR alan içeriğidir (aşağıdaki `_`).
            '\n' | '\r' if !in_quotes => {
                if ch == '\r' && chars.peek() == Some(&'\n') {
                    chars.next();
                }
                record.push(std::mem::take(&mut field));
                quoted_field = false;
                let blank = record.len() == 1 && record[0].trim().is_empty();
                if blank {
                    record.clear();
                } else {
                    records.push(std::mem::take(&mut record));
                }
                line += 1;
            }
            _ => {
                if ch == '\n' {
                    line += 1;
                }
                field.push(ch);
            }
        }
    }
    if in_quotes {
        return Err(manifest_error(format!(
            "{line}. satırda kapanmamış tırnak var"
        )));
    }
    // `quoted_field` yalnız son alanın tırnaklı olduğunu izler; boş satır
    // ayıklaması için son alanın boşluk durumu yeterlidir.
    let _ = quoted_field;
    if !field.is_empty() || !record.is_empty() {
        record.push(field);
        if !(record.len() == 1 && record[0].trim().is_empty()) {
            records.push(record);
        }
    }
    Ok(records)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Column {
    File,
    Court,
    Chamber,
    Docket,
    Decision,
    Date,
    Title,
    SourceUrl,
    Tags,
    Issue,
}

fn column_for(header: &str) -> Option<Column> {
    match header {
        "dosya" | "dosya adı" | "dosya adi" | "file" | "file name" | "filename" => {
            Some(Column::File)
        }
        "mahkeme" | "court" => Some(Column::Court),
        "daire" | "kurul" | "chamber" => Some(Column::Chamber),
        "esas" | "esas no" | "docket" | "docket no" => Some(Column::Docket),
        "karar" | "karar no" | "decision" | "decision no" => Some(Column::Decision),
        "tarih" | "karar tarihi" | "date" | "decision date" => Some(Column::Date),
        "başlık" | "başlik" | "baslik" | "title" => Some(Column::Title),
        "kaynak" | "kaynak url" | "url" | "source url" | "source_url" => Some(Column::SourceUrl),
        "etiket" | "etiketler" | "tags" => Some(Column::Tags),
        "konu" | "hukuki konu" | "issue" | "legal issue" => Some(Column::Issue),
        _ => None,
    }
}

/// Künye alanı **olmayan** yardımcı sütunlar (F12-T06 genişletmesi 7).
///
/// Avukatın Excel listesi sık sık ilk sütunda sıra numarası taşır
/// (`SIRA;DOSYA;MAHKEME;…`). Bu sütun hiçbir künye alanına yazılmaz; kapalı
/// listeden tanınır, **yok sayılır** ve kullanıcıya görünür uyarı bırakır.
/// Liste **kapalıdır**: burada olmayan başlık (`OKUL`) hâlâ açık
/// `E_MANIFEST`tir — yanlış yazılmış gerçek bir sütun sessizce düşmesin.
fn is_auxiliary_header(header: &str) -> bool {
    matches!(
        header,
        "sıra"
            | "sira"
            | "sıra no"
            | "sira no"
            | "sıra numarası"
            | "sira numarasi"
            | "s. no"
            | "s.no"
            | "satır"
            | "satir"
            | "row"
            | "index"
            | "#"
    )
}

fn non_empty(value: Option<&String>) -> Option<String> {
    value
        .map(|v| v.trim())
        .filter(|v| !v.is_empty())
        .map(str::to_string)
}

/// Windows-1254 (Türkçe) tek bayt kodlamasının 0x80–0xFF tablosu.
/// `None` = kodlamada tanımsız bayt (0x81, 0x8D, 0x8E, 0x8F, 0x90, 0x9D, 0x9E).
const CP1254_HIGH: [Option<char>; 128] = [
    Some('\u{20AC}'),
    None,
    Some('\u{201A}'),
    Some('\u{0192}'),
    Some('\u{201E}'),
    Some('\u{2026}'),
    Some('\u{2020}'),
    Some('\u{2021}'),
    Some('\u{02C6}'),
    Some('\u{2030}'),
    Some('\u{0160}'),
    Some('\u{2039}'),
    Some('\u{0152}'),
    None,
    None,
    None,
    None,
    Some('\u{2018}'),
    Some('\u{2019}'),
    Some('\u{201C}'),
    Some('\u{201D}'),
    Some('\u{2022}'),
    Some('\u{2013}'),
    Some('\u{2014}'),
    Some('\u{02DC}'),
    Some('\u{2122}'),
    Some('\u{0161}'),
    Some('\u{203A}'),
    Some('\u{0153}'),
    None,
    None,
    Some('\u{0178}'),
    Some('\u{00A0}'),
    Some('\u{00A1}'),
    Some('\u{00A2}'),
    Some('\u{00A3}'),
    Some('\u{00A4}'),
    Some('\u{00A5}'),
    Some('\u{00A6}'),
    Some('\u{00A7}'),
    Some('\u{00A8}'),
    Some('\u{00A9}'),
    Some('\u{00AA}'),
    Some('\u{00AB}'),
    Some('\u{00AC}'),
    Some('\u{00AD}'),
    Some('\u{00AE}'),
    Some('\u{00AF}'),
    Some('\u{00B0}'),
    Some('\u{00B1}'),
    Some('\u{00B2}'),
    Some('\u{00B3}'),
    Some('\u{00B4}'),
    Some('\u{00B5}'),
    Some('\u{00B6}'),
    Some('\u{00B7}'),
    Some('\u{00B8}'),
    Some('\u{00B9}'),
    Some('\u{00BA}'),
    Some('\u{00BB}'),
    Some('\u{00BC}'),
    Some('\u{00BD}'),
    Some('\u{00BE}'),
    Some('\u{00BF}'),
    Some('\u{00C0}'),
    Some('\u{00C1}'),
    Some('\u{00C2}'),
    Some('\u{00C3}'),
    Some('\u{00C4}'),
    Some('\u{00C5}'),
    Some('\u{00C6}'),
    Some('\u{00C7}'),
    Some('\u{00C8}'),
    Some('\u{00C9}'),
    Some('\u{00CA}'),
    Some('\u{00CB}'),
    Some('\u{00CC}'),
    Some('\u{00CD}'),
    Some('\u{00CE}'),
    Some('\u{00CF}'),
    Some('\u{011E}'),
    Some('\u{00D1}'),
    Some('\u{00D2}'),
    Some('\u{00D3}'),
    Some('\u{00D4}'),
    Some('\u{00D5}'),
    Some('\u{00D6}'),
    Some('\u{00D7}'),
    Some('\u{00D8}'),
    Some('\u{00D9}'),
    Some('\u{00DA}'),
    Some('\u{00DB}'),
    Some('\u{00DC}'),
    Some('\u{0130}'),
    Some('\u{015E}'),
    Some('\u{00DF}'),
    Some('\u{00E0}'),
    Some('\u{00E1}'),
    Some('\u{00E2}'),
    Some('\u{00E3}'),
    Some('\u{00E4}'),
    Some('\u{00E5}'),
    Some('\u{00E6}'),
    Some('\u{00E7}'),
    Some('\u{00E8}'),
    Some('\u{00E9}'),
    Some('\u{00EA}'),
    Some('\u{00EB}'),
    Some('\u{00EC}'),
    Some('\u{00ED}'),
    Some('\u{00EE}'),
    Some('\u{00EF}'),
    Some('\u{011F}'),
    Some('\u{00F1}'),
    Some('\u{00F2}'),
    Some('\u{00F3}'),
    Some('\u{00F4}'),
    Some('\u{00F5}'),
    Some('\u{00F6}'),
    Some('\u{00F7}'),
    Some('\u{00F8}'),
    Some('\u{00F9}'),
    Some('\u{00FA}'),
    Some('\u{00FB}'),
    Some('\u{00FC}'),
    Some('\u{0131}'),
    Some('\u{015F}'),
    Some('\u{00FF}'),
];

/// Künye listesi baytlarını metne çözer. Sıra **kapalıdır**:
/// 1. **UTF-32 BOM** (`FF FE 00 00` LE / `00 00 FE FF` BE): UTF-32
///    desteklenmez ve BOM'u **açıkça reddedilir** (F12-T06 genişletmesi 12).
///    LE BOM'u UTF-16LE BOM'uyla aynı iki baytla başlar; bu kontrol önce
///    gelmezse liste NUL serpiştirilmiş metne dönüşür ve hata yanlış şeyi
///    suçlar ("bilinmeyen sütun"). Tahmin yok.
/// 2. **UTF-16 BOM** (`FF FE` LE / `FE FF` BE): Excel'in "Unicode Text (*.txt)"
///    çıktısı (T06 genişletmesi 10). BOM kodlamayı **belirler**; BOM'suz çift
///    baytlı içerik tahmin edilmez — bu durumda içerik UTF-8/Windows-1254
///    yolunda açık hataya düşer, sessiz yorum yok.
/// 3. **UTF-8** (geçerliyse; BOM'lu UTF-8 eskisi gibi metinde `U+FEFF` olarak
///    kalır ve başlık anahtarı onu kırpar).
/// 4. **Windows-1254** (Türkçe Windows Excel'in "CSV (Comma delimited)" varsayılanı).
///
/// Tanımsız bayt, eksik kod birimi ve eşleşmemiş vekil sessizce değiştirilmez —
/// hangisi olduğu yazılarak reddedilir.
fn decode_manifest_text(bytes: &[u8]) -> Result<String, StorageError> {
    if bytes.starts_with(&[0xFF, 0xFE, 0x00, 0x00]) {
        return Err(manifest_error(
            "künye listesi UTF-32LE BOM'u: desteklenmiyor; liste UTF-8, Windows-1254 ya da UTF-16 BOM'lu olmalı",
        ));
    }
    if bytes.starts_with(&[0x00, 0x00, 0xFE, 0xFF]) {
        return Err(manifest_error(
            "künye listesi UTF-32BE BOM'u: desteklenmiyor; liste UTF-8, Windows-1254 ya da UTF-16 BOM'lu olmalı",
        ));
    }
    if let Some(rest) = bytes.strip_prefix(&[0xFF, 0xFE]) {
        return decode_utf16_manifest(rest, true);
    }
    if let Some(rest) = bytes.strip_prefix(&[0xFE, 0xFF]) {
        return decode_utf16_manifest(rest, false);
    }
    match std::str::from_utf8(bytes) {
        Ok(text) => Ok(text.to_string()),
        Err(_) => {
            let mut out = String::with_capacity(bytes.len());
            for (index, &byte) in bytes.iter().enumerate() {
                if byte < 0x80 {
                    out.push(char::from(byte));
                } else if let Some(ch) = CP1254_HIGH[usize::from(byte - 0x80)] {
                    out.push(ch);
                } else {
                    return Err(manifest_error(format!(
                        "künye listesi ne UTF-8 ne Windows-1254: 0x{byte:02X} tanımsız ({}. bayt)",
                        index + 1
                    )));
                }
            }
            Ok(out)
        }
    }
}

/// BOM'u atılmış UTF-16 gövdesini çözer. Tek bayt kalırsa kod birimi yarımdır
/// (sessiz kırpma yok); eşleşmemiş vekil `U+FFFD`ye dönmez, açık hatadır.
fn decode_utf16_manifest(bytes: &[u8], little_endian: bool) -> Result<String, StorageError> {
    if bytes.len() % 2 != 0 {
        return Err(manifest_error(format!(
            "künye listesi UTF-16: eksik bayt ({} bayt, çift olmalı)",
            bytes.len()
        )));
    }
    let units = bytes.chunks_exact(2).map(|pair| {
        let pair = [pair[0], pair[1]];
        if little_endian {
            u16::from_le_bytes(pair)
        } else {
            u16::from_be_bytes(pair)
        }
    });
    let mut out = String::with_capacity(bytes.len() / 2);
    for (index, decoded) in char::decode_utf16(units).enumerate() {
        match decoded {
            Ok(ch) => out.push(ch),
            Err(_) => {
                return Err(manifest_error(format!(
                    "künye listesi UTF-16: eşleşmemiş vekil ({}. kod birimi)",
                    index + 1
                )))
            }
        }
    }
    Ok(out)
}

/// Künye listesini **baytlardan** ayrıştırır: kodlama çözümü + `parse_manifest`.
/// Excel'in "CSV" çıktısı her zaman UTF-8 değildir; çözüm kuralı burada tek yerde.
pub fn parse_manifest_bytes(bytes: &[u8]) -> Result<Manifest, StorageError> {
    let text = decode_manifest_text(bytes)?;
    parse_manifest(&text)
}

/// Künye listesini ayrıştırır. `dosya` sütunu zorunludur; bilinmeyen sütun
/// adı sessizce yok sayılmaz (yanlış başlıkla içe alma fark edilmesin diye).
/// Yalnız **kapalı** yardımcı sütun listesi (`is_auxiliary_header`; sıra/no)
/// yok sayılır ve görünür uyarı bırakır.
///
/// İlk satır `sep=` yönergesiyse (F12-T06 genişletmesi 11) ayırıcıyı **o
/// belirler**, satır veri sayılmaz ve görünür uyarı bırakır — `detect_delimiter`
/// çalışmaz. Diğer hâllerde ayırıcı eskisi gibi başlıktan seçilir.
pub fn parse_manifest(text: &str) -> Result<Manifest, StorageError> {
    // Yönerge satırı **boş satırla** değiştirilir: `parse_records` satır
    // sayacı ve `line_no` uyarıları dosyadaki gerçek satırları gösterir
    // (yönerge 1, başlık 2, ilk veri 3).
    let mut warnings: Vec<String> = Vec::new();
    let (delimiter, body, header_line) = match separator_directive(text)? {
        Some((delimiter, body_start)) => {
            warnings.push(format!(
                "ilk satırdaki ayırıcı yönergesi (sep=) veri sayılmadı; ayırıcı: {}",
                delimiter_name(delimiter)
            ));
            (
                delimiter,
                Cow::Owned(format!("\n{}", &text[body_start..])),
                2usize,
            )
        }
        None => (detect_delimiter(text)?, Cow::Borrowed(text), 1usize),
    };
    let records = parse_records(&body, delimiter)?;
    let mut iter = records.into_iter();
    let header = iter
        .next()
        .ok_or_else(|| manifest_error("künye listesi boş"))?;
    let mut columns: Vec<(usize, Column)> = Vec::new();
    for (index, raw) in header.iter().enumerate() {
        let key = header_key(raw);
        if key.is_empty() {
            continue;
        }
        if is_auxiliary_header(&key) {
            warnings.push(format!(
                "“{}” sütunu künye alanı değil; yok sayıldı",
                raw.trim()
            ));
            continue;
        }
        let column = column_for(&key).ok_or_else(|| {
            manifest_error(format!(
                "bilinmeyen sütun “{key}”; beklenen sütunlar: dosya, mahkeme, daire, esas, karar, tarih, başlık, kaynak url, etiketler, konu"
            ))
        })?;
        if columns.iter().any(|(_, existing)| *existing == column) {
            return Err(manifest_error(format!("sütun iki kez tanımlı: {key}")));
        }
        columns.push((index, column));
    }
    if !columns.iter().any(|(_, c)| *c == Column::File) {
        return Err(manifest_error("“dosya” sütunu zorunlu"));
    }

    let mut rows: Vec<ManifestRow> = Vec::new();
    for (offset, record) in iter.enumerate() {
        let line_no = offset + header_line + 1;
        let cell = |column: Column| -> Option<&String> {
            columns
                .iter()
                .find(|(_, c)| *c == column)
                .and_then(|(index, _)| record.get(*index))
        };
        let Some(file) = non_empty(cell(Column::File)) else {
            warnings.push(format!("{line_no}. satırda dosya adı yok; atlandı"));
            continue;
        };
        // Çift kayıt kuralı **yol kimliğini** görür (F12-T06 genişletmesi 5):
        // `C:\a\ihtar.pdf` ile `ihtar.pdf` aynı dosyayı hedefleyebilir (biri
        // diğerinin soneki) → reddedilir. Farklı klasörlerdeki aynı ad
        // (`C:\a\ihtar.pdf` ↔ `D:\b\ihtar.pdf`) ayrı dosyalardır → geçerlidir;
        // hangi dosyanın hangi satırı aldığını `resolve` yol sonekiyle çözer.
        if rows
            .iter()
            .any(|row| values_may_target_same_file(&row.file, &file))
        {
            return Err(manifest_error(format!(
                "“{file}” listede iki kez geçiyor; hangi satırın geçerli olduğu tahmin edilmez"
            )));
        }
        let tags = non_empty(cell(Column::Tags))
            .map(|value| {
                value
                    .split([',', ';'])
                    .map(str::trim)
                    .filter(|t| !t.is_empty())
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default();
        rows.push(ManifestRow {
            file,
            court: non_empty(cell(Column::Court)),
            chamber: non_empty(cell(Column::Chamber)),
            docket_no: non_empty(cell(Column::Docket)),
            decision_no: non_empty(cell(Column::Decision)),
            decision_date: non_empty(cell(Column::Date)),
            title: non_empty(cell(Column::Title)),
            source_url: non_empty(cell(Column::SourceUrl)),
            user_tags: tags,
            legal_issue: non_empty(cell(Column::Issue)),
        });
    }
    if rows.is_empty() {
        return Err(manifest_error("künye listesinde işlenecek satır yok"));
    }
    let hash = hex::encode(Sha256::digest(text.as_bytes()));
    Ok(Manifest {
        hash,
        rows,
        warnings,
    })
}

/// Tek nüshanın içe alma girdisi. `citation.court` boşsa varsayılanlar
/// uygulanmış olmalıdır; bu modül künye **tamamlamaz**.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrecedentCopyInput {
    pub citation: NewPrecedent,
    pub text: String,
    /// `file` (varsayılan) | `document` | `paste`.
    #[serde(default)]
    pub source_kind: Option<String>,
    #[serde(default)]
    pub document_version_id: Option<String>,
}

/// `outcome`: `created` (yeni emsal), `duplicate` (aynı nüsha zaten var),
/// `conflict` (aynı künye, farklı metin — inceleme gerekir).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrecedentCopyOutcome {
    pub outcome: String,
    pub precedent_id: String,
    pub version_id: Option<String>,
    pub body_hash: String,
    pub char_count: i64,
    pub conflict_with_version_id: Option<String>,
    pub needs_review: bool,
}

/// Kimlik alanlarının anahtarı: `name_key` (Türkçe küçük harf + ayrışmış harf
/// birleştirme) — saklanan değer ile sorgu parametresi **aynı** fonksiyondan
/// geçer. F12-T06 gen 13: düz `to_lowercase()` `İ`yi `i` + `U+0307` yapıyor,
/// SQLite `lower()` ise `İ`yi hiç küçültmüyordu; aynı künye eşleşmiyordu.
fn norm(value: Option<&str>) -> String {
    value
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .map(name_key)
        .unwrap_or_default()
}

fn norm_some(value: &Option<String>) -> String {
    norm(value.as_deref())
}

impl Database {
    /// Kimlik karşılaştırmasının **iki tarafı** aynı normalizasyondan geçmeli.
    /// SQLite'ın yerleşik `lower()`ı yalnız ASCII küçültür: mahkeme `İstanbul`
    /// (ya da `Çankaya`) yazdığında saklanan değer `İstanbul` kalır, Rust
    /// `to_lowercase()` ise `i` + `U+0307` üretir — aynı künye bile eşleşmez ve
    /// aynı karar sessizce **ikinci emsal** olarak yazılırdı (F12-T06 gen 13).
    /// `dim_norm` skalar fonksiyonu iki tarafa da `norm`u uygular; ikinci bir
    /// normalizasyon kopyası yoktur.
    fn register_identity_norm(conn: &rusqlite::Connection) -> Result<(), StorageError> {
        conn.create_scalar_function(
            "dim_norm",
            1,
            rusqlite::functions::FunctionFlags::SQLITE_UTF8
                | rusqlite::functions::FunctionFlags::SQLITE_DETERMINISTIC,
            |ctx| {
                let value: Option<String> = ctx.get(0)?;
                Ok(norm(value.as_deref()))
            },
        )?;
        Ok(())
    }

    /// Künye eşleşmesi: mahkeme + daire + esas/karar/başvuru numarası **birebir**
    /// (küçük harfe indirgenmiş). En az bir numara dolu olmalıdır; yalnız
    /// mahkeme adıyla eşleştirmek farklı kararları birleştirirdi.
    pub fn find_precedent_by_identity(
        &self,
        citation: &NewPrecedent,
    ) -> Result<Option<String>, StorageError> {
        let docket = norm_some(&citation.docket_no);
        let decision = norm_some(&citation.decision_no);
        let application = norm_some(&citation.application_no);
        if docket.is_empty() && decision.is_empty() && application.is_empty() {
            return Ok(None);
        }
        Self::register_identity_norm(self.conn())?;
        let mut stmt = self.conn().prepare(
            "SELECT id FROM precedents
             WHERE dim_norm(court)=?1
               AND dim_norm(chamber)=?2
               AND dim_norm(docket_no)=?3
               AND dim_norm(decision_no)=?4
               AND dim_norm(application_no)=?5
             ORDER BY created_at ASC, id ASC LIMIT 1",
        )?;
        Ok(stmt
            .query_row(
                rusqlite::params![
                    norm(Some(&citation.court)),
                    norm_some(&citation.chamber),
                    docket,
                    decision,
                    application
                ],
                |row| row.get::<_, String>(0),
            )
            .optional()?)
    }

    /// Bir karar nüshasını kasaya yazar (F12-T06). Metin çıkarımı çağıranın
    /// işidir; burada ağ, dosya okuma veya worker çağrısı yoktur.
    pub fn import_precedent_copy(
        &self,
        input: &PrecedentCopyInput,
    ) -> Result<PrecedentCopyOutcome, StorageError> {
        let text = input.text.trim();
        if text.is_empty() {
            return Err(StorageError::InvalidSetting);
        }
        if input.citation.court.trim().is_empty() {
            return Err(StorageError::InvalidSetting);
        }
        let source_kind = input
            .source_kind
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty())
            .unwrap_or("file");
        if !matches!(source_kind, "paste" | "document" | "file") {
            return Err(StorageError::InvalidSetting);
        }
        if let Some(version_id) = input
            .document_version_id
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty())
        {
            let count: i64 = self.conn().query_row(
                "SELECT count(*) FROM document_versions WHERE id=?1",
                [version_id],
                |r| r.get(0),
            )?;
            if count == 0 {
                return Err(StorageError::NotFound);
            }
        }
        let body_hash = hex::encode(Sha256::digest(text.as_bytes()));
        let char_count = i64::try_from(text.chars().count()).unwrap_or(i64::MAX);

        // Aynı nüsha (aynı hash) daha önce yazılmışsa tekrar yazılmaz.
        let existing_precedent = self.find_precedent_by_identity(&input.citation)?;
        if let Some(precedent_id) = existing_precedent.as_deref() {
            let duplicate: Option<String> = self
                .conn()
                .query_row(
                    "SELECT id FROM precedent_versions
                     WHERE precedent_id=?1 AND body_hash=?2
                     ORDER BY acquired_at DESC, id DESC LIMIT 1",
                    rusqlite::params![precedent_id, body_hash],
                    |row| row.get(0),
                )
                .optional()?;
            if let Some(version_id) = duplicate {
                self.append_audit(
                    "precedent",
                    Some(precedent_id),
                    "import_duplicate",
                    "local-user",
                    &serde_json::json!({"bodyHash": body_hash, "charCount": char_count}),
                )?;
                return Ok(PrecedentCopyOutcome {
                    outcome: "duplicate".into(),
                    precedent_id: precedent_id.to_string(),
                    version_id: Some(version_id),
                    body_hash,
                    char_count,
                    conflict_with_version_id: None,
                    needs_review: false,
                });
            }
        }

        let latest_version: Option<String> = match existing_precedent.as_deref() {
            Some(precedent_id) => self
                .conn()
                .query_row(
                    "SELECT id FROM precedent_versions WHERE precedent_id=?1
                     ORDER BY acquired_at DESC, id DESC LIMIT 1",
                    [precedent_id],
                    |row| row.get(0),
                )
                .optional()?,
            None => None,
        };

        let mut outcome: Option<PrecedentCopyOutcome> = None;
        self.write_atomically(|| {
            let precedent_id = match existing_precedent.clone() {
                Some(id) => id,
                None => self.create_precedent(&input.citation)?.id,
            };
            let conflict_with = latest_version.clone();
            let version = self.insert_precedent_version(
                &precedent_id,
                text,
                &body_hash,
                char_count,
                source_kind,
                input
                    .document_version_id
                    .as_deref()
                    .map(str::trim)
                    .filter(|v| !v.is_empty()),
                conflict_with.as_deref(),
            )?;
            outcome = Some(PrecedentCopyOutcome {
                outcome: if conflict_with.is_some() {
                    "conflict".into()
                } else {
                    "created".into()
                },
                precedent_id,
                version_id: Some(version.id),
                body_hash: body_hash.clone(),
                char_count,
                conflict_with_version_id: conflict_with,
                needs_review: false,
            });
            Ok(())
        })?;
        let mut value = outcome.ok_or(StorageError::NotFound)?;
        // `needs_review` yalnız gerçek çakışmada true olur (yeni emsalde değil).
        value.needs_review = value.outcome == "conflict";
        Ok(value)
    }

    /// Sürüm satırı yazımı. `add_precedent_text` ile toplu içe alma **aynı**
    /// yolu kullanır; `conflict_with` yalnız toplu içe almada doludur.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn insert_precedent_version(
        &self,
        precedent_id: &str,
        text: &str,
        body_hash: &str,
        char_count: i64,
        source_kind: &str,
        document_version_id: Option<&str>,
        conflict_with: Option<&str>,
    ) -> Result<PrecedentVersionRow, StorageError> {
        let id = uuid::Uuid::now_v7().to_string();
        let now = now_iso();
        let conflict = i64::from(conflict_with.is_some());
        self.conn().execute(
            "INSERT INTO precedent_versions
               (id,precedent_id,document_version_id,acquired_at,source_kind,body_hash,
                verification_state,full_text,text_char_count,identity_conflict,conflict_with_version_id)
             VALUES (?1,?2,?3,?4,?5,?6,'text_verified',?7,?8,?9,?10)",
            rusqlite::params![
                id,
                precedent_id,
                document_version_id,
                now,
                source_kind,
                body_hash,
                text,
                char_count,
                conflict,
                conflict_with
            ],
        )?;
        self.append_audit(
            "precedent_version",
            Some(&id),
            "create",
            "local-user",
            &serde_json::json!({
                "sourceKind": source_kind,
                "charCount": char_count,
                "bodyHash": body_hash,
                "identityConflict": conflict_with.is_some(),
                "conflictWithVersionId": conflict_with,
            }),
        )?;
        self.get_precedent_version(&id)?
            .ok_or(StorageError::NotFound)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DatabaseKey;

    fn db() -> Database {
        Database::open_in_memory(&DatabaseKey::new([21u8; 32])).expect("db")
    }

    fn citation(court: &str, docket: Option<&str>, decision: Option<&str>) -> NewPrecedent {
        NewPrecedent {
            court: court.into(),
            chamber: Some("1. Hukuk Dairesi".into()),
            docket_no: docket.map(str::to_string),
            decision_no: decision.map(str::to_string),
            application_no: None,
            decision_date: Some("2025-05-02".into()),
            title: Some("Kira alacağı".into()),
            source_url: None,
            user_tags: vec![],
            legal_issue: None,
        }
    }

    fn copy(
        court: &str,
        docket: Option<&str>,
        decision: Option<&str>,
        text: &str,
    ) -> PrecedentCopyInput {
        PrecedentCopyInput {
            citation: citation(court, docket, decision),
            text: text.into(),
            source_kind: Some("file".into()),
            document_version_id: None,
        }
    }

    #[test]
    fn manifest_parses_quoted_fields_and_turkish_headers() {
        let csv = "\u{feff}Dosya,Mahkeme,Daire,Esas,Karar,Tarih,Başlık,Etiketler\n\
                   \"2024-123 karar.pdf\",Yargıtay,1. Hukuk Dairesi,2024/123,2025/456,2025-05-02,\"Kira, \"\"temerrüt\"\"\",kira; temerrüt\n";
        let manifest = parse_manifest(csv).expect("liste");
        assert_eq!(manifest.rows.len(), 1);
        let row = manifest.rows.first().expect("satır");
        assert_eq!(row.file, "2024-123 karar.pdf");
        assert_eq!(row.court.as_deref(), Some("Yargıtay"));
        assert_eq!(row.docket_no.as_deref(), Some("2024/123"));
        // Tırnak içindeki virgül alanı bölmez; kaçırılmış tırnak korunur.
        assert_eq!(row.title.as_deref(), Some("Kira, \"temerrüt\""));
        assert_eq!(
            row.user_tags,
            vec!["kira".to_string(), "temerrüt".to_string()]
        );
        assert!(!manifest.hash.is_empty());
        assert!(manifest.warnings.is_empty());
    }

    #[test]
    fn manifest_rejects_bad_headers_and_duplicate_files() {
        let unknown =
            parse_manifest("dosya,mahkeme,okul\nx.pdf,Yargıtay,abc\n").expect_err("sütun");
        assert_eq!(unknown.code(), "E_MANIFEST");

        let twice =
            parse_manifest("dosya,mahkeme\na.pdf,Yargıtay\nA.PDF,Hukuk\n").expect_err("çift kayıt");
        assert_eq!(twice.code(), "E_MANIFEST");

        assert_eq!(
            parse_manifest("mahkeme\na, Yargıtay\n")
                .expect_err("dosya sütunu")
                .code(),
            "E_MANIFEST"
        );
    }

    /// Ölçülen kusur (F12-T06 genişletmesi 6): Excel başlıkları **büyük
    /// harfle** yazılabilir (`DOSYA;MAHKEME;DAİRE;ESAS;KARAR;TARİH`).
    /// Unicode küçük harf `İ`yi `i` + `U+0307` üretir; başlık eşleşmez ve
    /// içe alma `E_MANIFEST` “bilinmeyen sütun” ile düşer. Kullanıcı iki kod
    /// noktasını tek harf görür.
    #[test]
    fn manifest_accepts_uppercase_turkish_headers() {
        let csv = "DOSYA;MAHKEME;DAİRE;ESAS;KARAR;TARİH;BAŞLIK;ETİKETLER\n\
                   karar.pdf;Yargıtay;1. Hukuk;2024/123;2025/456;2025-05-02;Kira;\"kira; temerrüt\"\n";
        let manifest = parse_manifest(csv).expect("büyük harfli Türkçe başlık");
        let row = manifest.rows.first().expect("satır");
        assert_eq!(row.court.as_deref(), Some("Yargıtay"));
        assert_eq!(row.chamber.as_deref(), Some("1. Hukuk"));
        assert_eq!(row.docket_no.as_deref(), Some("2024/123"));
        assert_eq!(row.decision_no.as_deref(), Some("2025/456"));
        assert_eq!(row.decision_date.as_deref(), Some("2025-05-02"));
        assert_eq!(row.title.as_deref(), Some("Kira"));
        assert_eq!(
            row.user_tags,
            vec!["kira".to_string(), "temerrüt".to_string()]
        );
    }

    /// macOS panosu başlığı ayrışmış (NFD) yazabilir: `Ş` = `S` + `U+0327`,
    /// `İ` = `I` + `U+0307`. Aynı tablo hem büyük harfi hem ayrışmış yazımı
    /// birleştirir; İngilizce başlık (`ISSUE`) Türkçe `I`→`ı` kuralına kurban
    /// edilmez — başlık **etiket**tir, dosya adı gibi kimlik değil. Yanlış
    /// klavyeyle `TARIH` yazan kullanıcı da `tarih` sütununu alır; tanınmayan
    /// başlık (`OKUL`) yine açık hatadır.
    #[test]
    fn manifest_accepts_decomposed_and_ascii_uppercase_headers() {
        let csv = "DOSYA;BAS\u{327}LIK;TARI\u{307}H\nkarar.pdf;Başlık;2025-05-02\n";
        let manifest = parse_manifest(csv).expect("ayrışmış başlık");
        assert_eq!(manifest.rows[0].title.as_deref(), Some("Başlık"));
        assert_eq!(
            manifest.rows[0].decision_date.as_deref(),
            Some("2025-05-02")
        );

        let english = parse_manifest("FILE;ISSUE\nkarar.pdf;kira\n").expect("İngilizce başlık");
        assert_eq!(english.rows[0].legal_issue.as_deref(), Some("kira"));

        let dotless = parse_manifest("DOSYA;TARIH\nkarar.pdf;2025-05-02\n").expect("TARIH");
        assert_eq!(dotless.rows[0].decision_date.as_deref(), Some("2025-05-02"));

        assert_eq!(
            parse_manifest("DOSYA;OKUL\nkarar.pdf;x\n")
                .expect_err("bilinmeyen sütun")
                .code(),
            "E_MANIFEST"
        );
    }

    /// Ölçülen kusur (F12-T06 genişletmesi 7): avukatın Excel listesi sık sık
    /// ilk sütunda **sıra numarası** taşır (`SIRA;DOSYA;MAHKEME;…`). `sıra`
    /// bir künye alanı değildir; tanınmayan sütun kapısı listeyi tümden
    /// `E_MANIFEST` ile düşürüyordu — kullanıcı yalnız gereksiz bir sütun
    /// yüzünden içe alamıyordu. Yardımcı sütun **kapalı** listeden tanınır ve
    /// **yok sayılır** (görünür uyarı); tanınmayan başlık (`OKUL`) hâlâ açık
    /// hatadır — tahmin yok.
    #[test]
    fn manifest_ignores_sequence_columns_with_a_warning() {
        let csv = "SIRA;DOSYA;MAHKEME;ESAS;KARAR TARİHİ\n\
                   1;karar.pdf;Yargıtay;2024/123;2025-05-02\n\
                   2;diger.pdf;Danıştay;2024/9;\n";
        let manifest = parse_manifest(csv).expect("sıra sütunu yok sayılır");
        assert_eq!(manifest.rows.len(), 2);
        // Sıra numarası hiçbir alana yazılmaz (dosya adı kirlenmez).
        assert_eq!(manifest.rows[0].file, "karar.pdf");
        assert_eq!(manifest.rows[0].court.as_deref(), Some("Yargıtay"));
        assert_eq!(manifest.rows[0].docket_no.as_deref(), Some("2024/123"));
        assert_eq!(
            manifest.rows[0].decision_date.as_deref(),
            Some("2025-05-02")
        );
        assert_eq!(manifest.rows[1].file, "diger.pdf");
        assert!(
            manifest.warnings.iter().any(|w| w.contains("SIRA")),
            "yok sayılan sütun görünür olmalı: {:?}",
            manifest.warnings
        );

        // Türkçe yazım ve kısaltmalar da kapalı listede.
        for header in ["Sıra No", "S. No", "Satır"] {
            let csv = format!("{header};Dosya\n1;karar.pdf\n");
            let manifest = parse_manifest(&csv).unwrap_or_else(|e| panic!("{header}: {e}"));
            assert_eq!(manifest.rows[0].file, "karar.pdf");
        }

        // Çıplak `NO` belirsizdir (sıra mı, karar no mu?): tahmin edilmez.
        let bare_no = parse_manifest("NO;DOSYA\n1;karar.pdf\n").expect_err("belirsiz NO");
        assert_eq!(bare_no.code(), "E_MANIFEST");

        // Tanınmayan sütun yine açık hata (kapı gevşemedi).
        let unknown = parse_manifest("SIRA;DOSYA;OKUL\n1;karar.pdf;x\n").expect_err("OKUL");
        assert_eq!(unknown.code(), "E_MANIFEST");
    }

    /// Ölçülen kusur (F12-T06 genişletmesi 8): avukat Excel başlığını
    /// kısaltmayla ve **sonda nokta/iki nokta** ile yazar
    /// (`ESAS NO.;KARAR NO.;KARAR TARİHİ:`); hücreye Alt+Enter ile satır
    /// sonu da koyar (`"ESAS\nNO"`). `header_key` yalnız baş/son boşluğu
    /// kırpıyordu → başlık tanınmıyor, liste tümden `E_MANIFEST` “bilinmeyen
    /// sütun” ile düşüyordu. Başlık **etiket**tir: iç boşluk koşusu tek
    /// boşluğa katlanır, sondaki nokta/iki nokta atılır — sütun kimliği
    /// değişmez; kapı kapalı kalır (`OKUL.` hâlâ açık hata).
    #[test]
    fn manifest_normalizes_header_punctuation_and_inner_whitespace() {
        let csv = "SIRA;DOSYA;MAHKEME;ESAS NO.;KARAR NO.;KARAR TARİHİ:\n\
                   1;karar.pdf;Yargıtay;2024/123;2025/456;2025-05-02\n";
        let manifest = parse_manifest(csv).expect("noktalı kısaltma başlıkları");
        assert_eq!(manifest.rows.len(), 1);
        let row = &manifest.rows[0];
        assert_eq!(row.file, "karar.pdf");
        assert_eq!(row.court.as_deref(), Some("Yargıtay"));
        assert_eq!(row.docket_no.as_deref(), Some("2024/123"));
        assert_eq!(row.decision_no.as_deref(), Some("2025/456"));
        assert_eq!(row.decision_date.as_deref(), Some("2025-05-02"));
        assert!(
            manifest.warnings.iter().any(|w| w.contains("SIRA")),
            "yok sayılan sütun görünür olmalı: {:?}",
            manifest.warnings
        );

        // Hücre içi satır sonu / NBSP / çift boşluk: başlık yine tanınır.
        let mut folded = String::from("DOSYA;\"ESAS\nNO\";KARAR\u{00a0}NO;KARAR  TARİHİ\n");
        folded.push_str("karar.pdf;2024/123;2025/456;2025-05-02\n");
        let manifest = parse_manifest(&folded).expect("iç boşluk katlanır");
        assert_eq!(manifest.rows[0].docket_no.as_deref(), Some("2024/123"));
        assert_eq!(manifest.rows[0].decision_no.as_deref(), Some("2025/456"));
        assert_eq!(
            manifest.rows[0].decision_date.as_deref(),
            Some("2025-05-02")
        );

        // Kapı gevşemedi: tanınmayan başlık (noktalı yazımıyla da) açık hata.
        for bad in ["OKUL.", "ID.", "NO."] {
            let csv = format!("DOSYA;{bad}\nkarar.pdf;x\n");
            assert_eq!(
                parse_manifest(&csv).expect_err(bad).code(),
                "E_MANIFEST",
                "{bad} tanınmamalı"
            );
        }
        // Yalnız nokta/iki nokta atılır — tire atılmaz.
        assert_eq!(
            parse_manifest("DOSYA;ESAS NO-\nkarar.pdf;1\n")
                .expect_err("tire")
                .code(),
            "E_MANIFEST"
        );
        // Yalnız noktadan oluşan başlık sessizce yutulmaz.
        assert_eq!(
            parse_manifest("DOSYA;.\nkarar.pdf;x\n")
                .expect_err("nokta başlık")
                .code(),
            "E_MANIFEST"
        );
        // Normalize edilmiş iki başlık aynı sütunu gösterirse çift sütun kapısı.
        assert_eq!(
            parse_manifest("DOSYA;ESAS;ESAS.\nkarar.pdf;1;2\n")
                .expect_err("çift sütun")
                .code(),
            "E_MANIFEST"
        );
    }

    /// Ölçülen kusur (F12-T06 genişletmesi 9): Excel for Mac'in "CSV
    /// (Macintosh)" çıktısı ve bazı hukuk yazılımları satırları **yalnız
    /// `\r` (CR)** ile bitirir. Ayrıştırıcı `\r`yi yalnız CRLF'in yarısı
    /// sanıp dışarıda atıyor, satır sonu saymıyordu → tüm liste tek kayıt
    /// oluyor, başlık tanınmıyor ve içe alma `E_MANIFEST` "bilinmeyen
    /// sütun" ile düşüyordu. Tek başına CR de satır sonudur; CRLF **tek**
    /// satır sonu sayılmaya devam eder ve tırnak içindeki CR alan
    /// içeriğidir (kaydı bölmez).
    #[test]
    fn manifest_accepts_classic_mac_cr_line_endings() {
        let csv = "DOSYA;MAHKEME;ESAS NO;KARAR TARİHİ;BAŞLIK\r\
                   karar.pdf;Yargıtay;2024/123;2025-05-02;\"Kira, temerrüt\"\r\
                   diger.pdf;Danıştay;2024/9;2025-06-03;İhtar, ek not\r";
        let manifest = parse_manifest(csv).expect("CR satır sonlu liste");
        assert_eq!(manifest.rows.len(), 2);
        assert_eq!(manifest.rows[0].file, "karar.pdf");
        assert_eq!(manifest.rows[0].court.as_deref(), Some("Yargıtay"));
        assert_eq!(manifest.rows[0].docket_no.as_deref(), Some("2024/123"));
        // Gövdedeki virgül (tırnaklı ya da düz) ayırıcı seçimini
        // bulandırmaz: ayırıcı yalnız başlık kaydından okunur.
        assert_eq!(manifest.rows[0].title.as_deref(), Some("Kira, temerrüt"));
        assert_eq!(manifest.rows[1].title.as_deref(), Some("İhtar, ek not"));
        assert_eq!(
            manifest.rows[1].decision_date.as_deref(),
            Some("2025-06-03")
        );

        // CRLF tek satır sonudur; boş kayıt/uyarı üretmez.
        let crlf = "DOSYA;MAHKEME\r\nkarar.pdf;Yargıtay\r\n";
        let manifest = parse_manifest(crlf).expect("CRLF liste");
        assert_eq!(manifest.rows.len(), 1);
        assert_eq!(manifest.rows[0].court.as_deref(), Some("Yargıtay"));
        assert!(
            manifest.warnings.is_empty(),
            "CRLF boş kayıt üretmemeli: {:?}",
            manifest.warnings
        );

        // Tırnak içindeki CR alan içeriğidir: kayıt bölünmez.
        let quoted = "DOSYA;BAŞLIK\r\"karar.pdf\";\"Kira\rbedeli\"\r";
        let manifest = parse_manifest(quoted).expect("tırnak içi CR");
        assert_eq!(manifest.rows.len(), 1);
        assert_eq!(manifest.rows[0].title.as_deref(), Some("Kira\rbedeli"));

        // Kapanmamış tırnak hatası CR'li dosyada da doğru satırı gösterir.
        let broken = "DOSYA;BAŞLIK\rkarar.pdf;\"açık\r";
        let err = parse_manifest(broken).expect_err("kapanmamış tırnak");
        assert!(
            err.to_string().contains("2. satırda"),
            "satır numarası CR ile ilerlemeli: {err}"
        );
    }

    /// Ölçülen kusur: Türkçe Excel (liste ayırıcısı `;`) künye listesini
    /// noktalı virgülle yazar; ayrıştırıcı yalnız virgül bildiği için başlığın
    /// tamamı tek hücre oluyor ve içe alma `E_MANIFEST` ile düşüyordu.
    #[test]
    fn semicolon_manifest_from_turkish_excel_is_parsed() {
        let csv = "\u{feff}Dosya;Mahkeme;Daire;Esas;Karar;Tarih;Başlık;Etiketler\n\
                   \"2024-123 karar.pdf\";\"Yargıtay; 1. Hukuk\";1. Hukuk Dairesi;2024/123;2025/456;2025-05-02;\"Kira, temerrüt\";\"kira; temerrüt\"\n";
        let manifest = parse_manifest(csv).expect("noktalı virgüllü liste");
        assert_eq!(manifest.rows.len(), 1);
        let row = manifest.rows.first().expect("satır");
        assert_eq!(row.file, "2024-123 karar.pdf");
        // Tırnak içindeki ayırıcı alanı bölmez.
        assert_eq!(row.court.as_deref(), Some("Yargıtay; 1. Hukuk"));
        assert_eq!(row.docket_no.as_deref(), Some("2024/123"));
        // Virgül, noktalı virgül ayırıcılı dosyada düz karakterdir.
        assert_eq!(row.title.as_deref(), Some("Kira, temerrüt"));
        assert_eq!(
            row.user_tags,
            vec!["kira".to_string(), "temerrüt".to_string()]
        );
    }

    #[test]
    fn tab_separated_manifest_is_parsed() {
        let tsv = "Dosya\tMahkeme\tEsas\nkarar.pdf\tDanıştay\t2024/9\n";
        let manifest = parse_manifest(tsv).expect("sekmeli liste");
        assert_eq!(manifest.rows[0].court.as_deref(), Some("Danıştay"));
        assert_eq!(manifest.rows[0].docket_no.as_deref(), Some("2024/9"));
    }

    /// İki ayırıcı birden görülürse hangisinin kastedildiği **tahmin edilmez**.
    #[test]
    fn mixed_delimiter_header_is_rejected_not_guessed() {
        let err = parse_manifest("dosya;mahkeme,daire\na.pdf;Yargıtay,1. Hukuk\n")
            .expect_err("karışık ayırıcı");
        assert_eq!(err.code(), "E_MANIFEST");
        assert!(
            err.to_string().contains("ayırıcı"),
            "mesaj ayırıcıyı adlandırmalı: {err}"
        );
    }

    /// Tek sütunlu liste (yalnız `dosya`) ayırıcısız da geçerlidir.
    #[test]
    fn single_column_manifest_keeps_comma_default() {
        let manifest = parse_manifest("dosya\nkarar.pdf\n").expect("tek sütun");
        assert_eq!(manifest.rows.len(), 1);
        assert!(manifest.rows[0].court.is_none());
    }

    /// Excel (Türkçe Windows) "CSV (Comma delimited)" varsayılanı **Windows-1254**'tür:
    /// ı = 0xFD, ş = 0xFE, Ö = 0xD6, ç = 0xE7, ü = 0xFC. UTF-8 okuyucu bunu reddediyordu.
    #[test]
    fn windows_1254_manifest_from_turkish_excel_is_decoded() {
        let bytes: &[u8] = &[
            0x64, 0x6F, 0x73, 0x79, 0x61, 0x3B, 0x6D, 0x61, 0x68, 0x6B, 0x65, 0x6D, 0x65, 0x3B,
            0x64, 0x61, 0x69, 0x72, 0x65, 0x3B, 0x62, 0x61, 0xFE, 0x6C, 0xFD, 0x6B, 0x0A, 0x6B,
            0x61, 0x72, 0x61, 0x72, 0x2E, 0x70, 0x64, 0x66, 0x3B, 0x59, 0x61, 0x72, 0x67, 0xFD,
            0x74, 0x61, 0x79, 0x3B, 0x31, 0x2E, 0x20, 0x48, 0x75, 0x6B, 0x75, 0x6B, 0x20, 0x44,
            0x61, 0x69, 0x72, 0x65, 0x73, 0x69, 0x3B, 0x4B, 0x69, 0x72, 0x61, 0x20, 0xD6, 0x6C,
            0xE7, 0xFC, 0x6D, 0xFC, 0x20, 0xDE, 0x61, 0x72, 0x74, 0x6C, 0x61, 0x72, 0xFD, 0x0A,
        ];
        let manifest = parse_manifest_bytes(bytes).expect("cp1254 liste");
        let row = manifest.rows.first().expect("satır");
        assert_eq!(row.file, "karar.pdf");
        assert_eq!(row.court.as_deref(), Some("Yargıtay"));
        assert_eq!(row.chamber.as_deref(), Some("1. Hukuk Dairesi"));
        assert_eq!(row.title.as_deref(), Some("Kira Ölçümü Şartları"));
    }

    /// Geçerli UTF-8 yeniden yorumlanmaz (Windows-1254 yalnız yedektir).
    #[test]
    fn utf8_manifest_bytes_are_not_redecoded() {
        let text = "dosya;mahkeme\nkarar.pdf;Yargıtay Şubesi\n";
        let manifest = parse_manifest_bytes(text.as_bytes()).expect("utf8 liste");
        assert_eq!(manifest.rows[0].court.as_deref(), Some("Yargıtay Şubesi"));
    }

    /// Tanımsız Windows-1254 baytı sessizce değiştirilmez; hangi bayt olduğu yazılır.
    #[test]
    fn undefined_windows_1254_byte_is_rejected_with_position() {
        let mut bytes = b"dosya;mahkeme\nkarar.pdf;Yarg".to_vec();
        bytes.push(0x81);
        bytes.extend_from_slice(b"tay\n");
        let err = parse_manifest_bytes(&bytes).expect_err("tanımsız bayt");
        assert_eq!(err.code(), "E_MANIFEST");
        assert!(
            err.to_string().contains("0x81"),
            "mesaj baytı yazmalı: {err}"
        );
    }

    fn utf16le_bytes(text: &str) -> Vec<u8> {
        let mut bytes = vec![0xFF, 0xFE];
        for unit in text.encode_utf16() {
            bytes.extend_from_slice(&unit.to_le_bytes());
        }
        bytes
    }

    fn utf16be_bytes(text: &str) -> Vec<u8> {
        let mut bytes = vec![0xFE, 0xFF];
        for unit in text.encode_utf16() {
            bytes.extend_from_slice(&unit.to_be_bytes());
        }
        bytes
    }

    /// Ölçülen kusur: Excel'in **"Unicode Text (*.txt)"** çıktısı UTF-16LE +
    /// BOM (`FF FE`) ve sekmeyle ayrılmıştır; çözücü yalnız UTF-8/Windows-1254
    /// bildiği için liste "0xFF tanımsız" ile reddediliyordu — avukatın
    /// Türkçe karakterleri bozmadan kaydettiği en yaygın metin çıktısı
    /// kullanılamıyordu. BOM kodlamayı **belirler** (tahmin yok).
    #[test]
    fn utf16_unicode_text_manifest_from_excel_is_decoded() {
        let text = "Dosya\tMahkeme\tEsas\tTarih\nkarar.pdf\tYargıtay\t2024/9\t2025-05-02\n";
        let manifest = parse_manifest_bytes(&utf16le_bytes(text)).expect("UTF-16LE liste");
        assert_eq!(manifest.rows.len(), 1);
        let row = manifest.rows.first().expect("satır");
        assert_eq!(row.file, "karar.pdf");
        assert_eq!(row.court.as_deref(), Some("Yargıtay"));
        assert_eq!(row.docket_no.as_deref(), Some("2024/9"));
        assert_eq!(row.decision_date.as_deref(), Some("2025-05-02"));
    }

    #[test]
    fn utf16be_manifest_is_decoded_from_bom() {
        let text = "Dosya\tMahkeme\nkarar.pdf\tDanıştay\n";
        let manifest = parse_manifest_bytes(&utf16be_bytes(text)).expect("UTF-16BE liste");
        assert_eq!(manifest.rows[0].court.as_deref(), Some("Danıştay"));
    }

    /// Bayt sayısı tekse kod birimi yarımdır: sessiz kırpma yok, açık hata.
    #[test]
    fn utf16_manifest_with_odd_byte_is_rejected() {
        let mut bytes = utf16le_bytes("dosya\tmahkeme\nkarar.pdf\tYargıtay\n");
        bytes.pop();
        let err = parse_manifest_bytes(&bytes).expect_err("eksik bayt");
        assert_eq!(err.code(), "E_MANIFEST");
        assert!(
            err.to_string().contains("UTF-16"),
            "mesaj kodlamayı adlandırmalı: {err}"
        );
    }

    /// Eşleşmemiş yüksek vekil sessizce `U+FFFD`ye dönmez.
    #[test]
    fn utf16_manifest_with_lone_surrogate_is_rejected() {
        let mut bytes = vec![0xFF, 0xFE];
        bytes.extend_from_slice(&0xD800u16.to_le_bytes());
        for unit in "karar.pdf".encode_utf16() {
            bytes.extend_from_slice(&unit.to_le_bytes());
        }
        let err = parse_manifest_bytes(&bytes).expect_err("vekil çifti");
        assert_eq!(err.code(), "E_MANIFEST");
        assert!(
            err.to_string().contains("vekil"),
            "mesaj vekil çiftini adlandırmalı: {err}"
        );
    }

    /// BOM'suz çift baytlı içerik **tahmin edilmez**: kural kapalıdır, eski
    /// yol (UTF-8 → Windows-1254) aynen işler.
    #[test]
    fn utf16_without_bom_is_not_guessed() {
        let text = "dosya;mahkeme\nkarar.pdf;Yargıtay\n";
        let mut bytes = Vec::new();
        for unit in text.encode_utf16() {
            bytes.extend_from_slice(&unit.to_le_bytes());
        }
        let err = parse_manifest_bytes(&bytes).expect_err("BOM'suz UTF-16");
        assert_eq!(err.code(), "E_MANIFEST");
        assert!(
            err.to_string().contains("bilinmeyen sütun"),
            "BOM'suz içerik tahmin edilmez, açık hata olur: {err}"
        );
    }

    fn utf32le_bytes(text: &str) -> Vec<u8> {
        let mut bytes = vec![0xFF, 0xFE, 0x00, 0x00];
        for ch in text.chars() {
            bytes.extend_from_slice(&(ch as u32).to_le_bytes());
        }
        bytes
    }

    fn utf32be_bytes(text: &str) -> Vec<u8> {
        let mut bytes = vec![0x00, 0x00, 0xFE, 0xFF];
        for ch in text.chars() {
            bytes.extend_from_slice(&(ch as u32).to_be_bytes());
        }
        bytes
    }

    /// Ölçülen kusur (F12-T06 genişletmesi 12): bir araç ya da Excel'in başka
    /// bir sürümü künye listesini **UTF-32 BOM'uyla** yazarsa çözücü
    /// UTF-32LE BOM'unu (`FF FE 00 00`) **UTF-16LE BOM'u** sanıp harflerin
    /// arasına NUL serpiştiriyor, UTF-32BE BOM'u (`00 00 FE FF`) ise
    /// Windows-1254 metnine dönüşüyordu; liste "bilinmeyen sütun" ile
    /// düşüyor ama hata **yanlış şeyi suçluyordu** (`þÿ\0\0` gibi). UTF-32
    /// desteklenmez; BOM'u açıkça reddedilir (tahmin yok).
    #[test]
    fn utf32le_bom_is_rejected_explicitly() {
        let bytes = utf32le_bytes("Dosya\tMahkeme\nkarar.pdf\tYargıtay\n");
        let err = parse_manifest_bytes(&bytes).expect_err("UTF-32LE BOM");
        assert_eq!(err.code(), "E_MANIFEST");
        assert!(
            err.to_string().contains("UTF-32LE"),
            "mesaj kodlamayı adlandırmalı: {err}"
        );
        assert!(
            err.to_string().contains("desteklenmiyor"),
            "mesaj açık ret olmalı: {err}"
        );
    }

    #[test]
    fn utf32be_bom_is_rejected_explicitly() {
        let bytes = utf32be_bytes("Dosya\tMahkeme\nkarar.pdf\tYargıtay\n");
        let err = parse_manifest_bytes(&bytes).expect_err("UTF-32BE BOM");
        assert_eq!(err.code(), "E_MANIFEST");
        assert!(
            err.to_string().contains("UTF-32BE"),
            "mesaj kodlamayı adlandırmalı: {err}"
        );
        assert!(
            err.to_string().contains("desteklenmiyor"),
            "mesaj açık ret olmalı: {err}"
        );
    }

    /// Yalnız BOM bile açık UTF-32 reddidir: sessiz boş liste ya da
    /// "bilinmeyen sütun" değil.
    #[test]
    fn utf32_bom_alone_is_rejected_as_utf32() {
        let err = parse_manifest_bytes(&[0xFF, 0xFE, 0x00, 0x00]).expect_err("yalnız BOM");
        assert_eq!(err.code(), "E_MANIFEST");
        assert!(
            err.to_string().contains("UTF-32LE"),
            "mesaj kodlamayı adlandırmalı: {err}"
        );
    }

    /// Negatif kontrol: UTF-32 kontrolü **dört baytlık BOM** ile sınırlıdır;
    /// BOM'dan sonra `00 00` gelmeyen UTF-16LE liste eskisi gibi çözülür.
    #[test]
    fn utf16_le_with_nonzero_first_char_is_not_mistaken_for_utf32() {
        let manifest =
            parse_manifest_bytes(&utf16le_bytes("Dosya\tMahkeme\nkarar.pdf\tYargıtay\n"))
                .expect("BOM'dan sonra sıfır olmayan ilk karakter UTF-32 sanılmamalı");
        assert_eq!(manifest.rows[0].court.as_deref(), Some("Yargıtay"));
    }

    /// Ölçülen kusur (F12-T06 genişletmesi 11): Excel/LibreOffice CSV'nin ilk
    /// satırına ayırıcıyı bildiren **`sep=;`** sihirli satırını yazar.
    /// Ayrıştırıcı bu satırı başlık sanıyor ve liste tümden `E_MANIFEST`
    /// “bilinmeyen sütun “sep=”” ile düşüyordu — avukatın Excel'den
    /// kaydettiği liste hiç kullanılamıyordu. Yönerge yalnız **ilk satırdır**;
    /// ayırıcıyı **o belirler**, satır veri sayılmaz ve görünür uyarı bırakır.
    #[test]
    fn separator_directive_line_is_recognized() {
        let csv = "sep=;\nDOSYA;MAHKEME;ESAS;BAŞLIK\nkarar.pdf;Yargıtay;2024/123;Kira, temerrüt\n";
        let manifest = parse_manifest(csv).expect("sep=; yönergeli liste");
        assert_eq!(manifest.rows.len(), 1);
        let row = &manifest.rows[0];
        assert_eq!(row.file, "karar.pdf");
        assert_eq!(row.court.as_deref(), Some("Yargıtay"));
        assert_eq!(row.docket_no.as_deref(), Some("2024/123"));
        // Ayırıcıyı yönerge belirler: virgül düz karakterdir.
        assert_eq!(row.title.as_deref(), Some("Kira, temerrüt"));
        assert!(
            manifest.warnings.iter().any(|w| w.contains("yönerge")),
            "yönerge satırı görünür olmalı: {:?}",
            manifest.warnings
        );
    }

    /// Yönerge BOM'lu ve CRLF'li de olabilir; `SEP=` büyük harfle aynı anlama
    /// gelir; sekme ayırıcısı da yönergede yazılabilir.
    #[test]
    fn separator_directive_handles_bom_crlf_uppercase_and_tab() {
        let csv = "\u{feff}SEP=,\r\nDOSYA,MAHKEME\r\nkarar.pdf,Yargıtay\r\n";
        let manifest = parse_manifest(csv).expect("BOM+CRLF+büyük harf yönerge");
        assert_eq!(manifest.rows[0].court.as_deref(), Some("Yargıtay"));

        let tsv = "sep=\t\nDOSYA\tMAHKEME\nkarar.pdf\tDanıştay\n";
        let manifest = parse_manifest(tsv).expect("sekmeli yönerge");
        assert_eq!(manifest.rows[0].court.as_deref(), Some("Danıştay"));
    }

    /// Yönerge ayırıcıyı **belirler**; başlıkla çelişirse sessizce sezgiye
    /// dönülmez (açık `E_MANIFEST`). Desteklenmeyen ayırıcı ve boş ayırıcı da
    /// açık hatadır — tahmin yok.
    #[test]
    fn separator_directive_is_authoritative_and_unsupported_is_rejected() {
        let err = parse_manifest("sep=,\nDOSYA;MAHKEME\nkarar.pdf;Yargıtay\n")
            .expect_err("yönerge ile başlık çelişiyor");
        assert_eq!(err.code(), "E_MANIFEST");
        assert!(
            err.to_string().contains("bilinmeyen sütun"),
            "yönergeye rağmen sezgiye dönülmemeli: {err}"
        );

        let err = parse_manifest("sep=|\nDOSYA|MAHKEME\nkarar.pdf|Yargıtay\n")
            .expect_err("desteklenmeyen");
        assert_eq!(err.code(), "E_MANIFEST");
        assert!(
            err.to_string().contains("ayırıcı"),
            "mesaj ayırıcıyı adlandırmalı: {err}"
        );

        let err = parse_manifest("sep=\nDOSYA\nkarar.pdf\n").expect_err("ayırıcı yok");
        assert_eq!(err.code(), "E_MANIFEST");
        assert!(err.to_string().contains("ayırıcı"), "{err}");
    }

    /// Yönerge satırı **veri sayılmaz** ama satır numaraları kaymaz: uyarılar
    /// dosyadaki gerçek satırı gösterir (yönerge 1, başlık 2, ilk veri 3).
    #[test]
    fn separator_directive_keeps_warning_line_numbers() {
        let csv = "sep=;\nDOSYA;MAHKEME\n;Yargıtay\nkarar.pdf;Yargıtay\n";
        let manifest = parse_manifest(csv).expect("liste");
        assert_eq!(manifest.rows.len(), 1);
        assert!(
            manifest
                .warnings
                .iter()
                .any(|w| w.starts_with("3. satırda")),
            "boş dosya adı dosyada 3. satırda: {:?}",
            manifest.warnings
        );

        let broken = "sep=;\nDOSYA;BAŞLIK\nkarar.pdf;\"açık";
        let err = parse_manifest(broken).expect_err("kapanmamış tırnak");
        assert!(
            err.to_string().contains("3. satırda"),
            "tırnak hatası gerçek satırı göstermeli: {err}"
        );
    }

    /// Sihirli satır **yalnız ilk satırdır**: `sep=` öneki olmayan başlık
    /// (`sep`) yönerge değildir; gövdedeki `sep=;` satırı veri olarak kalır
    /// (sessiz yutma yok).
    #[test]
    fn separator_directive_only_applies_to_the_first_line() {
        let err = parse_manifest("sep;DOSYA\nx.pdf;Yargıtay\n").expect_err("sep= değil");
        assert_eq!(err.code(), "E_MANIFEST");
        assert!(err.to_string().contains("bilinmeyen sütun"), "{err}");

        let manifest =
            parse_manifest("DOSYA;MAHKEME\nsep=;karar.pdf;Yargıtay\ndiger.pdf;Danıştay\n")
                .expect("gövdedeki sep= satırı veridir");
        assert_eq!(manifest.rows.len(), 2);
        assert_eq!(manifest.rows[0].file, "sep=");
        assert_eq!(manifest.rows[1].file, "diger.pdf");
    }

    /// Ölçülen kusur (F12-T07): dosya adı eşleşmesi yalnız **ASCII** harf
    /// duyarsızdı. Avukatın diskinde `İHTAR.pdf` dururken künye listesi
    /// `ihtar.pdf` yazdığında satır bulunmuyor, içe alma sessizce **varsayılan**
    /// künyeyi kullanıyordu (yanlış mahkeme/esas yazma riski). Türkçe katlama:
    /// `İ`→`i`, `I`→`ı`; `ı` ile `i` ayrı harf kalır.
    #[test]
    fn manifest_row_matching_is_turkish_case_insensitive() {
        let row = ManifestRow {
            file: "ihtar.pdf".into(),
            ..ManifestRow::default()
        };
        assert!(row.matches_name("İHTAR.pdf"), "İ→i katlanmalı");
        assert!(row.matches_name("İhtar.PDF"));
        assert!(row.matches_name("ihtar.pdf"));

        let upper = ManifestRow {
            file: "İHTAR.pdf".into(),
            ..ManifestRow::default()
        };
        assert!(upper.matches_name("ihtar.pdf"), "ters yön de eşleşmeli");

        let stem_only = ManifestRow {
            file: "İHTAR".into(),
            ..ManifestRow::default()
        };
        assert!(
            stem_only.matches_name("ihtar.pdf"),
            "uzantısız gövde eşleşir"
        );

        // Türkçe kural korunur: noktasız `I` küçük harfte `ı` olur; `ı` ile
        // `i` ayrı harftir ve eşleşmez (yanlış satıra bağlanmak daha kötüdür).
        assert!(!row.matches_name("IHTAR.pdf"));
        assert!(!row.matches_name("ıhtar.pdf"));

        // ASCII adlar eskisi gibi duyarsız.
        let ascii = ManifestRow {
            file: "karar.pdf".into(),
            ..ManifestRow::default()
        };
        assert!(ascii.matches_name("KARAR.PDF"));
    }

    /// macOS/HFS ayrışmış (NFD) yazımda `İ` = `I` + U+0307, `Ş` = `S` + U+0327.
    /// Ham karakter karşılaştırması bunları birleşik biçimle eşleştirmez;
    /// eşleşme önce Türkçe tabloyla birleştirir (tek tablo: `dim_evidence`).
    #[test]
    fn manifest_row_matching_composes_decomposed_turkish_letters() {
        let row = ManifestRow {
            file: "şişli ihtar.pdf".into(),
            ..ManifestRow::default()
        };
        assert!(row.matches_name("ŞİŞLİ İHTAR.PDF"));
        let decomposed = "S\u{0327}I\u{0307}S\u{0327}LI\u{0307} I\u{0307}HTAR.PDF";
        assert!(
            row.matches_name(decomposed),
            "ayrışmış Türkçe harf birleşik biçimle eşleşmeli"
        );
        // Ayrışmış küçük harf de aynı anahtara iner.
        let small = "s\u{0327}i\u{0307}s\u{0327}li\u{0307} i\u{0307}htar.pdf";
        assert!(row.matches_name(small));
        // F12-T14aq: Türkçe olmayan ayrışmış Latin harfi de birleştirilir
        // (Latin-1 + Latin Extended-A): macOS/HFS `cafe\u{0301}.pdf` yazar,
        // satır `café.pdf` der — aynı dosya adıdır, eşleşir.
        let e_acute = ManifestRow {
            file: "café.pdf".into(),
            ..ManifestRow::default()
        };
        assert!(
            e_acute.matches_name("cafe\u{0301}.pdf"),
            "ayrışmış é birleşik é ile eşleşmeli"
        );
        // F12-T14ar: Latin Extended-B (Romanian `ș` = s + U+0326) artık
        // ailededir: ayrışmış yazım birleşik adla eşleşir.
        let s_comma = ManifestRow {
            file: "șișli.pdf".into(),
            ..ManifestRow::default()
        };
        assert!(s_comma.matches_name("s\u{326}is\u{326}li.pdf"));
        // Latin dışı yazı sistemi hâlâ dışarıda (negatif): ayrışmış Yunan
        // harfi birleşik ada eşleşmez.
        let greek = ManifestRow {
            file: "α.pdf".into(),
            ..ManifestRow::default()
        };
        assert!(!greek.matches_name("α\u{301}.pdf"));
    }

    /// Aynı dosya iki kez: `ihtar.pdf` + `İHTAR.pdf` artık **çift kayıt**tır;
    /// hangi satırın geçerli olduğu tahmin edilmez (T06 kuralı).
    #[test]
    fn manifest_duplicate_detection_is_turkish_case_insensitive() {
        let err = parse_manifest("dosya,mahkeme\nihtar.pdf,Yargıtay\nİHTAR.PDF,Hukuk\n")
            .expect_err("çift kayıt");
        assert_eq!(err.code(), "E_MANIFEST");
        assert!(err.to_string().contains("iki kez"), "{err}");
    }

    /// Uçtan uca: ayrıştırılan liste, diskteki farklı Türkçe harf büyüklüğündeki
    /// dosyayı bulur; başka dosya eşleşmez.
    #[test]
    fn manifest_row_for_finds_file_with_different_turkish_case() {
        let manifest =
            parse_manifest("dosya,mahkeme,esas\nİhtar.pdf,Yargıtay,2024/9\n").expect("liste");
        let row = manifest.row_for("ihtar.pdf").expect("satır bulunmalı");
        assert_eq!(row.court.as_deref(), Some("Yargıtay"));
        assert_eq!(row.docket_no.as_deref(), Some("2024/9"));
        assert!(manifest.row_for("başka.pdf").is_none());
    }

    /// Kullanılmayan satır raporu (T06 genişletmesi 3): listede olup seçilen
    /// dosyaların hiçbiriyle eşleşmeyen satırlar **adıyla** döner; eşleşme
    /// kuralı `row_for` ile aynıdır (Türkçe harf duyarsız, uzantısız gövde).
    #[test]
    fn manifest_unused_rows_are_reported_with_the_same_match_rules() {
        let manifest = parse_manifest(
            "dosya,mahkeme\nİhtar.pdf,Yargıtay\nkira,Asliye Hukuk\nfazla.pdf,İdare\n",
        )
        .expect("liste");
        // `İhtar.pdf` Türkçe harf farkıyla, `kira` satırı uzantısız gövdeyle eşleşir.
        let unused = manifest.unused_rows(&["ihtar.pdf", "KİRA.pdf"]);
        assert_eq!(unused, vec!["fazla.pdf".to_string()]);
        // Hiç eşleşme yoksa bütün satırlar kullanılmamış sayılır (sıra korunur).
        let all = manifest.unused_rows(&["başka.pdf"]);
        assert_eq!(
            all,
            vec![
                "İhtar.pdf".to_string(),
                "kira".to_string(),
                "fazla.pdf".to_string()
            ]
        );
        // Tek satırlık liste, tek dosyayla eşleşince rapor boş.
        let single = parse_manifest("dosya\nkarar.pdf\n").expect("liste");
        assert!(single.unused_rows(&["KARAR.pdf"]).is_empty());
    }

    /// F12-T06 genişletmesi 5: `dosya` değeri **yol** olarak yazılabilir; yol
    /// artık **kimliktir** — eşleşme, seçilen dosyanın yolu aynı bileşenlerle
    /// bitiyorsa yapılır (son parça tek başına yetmez). Klasör yolu hiçbir
    /// dosyayla eşleşmez; adla arama yol satırını eşleştirmez.
    #[test]
    fn manifest_row_with_full_path_matches_the_selected_path() {
        let manifest = parse_manifest(
            "dosya,mahkeme,esas\n\
             C:\\Davalar\\2024\\İHTAR.pdf,Yargıtay,2024/9\n\
             /Users/av/Davalar/kira.pdf,Asliye Hukuk,2024/10\n\
             C:/Davalar/fazla.pdf,İdare,2024/11\n\
             2024/karar.pdf,Aile,2024/12\n",
        )
        .expect("liste");

        let files = [
            SelectedFile {
                name: "İHTAR.pdf",
                path: "C:\\Davalar\\2024\\İHTAR.pdf",
            },
            SelectedFile {
                name: "KİRA.PDF",
                path: "/Users/av/Davalar/kira.pdf",
            },
            SelectedFile {
                name: "fazla.pdf",
                path: "C:/Davalar/fazla.pdf",
            },
            SelectedFile {
                name: "karar.pdf",
                path: "/kasa/2024/karar.pdf",
            },
            SelectedFile {
                name: "başka.pdf",
                path: "/kasa/başka.pdf",
            },
        ];
        let resolved = manifest.resolve(&files);
        assert_eq!(
            resolved.row_for(0).and_then(|r| r.court.as_deref()),
            Some("Yargıtay"),
            "Windows yolu birebir eşleşir"
        );
        assert_eq!(
            resolved.row_for(1).and_then(|r| r.court.as_deref()),
            Some("Asliye Hukuk"),
            "POSIX yol + Türkçe harf duyarsızlığı"
        );
        assert!(
            resolved.row_for(2).is_some(),
            "ileri eğik çizgili Windows yolu"
        );
        assert!(
            resolved.row_for(3).is_some(),
            "göreli yol mutlak yolun soneki"
        );
        assert!(resolved.row_for(4).is_none());
        assert!(
            resolved.unused_rows.is_empty(),
            "her satır bir dosyaya uydu"
        );

        // Adla arama kimlik doğrulamaz: yol satırı `row_for`ta eşleşmez.
        assert!(
            manifest.row_for("ihtar.pdf").is_none(),
            "yol satırı adla eşleşmez"
        );

        // Sonu ayırıcıyla biten değer klasör yoludur: tahmin yok — hiçbir
        // dosyayla eşleşmez ve raporda kullanılmayan satır olarak görünür.
        let folder = parse_manifest("dosya,mahkeme\nC:\\Davalar\\,Yargıtay\nkira.pdf,Asliye\n")
            .expect("liste");
        let folder_files = [
            SelectedFile {
                name: "ihtar.pdf",
                path: "C:\\Davalar\\ihtar.pdf",
            },
            SelectedFile {
                name: "kira.pdf",
                path: "C:\\Davalar\\kira.pdf",
            },
        ];
        let folder_resolved = folder.resolve(&folder_files);
        assert!(
            folder_resolved.row_for(0).is_none(),
            "klasör yolu dosya adı sayılmaz"
        );
        assert!(
            folder_resolved.row_for(1).is_some(),
            "kira.pdf satırı uygulanır"
        );
        assert_eq!(
            folder_resolved.unused_rows,
            vec!["C:\\Davalar\\".to_string()]
        );
        // Klasör adı dosya gövdesine dönüşmez: `C:\Davalar\` satırı
        // `Davalar.pdf` dosyasına uymaz (klasör hedefsizdir).
        let named_like_folder = [SelectedFile {
            name: "Davalar.pdf",
            path: "/x/Davalar.pdf",
        }];
        assert!(folder.resolve(&named_like_folder).row_for(0).is_none());

        // Tek bileşenli klasör değeri de hedefsizdir (`Davalar\`): ad satırı
        // gibi görünse de sonu ayırıcıdır, dosya gövdesiyle eşleşmez.
        let bare_folder = parse_manifest("dosya\nDavalar\\\n").expect("liste");
        let bare = bare_folder.resolve(&named_like_folder);
        assert!(bare.row_for(0).is_none());
        assert_eq!(bare.unused_rows, vec!["Davalar\\".to_string()]);

        // Uzantısız gövde kuralı son parçada geçerli; farklı uzantı ayırt eder.
        let stem = parse_manifest("dosya\nC:\\Davalar\\ihtar\n").expect("liste");
        let stem_files = [SelectedFile {
            name: "ihtar.pdf",
            path: "C:\\Davalar\\ihtar.pdf",
        }];
        assert!(stem.resolve(&stem_files).row_for(0).is_some());
        let other = parse_manifest("dosya\nC:\\Davalar\\kira.txt\n").expect("liste");
        let other_files = [SelectedFile {
            name: "kira.pdf",
            path: "C:\\Davalar\\kira.pdf",
        }];
        assert!(other.resolve(&other_files).row_for(0).is_none());
    }

    /// Çift kayıt kuralı yol **kimliğini** görür (F12-T06 genişletmesi 5):
    /// aynı dosyayı hedefleyebilen satırlar (biri diğerinin bileşen soneki)
    /// reddedilir; farklı klasörlerdeki aynı ad artık **ayrı** dosyadır.
    #[test]
    fn manifest_duplicate_detection_uses_path_identity() {
        let err =
            parse_manifest("dosya,mahkeme\nC:\\Davalar\\ihtar.pdf,Yargıtay\nihtar.pdf,Hukuk\n")
                .expect_err("çift kayıt (yol + ad)");
        assert_eq!(err.code(), "E_MANIFEST");
        assert!(err.to_string().contains("iki kez"), "{err}");

        let err = parse_manifest("dosya\n2024\\ihtar.pdf\nDavalar\\2024\\İHTAR.pdf\n")
            .expect_err("çift kayıt (sonek)");
        assert_eq!(err.code(), "E_MANIFEST");
        assert!(err.to_string().contains("iki kez"), "{err}");

        // Farklı klasörlerdeki aynı ad iki ayrı dosyadır: liste geçerlidir.
        let manifest =
            parse_manifest("dosya,mahkeme\nC:\\a\\İHTAR.pdf,Yargıtay\nD:\\b\\ihtar.pdf,Hukuk\n")
                .expect("farklı klasörler ayrı dosyadır");
        assert_eq!(manifest.rows.len(), 2);
    }

    /// F12-T06 genişletmesi 5: aynı adlı iki dosya **farklı klasörden**
    /// seçilirse yol taşıyan satırlar kimlikle ayrışır — her dosya kendi
    /// satırını alır, çapraz eşleşme olmaz.
    #[test]
    fn manifest_path_rows_distinguish_same_named_files_in_different_folders() {
        let manifest = parse_manifest(
            "dosya,mahkeme,esas\n\
             2024\\ihtar.pdf,Yargıtay,2024/9\n\
             2023/ihtar.pdf,Asliye Hukuk,2023/7\n",
        )
        .expect("liste");
        let files = [
            SelectedFile {
                name: "ihtar.pdf",
                path: "/Users/av/Davalar/2024/ihtar.pdf",
            },
            SelectedFile {
                name: "ihtar.pdf",
                path: "/Users/av/Davalar/2023/ihtar.pdf",
            },
        ];
        let resolved = manifest.resolve(&files);
        assert_eq!(
            resolved.row_for(0).and_then(|r| r.court.as_deref()),
            Some("Yargıtay"),
            "2024 satırı 2024 dosyasına"
        );
        assert_eq!(
            resolved.row_for(1).and_then(|r| r.court.as_deref()),
            Some("Asliye Hukuk"),
            "2023 satırı 2023 dosyasına"
        );
        assert!(resolved.unused_rows.is_empty());
        assert!(resolved.ambiguous_rows.is_empty());
        assert!(!resolved.is_ambiguous(0) && !resolved.is_ambiguous(1));
    }

    /// Aynı adlı dosyalar varken **ad** satırı hangisine ait olduğu
    /// bilinmediği için hiçbirine uygulanmaz — iki dosyaya aynı künyeyi
    /// sessizce yazmaz; rapor `ambiguous_rows` ile görünür kılar.
    #[test]
    fn manifest_name_only_row_is_not_applied_to_several_same_named_files() {
        let manifest = parse_manifest("dosya,mahkeme\nihtar.pdf,Yargıtay\n").expect("liste");
        let files = [
            SelectedFile {
                name: "ihtar.pdf",
                path: "/x/2024/ihtar.pdf",
            },
            SelectedFile {
                name: "ihtar.pdf",
                path: "/x/2023/ihtar.pdf",
            },
        ];
        let resolved = manifest.resolve(&files);
        assert!(resolved.row_for(0).is_none(), "belirsiz satır uygulanmaz");
        assert!(resolved.row_for(1).is_none());
        assert!(resolved.is_ambiguous(0) && resolved.is_ambiguous(1));
        assert_eq!(resolved.ambiguous_rows, vec!["ihtar.pdf".to_string()]);
        assert!(
            resolved.unused_rows.is_empty(),
            "belirsiz satır ayrı raporlanır, kullanılmamış sayılmaz"
        );

        // Tek dosya seçilirse aynı ad satırı uygulanır (regresyon).
        let single = [SelectedFile {
            name: "ihtar.pdf",
            path: "/x/2024/ihtar.pdf",
        }];
        let only = manifest.resolve(&single);
        assert_eq!(
            only.row_for(0).and_then(|r| r.court.as_deref()),
            Some("Yargıtay")
        );
        assert!(!only.is_ambiguous(0));
    }

    /// Yol satırı **başka klasördeki** aynı ada uygulanmaz: yanlış klasör →
    /// satır kullanılmamış olarak raporlanır (tahmin yok).
    #[test]
    fn manifest_path_row_does_not_match_another_folder() {
        let manifest = parse_manifest("dosya,mahkeme\n2024/ihtar.pdf,Yargıtay\n").expect("liste");
        let files = [SelectedFile {
            name: "ihtar.pdf",
            path: "/x/2023/ihtar.pdf",
        }];
        let resolved = manifest.resolve(&files);
        assert!(resolved.row_for(0).is_none());
        assert_eq!(resolved.unused_rows, vec!["2024/ihtar.pdf".to_string()]);
        assert!(resolved.ambiguous_rows.is_empty());
    }

    /// Klasör bileşenleri de Türkçe harf duyarsızdır; ayrışmış (NFD) biçim
    /// birleşir — tek anahtar `name_key`.
    #[test]
    fn manifest_path_rows_fold_turkish_and_decomposed_components() {
        let manifest = parse_manifest("dosya\nDavalar\\2024\\İHTAR.pdf\n").expect("liste");
        let path = "/Users/av/DAVALAR/2024/I\u{0307}HTAR.pdf";
        let files = [SelectedFile {
            name: "İHTAR.pdf",
            path,
        }];
        assert!(
            manifest.resolve(&files).row_for(0).is_some(),
            "ayrışmış İ ve farklı büyüklükteki klasör eşleşmeli"
        );
    }

    #[test]
    fn import_creates_precedent_with_hashed_text() {
        let db = db();
        let result = db
            .import_precedent_copy(&copy(
                "Yargıtay",
                Some("2024/123"),
                Some("2025/456"),
                "Karar metni.",
            ))
            .expect("içe alındı");
        assert_eq!(result.outcome, "created");
        assert!(!result.needs_review);
        assert_eq!(result.char_count, 12);
        assert_eq!(
            result.body_hash,
            hex::encode(Sha256::digest(b"Karar metni."))
        );
        let versions = db.precedent_versions(&result.precedent_id).expect("sürüm");
        assert_eq!(versions.len(), 1);
        assert!(versions[0].has_text);
        assert!(!versions[0].identity_conflict);
        assert!(versions[0].conflict_with_version_id.is_none());
    }

    #[test]
    fn same_copy_is_duplicate_and_not_written_twice() {
        let db = db();
        let input = copy(
            "Yargıtay",
            Some("2024/123"),
            Some("2025/456"),
            "Aynı metin.",
        );
        let first = db.import_precedent_copy(&input).expect("ilk");
        let second = db.import_precedent_copy(&input).expect("ikinci");
        assert_eq!(second.outcome, "duplicate");
        assert_eq!(second.precedent_id, first.precedent_id);
        assert_eq!(second.version_id, first.version_id);
        assert_eq!(
            db.precedent_versions(&first.precedent_id)
                .expect("sürüm")
                .len(),
            1
        );
        assert_eq!(db.list_precedents().expect("liste").len(), 1);
    }

    #[test]
    fn same_identity_different_text_is_conflict_for_review() {
        let db = db();
        let first = db
            .import_precedent_copy(&copy(
                "Yargıtay",
                Some("2024/123"),
                Some("2025/456"),
                "Birinci nüsha.",
            ))
            .expect("ilk");
        let second = db
            .import_precedent_copy(&copy(
                "Yargıtay",
                Some("2024/123"),
                Some("2025/456"),
                "İkinci nüsha farklı.",
            ))
            .expect("ikinci");
        assert_eq!(second.outcome, "conflict");
        assert!(second.needs_review);
        assert_eq!(second.precedent_id, first.precedent_id);
        assert_eq!(second.conflict_with_version_id, first.version_id);
        // Sessiz birleştirme yok: iki nüsha ayrı sürüm olarak durur.
        let versions = db.precedent_versions(&first.precedent_id).expect("sürüm");
        assert_eq!(versions.len(), 2);
        let newest = versions.first().expect("en yeni");
        assert!(newest.identity_conflict);
        assert_eq!(newest.conflict_with_version_id, first.version_id);
    }

    /// Aynı künye **iki kez** içe alınınca ikinci nüsha `duplicate` olmalı.
    /// Mahkeme adı Türkçe büyük harf taşıyorsa (`İstanbul`, `Çankaya`) kimlik
    /// eşleşmesi iki tarafın **aynı** normalizasyonundan geçmeli; aksi hâlde
    /// aynı karar iki ayrı emsal olarak yazılır (sessiz çift kayıt).
    #[test]
    fn turkish_court_identity_is_case_insensitive_for_duplicates() {
        let db = db();
        let input = copy(
            "İstanbul Bölge Adliye Mahkemesi 13. Hukuk Dairesi",
            Some("2024/123"),
            Some("2025/456"),
            "Aynı metin.",
        );
        let first = db.import_precedent_copy(&input).expect("ilk");
        let second = db.import_precedent_copy(&input).expect("ikinci");
        assert_eq!(second.outcome, "duplicate");
        assert_eq!(second.precedent_id, first.precedent_id);
        assert_eq!(second.version_id, first.version_id);
        assert_eq!(db.list_precedents().expect("liste").len(), 1);
    }

    /// Aynı künye (Türkçe büyük harfli mahkeme) + **farklı** metin
    /// `conflict` olmalı ve incelemeye işaretlenmeli — sessiz çift kayıt yok.
    #[test]
    fn turkish_court_identity_is_case_insensitive_for_conflicts() {
        let db = db();
        let first = db
            .import_precedent_copy(&copy(
                "İstanbul Bölge Adliye Mahkemesi 13. Hukuk Dairesi",
                Some("2024/123"),
                Some("2025/456"),
                "Birinci nüsha.",
            ))
            .expect("ilk");
        let second = db
            .import_precedent_copy(&copy(
                "İSTANBUL BÖLGE ADLİYE MAHKEMESİ 13. HUKUK DAİRESİ",
                Some("2024/123"),
                Some("2025/456"),
                "İkinci nüsha farklı.",
            ))
            .expect("ikinci");
        assert_eq!(second.outcome, "conflict");
        assert!(second.needs_review);
        assert_eq!(second.precedent_id, first.precedent_id);
        assert_eq!(second.conflict_with_version_id, first.version_id);
        assert_eq!(db.list_precedents().expect("liste").len(), 1);
        let versions = db.precedent_versions(&first.precedent_id).expect("sürüm");
        assert_eq!(versions.len(), 2);
        assert!(versions.first().expect("en yeni").identity_conflict);
    }

    /// macOS/HFS ve pano ayrışmış (NFD) yazabilir: `İ` = `I` + `U+0307`.
    /// Birleşik ve ayrışmış yazım **aynı** kimliktir — normalize edilmezse aynı
    /// karar iki kez yazılır.
    #[test]
    fn decomposed_court_identity_matches_precomposed() {
        let db = db();
        let first = db
            .import_precedent_copy(&copy(
                "I\u{0307}stanbul Bölge Adliye Mahkemesi 13. Hukuk Dairesi",
                Some("2024/123"),
                Some("2025/456"),
                "Aynı metin.",
            ))
            .expect("ilk");
        let second = db
            .import_precedent_copy(&copy(
                "İstanbul Bölge Adliye Mahkemesi 13. Hukuk Dairesi",
                Some("2024/123"),
                Some("2025/456"),
                "Aynı metin.",
            ))
            .expect("ikinci");
        assert_eq!(second.outcome, "duplicate");
        assert_eq!(second.precedent_id, first.precedent_id);
        assert_eq!(db.list_precedents().expect("liste").len(), 1);
    }

    /// Aynı mahkeme + aynı numaralar ama **farklı daire** ayrı emsaldir
    /// (plan F12-T06: “aynı numaralı farklı daireleri birleştirme”).
    #[test]
    fn different_chamber_same_numbers_keeps_identity_separate() {
        let db = db();
        let mut first_citation = citation("Yargıtay", Some("2024/123"), Some("2025/456"));
        first_citation.chamber = Some("13. HUKUK DAİRESİ".into());
        let mut second_citation = citation("Yargıtay", Some("2024/123"), Some("2025/456"));
        second_citation.chamber = Some("9. HUKUK DAİRESİ".into());
        let first = db
            .import_precedent_copy(&PrecedentCopyInput {
                citation: first_citation,
                text: "Birinci daire kararı.".into(),
                source_kind: Some("file".into()),
                document_version_id: None,
            })
            .expect("ilk");
        let second = db
            .import_precedent_copy(&PrecedentCopyInput {
                citation: second_citation,
                text: "İkinci daire kararı.".into(),
                source_kind: Some("file".into()),
                document_version_id: None,
            })
            .expect("ikinci");
        assert_eq!(second.outcome, "created");
        assert_ne!(second.precedent_id, first.precedent_id);
        assert_eq!(db.list_precedents().expect("liste").len(), 2);
    }

    #[test]
    fn different_court_same_number_stays_separate() {
        let db = db();
        let yargitay = db
            .import_precedent_copy(&copy(
                "Yargıtay",
                Some("2024/123"),
                Some("2025/456"),
                "Yargıtay metni.",
            ))
            .expect("yargıtay");
        let danistay = db
            .import_precedent_copy(&copy(
                "Danıştay",
                Some("2024/123"),
                Some("2025/456"),
                "Danıştay metni.",
            ))
            .expect("danıştay");
        assert_eq!(danistay.outcome, "created");
        assert_ne!(danistay.precedent_id, yargitay.precedent_id);
        assert_eq!(db.list_precedents().expect("liste").len(), 2);
    }

    #[test]
    fn copies_without_identifier_never_merge() {
        let db = db();
        let first = db
            .import_precedent_copy(&copy("Yargıtay", None, None, "Künyesiz nüsha."))
            .expect("ilk");
        let second = db
            .import_precedent_copy(&copy("Yargıtay", None, None, "Künyesiz nüsha."))
            .expect("ikinci");
        // Numara yoksa aynı metin bile birleştirilmez: hangi karar olduğu bilinmiyor.
        assert_eq!(second.outcome, "created");
        assert_ne!(second.precedent_id, first.precedent_id);
    }

    #[test]
    fn empty_text_is_rejected() {
        let db = db();
        assert_eq!(
            db.import_precedent_copy(&copy("Yargıtay", Some("2024/1"), None, "   "))
                .expect_err("boş")
                .code(),
            "E_DB_SETTING"
        );
    }

    #[test]
    fn audit_records_hash_not_decision_text() {
        let db = db();
        let secret = "Müvekkilin adı geçen gizli karar metni.";
        let result = db
            .import_precedent_copy(&copy("Yargıtay", Some("2024/9"), Some("2025/9"), secret))
            .expect("içe alındı");
        let payload: String = db
            .conn()
            .query_row(
                "SELECT metadata_allowlist FROM audit_events WHERE entity_id=?1",
                [result.version_id.clone().unwrap_or_default()],
                |row| row.get(0),
            )
            .expect("denetim");
        assert!(payload.contains(&result.body_hash));
        assert!(!payload.contains("Müvekkilin"));
    }

    fn version_count(db: &Database) -> i64 {
        db.conn()
            .query_row("SELECT count(*) FROM precedent_versions", [], |r| r.get(0))
            .expect("sayım")
    }

    fn integrity_error(result: rusqlite::Result<usize>) {
        match result.map_err(StorageError::from) {
            Err(StorageError::Integrity(message)) => assert!(
                message.contains("precedent_versions"),
                "mesaj tabloyu adlandırmalı: {message}"
            ),
            other => panic!("beklenen E_DB_INTEGRITY, ölçülen: {other:?}"),
        }
    }

    /// v44: **"aynı künye, farklı metin" rozeti kanıtlanabilir olmalı** —
    /// işaret kendi emsalinin sürümünü gösterir, kendini göstermez, metinler
    /// gerçekten farklıdır ve rozet ile işaret birlikte yazılır.
    ///
    /// Ölçülen kusur (v43, gerçek SQLite): doğrudan SQL ile A emsalinin sürümü
    /// **B emsalinin sürümüyle** çakıştığını iddia edebiliyor, sürüm kendini
    /// gösterebiliyor ve **aynı** `body_hash` ile "farklı metin" rozeti
    /// yazılabiliyordu; bayrak 1 + işaret NULL da geçiyordu. Hedef sonradan
    /// yazılarak ters yönden de iddia bozulabiliyordu.
    ///
    /// v48 fikstür düzeltmesi (dürüst): satırlar artık **64 küçük harf hex**
    /// özet, dolu `full_text` ve uyumlu `text_char_count` ile yazılır — yoksa
    /// v48 biçim kapısı v44 kurallarını **maskelerdi** (v47'nin M5 dersi).
    #[test]
    fn a_precedent_conflict_marker_must_be_true() {
        let db = db();
        let h = |c: &str| c.repeat(64);
        db.conn()
            .execute_batch(&format!(
                "INSERT INTO precedents (id,court,created_at)
                 VALUES ('pA','Yargıtay','2026-01-01T00:00:00Z'),
                        ('pB','Danıştay','2026-01-01T00:00:00Z');
                 INSERT INTO precedent_versions
                   (id,precedent_id,acquired_at,source_kind,body_hash,verification_state,
                    full_text,text_char_count,identity_conflict)
                 VALUES ('vA1','pA','2026-01-01T00:00:00Z','paste','{}','text_verified','Metin A',7,0),
                        ('vA2','pA','2026-01-01T00:00:00Z','paste','{}','text_verified','Metin B',7,0),
                        ('vB1','pB','2026-01-01T00:00:00Z','paste','{}','text_verified','Metin Z',7,0);",
                h("a"),
                h("b"),
                h("8")
            ))
            .expect("emsaller");
        let insert = |id: &str, precedent: &str, hash: &str, flag: i64, pointer: Option<&str>| {
            db.conn().execute(
                "INSERT INTO precedent_versions
                   (id,precedent_id,acquired_at,source_kind,body_hash,verification_state,
                    full_text,text_char_count,identity_conflict,conflict_with_version_id)
                 VALUES (?1,?2,'2026-02-01T00:00:00Z','paste',?3,'text_verified','Sürüm metni',11,?4,?5)",
                rusqlite::params![id, precedent, hash, flag, pointer],
            )
        };
        // Meşru: kendi emsalinin farklı metinli sürümü · çakışmasız sürüm ·
        // var olmayan hedef (denetim izi).
        insert("vA3", "pA", &h("c"), 1, Some("vA1")).expect("kendi sürümü meşru");
        insert("vA4", "pA", &h("d"), 0, None).expect("çakışmasız meşru");
        insert("vA5", "pA", &h("e"), 1, Some("olmayan-sürüm")).expect("silinmiş hedef izi");
        // A emsalinin sürümü B emsalinin sürümünü gösteremez.
        integrity_error(insert("vA6", "pA", &h("f"), 1, Some("vB1")));
        // Sürüm kendini gösteremez.
        integrity_error(insert("vA7", "pA", &h("0"), 1, Some("vA7")));
        // "Farklı metin" iddiası aynı hash ile yazılamaz.
        integrity_error(insert("vA8", "pA", &h("a"), 1, Some("vA1")));
        // Bayrak yalnız 0/1; rozet ile işaret **birlikte** yazılır.
        integrity_error(insert("vA9", "pA", &h("1"), 3, Some("vA1")));
        // Eşitlik kuralı 3'ü "1 değil" sayar; 0/1 kuralı tek başına gerekli.
        integrity_error(insert("vA9b", "pA", &h("2"), 3, None));
        integrity_error(insert("vA10", "pA", &h("3"), 0, Some("vA1")));
        integrity_error(insert("vA11", "pA", &h("4"), 1, None));
        // Ters yön: hedef **sonradan** yazılsa da eski iddia tutmalı.
        db.conn()
            .execute_batch(&format!(
                "INSERT INTO precedent_versions
                   (id,precedent_id,acquired_at,source_kind,body_hash,verification_state,
                    full_text,text_char_count,identity_conflict,conflict_with_version_id)
                 VALUES ('vA12','pA','2026-02-02T00:00:00Z','paste','{}','text_verified',
                         'Sürüm metni',11,1,'vLater'),
                        ('vA13','pA','2026-02-02T00:00:00Z','paste','{}','text_verified',
                         'Sürüm metni',11,1,'vLaterSame');",
                h("5"),
                h("7")
            ))
            .expect("henüz yazılmamış hedefler");
        // Çapraz emsale yazılan hedef eski işareti çapraz bırakırdı.
        integrity_error(insert("vLater", "pB", &h("6"), 0, None));
        // Aynı hash'li hedef eski "farklı metin" iddiasını yalana çevirirdi.
        integrity_error(insert("vLaterSame", "pA", &h("7"), 0, None));
        assert_eq!(version_count(&db), 8, "yalnız meşru satırlar");
    }

    /// v44: sürüm satırı yazıldıktan sonra **kimliği, emsali, metin özeti ve
    /// çakışma iddiası değişmez**; diğer sütunların güncellemesi takılmaz
    /// (v35 dersi).
    ///
    /// Ölçülen kusur (v43): işaret UPDATE ile B emsaline çevriliyor,
    /// `body_hash` değiştirilerek iddia sonradan "doğru/yanlış" hâle
    /// getiriliyor, sürüm başka emsale taşınıyordu.
    #[test]
    fn a_precedent_version_conflict_marker_is_immutable() {
        let db = db();
        let h = |c: &str| c.repeat(64);
        db.conn()
            .execute_batch(&format!(
                "INSERT INTO precedents (id,court,created_at)
                 VALUES ('pA','Yargıtay','2026-01-01T00:00:00Z'),
                        ('pB','Danıştay','2026-01-01T00:00:00Z');
                 INSERT INTO precedent_versions
                   (id,precedent_id,acquired_at,source_kind,body_hash,verification_state,
                    full_text,text_char_count,identity_conflict)
                 VALUES ('vA1','pA','2026-01-01T00:00:00Z','paste','{}','text_verified','Metin A',7,0),
                        ('vB1','pB','2026-01-03T00:00:00Z','paste','{}','text_verified','Metin Z',7,0);
                 INSERT INTO precedent_versions
                   (id,precedent_id,acquired_at,source_kind,body_hash,verification_state,
                    full_text,text_char_count,identity_conflict,conflict_with_version_id)
                 VALUES ('vA2','pA','2026-01-02T00:00:00Z','paste','{}','text_verified',
                         'Metin B',7,1,'vA1');",
                h("a"),
                h("8"),
                h("b")
            ))
            .expect("sürümler");
        // v48 notu: bu yazma **biçimce geçerli** bir özet kullanır, böylece
        // reddi veren kural v44'ün değişmezlik kapısıdır (maskeleme yok).
        for sql in [
            "UPDATE precedent_versions SET conflict_with_version_id='vB1' WHERE id='vA2'",
            "UPDATE precedent_versions SET identity_conflict=0 WHERE id='vA2'",
            "UPDATE precedent_versions SET body_hash='9999999999999999999999999999999999999999999999999999999999999999' WHERE id='vA2'",
            "UPDATE precedent_versions SET precedent_id='pB' WHERE id='vA2'",
            "UPDATE precedent_versions SET id='vA2-yeni' WHERE id='vA2'",
        ] {
            integrity_error(db.conn().execute(sql, []));
        }
        // Diğer sütunlar güncellenebilir; değişmeyen yazma da takılmaz.
        db.conn()
            .execute(
                "UPDATE precedent_versions SET verification_state='metadata_verified' WHERE id='vA2'",
                [],
            )
            .expect("durum güncellenebilmeli");
        db.conn()
            .execute(
                "UPDATE precedent_versions SET conflict_with_version_id='vA1' WHERE id='vA2'",
                [],
            )
            .expect("değişmeyen yazma");
        let row: (String, i64, Option<String>, String) = db
            .conn()
            .query_row(
                "SELECT precedent_id,identity_conflict,conflict_with_version_id,body_hash
                   FROM precedent_versions WHERE id='vA2'",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .expect("vA2");
        assert_eq!(row, ("pA".into(), 1, Some("vA1".into()), h("b")));
        assert_eq!(version_count(&db), 3);
    }

    /// v48: **emsal sürümünün metni ve özeti iyi-biçimli doğar ve donar** —
    /// `body_hash` 64 küçük harf hex, `full_text` dolu ve kırpılmış,
    /// `text_char_count` metnin karakter sayısı, `source_kind` kapalı küme,
    /// `acquired_at` boş değil; yazıldıktan sonra metin/karakter sayısı/köken/
    /// edinme zamanı değişmez, `document_version_id` yalnız **koparılabilir**.
    ///
    /// Ölçülen kusur (v47, gerçek SQLite): 14 yazımın **14'ü** kabul
    /// ediliyordu — `'hash'` gibi 64 hane olmayan özet ekranda özet diye
    /// basılıyor, `full_text` boş/NULL iken `text_verified` yazılabiliyor,
    /// `text_char_count` metinle uyuşmuyor, yazılmış metin UPDATE ile
    /// çevrilebiliyordu (alıntı doğrulaması başka metne bakardı).
    #[test]
    fn precedent_version_content_is_frozen_and_well_formed() {
        let db = db();
        let h = |c: &str| c.repeat(64);
        db.conn()
            .execute_batch(&format!(
                "INSERT INTO precedents (id,court,created_at)
                 VALUES ('p1','Yargıtay','2026-01-01T00:00:00Z');
                 INSERT INTO precedent_versions
                   (id,precedent_id,acquired_at,source_kind,body_hash,verification_state,
                    full_text,text_char_count,identity_conflict)
                 VALUES ('v-ok','p1','2026-01-01T00:00:00Z','paste','{}','text_verified',
                         'Ödeme yapılmadı',15,0);",
                h("b")
            ))
            .expect("meşru satır");
        let insert =
            |id: &str, hash: &str, text: Option<&str>, count: i64, kind: &str, at: &str| {
                db.conn().execute(
                    "INSERT INTO precedent_versions
                       (id,precedent_id,acquired_at,source_kind,body_hash,verification_state,
                        full_text,text_char_count,identity_conflict)
                     VALUES (?1,'p1',?2,?3,?4,'text_verified',?5,?6,0)",
                    rusqlite::params![id, at, kind, hash, text, count],
                )
            };
        // Özet biçimi: 64 küçük harf hex (çekirdek SHA-256'yı hex kodlar).
        integrity_error(insert(
            "v-short",
            "hash",
            Some("Metin"),
            5,
            "paste",
            "2026-02-01T00:00:00Z",
        ));
        integrity_error(insert(
            "v-upper",
            &h("B"),
            Some("Metin"),
            5,
            "paste",
            "2026-02-01T00:00:00Z",
        ));
        integrity_error(insert(
            "v-63",
            &"b".repeat(63),
            Some("Metin"),
            5,
            "paste",
            "2026-02-01T00:00:00Z",
        ));
        // Metin: NULL / boş / yalnız boşluk / kırpılmamış olamaz.
        integrity_error(insert(
            "v-empty",
            &h("c"),
            Some(""),
            0,
            "paste",
            "2026-02-01T00:00:00Z",
        ));
        integrity_error(insert(
            "v-blank",
            &h("c"),
            Some("   "),
            3,
            "paste",
            "2026-02-01T00:00:00Z",
        ));
        integrity_error(insert(
            "v-null",
            &h("c"),
            None,
            0,
            "paste",
            "2026-02-01T00:00:00Z",
        ));
        integrity_error(insert(
            "v-edge",
            &h("c"),
            Some(" metin "),
            7,
            "paste",
            "2026-02-01T00:00:00Z",
        ));
        // Karakter sayısı metnin kendisiyle uyuşur (çekirdek `chars().count()`).
        integrity_error(insert(
            "v-count",
            &h("c"),
            Some("Ödeme yapılmadı"),
            99,
            "paste",
            "2026-02-01T00:00:00Z",
        ));
        // Köken kapalı küme; edinme zamanı boş olamaz.
        integrity_error(insert(
            "v-kind",
            &h("c"),
            Some("Metin"),
            5,
            "uydurma",
            "2026-02-01T00:00:00Z",
        ));
        integrity_error(insert("v-date", &h("c"), Some("Metin"), 5, "paste", ""));
        // Yazıldıktan sonra metin/köken/zaman donar.
        for sql in [
            "UPDATE precedent_versions SET full_text='Başka karar metni' WHERE id='v-ok'",
            "UPDATE precedent_versions SET text_char_count=1 WHERE id='v-ok'",
            "UPDATE precedent_versions SET acquired_at='2020-01-01T00:00:00Z' WHERE id='v-ok'",
            "UPDATE precedent_versions SET source_kind='document' WHERE id='v-ok'",
        ] {
            integrity_error(db.conn().execute(sql, []));
        }
        // `document_version_id` sonradan **takılamaz** (köken iddiası taşınmaz)…
        db.conn()
            .execute(
                "INSERT INTO precedent_versions
                   (id,precedent_id,document_version_id,acquired_at,source_kind,body_hash,
                    verification_state,full_text,text_char_count,identity_conflict)
                 VALUES ('v-dv','p1','dv1','2026-01-04T00:00:00Z','document',?1,
                         'text_verified','Karar metni',11,0)",
                [h("d")],
            )
            .expect("bağıyla doğan satır");
        integrity_error(db.conn().execute(
            "UPDATE precedent_versions SET document_version_id='dv2' WHERE id='v-dv'",
            [],
        ));
        integrity_error(db.conn().execute(
            "UPDATE precedent_versions SET document_version_id='dv1' WHERE id='v-ok'",
            [],
        ));
        // … ama belge sürümü silinebildiği için **koparılabilir** (meşru onarım).
        db.conn()
            .execute(
                "UPDATE precedent_versions SET document_version_id=NULL WHERE id='v-dv'",
                [],
            )
            .expect("bağı koparma meşru onarım");
        // Durum ilerler (v35 dersi) ve değişmeyen yazma takılmaz.
        db.conn()
            .execute(
                "UPDATE precedent_versions SET verification_state='metadata_verified' WHERE id='v-ok'",
                [],
            )
            .expect("durum güncellenebilmeli");
        db.conn()
            .execute(
                "UPDATE precedent_versions SET full_text='Ödeme yapılmadı' WHERE id='v-ok'",
                [],
            )
            .expect("değişmeyen yazma");
        assert_eq!(version_count(&db), 2, "yalnız meşru satırlar");
    }
}

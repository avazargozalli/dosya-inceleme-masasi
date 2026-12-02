//! Alıntı doğrulama. Modelin döndürdüğü alıntı, gerçek segment metninde
//! bulunmadan kaynak sayılmaz (INV-02, INV-12).

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuoteMatch {
    /// Birebir, aynı konumda.
    Exact,
    /// Aynı konumda ama yalnız normalizasyon farkı var (OCR/boşluk).
    Normalized,
    /// Birden fazla yerde geçiyor; hangisi kastedildiği belirsiz.
    Ambiguous,
    /// Metinde yok.
    NotFound,
    /// Kayıtlı hash ile alıntı uyuşmuyor (kurcalama).
    HashMismatch,
}

impl QuoteMatch {
    #[must_use]
    pub const fn is_usable(self) -> bool {
        matches!(self, Self::Exact | Self::Normalized)
    }
}

#[must_use]
pub fn hash_quote(quote: &str) -> String {
    hex::encode(Sha256::digest(quote.as_bytes()))
}

/// Segment içinde alıntıyı **Unicode scalar** konumunda arar.
/// `start_hint` verilirse önce o konum denenir; tutmazsa tüm metin taranır.
#[must_use]
pub fn verify_quote(
    segment: &str,
    quote: &str,
    expected_hash: Option<&str>,
    start_hint: Option<usize>,
) -> QuoteMatch {
    if let Some(expected) = expected_hash {
        if hash_quote(quote) != expected {
            return QuoteMatch::HashMismatch;
        }
    }
    if quote.is_empty() {
        return QuoteMatch::NotFound;
    }

    let scalars: Vec<char> = segment.chars().collect();
    let q: Vec<char> = quote.chars().collect();

    if let Some(start) = start_hint {
        if start <= scalars.len()
            && scalars.len() - start >= q.len()
            && scalars[start..start + q.len()] == q[..]
        {
            return QuoteMatch::Exact;
        }
    }

    let mut hits = 0usize;
    if scalars.len() >= q.len() {
        for window in scalars.windows(q.len()) {
            if window == q.as_slice() {
                hits += 1;
            }
        }
    }
    match hits {
        0 => {
            if normalize(segment).contains(&normalize(quote)) {
                QuoteMatch::Normalized
            } else {
                QuoteMatch::NotFound
            }
        }
        1 => QuoteMatch::Exact,
        _ => QuoteMatch::Ambiguous,
    }
}

/// Bitişik yazı (ligatür) karakterinin harf karşılığı.
///
/// PDF fontları `fi`/`fl` gibi çiftleri **tek glif** olarak yazar; metin
/// katmanından `U+FB01`/`U+FB02` döner. Bu bir yazım farkı değil **sunum**
/// artefaktıdır: `taraﬂar` ile `taraflar` aynı kelimedir. Ligatür açılmazsa
/// avukatın yazdığı alıntı `fiili`, `tasfiye`, `taraflar` gibi kelimelerde
/// sessizce "bulunamadı" olur (ölçüldü: gerçek PDF, F12).
#[must_use]
pub fn ligature_expansion(ch: char) -> Option<&'static str> {
    match ch {
        '\u{FB00}' => Some("ff"),
        '\u{FB01}' => Some("fi"),
        '\u{FB02}' => Some("fl"),
        '\u{FB03}' => Some("ffi"),
        '\u{FB04}' => Some("ffl"),
        '\u{FB05}' => Some("ft"),
        '\u{FB06}' => Some("st"),
        _ => None,
    }
}

/// Birleşen (combining) işaretler: bir **taban** harfin üstüne/altına gelen ve
/// tek başına harf olmayan işaretler (F12-T14af; T14aq ve T14ar genişletti).
///
/// Ayrışmış (NFD) yazımda harf iki kod noktasıdır: `ş` = `s` + `U+0327`
/// (sedil), `ğ` = `g` + `U+0306` (breve), `ö`/`ü` = taban + `U+0308` (iki
/// nokta), `İ` = `I` + `U+0307` (üst nokta), `é` = `e` + `U+0301` (akut),
/// `ș` = `s` + `U+0326` (virgül altı), `ễ` = `e` + `U+0302` + `U+0303`
/// (şapka + tilde: iki işaret — kanonik zincir).
///
/// Aile **kapalıdır**: yalnız `compose_precomposed` tablosunda karşılığı olan
/// **25 işaret** (Latin-1 Supplement, Latin Extended-A/B ve Latin Extended
/// Additional kanonik çiftlerinden). Başka işaret (Yunan tonos, Kiril,
/// Hindistan diyakritikleri…) birleştirilmez — ayrı ürün kararı; tablo kapalı
/// olduğu için burada da açılmaz.
#[must_use]
pub fn is_composable_mark(ch: char) -> bool {
    matches!(
        ch,
        '\u{300}'
            | '\u{301}'
            | '\u{302}'
            | '\u{303}'
            | '\u{304}'
            | '\u{306}'
            | '\u{307}'
            | '\u{308}'
            | '\u{309}'
            | '\u{30a}'
            | '\u{30b}'
            | '\u{30c}'
            | '\u{30f}'
            | '\u{311}'
            | '\u{31b}'
            | '\u{323}'
            | '\u{324}'
            | '\u{325}'
            | '\u{326}'
            | '\u{327}'
            | '\u{328}'
            | '\u{32d}'
            | '\u{32e}'
            | '\u{330}'
            | '\u{331}'
    )
}

/// Birleşen (nonspacing/enclosing) işaret mi — **kapalı blok ailesi**
/// (F12-T14ah). Kaynak **aralık** hesabı için: taban harften sonra gelen bu
/// işaretler görsel olarak önceki harfe aittir, tek başına harf değildir ve
/// raporlanan kaynak aralığı onları kapsar.
///
/// `is_composable_mark` yalnız **Türkçe** harf tablosunun işaretlerini bilir
/// (beş işaret); bu aile ondan geniştir: Latin/Grek/Kiril diyakritikleri
/// (`U+0300–036F`, `U+1AB0–1AFF`, `U+1DC0–1DFF`, `U+20D0–20F0`,
/// `U+FE20–FE2F`), Kiril uzantısı, İbrani, Arap, Süryani, Thaana, NKo ve
/// Devanagari'nin **Mn** işaretleri.
///
/// Aile **kapalıdır**: **Mc** (boşluklu, görünür) işaretler, biçim karakterleri
/// (`U+200B`, `U+00AD`…) ve listede olmayan bloklar küme sayılmaz — bunlar
/// kendi katmanlarında ele alınır. Yeni bir yazı sistemi gerekirse aralık
/// buraya eklenir; ikinci bir tablo açılmaz.
#[must_use]
pub fn is_combining_mark(ch: char) -> bool {
    matches!(
        ch as u32,
        0x0300..=0x036F // Combining Diacritical Marks (Mn/Me)
            | 0x0483..=0x0489 // Cyrillic combining
            | 0x0591..=0x05BD | 0x05BF | 0x05C1..=0x05C2 | 0x05C4..=0x05C5 | 0x05C7 // Hebrew Mn
            | 0x0610..=0x061A | 0x064B..=0x065F | 0x0670 | 0x06D6..=0x06DC
            | 0x06DF..=0x06E4 | 0x06E7..=0x06E8 | 0x06EA..=0x06ED // Arabic Mn
            | 0x0711 | 0x0730..=0x074A // Syriac Mn
            | 0x07A6..=0x07B0 // Thaana Mn
            | 0x07EB..=0x07F3 // NKo Mn
            | 0x0900..=0x0902 | 0x093A | 0x093C | 0x0941..=0x0948 | 0x094D
            | 0x0951..=0x0957 | 0x0962..=0x0963 // Devanagari Mn
            | 0x1AB0..=0x1AFF // Combining Diacritical Marks Extended
            | 0x1DC0..=0x1DFF // Combining Diacritical Marks Supplement
            | 0x20D0..=0x20F0 // Combining Diacritical Marks for Symbols
            | 0xFE20..=0xFE2F // Combining Half Marks
    )
}

/// **(taban, birleşen işaret) → birleşik harf** (kanonik NFC karşılığı) —
/// **Latin-1 Supplement + Latin Extended-A/B + Latin Extended Additional**
/// (F12-T14aq genişletti, F12-T14ar aileyi kapattı).
///
/// T14af tablosu yalnız Türkçe harfleri biliyordu; T14aq Avrupa Latin
/// harflerini ekledi; T14ar Romanian (`ș`/`ț`) ve Vietnamese (`ả`, `ơ`, `ễ`)
/// harflerini kapsayan **497 kanonik çift**e çıkardı (Unicode verisinden
/// üretilir). Zincir **çağıran döngüde** kurulur: taban + iki işaret
/// (`e` + `U+0302` + `U+0301` → `ế`) tek harfe iner; NFD çıktısı kanonik
/// sıralıdır, kanonik olmayan sıra tam NFC değildir (dürüst sınır).
///
/// Tablo **kapalıdır**: Latin Extended-C/D/E ve Latin dışı yazı sistemleri
/// (Yunan, Kiril, Arap…) birleştirilmez — ayrı ürün kararı. İki Türkçe **ek**
/// çift kanonik değildir (`i`/`ı` + `U+0307` → `i`) ve burada bilinçli durur
/// (T14af kuralı).
///
/// Tek uygulama burada durur: arama doğrulayıcısı, alıntı katmanları,
/// konum kümesi ve `normalize` aynı tabloyu okur — ikinci liste yoktur.
#[must_use]
pub fn compose_precomposed(base: char, mark: char) -> Option<char> {
    Some(match (base, mark) {
        // grave (mezar) (U+0300)
        ('A', '\u{300}') => '\u{c0}',
        ('E', '\u{300}') => '\u{c8}',
        ('I', '\u{300}') => '\u{cc}',
        ('N', '\u{300}') => '\u{1f8}',
        ('O', '\u{300}') => '\u{d2}',
        ('U', '\u{300}') => '\u{d9}',
        ('W', '\u{300}') => '\u{1e80}',
        ('Y', '\u{300}') => '\u{1ef2}',
        ('a', '\u{300}') => '\u{e0}',
        ('e', '\u{300}') => '\u{e8}',
        ('i', '\u{300}') => '\u{ec}',
        ('n', '\u{300}') => '\u{1f9}',
        ('o', '\u{300}') => '\u{f2}',
        ('u', '\u{300}') => '\u{f9}',
        ('w', '\u{300}') => '\u{1e81}',
        ('y', '\u{300}') => '\u{1ef3}',
        ('\u{c2}', '\u{300}') => '\u{1ea6}',
        ('\u{ca}', '\u{300}') => '\u{1ec0}',
        ('\u{d4}', '\u{300}') => '\u{1ed2}',
        ('\u{dc}', '\u{300}') => '\u{1db}',
        ('\u{e2}', '\u{300}') => '\u{1ea7}',
        ('\u{ea}', '\u{300}') => '\u{1ec1}',
        ('\u{f4}', '\u{300}') => '\u{1ed3}',
        ('\u{fc}', '\u{300}') => '\u{1dc}',
        ('\u{102}', '\u{300}') => '\u{1eb0}',
        ('\u{103}', '\u{300}') => '\u{1eb1}',
        ('\u{112}', '\u{300}') => '\u{1e14}',
        ('\u{113}', '\u{300}') => '\u{1e15}',
        ('\u{14c}', '\u{300}') => '\u{1e50}',
        ('\u{14d}', '\u{300}') => '\u{1e51}',
        ('\u{1a0}', '\u{300}') => '\u{1edc}',
        ('\u{1a1}', '\u{300}') => '\u{1edd}',
        ('\u{1af}', '\u{300}') => '\u{1eea}',
        ('\u{1b0}', '\u{300}') => '\u{1eeb}',
        //
        // acute (akut) (U+0301)
        ('A', '\u{301}') => '\u{c1}',
        ('C', '\u{301}') => '\u{106}',
        ('E', '\u{301}') => '\u{c9}',
        ('G', '\u{301}') => '\u{1f4}',
        ('I', '\u{301}') => '\u{cd}',
        ('K', '\u{301}') => '\u{1e30}',
        ('L', '\u{301}') => '\u{139}',
        ('M', '\u{301}') => '\u{1e3e}',
        ('N', '\u{301}') => '\u{143}',
        ('O', '\u{301}') => '\u{d3}',
        ('P', '\u{301}') => '\u{1e54}',
        ('R', '\u{301}') => '\u{154}',
        ('S', '\u{301}') => '\u{15a}',
        ('U', '\u{301}') => '\u{da}',
        ('W', '\u{301}') => '\u{1e82}',
        ('Y', '\u{301}') => '\u{dd}',
        ('Z', '\u{301}') => '\u{179}',
        ('a', '\u{301}') => '\u{e1}',
        ('c', '\u{301}') => '\u{107}',
        ('e', '\u{301}') => '\u{e9}',
        ('g', '\u{301}') => '\u{1f5}',
        ('i', '\u{301}') => '\u{ed}',
        ('k', '\u{301}') => '\u{1e31}',
        ('l', '\u{301}') => '\u{13a}',
        ('m', '\u{301}') => '\u{1e3f}',
        ('n', '\u{301}') => '\u{144}',
        ('o', '\u{301}') => '\u{f3}',
        ('p', '\u{301}') => '\u{1e55}',
        ('r', '\u{301}') => '\u{155}',
        ('s', '\u{301}') => '\u{15b}',
        ('u', '\u{301}') => '\u{fa}',
        ('w', '\u{301}') => '\u{1e83}',
        ('y', '\u{301}') => '\u{fd}',
        ('z', '\u{301}') => '\u{17a}',
        ('\u{c2}', '\u{301}') => '\u{1ea4}',
        ('\u{c5}', '\u{301}') => '\u{1fa}',
        ('\u{c6}', '\u{301}') => '\u{1fc}',
        ('\u{c7}', '\u{301}') => '\u{1e08}',
        ('\u{ca}', '\u{301}') => '\u{1ebe}',
        ('\u{cf}', '\u{301}') => '\u{1e2e}',
        ('\u{d4}', '\u{301}') => '\u{1ed0}',
        ('\u{d5}', '\u{301}') => '\u{1e4c}',
        ('\u{d8}', '\u{301}') => '\u{1fe}',
        ('\u{dc}', '\u{301}') => '\u{1d7}',
        ('\u{e2}', '\u{301}') => '\u{1ea5}',
        ('\u{e5}', '\u{301}') => '\u{1fb}',
        ('\u{e6}', '\u{301}') => '\u{1fd}',
        ('\u{e7}', '\u{301}') => '\u{1e09}',
        ('\u{ea}', '\u{301}') => '\u{1ebf}',
        ('\u{ef}', '\u{301}') => '\u{1e2f}',
        ('\u{f4}', '\u{301}') => '\u{1ed1}',
        ('\u{f5}', '\u{301}') => '\u{1e4d}',
        ('\u{f8}', '\u{301}') => '\u{1ff}',
        ('\u{fc}', '\u{301}') => '\u{1d8}',
        ('\u{102}', '\u{301}') => '\u{1eae}',
        ('\u{103}', '\u{301}') => '\u{1eaf}',
        ('\u{112}', '\u{301}') => '\u{1e16}',
        ('\u{113}', '\u{301}') => '\u{1e17}',
        ('\u{14c}', '\u{301}') => '\u{1e52}',
        ('\u{14d}', '\u{301}') => '\u{1e53}',
        ('\u{168}', '\u{301}') => '\u{1e78}',
        ('\u{169}', '\u{301}') => '\u{1e79}',
        ('\u{1a0}', '\u{301}') => '\u{1eda}',
        ('\u{1a1}', '\u{301}') => '\u{1edb}',
        ('\u{1af}', '\u{301}') => '\u{1ee8}',
        ('\u{1b0}', '\u{301}') => '\u{1ee9}',
        //
        // circumflex (şapka) (U+0302)
        ('A', '\u{302}') => '\u{c2}',
        ('C', '\u{302}') => '\u{108}',
        ('E', '\u{302}') => '\u{ca}',
        ('G', '\u{302}') => '\u{11c}',
        ('H', '\u{302}') => '\u{124}',
        ('I', '\u{302}') => '\u{ce}',
        ('J', '\u{302}') => '\u{134}',
        ('O', '\u{302}') => '\u{d4}',
        ('S', '\u{302}') => '\u{15c}',
        ('U', '\u{302}') => '\u{db}',
        ('W', '\u{302}') => '\u{174}',
        ('Y', '\u{302}') => '\u{176}',
        ('Z', '\u{302}') => '\u{1e90}',
        ('a', '\u{302}') => '\u{e2}',
        ('c', '\u{302}') => '\u{109}',
        ('e', '\u{302}') => '\u{ea}',
        ('g', '\u{302}') => '\u{11d}',
        ('h', '\u{302}') => '\u{125}',
        ('i', '\u{302}') => '\u{ee}',
        ('j', '\u{302}') => '\u{135}',
        ('o', '\u{302}') => '\u{f4}',
        ('s', '\u{302}') => '\u{15d}',
        ('u', '\u{302}') => '\u{fb}',
        ('w', '\u{302}') => '\u{175}',
        ('y', '\u{302}') => '\u{177}',
        ('z', '\u{302}') => '\u{1e91}',
        ('\u{1ea0}', '\u{302}') => '\u{1eac}',
        ('\u{1ea1}', '\u{302}') => '\u{1ead}',
        ('\u{1eb8}', '\u{302}') => '\u{1ec6}',
        ('\u{1eb9}', '\u{302}') => '\u{1ec7}',
        ('\u{1ecc}', '\u{302}') => '\u{1ed8}',
        ('\u{1ecd}', '\u{302}') => '\u{1ed9}',
        //
        // tilde (U+0303)
        ('A', '\u{303}') => '\u{c3}',
        ('E', '\u{303}') => '\u{1ebc}',
        ('I', '\u{303}') => '\u{128}',
        ('N', '\u{303}') => '\u{d1}',
        ('O', '\u{303}') => '\u{d5}',
        ('U', '\u{303}') => '\u{168}',
        ('V', '\u{303}') => '\u{1e7c}',
        ('Y', '\u{303}') => '\u{1ef8}',
        ('a', '\u{303}') => '\u{e3}',
        ('e', '\u{303}') => '\u{1ebd}',
        ('i', '\u{303}') => '\u{129}',
        ('n', '\u{303}') => '\u{f1}',
        ('o', '\u{303}') => '\u{f5}',
        ('u', '\u{303}') => '\u{169}',
        ('v', '\u{303}') => '\u{1e7d}',
        ('y', '\u{303}') => '\u{1ef9}',
        ('\u{c2}', '\u{303}') => '\u{1eaa}',
        ('\u{ca}', '\u{303}') => '\u{1ec4}',
        ('\u{d4}', '\u{303}') => '\u{1ed6}',
        ('\u{e2}', '\u{303}') => '\u{1eab}',
        ('\u{ea}', '\u{303}') => '\u{1ec5}',
        ('\u{f4}', '\u{303}') => '\u{1ed7}',
        ('\u{102}', '\u{303}') => '\u{1eb4}',
        ('\u{103}', '\u{303}') => '\u{1eb5}',
        ('\u{1a0}', '\u{303}') => '\u{1ee0}',
        ('\u{1a1}', '\u{303}') => '\u{1ee1}',
        ('\u{1af}', '\u{303}') => '\u{1eee}',
        ('\u{1b0}', '\u{303}') => '\u{1eef}',
        //
        // macron (uzun) (U+0304)
        ('A', '\u{304}') => '\u{100}',
        ('E', '\u{304}') => '\u{112}',
        ('G', '\u{304}') => '\u{1e20}',
        ('I', '\u{304}') => '\u{12a}',
        ('O', '\u{304}') => '\u{14c}',
        ('U', '\u{304}') => '\u{16a}',
        ('Y', '\u{304}') => '\u{232}',
        ('a', '\u{304}') => '\u{101}',
        ('e', '\u{304}') => '\u{113}',
        ('g', '\u{304}') => '\u{1e21}',
        ('i', '\u{304}') => '\u{12b}',
        ('o', '\u{304}') => '\u{14d}',
        ('u', '\u{304}') => '\u{16b}',
        ('y', '\u{304}') => '\u{233}',
        ('\u{c4}', '\u{304}') => '\u{1de}',
        ('\u{c6}', '\u{304}') => '\u{1e2}',
        ('\u{d5}', '\u{304}') => '\u{22c}',
        ('\u{d6}', '\u{304}') => '\u{22a}',
        ('\u{dc}', '\u{304}') => '\u{1d5}',
        ('\u{e4}', '\u{304}') => '\u{1df}',
        ('\u{e6}', '\u{304}') => '\u{1e3}',
        ('\u{f5}', '\u{304}') => '\u{22d}',
        ('\u{f6}', '\u{304}') => '\u{22b}',
        ('\u{fc}', '\u{304}') => '\u{1d6}',
        ('\u{1ea}', '\u{304}') => '\u{1ec}',
        ('\u{1eb}', '\u{304}') => '\u{1ed}',
        ('\u{226}', '\u{304}') => '\u{1e0}',
        ('\u{227}', '\u{304}') => '\u{1e1}',
        ('\u{22e}', '\u{304}') => '\u{230}',
        ('\u{22f}', '\u{304}') => '\u{231}',
        ('\u{1e36}', '\u{304}') => '\u{1e38}',
        ('\u{1e37}', '\u{304}') => '\u{1e39}',
        ('\u{1e5a}', '\u{304}') => '\u{1e5c}',
        ('\u{1e5b}', '\u{304}') => '\u{1e5d}',
        //
        // breve (kısa) (U+0306)
        ('A', '\u{306}') => '\u{102}',
        ('E', '\u{306}') => '\u{114}',
        ('G', '\u{306}') => '\u{11e}',
        ('I', '\u{306}') => '\u{12c}',
        ('O', '\u{306}') => '\u{14e}',
        ('U', '\u{306}') => '\u{16c}',
        ('a', '\u{306}') => '\u{103}',
        ('e', '\u{306}') => '\u{115}',
        ('g', '\u{306}') => '\u{11f}',
        ('i', '\u{306}') => '\u{12d}',
        ('o', '\u{306}') => '\u{14f}',
        ('u', '\u{306}') => '\u{16d}',
        ('\u{228}', '\u{306}') => '\u{1e1c}',
        ('\u{229}', '\u{306}') => '\u{1e1d}',
        ('\u{1ea0}', '\u{306}') => '\u{1eb6}',
        ('\u{1ea1}', '\u{306}') => '\u{1eb7}',
        //
        // dot above (üst nokta) (U+0307)
        ('A', '\u{307}') => '\u{226}',
        ('B', '\u{307}') => '\u{1e02}',
        ('C', '\u{307}') => '\u{10a}',
        ('D', '\u{307}') => '\u{1e0a}',
        ('E', '\u{307}') => '\u{116}',
        ('F', '\u{307}') => '\u{1e1e}',
        ('G', '\u{307}') => '\u{120}',
        ('H', '\u{307}') => '\u{1e22}',
        ('I', '\u{307}') => '\u{130}',
        ('M', '\u{307}') => '\u{1e40}',
        ('N', '\u{307}') => '\u{1e44}',
        ('O', '\u{307}') => '\u{22e}',
        ('P', '\u{307}') => '\u{1e56}',
        ('R', '\u{307}') => '\u{1e58}',
        ('S', '\u{307}') => '\u{1e60}',
        ('T', '\u{307}') => '\u{1e6a}',
        ('W', '\u{307}') => '\u{1e86}',
        ('X', '\u{307}') => '\u{1e8a}',
        ('Y', '\u{307}') => '\u{1e8e}',
        ('Z', '\u{307}') => '\u{17b}',
        ('a', '\u{307}') => '\u{227}',
        ('b', '\u{307}') => '\u{1e03}',
        ('c', '\u{307}') => '\u{10b}',
        ('d', '\u{307}') => '\u{1e0b}',
        ('e', '\u{307}') => '\u{117}',
        ('f', '\u{307}') => '\u{1e1f}',
        ('g', '\u{307}') => '\u{121}',
        ('h', '\u{307}') => '\u{1e23}',
        ('m', '\u{307}') => '\u{1e41}',
        ('n', '\u{307}') => '\u{1e45}',
        ('o', '\u{307}') => '\u{22f}',
        ('p', '\u{307}') => '\u{1e57}',
        ('r', '\u{307}') => '\u{1e59}',
        ('s', '\u{307}') => '\u{1e61}',
        ('t', '\u{307}') => '\u{1e6b}',
        ('w', '\u{307}') => '\u{1e87}',
        ('x', '\u{307}') => '\u{1e8b}',
        ('y', '\u{307}') => '\u{1e8f}',
        ('z', '\u{307}') => '\u{17c}',
        ('\u{15a}', '\u{307}') => '\u{1e64}',
        ('\u{15b}', '\u{307}') => '\u{1e65}',
        ('\u{160}', '\u{307}') => '\u{1e66}',
        ('\u{161}', '\u{307}') => '\u{1e67}',
        ('\u{17f}', '\u{307}') => '\u{1e9b}',
        ('\u{1e62}', '\u{307}') => '\u{1e68}',
        ('\u{1e63}', '\u{307}') => '\u{1e69}',
        //
        // diaeresis (iki nokta) (U+0308)
        ('A', '\u{308}') => '\u{c4}',
        ('E', '\u{308}') => '\u{cb}',
        ('H', '\u{308}') => '\u{1e26}',
        ('I', '\u{308}') => '\u{cf}',
        ('O', '\u{308}') => '\u{d6}',
        ('U', '\u{308}') => '\u{dc}',
        ('W', '\u{308}') => '\u{1e84}',
        ('X', '\u{308}') => '\u{1e8c}',
        ('Y', '\u{308}') => '\u{178}',
        ('a', '\u{308}') => '\u{e4}',
        ('e', '\u{308}') => '\u{eb}',
        ('h', '\u{308}') => '\u{1e27}',
        ('i', '\u{308}') => '\u{ef}',
        ('o', '\u{308}') => '\u{f6}',
        ('t', '\u{308}') => '\u{1e97}',
        ('u', '\u{308}') => '\u{fc}',
        ('w', '\u{308}') => '\u{1e85}',
        ('x', '\u{308}') => '\u{1e8d}',
        ('y', '\u{308}') => '\u{ff}',
        ('\u{d5}', '\u{308}') => '\u{1e4e}',
        ('\u{f5}', '\u{308}') => '\u{1e4f}',
        ('\u{16a}', '\u{308}') => '\u{1e7a}',
        ('\u{16b}', '\u{308}') => '\u{1e7b}',
        //
        // hook above (kanca üstü) (U+0309)
        ('A', '\u{309}') => '\u{1ea2}',
        ('E', '\u{309}') => '\u{1eba}',
        ('I', '\u{309}') => '\u{1ec8}',
        ('O', '\u{309}') => '\u{1ece}',
        ('U', '\u{309}') => '\u{1ee6}',
        ('Y', '\u{309}') => '\u{1ef6}',
        ('a', '\u{309}') => '\u{1ea3}',
        ('e', '\u{309}') => '\u{1ebb}',
        ('i', '\u{309}') => '\u{1ec9}',
        ('o', '\u{309}') => '\u{1ecf}',
        ('u', '\u{309}') => '\u{1ee7}',
        ('y', '\u{309}') => '\u{1ef7}',
        ('\u{c2}', '\u{309}') => '\u{1ea8}',
        ('\u{ca}', '\u{309}') => '\u{1ec2}',
        ('\u{d4}', '\u{309}') => '\u{1ed4}',
        ('\u{e2}', '\u{309}') => '\u{1ea9}',
        ('\u{ea}', '\u{309}') => '\u{1ec3}',
        ('\u{f4}', '\u{309}') => '\u{1ed5}',
        ('\u{102}', '\u{309}') => '\u{1eb2}',
        ('\u{103}', '\u{309}') => '\u{1eb3}',
        ('\u{1a0}', '\u{309}') => '\u{1ede}',
        ('\u{1a1}', '\u{309}') => '\u{1edf}',
        ('\u{1af}', '\u{309}') => '\u{1eec}',
        ('\u{1b0}', '\u{309}') => '\u{1eed}',
        //
        // ring above (halka) (U+030A)
        ('A', '\u{30a}') => '\u{c5}',
        ('U', '\u{30a}') => '\u{16e}',
        ('a', '\u{30a}') => '\u{e5}',
        ('u', '\u{30a}') => '\u{16f}',
        ('w', '\u{30a}') => '\u{1e98}',
        ('y', '\u{30a}') => '\u{1e99}',
        //
        // double acute (çift akut) (U+030B)
        ('O', '\u{30b}') => '\u{150}',
        ('U', '\u{30b}') => '\u{170}',
        ('o', '\u{30b}') => '\u{151}',
        ('u', '\u{30b}') => '\u{171}',
        //
        // caron (kuşak) (U+030C)
        ('A', '\u{30c}') => '\u{1cd}',
        ('C', '\u{30c}') => '\u{10c}',
        ('D', '\u{30c}') => '\u{10e}',
        ('E', '\u{30c}') => '\u{11a}',
        ('G', '\u{30c}') => '\u{1e6}',
        ('H', '\u{30c}') => '\u{21e}',
        ('I', '\u{30c}') => '\u{1cf}',
        ('K', '\u{30c}') => '\u{1e8}',
        ('L', '\u{30c}') => '\u{13d}',
        ('N', '\u{30c}') => '\u{147}',
        ('O', '\u{30c}') => '\u{1d1}',
        ('R', '\u{30c}') => '\u{158}',
        ('S', '\u{30c}') => '\u{160}',
        ('T', '\u{30c}') => '\u{164}',
        ('U', '\u{30c}') => '\u{1d3}',
        ('Z', '\u{30c}') => '\u{17d}',
        ('a', '\u{30c}') => '\u{1ce}',
        ('c', '\u{30c}') => '\u{10d}',
        ('d', '\u{30c}') => '\u{10f}',
        ('e', '\u{30c}') => '\u{11b}',
        ('g', '\u{30c}') => '\u{1e7}',
        ('h', '\u{30c}') => '\u{21f}',
        ('i', '\u{30c}') => '\u{1d0}',
        ('j', '\u{30c}') => '\u{1f0}',
        ('k', '\u{30c}') => '\u{1e9}',
        ('l', '\u{30c}') => '\u{13e}',
        ('n', '\u{30c}') => '\u{148}',
        ('o', '\u{30c}') => '\u{1d2}',
        ('r', '\u{30c}') => '\u{159}',
        ('s', '\u{30c}') => '\u{161}',
        ('t', '\u{30c}') => '\u{165}',
        ('u', '\u{30c}') => '\u{1d4}',
        ('z', '\u{30c}') => '\u{17e}',
        ('\u{dc}', '\u{30c}') => '\u{1d9}',
        ('\u{fc}', '\u{30c}') => '\u{1da}',
        ('\u{1b7}', '\u{30c}') => '\u{1ee}',
        ('\u{292}', '\u{30c}') => '\u{1ef}',
        //
        // double grave (çift mezar) (U+030F)
        ('A', '\u{30f}') => '\u{200}',
        ('E', '\u{30f}') => '\u{204}',
        ('I', '\u{30f}') => '\u{208}',
        ('O', '\u{30f}') => '\u{20c}',
        ('R', '\u{30f}') => '\u{210}',
        ('U', '\u{30f}') => '\u{214}',
        ('a', '\u{30f}') => '\u{201}',
        ('e', '\u{30f}') => '\u{205}',
        ('i', '\u{30f}') => '\u{209}',
        ('o', '\u{30f}') => '\u{20d}',
        ('r', '\u{30f}') => '\u{211}',
        ('u', '\u{30f}') => '\u{215}',
        //
        // inverted breve (ters breve) (U+0311)
        ('A', '\u{311}') => '\u{202}',
        ('E', '\u{311}') => '\u{206}',
        ('I', '\u{311}') => '\u{20a}',
        ('O', '\u{311}') => '\u{20e}',
        ('R', '\u{311}') => '\u{212}',
        ('U', '\u{311}') => '\u{216}',
        ('a', '\u{311}') => '\u{203}',
        ('e', '\u{311}') => '\u{207}',
        ('i', '\u{311}') => '\u{20b}',
        ('o', '\u{311}') => '\u{20f}',
        ('r', '\u{311}') => '\u{213}',
        ('u', '\u{311}') => '\u{217}',
        //
        // horn (boynuz) (U+031B)
        ('O', '\u{31b}') => '\u{1a0}',
        ('U', '\u{31b}') => '\u{1af}',
        ('o', '\u{31b}') => '\u{1a1}',
        ('u', '\u{31b}') => '\u{1b0}',
        //
        // dot below (alt nokta) (U+0323)
        ('A', '\u{323}') => '\u{1ea0}',
        ('B', '\u{323}') => '\u{1e04}',
        ('D', '\u{323}') => '\u{1e0c}',
        ('E', '\u{323}') => '\u{1eb8}',
        ('H', '\u{323}') => '\u{1e24}',
        ('I', '\u{323}') => '\u{1eca}',
        ('K', '\u{323}') => '\u{1e32}',
        ('L', '\u{323}') => '\u{1e36}',
        ('M', '\u{323}') => '\u{1e42}',
        ('N', '\u{323}') => '\u{1e46}',
        ('O', '\u{323}') => '\u{1ecc}',
        ('R', '\u{323}') => '\u{1e5a}',
        ('S', '\u{323}') => '\u{1e62}',
        ('T', '\u{323}') => '\u{1e6c}',
        ('U', '\u{323}') => '\u{1ee4}',
        ('V', '\u{323}') => '\u{1e7e}',
        ('W', '\u{323}') => '\u{1e88}',
        ('Y', '\u{323}') => '\u{1ef4}',
        ('Z', '\u{323}') => '\u{1e92}',
        ('a', '\u{323}') => '\u{1ea1}',
        ('b', '\u{323}') => '\u{1e05}',
        ('d', '\u{323}') => '\u{1e0d}',
        ('e', '\u{323}') => '\u{1eb9}',
        ('h', '\u{323}') => '\u{1e25}',
        ('i', '\u{323}') => '\u{1ecb}',
        ('k', '\u{323}') => '\u{1e33}',
        ('l', '\u{323}') => '\u{1e37}',
        ('m', '\u{323}') => '\u{1e43}',
        ('n', '\u{323}') => '\u{1e47}',
        ('o', '\u{323}') => '\u{1ecd}',
        ('r', '\u{323}') => '\u{1e5b}',
        ('s', '\u{323}') => '\u{1e63}',
        ('t', '\u{323}') => '\u{1e6d}',
        ('u', '\u{323}') => '\u{1ee5}',
        ('v', '\u{323}') => '\u{1e7f}',
        ('w', '\u{323}') => '\u{1e89}',
        ('y', '\u{323}') => '\u{1ef5}',
        ('z', '\u{323}') => '\u{1e93}',
        ('\u{1a0}', '\u{323}') => '\u{1ee2}',
        ('\u{1a1}', '\u{323}') => '\u{1ee3}',
        ('\u{1af}', '\u{323}') => '\u{1ef0}',
        ('\u{1b0}', '\u{323}') => '\u{1ef1}',
        //
        // diaeresis below (alt iki nokta) (U+0324)
        ('U', '\u{324}') => '\u{1e72}',
        ('u', '\u{324}') => '\u{1e73}',
        //
        // ring below (alt halka) (U+0325)
        ('A', '\u{325}') => '\u{1e00}',
        ('a', '\u{325}') => '\u{1e01}',
        //
        // comma below (alt virgül) (U+0326)
        ('S', '\u{326}') => '\u{218}',
        ('T', '\u{326}') => '\u{21a}',
        ('s', '\u{326}') => '\u{219}',
        ('t', '\u{326}') => '\u{21b}',
        //
        // cedilla (sedil) (U+0327)
        ('C', '\u{327}') => '\u{c7}',
        ('D', '\u{327}') => '\u{1e10}',
        ('E', '\u{327}') => '\u{228}',
        ('G', '\u{327}') => '\u{122}',
        ('H', '\u{327}') => '\u{1e28}',
        ('K', '\u{327}') => '\u{136}',
        ('L', '\u{327}') => '\u{13b}',
        ('N', '\u{327}') => '\u{145}',
        ('R', '\u{327}') => '\u{156}',
        ('S', '\u{327}') => '\u{15e}',
        ('T', '\u{327}') => '\u{162}',
        ('c', '\u{327}') => '\u{e7}',
        ('d', '\u{327}') => '\u{1e11}',
        ('e', '\u{327}') => '\u{229}',
        ('g', '\u{327}') => '\u{123}',
        ('h', '\u{327}') => '\u{1e29}',
        ('k', '\u{327}') => '\u{137}',
        ('l', '\u{327}') => '\u{13c}',
        ('n', '\u{327}') => '\u{146}',
        ('r', '\u{327}') => '\u{157}',
        ('s', '\u{327}') => '\u{15f}',
        ('t', '\u{327}') => '\u{163}',
        //
        // ogonek (U+0328)
        ('A', '\u{328}') => '\u{104}',
        ('E', '\u{328}') => '\u{118}',
        ('I', '\u{328}') => '\u{12e}',
        ('O', '\u{328}') => '\u{1ea}',
        ('U', '\u{328}') => '\u{172}',
        ('a', '\u{328}') => '\u{105}',
        ('e', '\u{328}') => '\u{119}',
        ('i', '\u{328}') => '\u{12f}',
        ('o', '\u{328}') => '\u{1eb}',
        ('u', '\u{328}') => '\u{173}',
        //
        // circumflex below (alt şapka) (U+032D)
        ('D', '\u{32d}') => '\u{1e12}',
        ('E', '\u{32d}') => '\u{1e18}',
        ('L', '\u{32d}') => '\u{1e3c}',
        ('N', '\u{32d}') => '\u{1e4a}',
        ('T', '\u{32d}') => '\u{1e70}',
        ('U', '\u{32d}') => '\u{1e76}',
        ('d', '\u{32d}') => '\u{1e13}',
        ('e', '\u{32d}') => '\u{1e19}',
        ('l', '\u{32d}') => '\u{1e3d}',
        ('n', '\u{32d}') => '\u{1e4b}',
        ('t', '\u{32d}') => '\u{1e71}',
        ('u', '\u{32d}') => '\u{1e77}',
        //
        // breve below (alt breve) (U+032E)
        ('H', '\u{32e}') => '\u{1e2a}',
        ('h', '\u{32e}') => '\u{1e2b}',
        //
        // tilde below (alt tilde) (U+0330)
        ('E', '\u{330}') => '\u{1e1a}',
        ('I', '\u{330}') => '\u{1e2c}',
        ('U', '\u{330}') => '\u{1e74}',
        ('e', '\u{330}') => '\u{1e1b}',
        ('i', '\u{330}') => '\u{1e2d}',
        ('u', '\u{330}') => '\u{1e75}',
        //
        // macron below (alt uzun) (U+0331)
        ('B', '\u{331}') => '\u{1e06}',
        ('D', '\u{331}') => '\u{1e0e}',
        ('K', '\u{331}') => '\u{1e34}',
        ('L', '\u{331}') => '\u{1e3a}',
        ('N', '\u{331}') => '\u{1e48}',
        ('R', '\u{331}') => '\u{1e5e}',
        ('T', '\u{331}') => '\u{1e6e}',
        ('Z', '\u{331}') => '\u{1e94}',
        ('b', '\u{331}') => '\u{1e07}',
        ('d', '\u{331}') => '\u{1e0f}',
        ('h', '\u{331}') => '\u{1e96}',
        ('k', '\u{331}') => '\u{1e35}',
        ('l', '\u{331}') => '\u{1e3b}',
        ('n', '\u{331}') => '\u{1e49}',
        ('r', '\u{331}') => '\u{1e5f}',
        ('t', '\u{331}') => '\u{1e6f}',
        ('z', '\u{331}') => '\u{1e95}',
        // Türkçe ek çiftler (kanonik değil, bilinçli — T14af):
        ('i', '\u{307}') => 'i',
        ('\u{131}', '\u{307}') => 'i',
        _ => return None,
    })
}

/// Kanonik sıralama sınıfı (canonical combining class) — **kapalı aile**
/// (F12-T14as). NFC kanonik sıralaması ardışık birleşen işaretleri bu sınıfa
/// göre dizer (küçük önce); **eşit sınıfta giriş sırası korunur** çünkü eşit
/// sınıflı işaretlerin sırası anlamlıdır (`e`+akut+şapka → `é`+şapka,
/// `e`+şapka+akut → `ế`). Aile dışı işaret `0` döner ve sıralamaya girmez —
/// kapı zaten `is_composable_mark`tir, ikinci liste yoktur.
#[must_use]
pub fn combining_class(mark: char) -> u8 {
    match mark {
        '\u{327}' | '\u{328}' => 202, // cedilla, ogonek
        '\u{31b}' => 216,             // horn (boynuz)
        '\u{323}' | '\u{324}' | '\u{325}' | '\u{326}' | '\u{32d}' | '\u{32e}' | '\u{330}'
        | '\u{331}' => 220, // alt (below) işaretleri
        '\u{300}' | '\u{301}' | '\u{302}' | '\u{303}' | '\u{304}' | '\u{306}' | '\u{307}'
        | '\u{308}' | '\u{309}' | '\u{30a}' | '\u{30b}' | '\u{30c}' | '\u{30f}' | '\u{311}' => {
            230 // üst (above) işaretleri
        }
        _ => 0,
    }
}

/// `base` + ardışık işaret koşusu → **kanonik sıralı birleşim** (F12-T14as).
///
/// `marks` ccc'ye göre **kararlı** sıralanır (eşit ccc'de giriş sırası
/// korunur) ve UAX #15 bloklama kuralıyla soldan sağa birleştirilir: bir
/// işaret, kendisinden önce gelen ve ccc'si kendisininkinden **küçük olmayan**
/// bir işaret varsa bloklanır. Birleşmeyen işaretler `marks` içinde **çıktı
/// sırasıyla** kalır; `T` işaretin taşıdığı yüktür (kaynak indeksi) — birleşim
/// yalnız karaktere bakar. Tek uygulama budur: `normalize`, `ComposedChars`,
/// `compose_precomposed_owned` ve `token_equals` aynı yolu okur.
pub fn compose_canonical_run<T>(base: char, marks: &mut Vec<(char, T)>) -> char {
    marks.sort_by_key(|(mark, _)| combining_class(*mark));
    let mut current = base;
    let mut index = 0;
    while index < marks.len() {
        let class = combining_class(marks[index].0);
        let blocked = marks[..index]
            .iter()
            .any(|(mark, _)| combining_class(*mark) >= class);
        if !blocked {
            if let Some(joined) = compose_precomposed(current, marks[index].0) {
                current = joined;
                marks.remove(index);
                continue;
            }
        }
        index += 1;
    }
    current
}

/// `compose_canonical_run`in yalın karakter biçimi (işaret yükü yok):
/// sıralama ve bloklama aynı çekirdekten gelir, ikinci uygulama yoktur.
pub fn compose_canonical_text(base: char, marks: &mut Vec<char>) -> char {
    let mut tagged: Vec<(char, ())> = std::mem::take(marks)
        .into_iter()
        .map(|mark| (mark, ()))
        .collect();
    let composed = compose_canonical_run(base, &mut tagged);
    *marks = tagged.into_iter().map(|(mark, ())| mark).collect();
    composed
}

/// Metni karşılaştırma için sadeleştirir: Türkçe harfleri ASCII'ye indirger,
/// şapkalı harfleri sadeleştirir, boşlukları tekler ve **ligatürleri açar**.
/// Kaynak alıntı gösterimi ham metinden yapılır; bu fonksiyon yalnız
/// eşleştirme içindir.
///
/// **F12-T14af/F12-T14aq/F12-T14ar:** ayrışmış (NFD) harf önce birleşik
/// (NFC) karşılığına çevrilir (`s` + `U+0327` → `ş`, `e` + `U+0301` → `é`);
/// aksi hâlde birleşen işaret sadeleştirmeden geçmeden kalır ve `ş`/`é` yazan
/// sorguyla eşleşmez. T14ar: kanonik **zincir** de tek harfe iner
/// (`e` + `U+0302` + `U+0301` → `ế`).
#[must_use]
pub fn normalize(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut last_space = false;
    let mut chars = input.chars().peekable();
    // F12-T14as: üretim tamponları döngü dışında — işaretsiz metinde ek
    // ayırma yok; koşu yalnız `is_composable_mark` görüldüğünde dolar.
    let mut run: Vec<char> = Vec::new();
    let mut produced: Vec<char> = Vec::new();
    while let Some(ch) = chars.next() {
        produced.clear();
        produced.push(ch);
        run.clear();
        while let Some(&next) = chars.peek() {
            if is_composable_mark(next) {
                run.push(next);
                chars.next();
            } else {
                break;
            }
        }
        if !run.is_empty() {
            // Ayrışmış harf: taban + ardışık işaret koşusu **kanonik sıraya**
            // dizilir (ccc artan, eşit ccc'de giriş sırası korunur) ve UAX #15
            // bloklamasıyla birleştirilir; kanonik olmayan yazım da tek harfe
            // iner (`o`+alt nokta+boynuz → `ợ`). Birleşmeyen işaretler çıktı
            // sırasıyla kuyruğa eklenir.
            produced[0] = compose_canonical_text(ch, &mut run);
            produced.extend(run.iter().copied());
        }
        for ch in produced.drain(..) {
            if let Some(expansion) = ligature_expansion(ch) {
                for letter in expansion.chars() {
                    out.push(letter);
                }
                last_space = false;
                continue;
            }
            let mapped = match ch {
                'İ' | 'I' => 'i',
                'ı' => 'i',
                'Ş' | 'ş' => 's',
                'Ğ' | 'ğ' => 'g',
                'Ü' | 'ü' => 'u',
                'Ö' | 'ö' => 'o',
                'Ç' | 'ç' => 'c',
                'Â' | 'â' | 'Î' | 'î' | 'Û' | 'û' => {
                    // Şapkalı harfler sadeleşir; ayrı karakter üretilmez.
                    match ch {
                        'Â' | 'â' => 'a',
                        'Î' | 'î' => 'i',
                        _ => 'u',
                    }
                }
                c => c.to_lowercase().next().unwrap_or(c),
            };
            if mapped.is_whitespace() {
                if !last_space && !out.is_empty() {
                    out.push(' ');
                }
                last_space = true;
            } else {
                out.push(mapped);
                last_space = false;
            }
        }
    }
    out.trim_end().to_string()
}

/// Kaynaklanan alıntının çevre metnini üretir (yeniden bağlama için).
#[must_use]
pub fn context_around(segment: &str, start: usize, end: usize, radius: usize) -> (String, String) {
    let scalars: Vec<char> = segment.chars().collect();
    let s = start.min(scalars.len());
    let e = end.min(scalars.len());
    let pre_start = s.saturating_sub(radius);
    let post_end = (e + radius).min(scalars.len());
    (
        scalars[pre_start..s].iter().collect(),
        scalars[e..post_end].iter().collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const SEG: &str =
        "Mahkeme, itirazın reddine karar verdi. Gerekçede ödeme yapılmadığı belirtildi.";

    #[test]
    fn exact_quote_matches_at_hint() {
        let quote = "itirazın reddine karar verdi";
        assert_eq!(verify_quote(SEG, quote, None, Some(9)), QuoteMatch::Exact);
    }

    #[test]
    fn repeated_quote_is_ambiguous() {
        let text = "ödeme yapılmadı. ödeme yapılmadı.";
        assert_eq!(
            verify_quote(text, "ödeme yapılmadı", None, None),
            QuoteMatch::Ambiguous
        );
    }

    #[test]
    fn missing_quote_is_not_found() {
        assert_eq!(
            verify_quote(SEG, "tamamen uydurma bir cümle", None, None),
            QuoteMatch::NotFound
        );
    }

    #[test]
    fn hash_mismatch_wins_over_text_match() {
        let quote = "itirazın reddine karar verdi";
        assert_eq!(
            verify_quote(SEG, quote, Some(&hash_quote("başka metin")), None),
            QuoteMatch::HashMismatch
        );
        assert!(verify_quote(SEG, quote, Some(&hash_quote(quote)), None).is_usable());
    }

    #[test]
    fn whitespace_and_case_normalization_is_accepted() {
        let text = "ÖDEME   YAPILMADI";
        assert_eq!(
            verify_quote(text, "ödeme yapılmadı", None, None),
            QuoteMatch::Normalized
        );
    }

    #[test]
    fn turkish_diacritics_fold_for_search() {
        assert_eq!(
            normalize("İtirazın REDDİNE karar"),
            "itirazin reddine karar"
        );
        assert_eq!(normalize("Şişli'deki ğ harfi"), "sisli'deki g harfi");
    }

    #[test]
    fn ligatures_from_the_pdf_font_are_expanded() {
        // Font `fl`/`fi` çiftini tek glif yazar; metin katmanından U+FB01/02
        // döner. Bu bir yazım farkı değildir: eşleştirmede açılmalı.
        assert_eq!(normalize("taraﬂar"), "taraflar");
        assert_eq!(normalize("ﬁili tasfiye"), "fiili tasfiye");
        assert_eq!(normalize("aﬀedilen"), "affedilen");
        // Uçtan uca: alıntı düz harflerle yazılmış, kaynak ligatürlü.
        assert_eq!(
            verify_quote(
                "Sözleşme taraﬂar arasında kurulmuştur",
                "taraflar arasında kurulmuştur",
                None,
                None
            ),
            QuoteMatch::Normalized
        );
    }

    #[test]
    fn context_is_unicode_safe() {
        let (before, after) = context_around("abcdef", 2, 3, 1);
        assert_eq!(before, "b");
        assert_eq!(after, "d");
    }

    /// F12-T14ah: kaynak aralığı için işaret ailesi Türkçe tablodan geniştir,
    /// ama **Mc** (boşluklu) işaret ve biçim karakterleri küme sayılmaz.
    #[test]
    fn combining_mark_family_is_closed_and_excludes_spacing_marks() {
        for ch in [
            '\u{301}', '\u{327}', '\u{306}', '\u{308}', '\u{307}', '\u{302}', '\u{64E}', '\u{5B4}',
            '\u{20D7}', '\u{FE20}', '\u{1DC0}', '\u{1AB0}', '\u{94D}',
        ] {
            assert!(is_combining_mark(ch), "{ch:?} birleşen işaret olmalı");
        }
        for ch in [
            'a', 'ş', ' ', ',', '\u{200B}', '\u{00AD}', '\u{93E}', '\u{903}', '\u{6DD}', '\u{5BE}',
        ] {
            assert!(!is_combining_mark(ch), "{ch:?} küme işareti olmamalı");
        }
    }

    /// F12-T14aq: birleştirme tablosu Latin-1 Supplement + Latin Extended-A
    /// kanonik çiftlerini kapsar (T14ar: Ext-B ve Additional da eklendi —
    /// aile sınırı `precomposed_table_covers_latin_extended_blocks_and_composes_chains`
    /// testinde). Türkçe ek çiftler (kanonik değil) korunur.
    #[test]
    fn precomposed_table_covers_european_latin_and_stays_closed() {
        // Latin-1 Supplement.
        assert_eq!(compose_precomposed('e', '\u{301}'), Some('é'));
        assert_eq!(compose_precomposed('E', '\u{301}'), Some('É'));
        assert_eq!(compose_precomposed('e', '\u{300}'), Some('è'));
        assert_eq!(compose_precomposed('e', '\u{302}'), Some('ê'));
        assert_eq!(compose_precomposed('e', '\u{308}'), Some('ë'));
        assert_eq!(compose_precomposed('n', '\u{303}'), Some('ñ'));
        assert_eq!(compose_precomposed('o', '\u{308}'), Some('ö'));
        assert_eq!(compose_precomposed('u', '\u{308}'), Some('ü'));
        assert_eq!(compose_precomposed('y', '\u{308}'), Some('ÿ'));
        assert_eq!(compose_precomposed('a', '\u{30a}'), Some('å'));
        assert_eq!(compose_precomposed('c', '\u{327}'), Some('ç'));
        // Latin Extended-A.
        assert_eq!(compose_precomposed('s', '\u{301}'), Some('ś'));
        assert_eq!(compose_precomposed('z', '\u{30c}'), Some('ž'));
        assert_eq!(compose_precomposed('a', '\u{304}'), Some('ā'));
        assert_eq!(compose_precomposed('o', '\u{30b}'), Some('ő'));
        assert_eq!(compose_precomposed('e', '\u{328}'), Some('ę'));
        assert_eq!(compose_precomposed('i', '\u{306}'), Some('ĭ'));
        // Türkçe kanonik ve ek çiftler (T14af kuralı korunur).
        assert_eq!(compose_precomposed('s', '\u{327}'), Some('ş'));
        assert_eq!(compose_precomposed('g', '\u{306}'), Some('ğ'));
        assert_eq!(compose_precomposed('I', '\u{307}'), Some('İ'));
        assert_eq!(compose_precomposed('i', '\u{307}'), Some('i'));
        assert_eq!(compose_precomposed('ı', '\u{307}'), Some('i'));
        // Kapalı aile: karşılığı olmayan işaret/harf birleşmez.
        assert_eq!(
            compose_precomposed('q', '\u{301}'),
            None,
            "tabloda olmayan taban"
        );
        assert_eq!(
            compose_precomposed('α', '\u{301}'),
            None,
            "Latin dışı dışarıda"
        );
        assert_eq!(
            compose_precomposed('a', '\u{1dc0}'),
            None,
            "aile dışı işaret birleşmez"
        );
        // Kapı ile tablo uyumlu: her tablo işareti `is_composable_mark`ten geçer.
        for mark in [
            '\u{300}', '\u{301}', '\u{302}', '\u{303}', '\u{304}', '\u{306}', '\u{307}', '\u{308}',
            '\u{30a}', '\u{30b}', '\u{30c}', '\u{327}', '\u{328}',
        ] {
            assert!(is_composable_mark(mark), "{mark:?} kapıdan geçmeli");
        }
        assert!(!is_composable_mark('\u{1dc0}'));
        assert!(!is_composable_mark('\u{20d0}'));
        // `normalize` aynı tabloyu okur: ayrışmış é birleşik é'ye iner.
        assert_eq!(normalize("cafe\u{301}"), "café");
        assert_eq!(normalize("s\u{327}eker"), "seker");
    }

    /// **F12-T14ar — kompozisyon ailesi Latin Extended-B + Latin Extended
    /// Additional.** Türkçe hukuk metinlerinde yabancı taraf adları geçer
    /// (`Ștefan`, `Nguyễn`); kaynak PDF/Word bu harfleri ayrışmış (NFD)
    /// yazabilir (LaTeX/InDesign, macOS pano). Tablo Unicode kanonik
    /// çiftlerinden üretilir; **zincir** (taban + iki işaret:
    /// `e`+`U+0302`+`U+0301` → `ế`) de tek harfe iner. Aile kapalıdır:
    /// Ext-C/D/E ve Latin dışı yazı sistemleri birleşmez.
    #[test]
    fn precomposed_table_covers_latin_extended_blocks_and_composes_chains() {
        // Latin Extended-B: Romanian comma below.
        assert_eq!(compose_precomposed('s', '\u{326}'), Some('ș'));
        assert_eq!(compose_precomposed('S', '\u{326}'), Some('Ș'));
        assert_eq!(compose_precomposed('t', '\u{326}'), Some('ț'));
        // Latin Extended Additional: hook above / horn / dot below.
        assert_eq!(compose_precomposed('a', '\u{309}'), Some('ả'));
        assert_eq!(compose_precomposed('o', '\u{31b}'), Some('ơ'));
        assert_eq!(compose_precomposed('u', '\u{31b}'), Some('ư'));
        assert_eq!(compose_precomposed('e', '\u{323}'), Some('ẹ'));
        // Zincir: ikinci işaret birleşik harfin üstüne biner.
        assert_eq!(normalize("Nguye\u{302}\u{303}n"), "nguyễn");
        assert_eq!(normalize("e\u{302}\u{301}"), "ế");
        assert_eq!(normalize("e\u{323}\u{302}"), "ệ");
        // Kanonik olmayan işaret sırası tam NFC değildir (dürüst sınır):
        // `e`+akut+şapka `é`+şapka olarak kalır — NFD çıktısı zaten
        // kanonik sıralıdır.
        assert_eq!(normalize("e\u{301}\u{302}"), "é\u{302}");
        // Aile kapalı: tabloda olmayan taban ve Latin dışı birleşmez.
        assert_eq!(compose_precomposed('q', '\u{301}'), None);
        assert_eq!(compose_precomposed('α', '\u{301}'), None);
        assert_eq!(compose_precomposed('и', '\u{306}'), None);
        // Kapı tabloyla uyumlu: yeni işaretler kapıdan geçer, dışı geçmez.
        for mark in [
            '\u{309}', '\u{30f}', '\u{311}', '\u{31b}', '\u{323}', '\u{324}', '\u{325}', '\u{326}',
            '\u{32d}', '\u{32e}', '\u{330}', '\u{331}',
        ] {
            assert!(is_composable_mark(mark), "{mark:?} kapıdan geçmeli");
        }
        assert!(!is_composable_mark('\u{1dc0}'));
        // Aksan harf kimliğidir: virgül altı `ș` sedil `ş` değildir.
        assert_ne!(
            compose_precomposed('s', '\u{326}'),
            compose_precomposed('s', '\u{327}')
        );
    }

    /// **F12-T14as — kanonik işaret sırası (ccc).** T14ar zinciri işaretleri
    /// yalnız **yazıldıkları sırayla** deniyordu; kaynak ters sırada yazarsa
    /// (`o`+alt nokta+boynuz) taban ilk işaretle birleşip yanlış harfte
    /// kalıyordu (`ọ`+boynuz) — görünmez bir kod noktası farkı. Kural: ardışık
    /// işaret koşusu **kanonik sıralama sınıfına** (ccc) göre dizilir (küçük
    /// önce, **eşit ccc'de giriş sırası korunur**) ve UAX #15 bloklama
    /// kuralıyla birleştirilir; eşit ccc sırası anlamlıdır (akut+şapka ≠
    /// şapka+akut). Aile kapalıdır: aile dışı işaret ne sıralanır ne birleşir.
    #[test]
    fn canonical_mark_order_composes_non_canonical_sequences() {
        // Vietnamese `phở`: kanca (U+0309, ccc 230) önce, boynuz (U+031B,
        // ccc 216) sonra yazılmış — kanonik sıra boynuzu öne alır → `ở`.
        assert_eq!(normalize("pho\u{309}\u{31b}"), "phở");
        // `ợ`: alt nokta (ccc 220) boynuzdan (216) sonra gelmeli.
        assert_eq!(normalize("o\u{323}\u{31b}"), "ợ");
        // `ự` aynı sınıf: `u`+alt nokta+boynuz.
        assert_eq!(normalize("u\u{323}\u{31b}"), "ự");
        // Sedil (ccc 202) üst akuttan (230) önce: sedil `s`+sedil'e, sonra
        // `s`ye katlanır; akut artık işareti kalır (tam NFC sırası).
        assert_eq!(normalize("s\u{301}\u{327}"), "s\u{301}");
        // Eşit ccc sırası **korunur** — anlamlıdır, sıralama onu değiştirmez.
        assert_eq!(normalize("e\u{301}\u{302}"), "é\u{302}");
        assert_eq!(normalize("e\u{302}\u{301}"), "ế");
        assert_ne!(normalize("e\u{301}\u{302}"), normalize("e\u{302}\u{301}"));
        // Aile kapalı: aile dışı işaret (U+0305, ccc 230) sıralamaya girmez,
        // sonraki boynuzu da kendine bağlayıp yutmaz.
        assert_eq!(normalize("o\u{305}\u{31b}"), "o\u{305}\u{31b}");
        // UAX #15 bloklama: eşit ccc'li artık işaret sonrakini bloklar
        // (`n`+diaeresis+tilde birleşmez — tam NFC), ama daha **küçük** ccc'li
        // artık bloklamaz (`z`+sedil+akut → `ź`+sedil).
        assert_eq!(normalize("n\u{308}\u{303}"), "n\u{308}\u{303}");
        assert_eq!(normalize("z\u{327}\u{301}"), "ź\u{327}");
        // Aksan harf kimliği korunur: `ở` ile `ợ` farklı harftir.
        assert_ne!(normalize("o\u{309}\u{31b}"), normalize("o\u{323}\u{31b}"));
    }

    /// ccc tablosu **kapalı aile**dir ve Unicode 15.1 değerleriyle birebirdir:
    /// sedil/ogonek 202, boynuz 216, alt işaretler 220, üst işaretler 230.
    #[test]
    fn combining_class_table_matches_unicode_for_the_closed_family() {
        for (mark, class) in [
            ('\u{327}', 202u8),
            ('\u{328}', 202),
            ('\u{31b}', 216),
            ('\u{323}', 220),
            ('\u{324}', 220),
            ('\u{325}', 220),
            ('\u{326}', 220),
            ('\u{32d}', 220),
            ('\u{32e}', 220),
            ('\u{330}', 220),
            ('\u{331}', 220),
            ('\u{300}', 230),
            ('\u{301}', 230),
            ('\u{302}', 230),
            ('\u{303}', 230),
            ('\u{304}', 230),
            ('\u{306}', 230),
            ('\u{307}', 230),
            ('\u{308}', 230),
            ('\u{309}', 230),
            ('\u{30a}', 230),
            ('\u{30b}', 230),
            ('\u{30c}', 230),
            ('\u{30f}', 230),
            ('\u{311}', 230),
        ] {
            assert_eq!(combining_class(mark), class, "{mark:?} ccc");
        }
        // Aile dışı: sınıf yok (0) — sıralamaya girmez.
        assert_eq!(combining_class('a'), 0);
        assert_eq!(combining_class('\u{305}'), 0);
        assert_eq!(combining_class('\u{1dc0}'), 0);
    }
}

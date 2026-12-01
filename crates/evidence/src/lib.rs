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
/// tek başına harf olmayan işaretler (F12-T14af; F12-T14aq genişletti).
///
/// Ayrışmış (NFD) yazımda harf iki kod noktasıdır: `ş` = `s` + `U+0327`
/// (sedil), `ğ` = `g` + `U+0306` (breve), `ö`/`ü` = taban + `U+0308` (iki
/// nokta), `İ` = `I` + `U+0307` (üst nokta), `â`/`î`/`û` = taban + `U+0302`
/// (şapka), `é` = `e` + `U+0301` (akut), `ñ` = `n` + `U+0303` (tilde).
/// Kullanıcı tek harf görür; Unicode'da iki kod noktası vardır.
///
/// Aile **kapalıdır**: yalnız `compose_precomposed` tablosunda karşılığı olan
/// işaretler (`U+0300`, `U+0301`, `U+0302`, `U+0303`, `U+0304`, `U+0306`,
/// `U+0307`, `U+0308`, `U+030A`, `U+030B`, `U+030C`, `U+0327`, `U+0328`).
/// Başka işaret (hook above, dot below, Greek tonos…) birleştirilmez —
/// ayrı ürün kararı; tablo kapalı olduğu için burada da açılmaz.
#[must_use]
pub fn is_composable_mark(ch: char) -> bool {
    matches!(
        ch,
        '\u{0300}'
            | '\u{0301}'
            | '\u{0302}'
            | '\u{0303}'
            | '\u{0304}'
            | '\u{0306}'
            | '\u{0307}'
            | '\u{0308}'
            | '\u{030A}'
            | '\u{030B}'
            | '\u{030C}'
            | '\u{0327}'
            | '\u{0328}'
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
/// **Latin-1 Supplement + Latin Extended-A** (F12-T14aq). T14af tablosu
/// yalnız Türkçe harfleri biliyordu; artık aynı tablo Avrupa Latin harflerini
/// de kapsar (`e` + `U+0301` → `é`, `n` + `U+0303` → `ñ`, `s` + `U+0301` → `ś`…).
///
/// Tablo **kapalıdır**: Latin Extended-B (Romanian `ș`/`ț`), Latin Extended
/// Additional (Vietnamese) ve Latin dışı yazı sistemleri birleştirilmez —
/// ayrı ürün kararı. İki Türkçe **ek** çift kanonik değildir (`i`/`ı` +
/// `U+0307` → `i`) ve burada bilinçli durur (T14af kuralı).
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
        ('O', '\u{300}') => '\u{d2}',
        ('U', '\u{300}') => '\u{d9}',
        ('a', '\u{300}') => '\u{e0}',
        ('e', '\u{300}') => '\u{e8}',
        ('i', '\u{300}') => '\u{ec}',
        ('o', '\u{300}') => '\u{f2}',
        ('u', '\u{300}') => '\u{f9}',
        //
        // acute (akut) (U+0301)
        ('A', '\u{301}') => '\u{c1}',
        ('C', '\u{301}') => '\u{106}',
        ('E', '\u{301}') => '\u{c9}',
        ('I', '\u{301}') => '\u{cd}',
        ('L', '\u{301}') => '\u{139}',
        ('N', '\u{301}') => '\u{143}',
        ('O', '\u{301}') => '\u{d3}',
        ('R', '\u{301}') => '\u{154}',
        ('S', '\u{301}') => '\u{15a}',
        ('U', '\u{301}') => '\u{da}',
        ('Y', '\u{301}') => '\u{dd}',
        ('Z', '\u{301}') => '\u{179}',
        ('a', '\u{301}') => '\u{e1}',
        ('c', '\u{301}') => '\u{107}',
        ('e', '\u{301}') => '\u{e9}',
        ('i', '\u{301}') => '\u{ed}',
        ('l', '\u{301}') => '\u{13a}',
        ('n', '\u{301}') => '\u{144}',
        ('o', '\u{301}') => '\u{f3}',
        ('r', '\u{301}') => '\u{155}',
        ('s', '\u{301}') => '\u{15b}',
        ('u', '\u{301}') => '\u{fa}',
        ('y', '\u{301}') => '\u{fd}',
        ('z', '\u{301}') => '\u{17a}',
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
        //
        // tilde (U+0303)
        ('A', '\u{303}') => '\u{c3}',
        ('I', '\u{303}') => '\u{128}',
        ('N', '\u{303}') => '\u{d1}',
        ('O', '\u{303}') => '\u{d5}',
        ('U', '\u{303}') => '\u{168}',
        ('a', '\u{303}') => '\u{e3}',
        ('i', '\u{303}') => '\u{129}',
        ('n', '\u{303}') => '\u{f1}',
        ('o', '\u{303}') => '\u{f5}',
        ('u', '\u{303}') => '\u{169}',
        //
        // macron (uzun) (U+0304)
        ('A', '\u{304}') => '\u{100}',
        ('E', '\u{304}') => '\u{112}',
        ('I', '\u{304}') => '\u{12a}',
        ('O', '\u{304}') => '\u{14c}',
        ('U', '\u{304}') => '\u{16a}',
        ('a', '\u{304}') => '\u{101}',
        ('e', '\u{304}') => '\u{113}',
        ('i', '\u{304}') => '\u{12b}',
        ('o', '\u{304}') => '\u{14d}',
        ('u', '\u{304}') => '\u{16b}',
        //
        // breve (U+0306)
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
        //
        // dot above (üst nokta) (U+0307)
        ('C', '\u{307}') => '\u{10a}',
        ('E', '\u{307}') => '\u{116}',
        ('G', '\u{307}') => '\u{120}',
        ('I', '\u{307}') => '\u{130}',
        ('Z', '\u{307}') => '\u{17b}',
        ('c', '\u{307}') => '\u{10b}',
        ('e', '\u{307}') => '\u{117}',
        ('g', '\u{307}') => '\u{121}',
        ('z', '\u{307}') => '\u{17c}',
        //
        // diaeresis (iki nokta) (U+0308)
        ('A', '\u{308}') => '\u{c4}',
        ('E', '\u{308}') => '\u{cb}',
        ('I', '\u{308}') => '\u{cf}',
        ('O', '\u{308}') => '\u{d6}',
        ('U', '\u{308}') => '\u{dc}',
        ('Y', '\u{308}') => '\u{178}',
        ('a', '\u{308}') => '\u{e4}',
        ('e', '\u{308}') => '\u{eb}',
        ('i', '\u{308}') => '\u{ef}',
        ('o', '\u{308}') => '\u{f6}',
        ('u', '\u{308}') => '\u{fc}',
        ('y', '\u{308}') => '\u{ff}',
        //
        // ring above (halka) (U+030A)
        ('A', '\u{30a}') => '\u{c5}',
        ('U', '\u{30a}') => '\u{16e}',
        ('a', '\u{30a}') => '\u{e5}',
        ('u', '\u{30a}') => '\u{16f}',
        //
        // double acute (çift akut) (U+030B)
        ('O', '\u{30b}') => '\u{150}',
        ('U', '\u{30b}') => '\u{170}',
        ('o', '\u{30b}') => '\u{151}',
        ('u', '\u{30b}') => '\u{171}',
        //
        // caron (kuşak) (U+030C)
        ('C', '\u{30c}') => '\u{10c}',
        ('D', '\u{30c}') => '\u{10e}',
        ('E', '\u{30c}') => '\u{11a}',
        ('L', '\u{30c}') => '\u{13d}',
        ('N', '\u{30c}') => '\u{147}',
        ('R', '\u{30c}') => '\u{158}',
        ('S', '\u{30c}') => '\u{160}',
        ('T', '\u{30c}') => '\u{164}',
        ('Z', '\u{30c}') => '\u{17d}',
        ('c', '\u{30c}') => '\u{10d}',
        ('d', '\u{30c}') => '\u{10f}',
        ('e', '\u{30c}') => '\u{11b}',
        ('l', '\u{30c}') => '\u{13e}',
        ('n', '\u{30c}') => '\u{148}',
        ('r', '\u{30c}') => '\u{159}',
        ('s', '\u{30c}') => '\u{161}',
        ('t', '\u{30c}') => '\u{165}',
        ('z', '\u{30c}') => '\u{17e}',
        //
        // cedilla (sedil) (U+0327)
        ('C', '\u{327}') => '\u{c7}',
        ('G', '\u{327}') => '\u{122}',
        ('K', '\u{327}') => '\u{136}',
        ('L', '\u{327}') => '\u{13b}',
        ('N', '\u{327}') => '\u{145}',
        ('R', '\u{327}') => '\u{156}',
        ('S', '\u{327}') => '\u{15e}',
        ('T', '\u{327}') => '\u{162}',
        ('c', '\u{327}') => '\u{e7}',
        ('g', '\u{327}') => '\u{123}',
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
        ('U', '\u{328}') => '\u{172}',
        ('a', '\u{328}') => '\u{105}',
        ('e', '\u{328}') => '\u{119}',
        ('i', '\u{328}') => '\u{12f}',
        ('u', '\u{328}') => '\u{173}',
        // Türkçe ek çiftler (kanonik değil, bilinçli — T14af):
        ('i', '\u{307}') => 'i',
        ('\u{131}', '\u{307}') => 'i',
        _ => return None,
    })
}

/// Metni karşılaştırma için sadeleştirir: Türkçe harfleri ASCII'ye indirger,
/// şapkalı harfleri sadeleştirir, boşlukları tekler ve **ligatürleri açar**.
/// Kaynak alıntı gösterimi ham metinden yapılır; bu fonksiyon yalnız
/// eşleştirme içindir.
///
/// **F12-T14af/F12-T14aq:** ayrışmış (NFD) harf önce birleşik (NFC)
/// karşılığına çevrilir (`s` + `U+0327` → `ş`, `e` + `U+0301` → `é`); aksi
/// hâlde birleşen işaret sadeleştirmeden geçmeden kalır ve `ş`/`é` yazan
/// sorguyla eşleşmez.
#[must_use]
pub fn normalize(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut last_space = false;
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        // Ayrışmış harf: taban + birleşen işaret tek harftir.
        let ch = match chars.peek() {
            Some(&next) => match compose_precomposed(ch, next) {
                Some(joined) => {
                    chars.next();
                    joined
                }
                None => ch,
            },
            None => ch,
        };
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
    /// kanonik çiftlerini kapsar; aile **kapalıdır** — Ext-B (Romanian
    /// `ș` = `s`+`U+0326`), dot below (`ạ`), hook above ve Latin dışı yazı
    /// sistemleri birleşmez. Türkçe ek çiftler (kanonik değil) korunur.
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
            compose_precomposed('s', '\u{326}'),
            None,
            "ș Ext-B dışarıda"
        );
        assert_eq!(
            compose_precomposed('a', '\u{323}'),
            None,
            "ạ dot below dışarıda"
        );
        assert_eq!(
            compose_precomposed('e', '\u{309}'),
            None,
            "hook above dışarıda"
        );
        assert_eq!(
            compose_precomposed('α', '\u{301}'),
            None,
            "Latin dışı dışarıda"
        );
        assert_eq!(
            compose_precomposed('q', '\u{301}'),
            None,
            "tabloda olmayan taban"
        );
        // Kapı ile tablo uyumlu: her tablo işareti `is_composable_mark`ten geçer.
        for mark in [
            '\u{300}', '\u{301}', '\u{302}', '\u{303}', '\u{304}', '\u{306}', '\u{307}', '\u{308}',
            '\u{30a}', '\u{30b}', '\u{30c}', '\u{327}', '\u{328}',
        ] {
            assert!(is_composable_mark(mark), "{mark:?} kapıdan geçmeli");
        }
        assert!(!is_composable_mark('\u{309}'));
        assert!(!is_composable_mark('\u{323}'));
        // `normalize` aynı tabloyu okur: ayrışmış é birleşik é'ye iner.
        assert_eq!(normalize("cafe\u{301}"), "café");
        assert_eq!(normalize("s\u{327}eker"), "seker");
    }
}

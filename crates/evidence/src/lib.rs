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
/// tek başına harf olmayan işaretler (F12-T14af).
///
/// Ayrışmış (NFD) yazımda Türkçe harf iki kod noktasıdır: `ş` = `s` + `U+0327`
/// (sedil), `ğ` = `g` + `U+0306` (breve), `ö`/`ü` = taban + `U+0308` (iki nokta),
/// `İ` = `I` + `U+0307` (üst nokta), `â`/`î`/`û` = taban + `U+0302` (şapka).
/// Kullanıcı tek harf görür; Unicode'da iki kod noktası vardır.
#[must_use]
pub fn is_composable_mark(ch: char) -> bool {
    matches!(
        ch,
        '\u{0327}' | '\u{0306}' | '\u{0308}' | '\u{0307}' | '\u{0302}'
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

/// **(taban, birleşen işaret) → birleşik (NFC) Türkçe harf** (F12-T14af).
///
/// Yalnız yukarıdaki beş işaret ve Türkçe harf tabanları eşlenir; tablo
/// **kapalıdır** — başka bir işaret/harf birleştirilmez (`s` + `U+0301` gibi
/// aksanlar Türkçe harf değildir). Tek uygulama burada durur: arama
/// doğrulayıcısı, alıntı katmanları ve `normalize` aynı tabloyu okur.
#[must_use]
pub fn compose_turkish(base: char, mark: char) -> Option<char> {
    Some(match (base, mark) {
        ('c', '\u{327}') => 'ç',
        ('C', '\u{327}') => 'Ç',
        ('s', '\u{327}') => 'ş',
        ('S', '\u{327}') => 'Ş',
        ('g', '\u{0306}') => 'ğ',
        ('G', '\u{0306}') => 'Ğ',
        ('o', '\u{0308}') => 'ö',
        ('O', '\u{0308}') => 'Ö',
        ('u', '\u{0308}') => 'ü',
        ('U', '\u{0308}') => 'Ü',
        ('a', '\u{0302}') => 'â',
        ('A', '\u{0302}') => 'Â',
        ('i', '\u{0302}') => 'î',
        ('I', '\u{0302}') => 'Î',
        ('u', '\u{0302}') => 'û',
        ('U', '\u{0302}') => 'Û',
        // Türkçe `İ` ayrışmış yazımda `I` + üst noktadır; `i` + üst nokta ve
        // `ı` + üst nokta görsel olarak `i`'dir.
        ('I', '\u{0307}') => 'İ',
        ('i', '\u{0307}') => 'i',
        ('ı', '\u{0307}') => 'i',
        _ => return None,
    })
}

/// Metni karşılaştırma için sadeleştirir: Türkçe harfleri ASCII'ye indirger,
/// şapkalı harfleri sadeleştirir, boşlukları tekler ve **ligatürleri açar**.
/// Kaynak alıntı gösterimi ham metinden yapılır; bu fonksiyon yalnız
/// eşleştirme içindir.
///
/// **F12-T14af:** ayrışmış (NFD) Türkçe harf önce birleşik (NFC) karşılığına
/// çevrilir (`s` + `U+0327` → `ş`); aksi hâlde birleşen işaret sadeleştirmeden
/// geçmeden kalır ve `ş` yazan sorguyla eşleşmez.
#[must_use]
pub fn normalize(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut last_space = false;
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        // Ayrışmış Türkçe harf: taban + birleşen işaret tek harftir.
        let ch = match chars.peek() {
            Some(&next) => match compose_turkish(ch, next) {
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
}

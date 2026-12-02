//! Emsal kütüphanesi ve atıf kontrolü.
//!
//! Kural: “bulunamadı” ile “uydurulmuş” birbirine dönüştürülmez. Bir kararın
//! künyesi eksikse `incomplete` işaretlenir; kullanıcı notu hukuki uygunluk
//! değerlendirmesidir, sistem hükmü değildir.

use rusqlite::{OptionalExtension, Row};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use dim_evidence::ligature_expansion;

use crate::parsing::{
    docket_match, exact_tokens, fold_tokens, DocketNumber, MatchScratch, SearchMatcher, SearchQuery,
};
use crate::{now_iso, Database, SearchMode, StorageError};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrecedentRow {
    pub id: String,
    pub court: String,
    pub chamber: Option<String>,
    pub docket_no: Option<String>,
    pub decision_no: Option<String>,
    pub application_no: Option<String>,
    pub decision_date: Option<String>,
    pub title: Option<String>,
    pub source_url: Option<String>,
    pub user_tags: Vec<String>,
    pub legal_issue: Option<String>,
    pub completeness: String,
    pub created_at: String,
    /// F12-T11 — kullanım dayanağı (`official_public|licence|permission|internal_only|unknown`).
    pub usage_basis: String,
    /// F12-T11 — yeniden dağıtım izni (`allowed|not_allowed|unknown`).
    pub redistribution: String,
    /// Koşul kaydının alındığı zaman; yoksa `None` (kayıt yok).
    pub terms_recorded_at: Option<String>,
    /// Okurun göreceği **yeniden denetlenmiş** izin: kanıtsız `allowed` burada
    /// `unknown` görünür (v57 kuralı okuma anında uygulanır). Liste rozeti bunu
    /// basar; ham `redistribution` yalnız kaydı gösteren panelde kullanılır.
    pub redistribution_effective: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewPrecedent {
    pub court: String,
    #[serde(default)]
    pub chamber: Option<String>,
    #[serde(default)]
    pub docket_no: Option<String>,
    #[serde(default)]
    pub decision_no: Option<String>,
    #[serde(default)]
    pub application_no: Option<String>,
    #[serde(default)]
    pub decision_date: Option<String>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub source_url: Option<String>,
    #[serde(default)]
    pub user_tags: Vec<String>,
    #[serde(default)]
    pub legal_issue: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrecedentNoteRow {
    pub id: String,
    pub precedent_id: String,
    pub case_id_optional: Option<String>,
    pub useful_passage_anchor: Option<String>,
    pub similarity_note: String,
    pub distinguishing_note: String,
    pub user_conclusion: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewPrecedentNote {
    #[serde(default)]
    pub case_id_optional: Option<String>,
    #[serde(default)]
    pub useful_passage_anchor: Option<String>,
    #[serde(default)]
    pub similarity_note: String,
    #[serde(default)]
    pub distinguishing_note: String,
    #[serde(default)]
    pub user_conclusion: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CitationCheckRow {
    pub id: String,
    /// Satırın yazıldığı **dosya**. v37'den önce yazılmış satırlarda göç
    /// sırasında başvurduğu sürümün dosyasından türetilir (başka bilgi yoktu).
    pub case_id: String,
    pub input_document_version_id: String,
    pub extracted_citation: String,
    pub candidate_precedent_id: Option<String>,
    pub identity_match: String,
    pub quote_match: String,
    /// Doğrulanan **pasajın kendisi** (v59). NULL = yalnız künye kontrolü
    /// (veya v59 öncesi satır); eski satırlarda `citation_context` künye
    /// metnine düşer.
    pub quote_text: Option<String>,
    pub meaning_review: String,
    pub meaning_note: String,
    pub meaning_reviewed_at: Option<String>,
    pub reason_codes: Vec<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CitationContext {
    pub found: bool,
    pub before: String,
    pub quote: String,
    pub after: String,
    /// Alıntının tam metindeki karakter konumu (bulunamadıysa `None`).
    pub char_position: Option<i64>,
    pub state: String,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrecedentBibliography {
    pub precedent_id: String,
    /// Kopyalanabilir bibliyografik künye metni.
    pub text: String,
    /// Bulunmayan künye alanları (etiket). Eksik alan **tahmin edilmez**.
    pub missing: Vec<String>,
    pub warnings: Vec<String>,
    pub source_url: Option<String>,
    /// `dd.mm.yyyy` biçiminde erişim/edinim tarihi.
    pub accessed_at: String,
    /// `version` = en yeni tam metin sürümünün edinim zamanı,
    /// `record` = künye kaydının oluşturulma zamanı.
    pub access_basis: String,
    pub has_full_text: bool,
}

/// Emsal kütüphanesi araması (F12-T10). Kapsam **açıkça** kütüphanedir; aktif
/// dosyanın belge araması bu sorguya girmez ve sonuçlar oraya karışmaz.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrecedentSearchQuery {
    /// Aranan metin; dosya aramasıyla **aynı** kip/tırnak kuralına tabidir.
    pub text: String,
    #[serde(default)]
    pub mode: SearchMode,
    #[serde(default)]
    pub limit: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrecedentSearchHit {
    pub precedent_id: String,
    pub court: String,
    pub chamber: Option<String>,
    pub docket_no: Option<String>,
    pub decision_no: Option<String>,
    pub decision_date: Option<String>,
    pub title: Option<String>,
    /// Eşleşmenin bulunduğu tam metin sürümü; metin gövdesi dönmez.
    pub version_id: String,
    pub acquired_at: String,
    pub source_kind: String,
    /// Eşleşme çevresinden pencere (en çok 240 karakter, “…” ile kırpılır).
    pub snippet: String,
    /// Pencerenin tam metindeki başlangıç karakteri.
    pub snippet_start: i64,
    /// Eşleşmenin tam metindeki karakter konumu; yalnız birebir/boşluk/katlama
    /// ile bulunabildiyse dolar. Bulunamazsa `None` — konum uydurulmaz.
    pub match_start: Option<i64>,
    pub match_length: Option<i64>,
    /// `full_text` = eşleşme kararın tam metninde, `metadata` = yalnız künye
    /// numaralarında (esas/karar/başvuru no).
    pub match_source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrecedentSearchPage {
    /// Her zaman `"precedent_library"`; arayüz kapsamı bununla yazar.
    pub scope: String,
    /// Çözümlenmiş kip (`auto` dönmez).
    pub mode: String,
    pub query: String,
    /// Tırnaklar atılmış, kipe göre çözümlenmiş metin.
    pub resolved_query: String,
    pub hits: Vec<PrecedentSearchHit>,
    /// Taranan tam metin sayısı.
    pub scanned: i64,
    /// Eşleşen emsal sayısı (gösterilenden fazla olabilir).
    pub matched: i64,
    /// Tam metni olmadığı için **aranamayan** emsal sayısı.
    pub without_text: i64,
    pub limit: u32,
    pub truncated: bool,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewCitationCheck {
    /// Kontrolün yazıldığı **dosya**. Çekirdek, sürüm **başka dosyada var ise**
    /// yazmayı reddeder (v37, `E_NOT_FOUND`) — satır yazılmaz. Var olmayan
    /// sürüm kimliği denetim izinde kalabilir (0033/0034 gevşekliği).
    pub case_id: String,
    pub input_document_version_id: String,
    pub extracted_citation: String,
    #[serde(default)]
    pub candidate_precedent_id: Option<String>,
    #[serde(default = "match_unknown")]
    pub identity_match: String,
    /// Doğrulanacak **alıntı pasajı** (v59). Yoksa alıntı hükmü ölçülmez
    /// (`not_checked` + `no_quote`). Alan **çağırandan hüküm almaz**:
    /// `quote_match` çekirdekte `verify_precedent_quote(quote_text)` ile
    /// türetilir; arayüzdeki serbest açılır liste bu yüzden kaldırıldı.
    #[serde(default)]
    pub quote_text: Option<String>,
    pub reason_codes: Vec<String>,
}

fn match_unknown() -> String {
    "unknown".to_string()
}

/// Kararın **tam metin** sürümü (F12-T05). Metnin kendisi UI'ya gönderilmez;
/// yalnız hash ve karakter sayısı taşınır.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrecedentVersionRow {
    pub id: String,
    pub precedent_id: String,
    pub document_version_id: Option<String>,
    pub acquired_at: String,
    pub source_kind: String,
    pub body_hash: String,
    /// `text_verified` = tam metin elimizde ve hash'i kayıtlı. Künye
    /// doğruluğu ayrı boyuttur; bu durum künyenin doğru olduğunu söylemez.
    pub verification_state: String,
    pub char_count: i64,
    /// Tam metin elde mi. `false` ise alıntı doğrulaması yapılamaz.
    pub has_text: bool,
    /// Aynı künyeyle **farklı** metin geldi (F12-T06). Sessiz birleştirme
    /// yapılmadı; kullanıcı iki nüshayı karşılaştırmalı.
    pub identity_conflict: bool,
    /// Çakışmanın karşılaştırılacağı önceki sürüm.
    pub conflict_with_version_id: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewPrecedentText {
    /// `paste` (kullanıcı yapıştırdı), `document` (kasadaki belge sürümü) veya
    /// `file` (dosyadan okundu).
    pub source_kind: String,
    pub text: String,
    #[serde(default)]
    pub document_version_id: Option<String>,
}

/// Kasadaki bir belge sürümünden emsale tam metin aktarmanın sonucu (F12-T13).
///
/// `version` yazılan (ya da aynı metin zaten varsa **var olan**) sürümdür.
/// `page_texts` **çıkarılmış** metindir: PDF/DOCX dosyasının kendisi kopyalanmaz,
/// sayfa metinleri birleştirilir. Bu yüzden OCR/boş sayfa sayıları ayrıca döner.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrecedentDocumentText {
    pub version: PrecedentVersionRow,
    /// Metnin alındığı ayrıştırma koşusu.
    pub parse_run_id: String,
    pub engine: String,
    /// `succeeded` | `partial` — kısmi ayrıştırmada eksik sayfa olabilir.
    pub parse_status: String,
    pub pages: i64,
    /// `text_origin IN ('ocr','mixed')` olan sayfa sayısı.
    pub ocr_pages: i64,
    /// Metni boş olduğu için birleştirmeye girmeyen sayfa sayısı.
    pub empty_pages: i64,
    pub char_count: i64,
    /// `false` ise aynı SHA-256 zaten kayıtlıydı; yeni sürüm yazılmadı.
    pub written: bool,
    pub notes: Vec<String>,
}

/// Kasadaki belge sürümünden üretilecek tam metnin üst sınırı. Aşılırsa metin
/// **yazılmaz**; sessizce kırpılmaz.
pub const MAX_PRECEDENT_DOCUMENT_TEXT_BYTES: usize = 16 * 1024 * 1024;

/// Metin içi alıntı doğrulaması (F12-T05). `state`:
/// - `match`: alıntı metinde bulundu; `method` farkın türünü söyler.
/// - `mismatch`: tam metin elimizde ama alıntı bulunamadı.
/// - `not_checked`: metin yok ya da alıntı anlamlı doğrulama için çok kısa.
///
/// Hiçbir durum tek başına “uydurulmuş” hükmü değildir.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuoteVerification {
    pub precedent_id: String,
    pub version_id: Option<String>,
    pub state: String,
    /// `exact` | `whitespace` | `turkish_fold` | `dehyphenated`
    pub method: Option<String>,
    /// Alıntının **kaynak metindeki** karakter konumu (0 tabanlı).
    pub matched_start: Option<i64>,
    pub matched_length: Option<i64>,
    pub occurrences: i64,
    /// `no_full_text` | `quote_too_short` | `not_found`
    pub reason: Option<String>,
    /// Taranan tam metin sürümü sayısı (güncel + eski).
    pub versions_scanned: i64,
    /// Taranan **eski** sürüm sayısı. Güncel sürümde bulunan alıntı için `0`.
    pub historical_versions_scanned: i64,
    /// Alıntı yalnız eski bir sürümde bulundu: güncel tam metinde geçmiyor.
    pub found_in_old_version: bool,
    /// Daha eski sürümler `MAX_HISTORICAL_VERSIONS_PER_PRECEDENT` sınırı
    /// yüzünden **taranmadı**; `mismatch` bu durumda kesin değildir.
    pub historical_truncated: bool,
    pub quote: String,
    pub checked_at: String,
}

/// Alıntı doğrulaması için en kısa anlamlı alıntı. Daha kısa alıntı yanlış
/// kesinlik üretir: “reddine” gibi tek kelime hemen her kararda geçer.
pub(crate) const MIN_QUOTE_CHARS: usize = 8;
/// Bir atıf kontrolünde saklanabilecek **alıntı pasajının** üst sınırı (v59).
/// Şema da aynı sınırı uygular (0059).
pub(crate) const MAX_QUOTE_TEXT_CHARS: usize = 4000;

/// Emsal başına taranacak **eski** tam metin sürümü üst sınırı (F12-T05).
///
/// Güncel (en yeni metinli) sürüm her zaman taranır; sınırın ötesindeki daha
/// eski sürümler taranmaz ve sonuç `historical_truncated` ile işaretlenir —
/// sessiz kesme yok.
pub(crate) const MAX_HISTORICAL_VERSIONS_PER_PRECEDENT: usize = 5;

/// Doğrulamada taranan tek tam metin sürümü.
///
/// `intext_quotes` de aynı kapsamları kullanır: metin içi alıntı denetimi ile
/// tek alıntı doğrulaması **aynı sürüm seçimini** ve aynı katman sırasını
/// paylaşır (iki yol ayrışırsa aynı alıntı iki ekranda farklı hüküm alırdı).
pub(crate) struct TextScope {
    pub(crate) version_id: String,
    /// En yeni metinli sürüm: katman içinde bu sürüm eski sürümlerden önce gelir.
    pub(crate) is_current: bool,
    pub(crate) text: String,
}

/// Metin içi alıntı denetiminin tek alıntı için bulduğu eşleşme.
pub(crate) struct QuoteScopeHit {
    /// Kaynak metindeki konumlar (başlangıç, uzunluk), en çok istenen sayıda.
    pub(crate) positions: Vec<(i64, i64)>,
    /// Eşleşen sürümün **içindeki** toplam konum sayısı (konum kapağından
    /// bağımsız; `ambiguous` hükmü bu sayıya dayanır).
    pub(crate) occurrences: i64,
    pub(crate) method: &'static str,
    pub(crate) version_id: String,
    pub(crate) is_current: bool,
    /// Eşleşen sürümün `scopes` içindeki indeksi (kaynak metni okumak için).
    pub(crate) scope_index: usize,
    /// Eşleşmeye kadar bakılan **farklı** sürüm sayısı (güncel dâhil).
    pub(crate) versions_scanned: usize,
    /// Bunlardan **eski** sürüm sayısı.
    pub(crate) historical_versions_scanned: usize,
}

/// Eşleşme katmanı; sıra güçten zayıfa doğrudur (belge tarafıyla aynı).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum QuoteTier {
    Exact,
    Whitespace,
    /// Yalnız **görünmez biçim karakterleri** yok sayılır (yumuşak tire
    /// `U+00AD`, ZWSP `U+200B`, ZWNJ/ZWJ `U+200C`/`U+200D`, kelime
    /// birleştirici `U+2060`, BOM `U+FEFF`) + boşluklar teklenir; harfler
    /// korunur (F12-T14ad). PDF/DOCX metin katmanı ve panodan kopyalama bu
    /// karakterleri kelimenin **içine** sokar; görünmez oldukları için
    /// kullanıcı farkı göremez. Yazım değil **sunum** artefaktıdır — arama
    /// tarafındaki T14ac kararının alıntı karşılığı.
    Invisible,
    /// Yalnız **ayrışmış (NFD) Türkçe harf** birleştirilir (`s` + `U+0327` →
    /// `ş`, `g` + `U+0306` → `ğ`, `I` + `U+0307` → `İ`); harfler korunur
    /// (F12-T14af). LaTeX/Word kaynaklı PDF'ler ve bazı panolar Türkçe harfi
    /// iki kod noktasıyla yazar; kullanıcı tek harf görür. Harf sadeleştiren
    /// `turkish_fold`dan **güçlüdür**: yalnız yazım biçimi farkıdır.
    Decomposed,
    /// Yalnız font kaynaklı **bitişik yazı** (`ﬂ`→`fl`) açılır; harfler korunur.
    Ligature,
    /// **Kesme işareti** ailesi eşitlenir: `’` (U+2019) ve `ʼ` (U+02BC) ASCII
    /// `'` sayılır; boşluklar teklenir. Harfler korunur (F12-T14r). Türkçe
    /// hukuk metinlerinde kaynak `Anayasa’nın` yazarken dilekçe `Anayasa'nın`
    /// yazar; bu bir alıntı hatası değildir.
    Apostrophe,
    TurkishFold,
    Dehyphenated,
    /// `…`/`...` ile **kısaltılmış** alıntı: parçalar araya metin girmeden,
    /// kaynakta **aynı sırayla** aranır (F12-T14p). Beş taban
    /// normalizasyonunun her biri ayrı katmandır (`ElidedExact` …
    /// `ElidedDehyphenated`); raporlanan yöntem etiketi tek: `elided`.
    ElidedExact,
    ElidedWhitespace,
    ElidedLigature,
    ElidedTurkishFold,
    ElidedDehyphenated,
}

impl QuoteTier {
    const ORDER: [QuoteTier; 13] = [
        QuoteTier::Exact,
        QuoteTier::Whitespace,
        QuoteTier::Invisible,
        QuoteTier::Decomposed,
        QuoteTier::Ligature,
        QuoteTier::Apostrophe,
        QuoteTier::TurkishFold,
        QuoteTier::Dehyphenated,
        QuoteTier::ElidedExact,
        QuoteTier::ElidedWhitespace,
        QuoteTier::ElidedLigature,
        QuoteTier::ElidedTurkishFold,
        QuoteTier::ElidedDehyphenated,
    ];

    fn method(self) -> &'static str {
        match self {
            QuoteTier::Exact => "exact",
            QuoteTier::Whitespace => "whitespace",
            QuoteTier::Invisible => "invisible",
            QuoteTier::Decomposed => "decomposed",
            QuoteTier::Ligature => "ligature",
            QuoteTier::Apostrophe => "apostrophe",
            QuoteTier::TurkishFold => "turkish_fold",
            QuoteTier::Dehyphenated => "dehyphenated",
            QuoteTier::ElidedExact
            | QuoteTier::ElidedWhitespace
            | QuoteTier::ElidedLigature
            | QuoteTier::ElidedTurkishFold
            | QuoteTier::ElidedDehyphenated => "elided",
        }
    }

    /// `elided` katmanı hangi taban normalizasyonunu kullanır? `None` = bu
    /// katman tam alıntı katmanıdır.
    fn elided_base(self) -> Option<QuoteTier> {
        match self {
            QuoteTier::ElidedExact => Some(QuoteTier::Exact),
            QuoteTier::ElidedWhitespace => Some(QuoteTier::Whitespace),
            QuoteTier::ElidedLigature => Some(QuoteTier::Ligature),
            QuoteTier::ElidedTurkishFold => Some(QuoteTier::TurkishFold),
            QuoteTier::ElidedDehyphenated => Some(QuoteTier::Dehyphenated),
            _ => None,
        }
    }
}

/// Katmanın sadeleştirilmiş metni (konum eşlemesiyle).
fn tier_mapped(text: &str, tier: QuoteTier) -> MappedText {
    match tier {
        QuoteTier::Whitespace => collapse_ws_with_map(text),
        QuoteTier::Invisible => invisible_with_map(text),
        QuoteTier::Decomposed => decomposed_with_map(text),
        QuoteTier::Ligature => ligature_with_map(text),
        QuoteTier::Apostrophe => apostrophe_with_map(text),
        QuoteTier::TurkishFold => turkish_fold_with_map(text),
        // `exact` bu yolu kullanmaz; en zayıf katman tire birleştirmedir.
        // `elided` katmanları tabanlarına çözülerek çağrılır (aşağıdaki
        // `elided_base`); buraya doğrudan gelirse tire birleştirme uygulanır.
        QuoteTier::Exact
        | QuoteTier::Dehyphenated
        | QuoteTier::ElidedExact
        | QuoteTier::ElidedWhitespace
        | QuoteTier::ElidedLigature
        | QuoteTier::ElidedTurkishFold
        | QuoteTier::ElidedDehyphenated => dehyphenate_with_map(text),
    }
}

/// `…`, `...`, `[…]` veya `[...]` ile kısaltılmış **ya da** başı/sonu
/// kısaltma işaretiyle kırpılmış bir alıntıyı parçalara ayırır
/// (F12-T14p/T14q).
///
/// Kurallar:
/// - **İç** kısaltma (`A … B`) en az **iki** dolu parça ister; her parça en az
///   [`MIN_QUOTE_CHARS`] karakter olmalıdır. Kısa parça tek başına hemen her
///   kararda geçebileceği için kısaltılmış sayılmaz.
/// - **Kenar** kırpması (`… B` / `A …` / `… B …`) tek parça bırakabilir; o tek
///   parça da en az [`MIN_QUOTE_CHARS`] karakter olmalıdır. Gösterilen kısım
///   bitişik metindir ama tam alıntı katmanları yine önce denenir (kaynakta
///   gerçek `…` geçiyorsa eşleşme `exact` kalır).
/// - Boş parçalar (yan yana iki işaret) atılır; yalnız işaretlerden oluşan
///   alıntı kısaltılmış sayılmaz (`unclosed` değil, yalnız `not_found`).
pub(crate) fn elided_segments(quote: &str) -> Option<Vec<String>> {
    // En uzun işaret önce denenmezse `[...]` içindeki `...` erken kesilir;
    // `find` konumu işaretin başlangıcı olduğu için `[` her zaman kazanır,
    // yine de liste uzundan kısaya tutulur.
    const TOKENS: [&str; 4] = ["[...]", "[…]", "...", "…"];
    /// Tek alıntıdaki parça sayısı üst sınırı: daha fazlası tarama maliyetini
    /// ve yanlış eşleşme yüzeyini büyütür.
    const MAX_SEGMENTS: usize = 16;
    let mut parts: Vec<String> = Vec::new();
    let mut rest = quote;
    loop {
        let mut found: Option<(usize, &'static str)> = None;
        for token in TOKENS {
            if let Some(at) = rest.find(token) {
                if found.is_none_or(|(best, _)| at < best) {
                    found = Some((at, token));
                }
            }
        }
        let Some((at, token)) = found else {
            parts.push(rest.trim().to_string());
            break;
        };
        parts.push(rest[..at].trim().to_string());
        rest = &rest[at + token.len()..];
        if parts.len() > MAX_SEGMENTS {
            return None;
        }
    }
    // Kenar kırpması (T14q): ilk/son parçanın boş kalması, alıntının o uçtan
    // kısaltma işaretiyle kırpıldığını gösterir. İç kısaltma iki parça ister;
    // tek parça yalnız bu kenar durumunda geçerlidir.
    let clipped_start = parts.first().is_some_and(String::is_empty);
    let clipped_end = parts.last().is_some_and(String::is_empty);
    let parts: Vec<String> = parts.into_iter().filter(|part| !part.is_empty()).collect();
    if parts.is_empty() || (parts.len() == 1 && !(clipped_start || clipped_end)) {
        return None;
    }
    if parts
        .iter()
        .any(|part| part.chars().count() < MIN_QUOTE_CHARS)
    {
        return None;
    }
    Some(parts)
}

/// Sıralı parça dizisini `hay` içinde **araya başka eşleşme girmeden** arar.
///
/// Dönüş: her tam eşleşmenin `(başlangıç, bitiş)` **bayt** aralığı (en çok
/// `limit` tanesi) ve **toplam** eşleşme sayısı. İlk parçanın her konumu
/// denenir; kalan parçalar öncekinin bittiği yerden **sonra** aranır — sıra
/// ve örtüşmeme böyle zorlanır.
pub(crate) fn find_sequence_ranges(
    hay: &str,
    needles: &[String],
    limit: usize,
) -> (Vec<(usize, usize)>, i64) {
    let Some((first, rest)) = needles.split_first() else {
        return (Vec::new(), 0);
    };
    if first.is_empty() {
        return (Vec::new(), 0);
    }
    let mut ranges: Vec<(usize, usize)> = Vec::new();
    let mut count = 0i64;
    let mut from = 0usize;
    while let Some(offset) = hay[from..].find(first.as_str()) {
        let start = from + offset;
        let mut cursor = start + first.len();
        let mut complete = true;
        for needle in rest {
            if needle.is_empty() {
                continue;
            }
            match hay[cursor..].find(needle.as_str()) {
                Some(next) => cursor += next + needle.len(),
                None => {
                    complete = false;
                    break;
                }
            }
        }
        if complete {
            count += 1;
            if ranges.len() < limit {
                ranges.push((start, cursor));
            }
        }
        let advance = hay[start..].chars().next().map(char::len_utf8).unwrap_or(1);
        from = start + advance;
        if from >= hay.len() {
            break;
        }
    }
    (ranges, count)
}

/// `elided_segments` parçalarını verilen **taban** katmanda sırayla arar;
/// sonuç kaynak metnin **karakter** (başlangıç, uzunluk) aralıklarıdır.
///
/// Eşleşmenin uzunluğu alıntının uzunluğu **değildir**: aralık, kaynakta ilk
/// parçanın başından son parçanın sonuna kadardır ve atlanan kısmı **içerir**
/// (arayüz bu ham kaynağı gösterir).
pub(crate) fn find_elided_sequences_in_text(
    text: &str,
    segments: &[String],
    base: QuoteTier,
    limit: usize,
) -> (Vec<(i64, i64)>, i64) {
    if base == QuoteTier::Exact {
        let (ranges, count) = find_sequence_ranges(text, segments, limit);
        let positions = ranges
            .into_iter()
            .map(|(start, end)| {
                let start_chars = i64::try_from(text[..start].chars().count()).unwrap_or(i64::MAX);
                let length = i64::try_from(text[start..end].chars().count()).unwrap_or(i64::MAX);
                // F12-T14ah: kısaltılmış alıntının birebir parça aralığı da
                // son eşleşen karakterin kümesiyle biter.
                (start_chars, extend_over_cluster(text, start_chars, length))
            })
            .collect();
        return (positions, count);
    }
    let hay = tier_mapped(text, base);
    let needles: Vec<String> = segments
        .iter()
        .map(|segment| tier_mapped(segment, base).text)
        .collect();
    if needles.iter().any(String::is_empty) {
        return (Vec::new(), 0);
    }
    let (ranges, count) = find_sequence_ranges(&hay.text, &needles, limit);
    let positions = ranges
        .into_iter()
        .filter_map(|(start, end)| mapped_span(&hay, start, end - start))
        .collect();
    (positions, count)
}

/// Tek bir sürümde, tek katmanda **bütün** eşleşmeleri arar. Konum ve uzunluk
/// **kaynak metnin** karakter cinsindendir; dönüş ikinci değeri toplam sayıdır
/// (konum listesi `limit` ile sınırlıdır, sayı değil — `ambiguous` hükmü tam
/// sayıya dayanır).
fn find_all_in_scope(
    scope: &TextScope,
    quote: &str,
    quote_chars: usize,
    tier: QuoteTier,
    limit: usize,
) -> (Vec<(i64, i64)>, i64) {
    if quote.is_empty() {
        return (Vec::new(), 0);
    }
    let mut positions: Vec<(i64, i64)> = Vec::new();
    let mut count = 0i64;
    if tier == QuoteTier::Exact {
        for (byte, _) in scope.text.match_indices(quote) {
            count += 1;
            if positions.len() < limit {
                let start = char_offset(&scope.text, byte);
                // F12-T14ah: birebir katmanda uzunluk alıntının karakter
                // sayısıdır; sondaki birleşen işaretler kaynak kümeye aittir.
                let length = i64::try_from(quote_chars).unwrap_or(i64::MAX);
                positions.push((start, extend_over_cluster(&scope.text, start, length)));
            }
        }
        return (positions, count);
    }
    let haystack = tier_mapped(&scope.text, tier);
    let needle = tier_mapped(quote, tier);
    if needle.text.is_empty() {
        return (Vec::new(), 0);
    }
    let mut from = 0usize;
    while let Some(offset) = haystack.text[from..].find(&needle.text) {
        let at = from + offset;
        count += 1;
        if positions.len() < limit {
            if let Some(span) = mapped_span(&haystack, at, needle.text.len()) {
                positions.push(span);
            }
        }
        from = at + needle.text.len().max(1);
        if from >= haystack.text.len() {
            break;
        }
    }
    (positions, count)
}

/// Emsal tam metin kapsamlarında alıntıyı katman-major arar: her katmanda önce
/// güncel sürüm, sonra eski sürümler yeniden eskiye. Böylece eski sürümdeki
/// **birebir** eşleşme, günceldeki zayıf (boşluk/harf/tire) eşleşmeyi yener.
///
/// `verify_precedent_quote` (tek alıntı) ve `check_in_text_quotes_in_precedent`
/// (metin içi) **aynı** yolu kullanır; kural iki yerde yazılmaz.
pub(crate) fn find_quote_in_scopes(
    scopes: &[TextScope],
    quote: &str,
    quote_chars: usize,
    position_limit: usize,
) -> Option<QuoteScopeHit> {
    // Kısaltılmış alıntı parçaları **bir kez** çözülür; `…` yoksa elided
    // katmanları hiç taranmaz (maliyet yalnız kısaltılmış alıntıda).
    let elided = elided_segments(quote);
    for tier in QuoteTier::ORDER {
        for (index, scope) in scopes.iter().enumerate() {
            let (positions, occurrences) = match tier.elided_base() {
                None => find_all_in_scope(scope, quote, quote_chars, tier, position_limit),
                Some(base) => match elided.as_deref() {
                    Some(segments) => {
                        find_elided_sequences_in_text(&scope.text, segments, base, position_limit)
                    }
                    None => (Vec::new(), 0),
                },
            };
            if occurrences == 0 {
                continue;
            }
            return Some(QuoteScopeHit {
                positions,
                occurrences,
                method: tier.method(),
                version_id: scope.version_id.clone(),
                is_current: scope.is_current,
                scope_index: index,
                versions_scanned: index + 1,
                historical_versions_scanned: index,
            });
        }
    }
    None
}

pub(crate) struct MappedText {
    pub(crate) text: String,
    /// `text` içindeki karakter indeksinin kaynak metindeki karakter indeksi.
    pub(crate) map: Vec<usize>,
    /// Her çıktı karakterinin kaynak metindeki **bitiş** indeksi (hariç).
    /// `map` yalnız tabanı taşır; ayrışmış (NFD) harfin birleşen
    /// işareti bu vektörde kapanır, böylece eşleşme metnin/iğnenin son
    /// karakteriyle bitse de raporlanan kaynak aralığı işareti kapsar
    /// (F12-T14ag).
    pub(crate) ends: Vec<usize>,
}

/// `MappedText`i `ends` vektörüyle birlikte kurar: her çıktı karakterinin
/// kaynak kümesi bitişi (hariç) tek geçişte hesaplanır — ayrışmış (NFD) Türkçe
/// harf iki kod noktasıdır (`s` + `U+0327`); taban `map`te durur, birleşen
/// işaret bitişe eklenir. Küme kuralı **tek** tablodan gelir
/// (`compose_precomposed`), ikinci bir eşleme yoktur (F12-T14ag). Kaynak
/// karakterler **bir kez** toplanır — `input.chars().skip(start)` her çıktı
/// karakteri için çağrılsaydı büyük metinde O(n²) olurdu (4M karakterlik
/// kütüphane bütçesi testi bunu ölçtü).
fn mapped_text(input: &str, text: String, map: Vec<usize>) -> MappedText {
    let chars: Vec<char> = input.chars().collect();
    let ends = map
        .iter()
        .map(|start| {
            let base = chars.get(*start);
            let mark = chars.get(start + 1);
            let mut end = match (base, mark) {
                (Some(base), Some(mark))
                    if crate::parsing::compose_precomposed(*base, *mark).is_some() =>
                {
                    start + 2
                }
                _ => start + 1,
            };
            // F12-T14ah: küme kuralı **kapalı Türkçe tablosuyla sınırlı
            // değildir**. Tabandan sonra gelen her birleşen işaret (Türkçe
            // olmayan aksan `s`+`U+0301`, aynı harften sonra ikinci işaret)
            // görsel olarak o harfe aittir; aralık onları da kapsar. Küme
            // kısa olduğu için ek tarama sınırlıdır (en kötü ihtimalle küme
            // uzunluğunun karesi; tipik metinde 1–2).
            while chars
                .get(end)
                .is_some_and(|ch| dim_evidence::is_combining_mark(*ch))
            {
                end += 1;
            }
            end
        })
        .collect();
    MappedText { text, map, ends }
}

/// `(karakter, kaynak indeksi)` akışı; ayrışmış (NFD) Türkçe harf **tek**
/// harfe birleştirilir (F12-T14af). Kaynak indeksi tabanın indeksidir; sonraki
/// karakterin indeksi işaretten sonra geldiği için raporlanan aralık işareti
/// kapsar.
fn composed_pairs(input: &str) -> impl Iterator<Item = (char, usize)> + '_ {
    crate::parsing::ComposedChars::new(input.chars().enumerate().map(|(index, ch)| (ch, index)))
}

fn fold_char(ch: char) -> char {
    match ch {
        'İ' | 'I' => 'i',
        'ı' => 'i',
        'Ş' | 'ş' => 's',
        'Ğ' | 'ğ' => 'g',
        'Ü' | 'ü' => 'u',
        'Ö' | 'ö' => 'o',
        'Ç' | 'ç' => 'c',
        'Â' | 'â' => 'a',
        'Î' | 'î' => 'i',
        'Û' | 'û' => 'u',
        c => c.to_lowercase().next().unwrap_or(c),
    }
}

/// `dim_evidence::normalize` ile **aynı** sadeleştirme, ama konum eşlemesiyle.
/// İkisi ayrışırsa `fold_matches_evidence_normalize` testi kırılır.
pub(crate) fn normalize_with_map(input: &str) -> MappedText {
    normalize_with_map_impl(input, false)
}

/// `normalize_with_map`in **görünmezleri yok sayan** kipi (F12-T14ad): harf
/// kuralı aynı, yalnız `U+00AD`/`U+200B`/`U+200C`/`U+200D`/`U+2060`/`U+FEFF`
/// eşleşmede yok sayılır. Kamu `normalize_with_map` `dim_evidence::normalize`
/// ile birebir kalır (eşdeğerlik testi); alıntı katmanı bu kipi okur.
fn normalize_with_map_impl(input: &str, skip_invisible: bool) -> MappedText {
    let mut out = String::with_capacity(input.len());
    let mut map = Vec::with_capacity(input.len());
    let mut last_space = false;
    for (ch, index) in composed_pairs(input) {
        if skip_invisible && crate::parsing::is_invisible_format(ch) {
            continue;
        }
        // Ligatür (`ﬂ`/`ﬁ`) bir yazım farkı değil **sunum** artefaktıdır: iki
        // harfe açılır, ikisi de aynı kaynak indeksini taşır.
        if let Some(expansion) = ligature_expansion(ch) {
            for letter in expansion.chars() {
                out.push(letter);
                map.push(index);
            }
            last_space = false;
            continue;
        }
        let mapped = fold_char(ch);
        if mapped.is_whitespace() {
            if !last_space && !out.is_empty() {
                out.push(' ');
                map.push(index);
            }
            last_space = true;
        } else {
            out.push(mapped);
            map.push(index);
            last_space = false;
        }
    }
    while out.ends_with(' ') {
        out.pop();
        map.pop();
    }
    mapped_text(input, out, map)
}

/// Boşluk sadeleştirmesi + **ligatür açma**; harfler korunur.
///
/// `normalize_with_map`den daha güçlüdür (Türkçe harf sadeleştirmesi yapmaz):
/// yalnız font kaynaklı bitişik yazıyı düzeltir, bu yüzden `fold` katmanından
/// önce denenir ve nedeni arayüzde ayrı gösterilir.
pub(crate) fn ligature_with_map(input: &str) -> MappedText {
    let mut out = String::with_capacity(input.len());
    let mut map = Vec::with_capacity(input.len());
    let mut last_space = false;
    for (ch, index) in composed_pairs(input) {
        // F12-T14ad: görünmez biçim karakteri **sunum** artefaktıdır; harfler
        // aynı olduğu sürece eşleşmeyi engellemez (ligatürle bileşince de).
        if crate::parsing::is_invisible_format(ch) {
            continue;
        }
        if let Some(expansion) = ligature_expansion(ch) {
            for letter in expansion.chars() {
                out.push(letter);
                map.push(index);
            }
            last_space = false;
            continue;
        }
        if ch.is_whitespace() {
            if !last_space && !out.is_empty() {
                out.push(' ');
                map.push(index);
            }
            last_space = true;
        } else {
            out.push(ch);
            map.push(index);
            last_space = false;
        }
    }
    while out.ends_with(' ') {
        out.pop();
        map.pop();
    }
    mapped_text(input, out, map)
}

/// Yalnız boşluk sadeleştirmesi; harfler **korunur** (birebir olmayan ama
/// yalnız satır/biçim farkından kaynaklanan eşleşme için).
pub(crate) fn collapse_ws_with_map(input: &str) -> MappedText {
    map_chars_with_collapsed_ws(input, |ch| ch)
}

/// **Kesme işareti** ailesi: `’` (U+2019) ve `ʼ` (U+02BC) ASCII `'` sayılır.
/// Harfler, boşluklar ve diğer noktalama korunur; kesme işareti **silinmez** —
/// eksik ya da fazla kesme işareti eşleşmez (F12-T14r).
fn fold_apostrophe(ch: char) -> char {
    match ch {
        '\u{2019}' | '\u{02BC}' => '\'',
        c => c,
    }
}

/// Boşluk sadeleştirmesi + **kesme işareti** eşitlemesi (F12-T14r).
///
/// Türkçe hukuk metinlerinde kaynak `Anayasa’nın` yazarken dilekçe
/// `Anayasa'nın` yazar; harf farkı olmadığı için bu katman ayrı raporlanır.
/// F12-T14ad: görünmez biçim karakterleri de yok sayılır (sunum artefaktı).
pub(crate) fn apostrophe_with_map(input: &str) -> MappedText {
    // F12-T14af: kesme işareti katmanı da ayrışmış harfi birleştirir (daha
    // güçlü katmanların kapsadığı farkı zayıf katman da kapsar).
    map_pairs_skipping_invisible(input, composed_pairs(input), input.len(), fold_apostrophe)
}

/// Yalnız **görünmez biçim karakterleri** yok sayılır + boşluklar teklenir;
/// harfler, noktalama ve kesme işareti **korunur** (F12-T14ad). Ayrışmış
/// harf **birleştirilmez** — o fark kendi katmanının işidir (T14af).
///
/// Kaynak `bedel<ZWSP>lini` yazarken alıntı `bedellini` yazar; karakter
/// görünmez olduğu için kullanıcı farkı göremez. Konum eşlemesi kaynak
/// karakter indeksidir: raporlanan aralık görünmez karakteri **kapsar**.
pub(crate) fn invisible_with_map(input: &str) -> MappedText {
    map_pairs_skipping_invisible(
        input,
        input.chars().enumerate().map(|(index, ch)| (ch, index)),
        input.len(),
        |ch| ch,
    )
}

/// Yalnız **ayrışmış (NFD) harf** birleştirilir (`s` + `U+0327` → `ş`,
/// `e` + `U+0301` → `é`); görünmez biçim karakterleri yok sayılır, boşluklar
/// teklenir, harfler korunur (F12-T14af; tablo T14aq'da genişledi).
///
/// Bu katman `invisible`dan **sonra** denenir: görünmez farkı yoksa yalnız
/// yazım biçimi (NFD/NFC) farkı burada kapanır ve `decomposed` etiketiyle
/// raporlanır — harf sadeleştiren `turkish_fold`dan **güçlüdür** (harf
/// kimliği korunur).
pub(crate) fn decomposed_with_map(input: &str) -> MappedText {
    map_pairs_skipping_invisible(input, composed_pairs(input), input.len(), |ch| ch)
}

/// `normalize_with_map` + kesme işareti eşitlemesi (F12-T14r): harf
/// sadeleştirmesi kesme işareti farkıyla **birleştiğinde** de eşleşir
/// (`anayasa’nın` ↔ `Anayasa'nın`). Konum eşlemesi korunur: kesme işareti
/// 1 karakterden 1 karaktere eşlenir. F12-T14ad: görünmez biçim karakterleri
/// yok sayılır (sunum artefaktı) — harf kuralı `normalize_with_map` ile aynı.
pub(crate) fn turkish_fold_with_map(input: &str) -> MappedText {
    let folded: String = input.chars().map(fold_apostrophe).collect();
    normalize_with_map_impl(&folded, true)
}

/// Boşlukları tekler ve her karakteri `map_char` ile eşler; konum eşlemesi
/// kaynak metnin karakter indeksidir.
fn map_chars_with_collapsed_ws(input: &str, map_char: impl Fn(char) -> char) -> MappedText {
    let mut out = String::with_capacity(input.len());
    let mut map = Vec::with_capacity(input.len());
    let mut last_space = false;
    for (index, ch) in input.chars().enumerate() {
        let mapped = map_char(ch);
        if mapped.is_whitespace() {
            if !last_space && !out.is_empty() {
                out.push(' ');
                map.push(index);
            }
            last_space = true;
        } else {
            out.push(mapped);
            map.push(index);
            last_space = false;
        }
    }
    while out.ends_with(' ') {
        out.pop();
        map.pop();
    }
    mapped_text(input, out, map)
}

/// `map_pairs_skipping_invisible`in gövdesi: **görünmez** biçim karakterleri
/// atılır (F12-T14ad), boşluklar teklenir, `map_char` uygulanır; her çıktı
/// karakteri **kaynak** karakter indeksini taşır — yok sayılan karakter
/// çıktıya girmediği için harfler arasındaki indeks boşluğu raporlanan
/// aralıkta kapanır (kaynak aralığı görünmez karakteri kapsar).
fn map_pairs_skipping_invisible(
    input: &str,
    pairs: impl Iterator<Item = (char, usize)>,
    capacity: usize,
    map_char: impl Fn(char) -> char,
) -> MappedText {
    let mut out = String::with_capacity(capacity);
    let mut map = Vec::with_capacity(capacity);
    let mut last_space = false;
    for (ch, index) in pairs {
        if crate::parsing::is_invisible_format(ch) {
            continue;
        }
        let mapped = map_char(ch);
        if mapped.is_whitespace() {
            if !last_space && !out.is_empty() {
                out.push(' ');
                map.push(index);
            }
            last_space = true;
        } else {
            out.push(mapped);
            map.push(index);
            last_space = false;
        }
    }
    while out.ends_with(' ') {
        out.pop();
        map.pop();
    }
    mapped_text(input, out, map)
}

/// **Satır/sayfa sonunda tire ile bölünmüş** kelimeyi birleştiren sadeleştirme.
///
/// `normalize_with_map` ile aynı harf sadeleştirmesi, üstüne iki kural:
///
/// - **Tire + satır sonu + harf/rakam** → tire ve satır sonu atılır, kelime
///   birleşir (`bedel-\nlini` → `bedellini`). Yalnız **kanıtlı** bölünmede
///   uygulanır: tire ile kelime arasında satır sonu yoksa (`kredi-kartı`) tire
///   korunur, çünkü o gerçek bir tiredir; iki ve daha çok satır sonu
///   paragraf/sayfa ayrımıdır, birleştirilmez.
/// - **Yumuşak tire** (`U+00AD`) her yerde atılır: görünmez, yazım farkı değildir.
///
/// Kuralın **tek** uygulaması `parsing::dehyphenated_chars`tır; arama
/// eşleştiricisi de aynı çekirdeği okur (F12-T14u). Konum eşlemesi korunur;
/// birleşen harf kendi kaynak indeksini taşır, böylece raporlanan aralık
/// kaynakta tireyi ve satır sonunu **içerir**.
pub(crate) fn dehyphenate_with_map(input: &str) -> MappedText {
    let mut out = String::with_capacity(input.len());
    let mut map = Vec::with_capacity(input.len());
    let mut last_space = false;
    for (ch, index) in
        crate::parsing::ComposedChars::new(crate::parsing::dehyphenated_chars(input).into_iter())
    {
        // F12-T14ad: görünmez biçim karakteri (yumuşak tire dışındakiler de)
        // eşleşmede yok sayılır; boşluk durumunu değiştirmez.
        if crate::parsing::is_invisible_format(ch) {
            continue;
        }
        if let Some(expansion) = ligature_expansion(ch) {
            for letter in expansion.chars() {
                out.push(letter);
                map.push(index);
            }
            last_space = false;
            continue;
        }
        // Kesme işareti de eşitlenir: en zayıf katman harf + tire + kesme
        // işareti farklarını birlikte taşıyabilir (F12-T14r).
        let mapped = fold_apostrophe(fold_char(ch));
        if mapped.is_whitespace() {
            if !last_space && !out.is_empty() {
                out.push(' ');
                map.push(index);
            }
            last_space = true;
        } else {
            out.push(mapped);
            map.push(index);
            last_space = false;
        }
    }
    while out.ends_with(' ') {
        out.pop();
        map.pop();
    }
    mapped_text(input, out, map)
}

/// `dehyphenate_with_map`in **harf sadeleştirmesi yapmayan** kipi (F12-T14u,
/// `İfade` konum katmanı): harfler korunur, yalnız Türkçe küçük harf uygulanır;
/// tire + satır sonu birleştirmesi aynı çekirdekten (`parsing::dehyphenated_chars`)
/// gelir — kip yalnız **harf** kuralını değiştirir.
fn dehyphenate_turkish_with_map(input: &str) -> MappedText {
    let pairs = crate::parsing::dehyphenated_chars(input);
    let raw: String = pairs.iter().map(|(ch, _)| *ch).collect();
    let lowered = turkish_lower_with_map(&raw);
    let map = lowered
        .map
        .iter()
        .map(|index| pairs[*index].1)
        .collect::<Vec<usize>>();
    mapped_text(input, lowered.text, map)
}

pub(crate) fn char_offset(text: &str, byte: usize) -> i64 {
    i64::try_from(text[..byte].chars().count()).unwrap_or(i64::MAX)
}

/// Eşleşme aralığının bitişini **kaynak** metindeki kümeye genişletir: son
/// eşleşen karakterden sonra gelen birleşen işaretler görsel olarak o
/// karaktere aittir (F12-T14ah; T14ag dürüst sınırları b–c). Aile
/// `dim_evidence::is_combining_mark`tan gelir — ikinci tablo yok. Görünmez
/// biçim karakteri, boşluk, noktalama ve **Mc** (boşluklu) işaretler küme
/// sayılmaz; onlar kendi katmanlarında ele alınır. İdempotenttir: aralık
/// işaretleri zaten kapsıyorsa uzunluk değişmez.
pub(crate) fn extend_over_cluster(text: &str, start: i64, length: i64) -> i64 {
    let (Ok(start), Ok(length)) = (usize::try_from(start), usize::try_from(length)) else {
        return length;
    };
    if length == 0 {
        return i64::try_from(length).unwrap_or(i64::MAX);
    }
    let mut extra = 0usize;
    for ch in text.chars().skip(start.saturating_add(length)) {
        if !dim_evidence::is_combining_mark(ch) {
            break;
        }
        extra += 1;
    }
    i64::try_from(length.saturating_add(extra)).unwrap_or(i64::MAX)
}

/// Eşleşmenin **kaynak metindeki** aralığını (başlangıç, uzunluk) karakter
/// cinsinden verir. `at_byte`/`len_bytes` sadeleştirilmiş metindeki eşleşmeyi
/// gösterir; `map` her çıktı karakterinin kaynak indeksini taşıdığı için aralık
/// kaynakta **tireyi, satır sonunu ve katlanan boşlukları içerir**.
///
/// Neden gerekli: `matched_length` alıntının karakter sayısı olamaz — boşluk
/// katlama ve tire birleştirme kaynak aralığını kısaltır/uzatır. Yanlış uzunluk,
/// `citation_context`'in “sonrası” dilimini kelimenin ortasından başlatıyordu.
pub(crate) fn mapped_span(
    mapped: &MappedText,
    at_byte: usize,
    len_bytes: usize,
) -> Option<(i64, i64)> {
    let start_char = mapped.text[..at_byte].chars().count();
    let end_char = start_char + mapped.text[at_byte..at_byte + len_bytes].chars().count();
    let start = *mapped.map.get(start_char)?;
    let end = match mapped.map.get(end_char) {
        // F12-T14ah: bir sonraki çıktı karakterinin **başlangıcı** ile son
        // eşleşen karakterin **küme sonu** karşılaştırılır; büyük olan
        // kazanır. Böylece araya giren görünmez karakter (T14ad kuralı)
        // aralıkta kalırken tabanla birleşmeyen işaret de kaçmaz.
        Some(next) => (*next).max(*mapped.ends.get(end_char.checked_sub(1)?)?),
        // F12-T14ag: eşleşme metnin sonunda bitiyorsa bitiş, son çıktı
        // karakterinin **kaynak kümesi** sonudur; ayrışmış (NFD) Türkçe
        // harfin birleşen işareti aralığa dahil kalır (`map.last()+1` onu
        // kaçırıyordu — T14af sınır (d)).
        None => mapped.ends.last().copied().unwrap_or(start + 1),
    };
    Some((
        i64::try_from(start).unwrap_or(i64::MAX),
        i64::try_from(end.saturating_sub(start)).unwrap_or(i64::MAX),
    ))
}

fn valid_identity(value: &str) -> bool {
    matches!(value, "match" | "mismatch" | "unknown")
}

impl Database {
    pub fn create_precedent(&self, new: &NewPrecedent) -> Result<PrecedentRow, StorageError> {
        if new.court.trim().is_empty() {
            return Err(StorageError::InvalidSetting);
        }
        let complete = new
            .docket_no
            .as_deref()
            .is_some_and(|v| !v.trim().is_empty())
            && new
                .decision_no
                .as_deref()
                .is_some_and(|v| !v.trim().is_empty());
        let id = uuid::Uuid::now_v7().to_string();
        let now = now_iso();
        self.conn().execute(
            "INSERT INTO precedents (id,court,chamber,docket_no,decision_no,application_no,decision_date,title,source_url,user_tags,legal_issue,completeness,created_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13)",
            rusqlite::params![
                id,
                new.court.trim(),
                new.chamber.as_deref().map(str::trim).filter(|s| !s.is_empty()),
                new.docket_no.as_deref().map(str::trim).filter(|s| !s.is_empty()),
                new.decision_no.as_deref().map(str::trim).filter(|s| !s.is_empty()),
                new.application_no.as_deref().map(str::trim).filter(|s| !s.is_empty()),
                new.decision_date
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(normalize_decision_date),
                new.title.as_deref().map(str::trim).filter(|s| !s.is_empty()),
                new.source_url.as_deref().map(str::trim).filter(|s| !s.is_empty()),
                serde_json::to_string(&new.user_tags).unwrap_or_else(|_| "[]".into()),
                new.legal_issue.as_deref().map(str::trim).filter(|s| !s.is_empty()),
                if complete { "complete" } else { "incomplete" },
                now
            ],
        )?;
        self.append_audit(
            "precedent",
            Some(&id),
            "create",
            "local-user",
            &serde_json::json!({"court": new.court}),
        )?;
        self.get_precedent(&id)?.ok_or(StorageError::NotFound)
    }

    pub fn get_precedent(&self, id: &str) -> Result<Option<PrecedentRow>, StorageError> {
        let mut stmt = self.conn().prepare(
            "SELECT id,court,chamber,docket_no,decision_no,application_no,decision_date,title,source_url,user_tags,legal_issue,completeness,created_at,usage_basis,redistribution,terms_recorded_at,terms_url,terms_note
             FROM precedents WHERE id=?1",
        )?;
        Ok(stmt.query_row([id], map_precedent).optional()?)
    }

    pub fn list_precedents(&self) -> Result<Vec<PrecedentRow>, StorageError> {
        let mut stmt = self.conn().prepare(
            "SELECT id,court,chamber,docket_no,decision_no,application_no,decision_date,title,source_url,user_tags,legal_issue,completeness,created_at,usage_basis,redistribution,terms_recorded_at,terms_url,terms_note
             FROM precedents ORDER BY created_at DESC",
        )?;
        let rows = stmt.query_map([], map_precedent)?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    /// Emsal notu. `case_id_optional` verilirse o dosyaya özeldir; verilmezse
    /// kütüphane notudur. Başka dosyanın özel notu bu yolla taşınmaz.
    pub fn create_precedent_note(
        &self,
        precedent_id: &str,
        new: &NewPrecedentNote,
    ) -> Result<PrecedentNoteRow, StorageError> {
        if self.get_precedent(precedent_id)?.is_none() {
            return Err(StorageError::NotFound);
        }
        if let Some(case_id) = &new.case_id_optional {
            let count: i64 = self.conn().query_row(
                "SELECT count(*) FROM cases WHERE id=?1 AND deleted_at IS NULL",
                [case_id],
                |r| r.get(0),
            )?;
            if count == 0 {
                return Err(StorageError::NotFound);
            }
        }
        let id = uuid::Uuid::now_v7().to_string();
        self.conn().execute(
            "INSERT INTO precedent_notes (id,precedent_id,case_id_optional,useful_passage_anchor,similarity_note,distinguishing_note,user_conclusion,created_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
            rusqlite::params![
                id,
                precedent_id,
                new.case_id_optional,
                new.useful_passage_anchor,
                new.similarity_note.trim(),
                new.distinguishing_note.trim(),
                new.user_conclusion.trim(),
                now_iso()
            ],
        )?;
        self.get_precedent_note(&id)?.ok_or(StorageError::NotFound)
    }

    pub fn get_precedent_note(&self, id: &str) -> Result<Option<PrecedentNoteRow>, StorageError> {
        let mut stmt = self.conn().prepare(
            "SELECT id,precedent_id,case_id_optional,useful_passage_anchor,similarity_note,distinguishing_note,user_conclusion,created_at
             FROM precedent_notes WHERE id=?1",
        )?;
        Ok(stmt
            .query_row([id], |row| {
                Ok(PrecedentNoteRow {
                    id: row.get(0)?,
                    precedent_id: row.get(1)?,
                    case_id_optional: row.get(2)?,
                    useful_passage_anchor: row.get(3)?,
                    similarity_note: row.get(4)?,
                    distinguishing_note: row.get(5)?,
                    user_conclusion: row.get(6)?,
                    created_at: row.get(7)?,
                })
            })
            .optional()?)
    }

    pub fn list_precedent_notes(
        &self,
        precedent_id: &str,
    ) -> Result<Vec<PrecedentNoteRow>, StorageError> {
        let mut stmt = self.conn().prepare(
            "SELECT id,precedent_id,case_id_optional,useful_passage_anchor,similarity_note,distinguishing_note,user_conclusion,created_at
             FROM precedent_notes WHERE precedent_id=?1 ORDER BY created_at DESC",
        )?;
        let rows = stmt.query_map([precedent_id], |row| {
            Ok(PrecedentNoteRow {
                id: row.get(0)?,
                precedent_id: row.get(1)?,
                case_id_optional: row.get(2)?,
                useful_passage_anchor: row.get(3)?,
                similarity_note: row.get(4)?,
                distinguishing_note: row.get(5)?,
                user_conclusion: row.get(6)?,
                created_at: row.get(7)?,
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    /// Atıf kontrolü kaydı. `identity_match`/`quote_match` ayrı boyutlardır;
    /// hiçbiri tek başına “sahte” hükmü üretmez.
    ///
    /// Kapsam (v37): kontrol, **kendi dosyasının** belge sürümüne yazılır.
    /// Sürüm **başka dosyada var ise** satır yazılmaz (`E_NOT_FOUND`) — aksi
    /// hâlde A'nın belgesinden çıkarılmış alıntı B dosyasının ekranında
    /// görünürdü (INV-05). Var olmayan sürüm kimliği denetim izinde kalabilir
    /// (0033/0034 gevşekliği).
    pub fn record_citation_check(
        &self,
        new: &NewCitationCheck,
    ) -> Result<CitationCheckRow, StorageError> {
        if new.extracted_citation.trim().is_empty() || !valid_identity(&new.identity_match) {
            return Err(StorageError::InvalidSetting);
        }
        let case_id = new.case_id.trim();
        if case_id.is_empty() {
            return Err(StorageError::InvalidSetting);
        }
        // Kapsam (v37): sürüm **başka dosyada var ise** reddedilir. Var olmayan
        // kimlik denetim izinde kalabilir (0033/0034 gevşekliği: belge/sürüm
        // sonradan silinebilir, satır yaşamalıdır).
        let foreign: bool = self.conn().query_row(
            "SELECT EXISTS (
                SELECT 1
                  FROM document_versions v
                  JOIN documents d ON d.id = v.document_id
                 WHERE v.id = ?1 AND d.case_id <> ?2)",
            rusqlite::params![new.input_document_version_id, case_id],
            |row| row.get(0),
        )?;
        if foreign {
            return Err(StorageError::NotFound);
        }
        if let Some(precedent_id) = &new.candidate_precedent_id {
            if self.get_precedent(precedent_id)?.is_none() {
                return Err(StorageError::NotFound);
            }
        }
        // v59: alıntı hükmü **türetilir**, çağırandan alınmaz. Ölçüm, satırda
        // duran **alıntı pasajının** (`quote_text`) aday emsalin tam metninde
        // aranmasıyla yapılır:
        //   * aday yoksa ölçüm konusu yoktur → `not_checked` (`no_candidate`),
        //   * alıntı metni yoksa ölçülecek pasaj yoktur → `not_checked`
        //     (`no_quote`),
        //   * metin yoksa / alıntı çok kısaysa → `not_checked` (doğrulamanın
        //     gerekçesi: `no_full_text` / `quote_too_short`),
        //   * bulunduysa `match`, metin varken bulunamadıysa `mismatch`.
        // Böylece rozetin bastığı hüküm ile `citation_context`in yeniden
        // doğruladığı hüküm **aynı** pasaj için **aynı** olur.
        let quote_text = new
            .quote_text
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty());
        if let Some(text) = quote_text {
            if text.chars().count() > MAX_QUOTE_TEXT_CHARS {
                return Err(StorageError::InvalidSetting);
            }
        }
        let (quote_match, quote_reason): (&str, String) =
            match (&new.candidate_precedent_id, quote_text) {
                (None, _) => ("not_checked", "no_candidate".to_string()),
                (Some(_), None) => ("not_checked", "no_quote".to_string()),
                (Some(precedent_id), Some(text)) => {
                    let verification = self.verify_precedent_quote(precedent_id, text)?;
                    match verification.state.as_str() {
                        "match" => ("match", String::new()),
                        "mismatch" => ("mismatch", "not_found".to_string()),
                        _ => (
                            "not_checked",
                            verification
                                .reason
                                .clone()
                                .unwrap_or_else(|| "no_full_text".to_string()),
                        ),
                    }
                }
            };
        // Hangi boyutun ölçülmediği kayıtta görünür (v46 sözleşmesi): çağıran
        // yalnız kendi gerekçelerini ekler, türetilmiş gerekçe kaybolmaz.
        let mut reason_codes = new.reason_codes.clone();
        if quote_match == "not_checked" {
            for code in ["text_not_checked", quote_reason.as_str()] {
                if !reason_codes.iter().any(|c| c == code) {
                    reason_codes.push(code.to_string());
                }
            }
        } else if quote_match == "mismatch" && !reason_codes.iter().any(|c| c == "not_found") {
            reason_codes.push("not_found".to_string());
        }
        let id = uuid::Uuid::now_v7().to_string();
        // v46: satır **incelenmemiş** doğar. Anlam incelemesi ayrı avukat
        // eylemidir (`review_citation_meaning`); çağıran «incelendi» damgası
        // oluşturamaz (şemada da `citation_check_subject_guard_bi` kapısı var).
        self.conn().execute(
            "INSERT INTO citation_checks (id,case_id,input_document_version_id,extracted_citation,quote_text,candidate_precedent_id,identity_match,quote_match,meaning_review,reason_codes,created_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,'not_reviewed',?9,?10)",
            rusqlite::params![
                id,
                case_id,
                new.input_document_version_id,
                new.extracted_citation.trim(),
                quote_text,
                new.candidate_precedent_id,
                new.identity_match,
                quote_match,
                serde_json::to_string(&reason_codes).unwrap_or_else(|_| "[]".into()),
                now_iso()
            ],
        )?;
        self.append_audit(
            "citation_check",
            Some(&id),
            "create",
            "local-user",
            &serde_json::json!({"identity": new.identity_match, "quote": quote_match}),
        )?;
        self.get_citation_check(&id)?.ok_or(StorageError::NotFound)
    }

    pub fn get_citation_check(&self, id: &str) -> Result<Option<CitationCheckRow>, StorageError> {
        let mut stmt = self.conn().prepare(
            "SELECT id,case_id,input_document_version_id,extracted_citation,candidate_precedent_id,identity_match,quote_match,meaning_review,meaning_note,meaning_reviewed_at,reason_codes,created_at,quote_text
             FROM citation_checks WHERE id=?1",
        )?;
        Ok(stmt.query_row([id], map_check).optional()?)
    }

    /// Bir **dosyanın** belirli bir sürümü için yazılmış atıf kontrolleri.
    ///
    /// Kapsam iki anahtarla sorulur (v37): satırın `case_id`'si ve sürümü.
    /// Böylece B dosyasının sürüm kimliği A dosyasının listesine karışamaz;
    /// çapraz yazılmış eski bir satır **kendi** dosyasının listesinde kalır ama
    /// başka dosyanın sürümü altında görünmez.
    pub fn list_citation_checks(
        &self,
        case_id: &str,
        version_id: &str,
    ) -> Result<Vec<CitationCheckRow>, StorageError> {
        let mut stmt = self.conn().prepare(
            "SELECT id,case_id,input_document_version_id,extracted_citation,candidate_precedent_id,identity_match,quote_match,meaning_review,meaning_note,meaning_reviewed_at,reason_codes,created_at,quote_text
             FROM citation_checks
             WHERE case_id=?1 AND input_document_version_id=?2
             ORDER BY created_at DESC",
        )?;
        let rows = stmt.query_map([case_id, version_id], map_check)?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    /// Alıntının anlamını avukat değerlendirir. Künye ve birebir eşleşme
    /// ayrı boyutlardır; burada yalnız "kararın anlamını yansıtıyor mu?"
    /// sorusu kaydedilir. `misleading`/`off_context` için gerekçe zorunludur —
    /// gerekçesiz "yanlış" damgası basılamaz.
    pub fn review_citation_meaning(
        &self,
        id: &str,
        review: &str,
        note: &str,
    ) -> Result<CitationCheckRow, StorageError> {
        if !matches!(review, "accurate" | "misleading" | "off_context") {
            return Err(StorageError::InvalidSetting);
        }
        let note = note.trim();
        if review != "accurate" && note.is_empty() {
            return Err(StorageError::InvalidSetting);
        }
        let changed = self.conn().execute(
            "UPDATE citation_checks SET meaning_review=?1, meaning_note=?2, meaning_reviewed_at=?3 WHERE id=?4",
            rusqlite::params![review, note, now_iso(), id],
        )?;
        if changed == 0 {
            return Err(StorageError::NotFound);
        }
        self.append_audit(
            "citation_check",
            Some(id),
            "meaning_review",
            "local-user",
            &serde_json::json!({"review": review}),
        )?;
        self.get_citation_check(id)?.ok_or(StorageError::NotFound)
    }

    /// Alıntının tam metindeki çevresini döndürür: önce birebir doğrulama
    /// yapılır, sonra `radius` karakter öncesi/sonrası alınır. Metin yoksa
    /// `found=false` ve neden döner; uydurma bağlam üretilmez.
    pub fn citation_context(
        &self,
        check_id: &str,
        radius: usize,
    ) -> Result<CitationContext, StorageError> {
        let check = self
            .get_citation_check(check_id)?
            .ok_or(StorageError::NotFound)?;
        let mut context = CitationContext {
            found: false,
            before: String::new(),
            quote: check
                .quote_text
                .clone()
                .unwrap_or_else(|| check.extracted_citation.clone()),
            after: String::new(),
            char_position: None,
            state: "not_checked".into(),
            reason: None,
        };
        let Some(precedent_id) = check.candidate_precedent_id else {
            context.reason = Some("no_candidate".into());
            return Ok(context);
        };
        let verification = self.verify_precedent_quote(&precedent_id, &context.quote)?;
        context.state = verification.state.clone();
        context.reason = verification.reason.clone();
        let (Some(version_id), Some(start)) =
            (verification.version_id.clone(), verification.matched_start)
        else {
            return Ok(context);
        };
        let text: Option<String> = self
            .conn()
            .query_row(
                "SELECT full_text FROM precedent_versions WHERE id=?1",
                [&version_id],
                |row| row.get(0),
            )
            .optional()?;
        let Some(text) = text else {
            context.reason = Some("no_full_text".into());
            return Ok(context);
        };
        let start = usize::try_from(start).unwrap_or(0);
        let chars: Vec<char> = text.chars().collect();
        if start > chars.len() {
            return Ok(context);
        }
        // **Kaynak aralığı** kullanılır: boşluk katlama ve tire birleştirmede
        // aralık alıntının karakter sayısından farklıdır. Alıntı uzunluğuyla
        // dilimlemek “sonrası” bağlamı kelimenin ortasından başlatıyordu.
        let span = verification
            .matched_length
            .and_then(|v| usize::try_from(v).ok())
            .filter(|v| *v > 0)
            .unwrap_or_else(|| context.quote.chars().count());
        let before_start = start.saturating_sub(radius.max(1));
        let after_end = (start + span + radius.max(1)).min(chars.len());
        context.found = true;
        context.char_position = Some(i64::try_from(start).unwrap_or(i64::MAX));
        context.before = chars[before_start..start].iter().collect();
        context.after = chars[(start + span).min(chars.len())..after_end]
            .iter()
            .collect();
        Ok(context)
    }

    /// Karar **tam metnini** kasaya kaydeder (F12-T05). Metin şifreli
    /// veritabanında kalır; dışarıya yalnız hash ve karakter sayısı çıkar.
    /// Kaynak türü ve varsa kasadaki belge sürümü denetlenir.
    pub fn add_precedent_text(
        &self,
        precedent_id: &str,
        new: &NewPrecedentText,
    ) -> Result<PrecedentVersionRow, StorageError> {
        if self.get_precedent(precedent_id)?.is_none() {
            return Err(StorageError::NotFound);
        }
        let text = new.text.trim();
        if text.is_empty() {
            return Err(StorageError::InvalidSetting);
        }
        let source_kind = new.source_kind.trim();
        if !matches!(source_kind, "paste" | "document" | "file") {
            return Err(StorageError::InvalidSetting);
        }
        let document_version_id = new
            .document_version_id
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty());
        if let Some(version_id) = document_version_id {
            let count: i64 = self.conn().query_row(
                "SELECT count(*) FROM document_versions WHERE id=?1",
                [version_id],
                |r| r.get(0),
            )?;
            if count == 0 {
                return Err(StorageError::NotFound);
            }
        }
        let mut hasher = Sha256::new();
        hasher.update(text.as_bytes());
        let body_hash = hex::encode(hasher.finalize());
        let char_count = i64::try_from(text.chars().count()).unwrap_or(i64::MAX);
        // Sürüm yazımı toplu içe alma ile **aynı** yoldan geçer (F12-T06);
        // yapıştırma yolunda çakışma işareti konmaz.
        self.insert_precedent_version(
            precedent_id,
            text,
            &body_hash,
            char_count,
            source_kind,
            document_version_id,
            None,
        )
    }

    /// Başarılı ya da kısmi son ayrıştırma koşusunun sayfa metinlerinden emsal
    /// tam metni üretir (F12-T13). Dosyanın kendisi kopyalanmaz: metin
    /// **çıkarılmış** hâldir ve hangi koşudan geldiği sonuçta yazılır.
    ///
    /// - Ayrıştırma yoksa / metin boşsa metin yazılmaz (`E_PRECEDENT_SOURCE`).
    /// - Sayfa metinleri çift satır sonuyla birleştirilir; boş sayfalar atlanır
    ///   ve sayısı raporlanır. Sayfa numarası metne **eklenmez** (uydurma künye
    ///   olurdu).
    /// - Aynı SHA-256 bu emsalde zaten varsa yeni sürüm yazılmaz; var olan
    ///   sürüm `written=false` ile döner.
    pub fn precedent_text_from_document(
        &self,
        precedent_id: &str,
        document_version_id: &str,
    ) -> Result<PrecedentDocumentText, StorageError> {
        if self.get_precedent(precedent_id)?.is_none() {
            return Err(StorageError::NotFound);
        }
        let version_id = document_version_id.trim();
        if version_id.is_empty() || self.get_version(version_id)?.is_none() {
            return Err(StorageError::NotFound);
        }
        let run = self
            .list_parse_runs(version_id)?
            .into_iter()
            .find(|r| matches!(r.status.as_str(), "succeeded" | "partial"))
            .ok_or_else(|| {
                StorageError::PrecedentSource(
                    "belge sürümünün başarılı ya da kısmi ayrıştırması yok".into(),
                )
            })?;
        let pages = self.pages_for_run(&run.id)?;
        if pages.is_empty() {
            return Err(StorageError::PrecedentSource(
                "ayrıştırılmış sayfa bulunamadı".into(),
            ));
        }
        let mut body = String::new();
        let mut ocr_pages = 0i64;
        let mut empty_pages = 0i64;
        for page in &pages {
            if matches!(page.text_origin.as_str(), "ocr" | "mixed") {
                ocr_pages += 1;
            }
            let text = page.text.trim();
            if text.is_empty() {
                empty_pages += 1;
                continue;
            }
            if !body.is_empty() {
                body.push_str("\n\n");
            }
            body.push_str(text);
        }
        if body.trim().is_empty() {
            return Err(StorageError::PrecedentSource(
                "ayrıştırılmış sayfaların metni boş".into(),
            ));
        }
        if body.len() > MAX_PRECEDENT_DOCUMENT_TEXT_BYTES {
            return Err(StorageError::PrecedentSource(format!(
                "çıkarılan metin {MAX_PRECEDENT_DOCUMENT_TEXT_BYTES} bayt sınırını aşıyor"
            )));
        }
        let mut hasher = Sha256::new();
        hasher.update(body.as_bytes());
        let body_hash = hex::encode(hasher.finalize());
        let char_count = i64::try_from(body.chars().count()).unwrap_or(i64::MAX);
        let mut notes = vec![
            "Metin kasadaki belgeden çıkarıldı (dosyanın kopyası değil); sayfa sınırları çift satır sonuyla ayrıldı."
                .to_string(),
        ];
        if ocr_pages > 0 {
            notes.push(format!(
                "{ocr_pages} sayfa OCR ile çıkarıldı; alıntı doğrulaması bu metne göre yapılır."
            ));
        }
        if empty_pages > 0 {
            notes.push(format!(
                "{empty_pages} sayfa metinsiz; birleştirmeye alınmadı."
            ));
        }
        if run.status == "partial" {
            notes.push("Ayrıştırma kısmi (partial); eksik sayfa olabilir.".to_string());
        }

        let existing: Option<String> = self
            .conn()
            .query_row(
                "SELECT id FROM precedent_versions WHERE precedent_id=?1 AND body_hash=?2 LIMIT 1",
                rusqlite::params![precedent_id, body_hash],
                |row| row.get(0),
            )
            .optional()?;
        let written = existing.is_none();
        if !written {
            notes.push(
                "Aynı metin (aynı SHA-256) bu emsalde zaten kayıtlı; yeni sürüm yazılmadı."
                    .to_string(),
            );
        }
        let version = if let Some(id) = existing {
            self.get_precedent_version(&id)?
                .ok_or(StorageError::NotFound)?
        } else {
            let inserted = self.insert_precedent_version(
                precedent_id,
                &body,
                &body_hash,
                char_count,
                "document",
                Some(version_id),
                None,
            )?;
            // Hangi koşudan geldiği denetimde kalsın; metin denetime yazılmaz.
            self.append_audit(
                "precedent_version",
                Some(&inserted.id),
                "text_from_document",
                "local-user",
                &serde_json::json!({
                    "documentVersionId": version_id,
                    "parseRunId": run.id,
                    "pages": i64::try_from(pages.len()).unwrap_or(i64::MAX),
                    "ocrPages": ocr_pages,
                    "emptyPages": empty_pages,
                    "charCount": char_count,
                }),
            )?;
            inserted
        };
        Ok(PrecedentDocumentText {
            version,
            parse_run_id: run.id,
            engine: run.engine,
            parse_status: run.status,
            pages: i64::try_from(pages.len()).unwrap_or(i64::MAX),
            ocr_pages,
            empty_pages,
            char_count,
            written,
            notes,
        })
    }

    pub fn get_precedent_version(
        &self,
        id: &str,
    ) -> Result<Option<PrecedentVersionRow>, StorageError> {
        let mut stmt = self.conn().prepare(
            "SELECT id,precedent_id,document_version_id,acquired_at,source_kind,body_hash,verification_state,text_char_count,
                    (full_text IS NOT NULL AND length(full_text)>0),identity_conflict,conflict_with_version_id
             FROM precedent_versions WHERE id=?1",
        )?;
        Ok(stmt.query_row([id], map_version).optional()?)
    }

    /// Emsalin tam metin sürümleri; en yeni önce. Metin gövdesi dönmez.
    pub fn precedent_versions(
        &self,
        precedent_id: &str,
    ) -> Result<Vec<PrecedentVersionRow>, StorageError> {
        let mut stmt = self.conn().prepare(
            "SELECT id,precedent_id,document_version_id,acquired_at,source_kind,body_hash,verification_state,text_char_count,
                    (full_text IS NOT NULL AND length(full_text)>0),identity_conflict,conflict_with_version_id
             FROM precedent_versions WHERE precedent_id=?1
             ORDER BY acquired_at DESC, id DESC",
        )?;
        let rows = stmt.query_map([precedent_id], map_version)?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    /// Metin içi alıntıyı emsalin **en yeni tam metninde**, bulunamazsa
    /// **eski tam metin sürümlerinde** doğrular (F12-T05).
    ///
    /// Katman sırası belge tarafıyla (`intext_quotes`) aynıdır: her katman için
    /// önce güncel sürüm, sonra eski sürümler yeniden eskiye. Böylece eski
    /// sürümdeki birebir eşleşme, günceldeki zayıf (boşluk/harf/tire)
    /// eşleşmesini yener; aynı katmanda güncel sürüm kazanır.
    ///
    /// Yalnız okuma yapar; sonuç kaydı ayrı atıf kontrolüdür. Tam metin yoksa
    /// `not_checked` döner — bu “uydurulmuş” demek değildir.
    pub fn verify_precedent_quote(
        &self,
        precedent_id: &str,
        quote: &str,
    ) -> Result<QuoteVerification, StorageError> {
        if self.get_precedent(precedent_id)?.is_none() {
            return Err(StorageError::NotFound);
        }
        let quote = quote.trim();
        let quote_chars = quote.chars().count();
        let mut result = QuoteVerification {
            precedent_id: precedent_id.to_string(),
            version_id: None,
            state: "not_checked".into(),
            method: None,
            matched_start: None,
            matched_length: None,
            occurrences: 0,
            reason: None,
            versions_scanned: 0,
            historical_versions_scanned: 0,
            found_in_old_version: false,
            historical_truncated: false,
            quote: quote.to_string(),
            checked_at: now_iso(),
        };
        if quote_chars < MIN_QUOTE_CHARS {
            result.reason = Some("quote_too_short".into());
            return Ok(result);
        }
        let (scopes, truncated) = self.quote_scopes(precedent_id)?;
        if scopes.is_empty() {
            result.reason = Some("no_full_text".into());
            return Ok(result);
        }
        result.historical_truncated = truncated;
        // Bulunamazsa "hangi metne baktık" sorusunun cevabı güncel sürüm olur.
        result.version_id = Some(scopes[0].version_id.clone());
        match find_quote_in_scopes(&scopes, quote, quote_chars, 1) {
            Some(hit) => {
                result.state = "match".into();
                result.method = Some(hit.method.into());
                result.matched_start = hit.positions.first().map(|(start, _)| *start);
                result.matched_length = hit.positions.first().map(|(_, span)| *span);
                result.occurrences = hit.occurrences;
                result.version_id = Some(hit.version_id);
                result.found_in_old_version = !hit.is_current;
                result.versions_scanned = i64::try_from(hit.versions_scanned).unwrap_or(i64::MAX);
                result.historical_versions_scanned =
                    i64::try_from(hit.historical_versions_scanned).unwrap_or(i64::MAX);
                Ok(result)
            }
            None => {
                result.state = "mismatch".into();
                result.reason = Some("not_found".into());
                result.versions_scanned = i64::try_from(scopes.len()).unwrap_or(i64::MAX);
                result.historical_versions_scanned =
                    i64::try_from(scopes.len().saturating_sub(1)).unwrap_or(i64::MAX);
                Ok(result)
            }
        }
    }

    /// Doğrulamada taranacak tam metin kapsamları: en yeni metinli sürüm
    /// `is_current=true`, ardından eski sürümler yeniden eskiye
    /// `MAX_HISTORICAL_VERSIONS_PER_PRECEDENT` ile sınırlı. İkinci dönüş
    /// değeri, sınır yüzünden taranmayan sürüm olup olmadığını söyler.
    ///
    /// `intext_quotes::check_in_text_quotes_in_precedent` de bu seçimi kullanır.
    pub(crate) fn quote_scopes(
        &self,
        precedent_id: &str,
    ) -> Result<(Vec<TextScope>, bool), StorageError> {
        let mut stmt = self.conn().prepare(
            "SELECT id, full_text FROM precedent_versions
              WHERE precedent_id=?1 AND full_text IS NOT NULL AND length(trim(full_text))>0
              ORDER BY acquired_at DESC, id DESC",
        )?;
        let rows = stmt.query_map([precedent_id], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?;
        let mut scopes: Vec<TextScope> = Vec::new();
        let mut truncated = false;
        for row in rows {
            let (version_id, text) = row?;
            if scopes.is_empty() {
                scopes.push(TextScope {
                    version_id,
                    is_current: true,
                    text,
                });
            } else if scopes.len() <= MAX_HISTORICAL_VERSIONS_PER_PRECEDENT {
                scopes.push(TextScope {
                    version_id,
                    is_current: false,
                    text,
                });
            } else {
                truncated = true;
            }
        }
        Ok((scopes, truncated))
    }

    /// Bibliyografik künye (F12-T12): künye alanları, kaynak bağlantısı ve
    /// erişim tarihi. Eksik alan **tahmin edilmez**; `missing` listesinde
    /// görünür. Erişim tarihi varsa en yeni tam metin sürümünün edinim
    /// zamanından, yoksa künye kaydının oluşturulma zamanından alınır ve
    /// hangisinin kullanıldığı `access_basis` ile söylenir.
    pub fn precedent_bibliography(
        &self,
        precedent_id: &str,
    ) -> Result<PrecedentBibliography, StorageError> {
        let precedent = self
            .get_precedent(precedent_id)?
            .ok_or(StorageError::NotFound)?;
        let mut missing: Vec<String> = Vec::new();
        let mut warnings: Vec<String> = Vec::new();

        let mut head = precedent.court.trim().to_string();
        if let Some(chamber) = non_empty(precedent.chamber.as_deref()) {
            head = format!("{head} {chamber}");
        }
        let mut parts = vec![head];

        match non_empty(precedent.decision_date.as_deref()) {
            Some(raw) => match iso_to_tr_date(raw) {
                Some(short) => parts.push(short),
                None => {
                    parts.push(raw.to_string());
                    warnings.push(format!(
                        "Tarih ISO (YYYY-AA-GG) biçiminde değil: “{raw}” olduğu gibi yazıldı."
                    ));
                }
            },
            None => missing.push("karar tarihi".into()),
        }
        match non_empty(precedent.docket_no.as_deref()) {
            Some(docket) => parts.push(format!("E. {docket}")),
            None => missing.push("esas numarası".into()),
        }
        match non_empty(precedent.decision_no.as_deref()) {
            Some(decision) => parts.push(format!("K. {decision}")),
            None => missing.push("karar numarası".into()),
        }
        if let Some(application) = non_empty(precedent.application_no.as_deref()) {
            parts.push(format!("B. No: {application}"));
        }
        match non_empty(precedent.title.as_deref()) {
            Some(title) => parts.push(format!("“{title}”")),
            None => missing.push("başlık".into()),
        }

        let (accessed_raw, access_basis) = match self
            .conn()
            .query_row(
                "SELECT acquired_at FROM precedent_versions
                  WHERE precedent_id=?1 AND full_text IS NOT NULL AND length(trim(full_text))>0
                  ORDER BY acquired_at DESC, id DESC LIMIT 1",
                [precedent_id],
                |row| row.get::<_, String>(0),
            )
            .optional()?
        {
            Some(stamp) => (stamp, "version"),
            None => (precedent.created_at.clone(), "record"),
        };
        let accessed_at = iso_to_tr_date(&accessed_raw)
            .unwrap_or_else(|| accessed_raw.chars().take(10).collect::<String>());
        if access_basis == "record" {
            warnings.push(
                "Tam metin edinimi yok; erişim tarihi olarak künye kaydının oluşturulma zamanı kullanıldı."
                    .into(),
            );
        }

        let source_url = non_empty(precedent.source_url.as_deref()).map(str::to_string);
        let mut text = parts.join(", ");
        match &source_url {
            Some(url) => text.push_str(&format!(". Kaynak: {url} (erişim: {accessed_at})")),
            None => missing.push("kaynak bağlantısı".into()),
        }
        if !missing.is_empty() {
            warnings.insert(
                0,
                format!(
                    "Künye eksik: {}. Eksik alan tahmin edilmedi.",
                    missing.join(", ")
                ),
            );
        }
        let with_text: i64 = self.conn().query_row(
            "SELECT count(*) FROM precedent_versions
              WHERE precedent_id=?1 AND full_text IS NOT NULL AND length(trim(full_text))>0",
            [precedent_id],
            |row| row.get(0),
        )?;
        Ok(PrecedentBibliography {
            precedent_id: precedent.id,
            text,
            missing,
            warnings,
            source_url,
            accessed_at,
            access_basis: access_basis.into(),
            has_full_text: with_text > 0,
        })
    }

    /// Emsal kütüphanesi araması (F12-T10).
    ///
    /// **Kapsam ayrımı:** yalnız emsal kayıtlarının en yeni tam metni ve künye
    /// numaraları taranır. Aktif dosyanın belge segmentleri (`text_segments`)
    /// bu sorguya hiç girmez; dönen `scope` her zaman `precedent_library` olur.
    /// Metin gövdesi dışarı çıkmaz — yalnız eşleşme çevresinden pencere.
    pub fn search_precedents(
        &self,
        query: &PrecedentSearchQuery,
    ) -> Result<PrecedentSearchPage, StorageError> {
        let resolved = SearchQuery {
            text: query.text.clone(),
            mode: query.mode,
        }
        .resolve()?;
        if resolved.text.trim().is_empty() {
            return Err(StorageError::SearchQuery("arama metni boş".into()));
        }
        let limit = query
            .limit
            .unwrap_or(DEFAULT_PRECEDENT_SEARCH_LIMIT)
            .clamp(1, MAX_PRECEDENT_SEARCH_LIMIT);
        let matcher = SearchMatcher::new(&resolved.text, resolved.mode, resolved.docket.clone());
        // Künye alanı rolü adıyla belli eder (esas/karar/başvuru); metadata
        // karşılaştırmasında E./K. rolü aranmaz — yalnız yıl + numara.
        let metadata_docket = resolved.docket.as_ref().map(|docket| DocketNumber {
            year: docket.year.clone(),
            number: docket.number.clone(),
            role: None,
        });
        // Tam metni olmayan kayıt **sessizce atlanmaz**; sayısı ayrıca bildirilir.
        let without_text: i64 = self.conn().query_row(
            "SELECT count(*) FROM precedents p
              WHERE NOT EXISTS (
                    SELECT 1 FROM precedent_versions v
                     WHERE v.precedent_id=p.id
                       AND v.full_text IS NOT NULL AND length(trim(v.full_text))>0)",
            [],
            |row| row.get(0),
        )?;
        let mut stmt = self.conn().prepare(
            "SELECT p.id,p.court,p.chamber,p.docket_no,p.decision_no,p.application_no,
                    p.decision_date,p.title,v.id,v.acquired_at,v.source_kind,v.full_text
               FROM precedents p
               JOIN precedent_versions v ON v.id = (
                    SELECT id FROM precedent_versions
                     WHERE precedent_id=p.id
                       AND full_text IS NOT NULL AND length(trim(full_text))>0
                     ORDER BY acquired_at DESC, id DESC LIMIT 1)
              ORDER BY p.court, p.chamber, p.decision_date DESC, p.id",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok((
                PrecedentSearchSeed {
                    precedent_id: row.get(0)?,
                    court: row.get(1)?,
                    chamber: row.get(2)?,
                    docket_no: row.get(3)?,
                    decision_no: row.get(4)?,
                    application_no: row.get(5)?,
                    decision_date: row.get(6)?,
                    title: row.get(7)?,
                    version_id: row.get(8)?,
                    acquired_at: row.get(9)?,
                    source_kind: row.get(10)?,
                },
                row.get::<_, String>(11)?,
            ))
        })?;
        let mut hits: Vec<PrecedentSearchHit> = Vec::new();
        let mut scanned = 0i64;
        let mut matched = 0i64;
        let mut scratch = MatchScratch::default();
        for row in rows {
            let (seed, full_text) = row?;
            scanned += 1;
            let normalized = dim_evidence::normalize(&full_text);
            let text_match = matcher.matches(Some(&full_text), Some(&normalized), &mut scratch);
            let metadata_match = resolved.mode == SearchMode::Docket
                && metadata_docket.as_ref().is_some_and(|docket| {
                    [
                        seed.docket_no.as_deref(),
                        seed.decision_no.as_deref(),
                        seed.application_no.as_deref(),
                    ]
                    .into_iter()
                    .flatten()
                    .any(|value| docket_match(value, docket))
                });
            if !(text_match || metadata_match) {
                continue;
            }
            matched += 1;
            if hits.len() >= usize::try_from(limit).unwrap_or(usize::MAX) {
                continue;
            }
            let position = if text_match {
                locate_in_text(&full_text, &resolved.text, resolved.mode)
            } else {
                None
            };
            let (snippet, snippet_start) =
                snippet_window(&full_text, position.map(|(start, _)| start));
            hits.push(PrecedentSearchHit {
                precedent_id: seed.precedent_id,
                court: seed.court,
                chamber: seed.chamber,
                docket_no: seed.docket_no,
                decision_no: seed.decision_no,
                decision_date: seed.decision_date,
                title: seed.title,
                version_id: seed.version_id,
                acquired_at: seed.acquired_at,
                source_kind: seed.source_kind,
                snippet,
                snippet_start,
                match_start: position.map(|(start, _)| start),
                match_length: position.map(|(_, length)| length),
                match_source: if text_match { "full_text" } else { "metadata" }.into(),
            });
        }
        let truncated = matched > i64::from(limit);
        let mut notes = vec![
            "Kapsam yalnız emsal kütüphanesidir; aktif dosyanın belgeleri bu aramada taranmaz."
                .to_string(),
        ];
        if without_text > 0 {
            notes.push(format!(
                "{without_text} emsalin tam metni yok; bu kayıtlar metin aramasında taranmadı. \
                 Esas/karar numarasıyla arayın."
            ));
        }
        if truncated {
            notes.push(format!(
                "{matched} eşleşmeden ilk {limit} tanesi gösteriliyor."
            ));
        }
        if matched == 0 {
            notes.push(
                "Emsal kütüphanesinde eşleşme yok. Bu bir “karar yok” hükmü değildir; \
                 dosya belgelerinde aramak için kapsamı değiştirin."
                    .into(),
            );
        }
        Ok(PrecedentSearchPage {
            scope: PRECEDENT_SEARCH_SCOPE.to_string(),
            mode: resolved.mode.tag().to_string(),
            query: query.text.trim().to_string(),
            resolved_query: resolved.text.clone(),
            hits,
            scanned,
            matched,
            without_text,
            limit,
            truncated,
            notes,
        })
    }
}

/// Kütüphane aramasının kapsam etiketi; arayüz ve testler bunu kullanır.
pub const PRECEDENT_SEARCH_SCOPE: &str = "precedent_library";
pub const MAX_PRECEDENT_SEARCH_LIMIT: u32 = 50;
const DEFAULT_PRECEDENT_SEARCH_LIMIT: u32 = 25;
/// Eşleşme penceresi: 240 karakter, eşleşmeden önce en çok 60 karakter bağlam.
const SNIPPET_WINDOW: usize = 240;
const SNIPPET_LEAD: usize = 60;

struct PrecedentSearchSeed {
    precedent_id: String,
    court: String,
    chamber: Option<String>,
    docket_no: Option<String>,
    decision_no: Option<String>,
    application_no: Option<String>,
    decision_date: Option<String>,
    title: Option<String>,
    version_id: String,
    acquired_at: String,
    source_kind: String,
}

/// Eşleşmenin metindeki yerini bulur: birebir → boşluk sadeleştirmesi →
/// Türkçe katlama + **kesme işareti eşitlemesi** (F12-T14s; `Anayasa'nın`
/// sorgusu `Anayasa’nın` metninde konumuyla bulunur) → **belirteç köprüsü**
/// (F12-T14t; `İfade`/`Esnek` eşleştiricisi belirteçleri bitişik sayar ve
/// araya noktalama girebilir) → **satır sonu tiresi** (F12-T14u; `bedel-\nlini`
/// tek belirteç olarak arandığında birleştirilir). Bulunamazsa `None`;
/// **konum uydurulmaz**. `Tam` kipi noktalamaya duyarlı kalır: köprü ve
/// birleştirme katmanları yalnız belirteç kiplerinde çalışır (F15 #35/#36).
///
/// F12-T14w: dosya araması da **aynı** konumlayıcıyı okur (ikinci uygulama
/// yok). İlk üç katman **sözcük başı çapasına** uyar (`anchored_find`):
/// doğrulayıcı `Tam` kipinde çapasız alt dizeyi kabul etmez, `İfade`/`Esnek`
/// de belirteç sınırında eşleşir — konum aynı kuralı uygulamazsa başka bir
/// geçişi (ör. `kiraathane` içindeki `kira`) işaretlerdi.
/// F12-T14ac: metin ya da iğne **görünmez biçim karakteri** taşıyorsa
/// (`U+00AD`, `U+200B`, `U+200C`, `U+200D`, `U+2060`, `U+FEFF` — PDF/DOCX
/// metin katmanı ve pano artefaktı) ikisi de bir kez ayıklanır, konum katmanı
/// temiz metinde çalışır ve sonuç **kaynak** karakter aralığına geri eşlenir;
/// görünmez karakter eşleşmenin içinde kaldığı için uzunluk onu kapsar.
pub(crate) fn locate_in_text(text: &str, needle: &str, mode: SearchMode) -> Option<(i64, i64)> {
    let needle = needle.trim();
    if needle.is_empty() {
        return None;
    }
    let has_invisible = |value: &str| value.chars().any(crate::parsing::is_invisible_format);
    if !has_invisible(text) && !has_invisible(needle) {
        return locate_in_text_plain(text, needle, mode);
    }
    let (clean_text, map) = crate::parsing::strip_invisible_for_location(text);
    // F12-T14ao: kırılma işaretleri iğnede de korunur; dehyphenate katmanı
    // satır sonuyla birleşmeyi bunlar üzerinden kurar.
    let clean_needle: String = needle
        .chars()
        .filter(|ch| {
            !crate::parsing::is_invisible_format(*ch)
                || crate::parsing::is_invisible_break_marker(*ch)
        })
        .collect();
    let clean_needle = clean_needle.trim();
    if clean_needle.is_empty() || map.is_empty() {
        return None;
    }
    let (start, length) = locate_in_text_plain(&clean_text, clean_needle, mode)?;
    let start = usize::try_from(start).ok()?;
    let length = usize::try_from(length).ok()?;
    if length == 0 {
        return None;
    }
    let source_start = *map.get(start)?;
    let last = start.checked_add(length)?.checked_sub(1)?;
    let source_end = map.get(last).map(|index| index + 1)?;
    Some((
        i64::try_from(source_start).ok()?,
        i64::try_from(source_end.saturating_sub(source_start)).ok()?,
    ))
}

/// `locate_in_text`in görünmez karakter ayıklaması **yapmayan** çekirdeği;
/// katmanların tek uygulaması burada durur.
fn locate_in_text_plain(text: &str, needle: &str, mode: SearchMode) -> Option<(i64, i64)> {
    let needle = needle.trim();
    if needle.is_empty() {
        return None;
    }
    let length = i64::try_from(needle.chars().count()).unwrap_or(i64::MAX);
    // `İfade` kipi tam belirteç ister: alt dize katmanı bir belirtecin yalnız
    // başını bulursa (`kiraathane` içindeki `kira`) eşleşme değildir.
    let whole_token = mode == SearchMode::Phrase;
    if let Some(byte) = crate::parsing::anchored_find_with(text, needle, whole_token) {
        let start = char_offset(text, byte);
        // F12-T14ah: birebir katmanın uzunluğu iğnenin karakter sayısıdır;
        // sondaki birleşen işaretler kaynakta aynı kümeye aittir.
        return Some((start, extend_over_cluster(text, start, length)));
    }
    let haystack = collapse_ws_with_map(text);
    let wanted = collapse_ws_with_map(needle);
    if !wanted.text.is_empty() {
        if let Some(at) =
            crate::parsing::anchored_find_with(&haystack.text, &wanted.text, whole_token)
        {
            // F12-T14ai: uzunluk **kaynak aralığından** gelir — katlanan
            // boşluk kaynakta birden çok karakter olabilir (T14ah sonrası
            // kalan kopya: sadeleştirilmiş koordinat son harfi düşürüyordu).
            if let Some(span) = mapped_span(&haystack, at, wanted.text.len()) {
                return Some(span);
            }
        }
    }
    // F12-T14ab: `Tam`/`İfade` doğrulayıcısı ligatürü açar (`taraﬂar` ↔
    // `taraflar`) — konum da açar; uzunluk **kaynak** aralığından gelir
    // (ligatür tek glif, 7 karakter). Harf sadeleştirmesi yok.
    let haystack = fold_ws_with_map(text);
    let wanted = fold_ws_with_map(needle);
    if !wanted.text.is_empty() {
        if let Some(at) =
            crate::parsing::anchored_find_with(&haystack.text, &wanted.text, whole_token)
        {
            if let Some(span) = mapped_span(&haystack, at, wanted.text.len()) {
                return Some(span);
            }
        }
    }
    let haystack = turkish_fold_with_map(text);
    let wanted = turkish_fold_with_map(needle);
    if !wanted.text.is_empty() {
        if let Some(at) =
            crate::parsing::anchored_find_with(&haystack.text, &wanted.text, whole_token)
        {
            // F12-T14ai: uzunluk **kaynak aralığından** gelir; katlanmış
            // harfin/boşluğun kaynak uzunluğu sadeleştirilmiş uzunluktan
            // farklı olabilir (kalan kopya kapandı).
            if let Some(span) = mapped_span(&haystack, at, wanted.text.len()) {
                return Some(span);
            }
        }
    }
    match mode {
        // `İfade`: belirteçler aynı sırada ve bitişik; araya noktalama girebilir,
        // son belirteç **tam** olmalı.
        SearchMode::Phrase => {
            let lowered = turkish_lower_with_map(text);
            if let Some(position) = locate_token_sequence(&lowered, &exact_tokens(needle), false) {
                return Some(position);
            }
            // F12-T14u: tek belirteç içindeki satır sonu tiresi
            // (`bedel-\nlini` ↔ `bedellini`); harfler korunur.
            if !crate::parsing::may_dehyphenate(text) {
                return None;
            }
            locate_token_sequence(
                &dehyphenate_turkish_with_map(text),
                &exact_tokens(needle),
                false,
            )
        }
        // `Esnek`: aynı belirteç kuralı + son belirteç önek olabilir
        // (`itiraz` → `itirazın`); konum eşleşen tam belirteci kapsar.
        SearchMode::Flexible => {
            if let Some(position) =
                locate_token_sequence(&normalize_with_map(text), &fold_tokens(needle), true)
            {
                return Some(position);
            }
            // F12-T14u: `Esnek` harf sadeleştirmesiyle birlikte.
            if !crate::parsing::may_dehyphenate(text) {
                return None;
            }
            locate_token_sequence(&dehyphenate_with_map(text), &fold_tokens(needle), true)
        }
        _ => None,
    }
}

/// Türkçe küçük harf (tek karakter): `İ`→`i`, `I`→`ı`; diğerleri Unicode
/// küçük harf. Ligatür açma ve harf sadeleştirmesi **burada değildir** —
/// `Tam`/`İfade` harfleri korur (`fold_char` sadeleştirir, o `normalize` yolu).
fn turkish_lower_char(ch: char) -> char {
    match ch {
        'İ' => 'i',
        'I' => 'ı',
        _ => ch.to_lowercase().next().unwrap_or(ch),
    }
}

/// `parsing::turkish_lower`ın konum eşlemeli karşılığı (F12-T14t): `İ`→`i`,
/// `I`→`ı`, diğerleri Unicode küçük harf. Çok karaktere açılan küçük harfte
/// üretilen her karakter aynı kaynak indeksini taşır; konum eşlemesi korunur.
/// F12-T14ab: ligatür (`ﬁ`/`ﬂ`) **iki harfe** açılır, ikisi de aynı kaynak
/// indeksini taşır — `taraﬂar` eşleşmesinin kaynak aralığı 7 karakterdir.
fn turkish_lower_with_map(input: &str) -> MappedText {
    let mut out = String::with_capacity(input.len());
    let mut map = Vec::with_capacity(input.len());
    for (ch, index) in composed_pairs(input) {
        if let Some(expansion) = ligature_expansion(ch) {
            for letter in expansion.chars() {
                out.push(letter);
                map.push(index);
            }
            continue;
        }
        out.push(turkish_lower_char(ch));
        map.push(index);
    }
    mapped_text(input, out, map)
}

/// `parsing::fold_ws`in konum eşlemeli karşılığı (F12-T14ab): Türkçe küçük
/// harf + **kesme işareti eşitlemesi** + **ligatür açma**, boşluklar teklenir;
/// harfler **sadeleştirilmez**. `Tam`/`İfade` doğrulayıcısının kuralıdır; bu
/// yüzden harf sadeleştiren `turkish_fold_with_map` katmanından **önce**
/// denenir ve uzunluk kaynak aralığından (`mapped_span`) gelir.
fn fold_ws_with_map(input: &str) -> MappedText {
    let mut out = String::with_capacity(input.len());
    let mut map = Vec::with_capacity(input.len());
    let mut last_space = false;
    for (ch, index) in composed_pairs(input) {
        if let Some(expansion) = ligature_expansion(ch) {
            for letter in expansion.chars() {
                out.push(letter);
                map.push(index);
            }
            last_space = false;
            continue;
        }
        let mapped = fold_apostrophe(turkish_lower_char(ch));
        if mapped.is_whitespace() {
            if !last_space && !out.is_empty() {
                out.push(' ');
                map.push(index);
            }
            last_space = true;
        } else {
            out.push(mapped);
            map.push(index);
            last_space = false;
        }
    }
    while out.ends_with(' ') {
        out.pop();
        map.pop();
    }
    mapped_text(input, out, map)
}

/// Mapped metnin alfanümerik belirteç aralıkları (**karakter** indeksi) ve
/// belirteç metinleri. Sınır kuralı eşleştiricinin `token_spans` kuralıyla
/// aynıdır: alfanümerik olmayan her karakter ayırıcıdır.
fn mapped_tokens(mapped: &MappedText) -> (Vec<(usize, usize)>, Vec<String>) {
    let chars: Vec<char> = mapped.text.chars().collect();
    let mut spans: Vec<(usize, usize)> = Vec::new();
    let mut tokens: Vec<String> = Vec::new();
    let mut start: Option<usize> = None;
    for (index, ch) in chars.iter().enumerate() {
        // F12-T14af: birleşen işaret belirteci bölmez (savunma katmanı;
        // katman çıktıları zaten birleşiktir).
        if crate::parsing::is_composable_mark(*ch) {
            continue;
        }
        if ch.is_alphanumeric() {
            if start.is_none() {
                start = Some(index);
            }
        } else if let Some(begin) = start.take() {
            spans.push((begin, index));
            tokens.push(chars[begin..index].iter().collect());
        }
    }
    if let Some(begin) = start {
        spans.push((begin, chars.len()));
        tokens.push(chars[begin..].iter().collect());
    }
    (spans, tokens)
}

/// Belirteç dizisi metinde **bitişik** geçiyor mu? Aradaki karakterler
/// serbesttir (tire, virgül, eğik çizgi, tırnak, satır sonu…). `prefix_last`
/// ise son iğne belirteci samanlık belirtecinin öneki olabilir (`Esnek`
/// kipinin kuralı). Konum, ilk belirtecin başından son belirtecin sonuna
/// kadar **kaynak** aralığıdır — aradaki noktalama uzunluğa dahildir
/// (`matched_length` = kaynak aralığı kuralı); uydurma yok.
fn locate_token_sequence(
    mapped: &MappedText,
    needle_tokens: &[String],
    prefix_last: bool,
) -> Option<(i64, i64)> {
    if needle_tokens.is_empty() {
        return None;
    }
    let (spans, tokens) = mapped_tokens(mapped);
    if needle_tokens.len() > spans.len() {
        return None;
    }
    let last = needle_tokens.len() - 1;
    for start in 0..=(spans.len() - needle_tokens.len()) {
        let matched = needle_tokens.iter().enumerate().all(|(offset, want)| {
            let token = &tokens[start + offset];
            if prefix_last && offset == last {
                token.starts_with(want.as_str())
            } else {
                token == want
            }
        });
        if !matched {
            continue;
        }
        let first = spans[start].0;
        let end = spans[start + last].1;
        let source_start = *mapped.map.get(first)?;
        // F12-T14ag: son belirteç ayrışmış (NFD) Türkçe harfle bitiyorsa
        // bitiş kaynak kümesinin sonudur; birleşen işaret uzunluğa dahildir.
        let source_end = *mapped.ends.get(end - 1)?;
        let length = i64::try_from(source_end.saturating_sub(source_start)).ok()?;
        return Some((i64::try_from(source_start).ok()?, length));
    }
    None
}

/// Eşleşme çevresinden pencere. Metnin tamamı arayüze gönderilmez.
/// F12-T14w: dosya araması da **aynı** pencere kuralını okur (kütüphaneyle
/// tek uygulama); eşleşme geç gelse bile pencere onu içerir.
pub(crate) fn snippet_window(text: &str, start: Option<i64>) -> (String, i64) {
    let chars: Vec<char> = text.chars().collect();
    let total = chars.len();
    let position = start
        .and_then(|value| usize::try_from(value).ok())
        .filter(|value| *value < total);
    let from = position.map_or(0, |pos| pos.saturating_sub(SNIPPET_LEAD));
    let to = (from + SNIPPET_WINDOW).min(total);
    let mut out = String::new();
    if from > 0 {
        out.push('…');
    }
    out.extend(chars[from..to].iter());
    if to < total {
        out.push('…');
    }
    (out, i64::try_from(from).unwrap_or(0))
}

fn non_empty(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|v| !v.is_empty())
}

/// Karar tarihi **ISO gün** olarak saklanır: v56 kapısı gerçek takvim günü
/// ister (`YYYY-AA-GG`) ve hukuki tarih gün taşır. Türkçe yazım burada
/// çevrilir — `GG.AA.YYYY`, `GG/AA/YYYY`, `YYYY/AA/GG` → `YYYY-AA-GG`.
/// **Sıra tahmin edilmez**: çözülemeyen değer olduğu gibi bırakılır ve şema
/// kapısı reddeder (fail-closed; toplu içe alma tarihi ham geçiriyor).
fn normalize_decision_date(raw: &str) -> String {
    let value = raw.trim();
    let parts: Vec<&str> = value.split(['.', '/']).collect();
    if parts.len() != 3 {
        return value.to_string();
    }
    let (day, month, year) = if parts[0].len() == 4 {
        (parts[2], parts[1], parts[0])
    } else if parts[2].len() == 4 {
        (parts[0], parts[1], parts[2])
    } else {
        return value.to_string();
    };
    let (Ok(day), Ok(month), Ok(year)) = (
        day.parse::<u32>(),
        month.parse::<u32>(),
        year.parse::<u32>(),
    ) else {
        return value.to_string();
    };
    format!("{year:04}-{month:02}-{day:02}")
}

/// `YYYY-AA-GG` → `GG.AA.YYYY`. Biçim tutmuyorsa `None` — tarih uydurulmaz.
fn iso_to_tr_date(raw: &str) -> Option<String> {
    let date = raw.trim().get(0..10)?;
    let bytes = date.as_bytes();
    if bytes[4] != b'-' || bytes[7] != b'-' {
        return None;
    }
    let year: u32 = date.get(0..4)?.parse().ok()?;
    let month: u32 = date.get(5..7)?.parse().ok()?;
    let day: u32 = date.get(8..10)?.parse().ok()?;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    Some(format!("{day:02}.{month:02}.{year:04}"))
}

fn map_precedent(row: &Row<'_>) -> rusqlite::Result<PrecedentRow> {
    let tags: String = row.get(9)?;
    let usage_basis: String = row.get(13)?;
    let redistribution: String = row.get(14)?;
    let terms_recorded_at: Option<String> = row.get(15)?;
    let terms_url: Option<String> = row.get(16)?;
    let terms_note: String = row.get(17)?;
    Ok(PrecedentRow {
        id: row.get(0)?,
        court: row.get(1)?,
        chamber: row.get(2)?,
        docket_no: row.get(3)?,
        decision_no: row.get(4)?,
        application_no: row.get(5)?,
        decision_date: row.get(6)?,
        title: row.get(7)?,
        source_url: row.get(8)?,
        user_tags: serde_json::from_str(&tags).unwrap_or_default(),
        legal_issue: row.get(10)?,
        completeness: row.get(11)?,
        created_at: row.get(12)?,
        // Ham sütun **iddiadır**; okura giden değer yeniden denetlenmiş hâlidir.
        redistribution_effective: crate::precedent_terms::effective_redistribution(
            &usage_basis,
            &redistribution,
            terms_url.as_deref(),
            &terms_note,
            terms_recorded_at.as_deref(),
        )
        .to_string(),
        usage_basis,
        redistribution,
        terms_recorded_at,
    })
}

fn map_check(row: &Row<'_>) -> rusqlite::Result<CitationCheckRow> {
    let reasons: String = row.get(10)?;
    Ok(CitationCheckRow {
        id: row.get(0)?,
        case_id: row.get(1)?,
        input_document_version_id: row.get(2)?,
        extracted_citation: row.get(3)?,
        candidate_precedent_id: row.get(4)?,
        identity_match: row.get(5)?,
        quote_match: row.get(6)?,
        quote_text: row.get(12)?,
        meaning_review: row.get(7)?,
        meaning_note: row.get(8)?,
        meaning_reviewed_at: row.get(9)?,
        reason_codes: serde_json::from_str(&reasons).unwrap_or_default(),
        created_at: row.get(11)?,
    })
}

fn map_version(row: &Row<'_>) -> rusqlite::Result<PrecedentVersionRow> {
    Ok(PrecedentVersionRow {
        id: row.get(0)?,
        precedent_id: row.get(1)?,
        document_version_id: row.get(2)?,
        acquired_at: row.get(3)?,
        source_kind: row.get(4)?,
        body_hash: row.get(5)?,
        verification_state: row.get(6)?,
        char_count: row.get(7)?,
        has_text: row.get::<_, i64>(8)? != 0,
        identity_conflict: row.get::<_, i64>(9)? != 0,
        conflict_with_version_id: row.get(10)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cases::{CaseKind, NewCase};
    use crate::{DatabaseKey, PrecedentInTextInput, SearchFilters};

    fn db() -> Database {
        Database::open_in_memory(&DatabaseKey::new([37u8; 32])).expect("db")
    }

    fn precedent(court: &str, docket: Option<&str>, decision: Option<&str>) -> NewPrecedent {
        NewPrecedent {
            court: court.into(),
            chamber: Some("1. Hukuk Dairesi".into()),
            docket_no: docket.map(str::to_string),
            decision_no: decision.map(str::to_string),
            application_no: None,
            decision_date: Some("2025-06-01".into()),
            title: Some("Kira alacağı".into()),
            source_url: Some("https://example.invalid/karar".into()),
            user_tags: vec!["kira".into(), "temerrut".into()],
            legal_issue: Some("Temerrüt".into()),
        }
    }

    #[test]
    fn completeness_depends_on_docket_and_decision() {
        let db = db();
        let complete = db
            .create_precedent(&precedent("Yargıtay", Some("2024/123"), Some("2025/456")))
            .expect("emsal");
        assert_eq!(complete.completeness, "complete");
        assert_eq!(complete.user_tags.len(), 2);

        let incomplete = db
            .create_precedent(&precedent("Yargıtay", Some("2024/123"), None))
            .expect("emsal");
        assert_eq!(incomplete.completeness, "incomplete");
    }

    #[test]
    fn court_is_required() {
        let db = db();
        assert!(db.create_precedent(&precedent("   ", None, None)).is_err());
    }

    /// v56: künye doğuşta **kanıtla tutarlı**, sonrasında **donmuş** olmalı.
    ///
    /// Ölçülen kusur (gerçek SQLite v55): 36 kusur yazımının **36'sı** kabul
    /// ediliyordu — `complete` rozeti numarasız doğabiliyor (aynı ekranda
    /// `missing` listesiyle çelişiyor), karar tarihi `dün` / `02.05.2025`
    /// olabiliyor (bibliyografi tarihi **olduğu gibi** yazıyor), etiketler
    /// bozuk JSON olabiliyor (okuyucu sessizce boşaltıyor) ve satır sonradan
    /// **başka karara** çevrilebiliyordu (nüsha yanlış künyeye bağlanır).
    /// Kullanım koşulu sütunları (`set_precedent_usage_terms`) bu kapının
    /// **dışında**: meşru yazma takılmamalı.
    #[test]
    fn precedent_identity_is_coherent_at_birth_and_frozen_afterwards() {
        let db = db();
        const AT: &str = "2026-01-01T00:00:00Z";
        const SQL: &str = "INSERT INTO precedents
               (id,court,chamber,docket_no,decision_no,application_no,decision_date,
                title,source_url,user_tags,legal_issue,completeness,created_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13)";
        type Row = (
            String,
            String,
            Option<String>,
            Option<String>,
            Option<String>,
            Option<String>,
            Option<String>,
            Option<String>,
            Option<String>,
            String,
            Option<String>,
            String,
            String,
        );
        let base = |id: &str| -> Row {
            (
                id.into(),
                "Yargıtay".into(),
                Some("7. Hukuk Dairesi".into()),
                Some("2024/7".into()),
                Some("2025/8".into()),
                None,
                Some("2025-05-02".into()),
                Some("Emsal A".into()),
                Some("https://example.invalid/karar".into()),
                "[]".into(),
                Some("Kira".into()),
                "complete".into(),
                AT.into(),
            )
        };
        let write = |row: &Row| {
            db.conn()
                .execute(
                    SQL,
                    rusqlite::params![
                        row.0, row.1, row.2, row.3, row.4, row.5, row.6, row.7, row.8, row.9,
                        row.10, row.11, row.12
                    ],
                )
                .map_err(StorageError::from)
        };

        // --- doğum kusurları: her biri **tek** cümleyi taşırır -----------------
        let mut attacks: Vec<(&str, _)> = Vec::new();
        let mut row = base("p-id");
        row.0 = String::new();
        attacks.push(("boş kimlik", row));
        let mut row = base("p-court");
        row.1 = String::new();
        attacks.push(("boş mahkeme", row));
        let mut row = base("p-court-space");
        row.1 = "   ".into();
        attacks.push(("yalnız boşluk mahkeme", row));
        let mut row = base("p-court-pad");
        row.1 = " Yargıtay ".into();
        attacks.push(("kırpılmamış mahkeme", row));
        let mut row = base("p-comp-1");
        row.3 = None;
        row.4 = None;
        attacks.push(("rozet yalanı: complete + iki numara NULL", row));
        let mut row = base("p-comp-2");
        row.4 = None;
        attacks.push(("rozet yalanı: complete + karar no yok", row));
        let mut row = base("p-comp-3");
        row.11 = "incomplete".into();
        attacks.push(("rozet eksik-beyanı: incomplete + iki numara dolu", row));
        for (index, raw) in [
            "dün",
            "02.05.2025",
            "2026-02-30",
            "2023-02-29",
            "2026-1-5",
            "2026-05-02T12:00:00Z",
        ]
        .into_iter()
        .enumerate()
        {
            let mut row = base(&format!("p-date-{index}"));
            row.6 = Some(raw.into());
            attacks.push(("karar tarihi takvim günü değil", row));
        }
        let mut row = base("p-chamber-space");
        row.2 = Some("   ".into());
        attacks.push(("daire yalnız boşluk", row));
        let mut row = base("p-chamber-empty");
        row.2 = Some(String::new());
        attacks.push(("daire boş metin", row));
        let mut row = base("p-chamber-pad");
        row.2 = Some(" 7. Hukuk ".into());
        attacks.push(("daire kırpılmamış", row));
        let mut row = base("p-decision-pad");
        row.4 = Some(" 2025/8 ".into());
        attacks.push(("karar no kırpılmamış", row));
        let mut row = base("p-tags-bad");
        row.9 = "bozuk".into();
        attacks.push(("etiket bozuk JSON", row));
        let mut row = base("p-tags-obj");
        row.9 = "{\"a\":1}".into();
        attacks.push(("etiket nesne", row));
        let mut row = base("p-tags-num");
        row.9 = "[1,2]".into();
        attacks.push(("etiket sayı dizisi", row));
        let mut row = base("p-created-empty");
        row.12 = String::new();
        attacks.push(("boş created_at", row));
        let mut row = base("p-created-word");
        row.12 = "dün".into();
        attacks.push(("created_at 'dün'", row));
        let mut row = base("p-issue-space");
        row.10 = Some("   ".into());
        attacks.push(("konu yalnız boşluk", row));
        let mut row = base("p-title-pad");
        row.7 = Some(" Emsal A ".into());
        attacks.push(("başlık kırpılmamış", row));
        let mut row = base("p-url-pad");
        row.8 = Some(" https://example.invalid ".into());
        attacks.push(("kaynak url kırpılmamış", row));

        for (index, (name, row)) in attacks.iter().enumerate() {
            match write(row) {
                Err(err) => assert_eq!(
                    err.code(),
                    "E_DB_INTEGRITY",
                    "{index} {name}: beklenen kapı, gelen {err}"
                ),
                Ok(_) => panic!("{index} {name}: kapı yok — yazma kabul edildi"),
            }
        }

        // --- meşru doğumlar kapıdan geçer ------------------------------------
        let full = db
            .create_precedent(&precedent("Yargıtay", Some("2024/7"), Some("2025/8")))
            .expect("tam künye");
        assert_eq!(full.completeness, "complete");
        assert_eq!(full.user_tags.len(), 2);
        let mut minimal_input = precedent("Danıştay", None, None);
        minimal_input.decision_date = None;
        let minimal = db.create_precedent(&minimal_input).expect("eksik künye");
        assert_eq!(minimal.completeness, "incomplete");
        assert_eq!(minimal.decision_date, None);
        // Türkçe tarih yazımı ISO güne çevrilir (sıra tahmini yok).
        let mut turkish = precedent("Yargıtay", Some("2024/9"), Some("2025/9"));
        turkish.decision_date = Some("02.05.2025".into());
        let normalized = db.create_precedent(&turkish).expect("TR tarih");
        assert_eq!(normalized.decision_date.as_deref(), Some("2025-05-02"));
        assert!(db
            .precedent_bibliography(&normalized.id)
            .expect("künye")
            .text
            .contains("02.05.2025"));
        // Artık yıl gerçek gündür.
        let mut leap = precedent("Yargıtay", Some("2024/10"), Some("2025/10"));
        leap.decision_date = Some("2024-02-29".into());
        assert!(db.create_precedent(&leap).is_ok());
        // Çözülemeyen tarih **uydurulmaz**: yazma kapıda durur.
        let mut broken = precedent("Yargıtay", Some("2024/11"), Some("2025/11"));
        broken.decision_date = Some("dün".into());
        let rejected = db.create_precedent(&broken).expect_err("tarih kapısı");
        assert_eq!(rejected.code(), "E_DB_INTEGRITY");

        // --- UPDATE saldırıları ----------------------------------------------
        let target = db
            .create_precedent(&precedent("Yargıtay", Some("2024/12"), Some("2025/12")))
            .expect("hedef");
        let updates = [
            ("mahkeme", "court='Danıştay'"),
            ("daire NULL", "chamber=NULL"),
            ("esas no", "docket_no='2024/99'"),
            ("karar no", "decision_no='2025/99'"),
            ("başvuru no", "application_no='2024/1'"),
            ("karar tarihi", "decision_date='2020-01-01'"),
            ("başlık", "title='Başka'"),
            ("kaynak url", "source_url='https://example.invalid/baska'"),
            ("etiketler", "user_tags='[\"x\"]'"),
            ("konu", "legal_issue='Başka'"),
            ("rozet", "completeness='incomplete'"),
            ("created_at", "created_at='2020-01-01T00:00:00Z'"),
            ("kimlik", "id='p-takas'"),
        ];
        for (name, set) in updates {
            let sql = format!("UPDATE precedents SET {set} WHERE id='{}'", target.id);
            match db.conn().execute(&sql, []).map_err(StorageError::from) {
                Err(err) => assert_eq!(err.code(), "E_DB_INTEGRITY", "{name}: {err}"),
                Ok(_) => panic!("{name}: kimlik sütunu çevrilebildi"),
            }
        }
        // Değişmeyen yazma takılmaz.
        db.conn()
            .execute(
                "UPDATE precedents SET court='Yargıtay',completeness='complete' WHERE id=?1",
                [&target.id],
            )
            .expect("no-op");
        // Kullanım koşulu sütunları bu kapının dışında — meşru yol çalışır.
        let terms = db
            .set_precedent_usage_terms(
                &target.id,
                &crate::SetUsageTermsInput {
                    usage_basis: "official_public".into(),
                    redistribution: "allowed".into(),
                    terms_url: Some("https://example.invalid/terms".into()),
                    terms_note: "Resmî Gazete".into(),
                },
            )
            .expect("koşul yazımı");
        assert_eq!(terms.redistribution, "allowed");
        assert_eq!(terms.redistribution_effective, "allowed");
        // Satır hiç değişmedi: künye alanları yerinde.
        let after = db.get_precedent(&target.id).expect("oku").expect("var");
        assert_eq!(after.court, "Yargıtay");
        assert_eq!(after.docket_no.as_deref(), Some("2024/12"));
    }

    #[test]
    fn case_specific_note_requires_existing_case() {
        let db = db();
        let p = db
            .create_precedent(&precedent("Yargıtay", Some("2024/1"), Some("2025/2")))
            .expect("emsal");
        let note = db
            .create_precedent_note(
                &p.id,
                &NewPrecedentNote {
                    case_id_optional: None,
                    useful_passage_anchor: None,
                    similarity_note: "benzer".into(),
                    distinguishing_note: "farklı".into(),
                    user_conclusion: "kullanılabilir".into(),
                },
            )
            .expect("not");
        assert!(note.case_id_optional.is_none());

        assert!(db
            .create_precedent_note(
                &p.id,
                &NewPrecedentNote {
                    case_id_optional: Some("olmayan-dosya".into()),
                    useful_passage_anchor: None,
                    similarity_note: String::new(),
                    distinguishing_note: String::new(),
                    user_conclusion: String::new(),
                },
            )
            .is_err());
    }

    /// v49: **emsal notunun kapsamı, konusu ve metni kanıtlanabilir olmalı**.
    ///
    /// Ölçülen kusur (v48, gerçek SQLite; `scratch/dim-v49-probe/measure_before.log`):
    /// 18 kusur yazımının **15'i** kabul ediliyordu — dosyaya özel not
    /// `case_id_optional=NULL` ile kütüphaneye çevrilebiliyor (arayüzdeki
    /// «dosyaya özel» rozeti sessizce «kütüphane» oluyor), not başka dosyaya ve
    /// başka emsale taşınabiliyor (metin başka kararın altında okunuyor), üç
    /// metin alanı ile `created_at` sonradan değiştirilebiliyor, silinmiş
    /// dosyaya bağ kurulabiliyor, boş kimlik/zaman, kırpılmamış metin ve
    /// yalnız boşluktan çapa yazılabiliyordu. Çekirdek yalnız INSERT eder
    /// (`create_precedent_note`), şema ise hiçbir tetikleyici taşımıyordu.
    #[test]
    fn a_precedent_note_cannot_be_rewritten_or_detached_from_its_subject() {
        let db = db();
        let note_error = |result: Result<usize, StorageError>, label: &str| match result {
            Err(StorageError::Integrity(message)) => assert!(
                message.contains("precedent_notes"),
                "{label}: mesaj tabloyu adlandırmıyor: {message}"
            ),
            other => panic!("{label}: beklenen E_DB_INTEGRITY, ölçülen: {other:?}"),
        };
        let make_case = |title: &str| {
            db.create_case(&NewCase {
                title: title.into(),
                case_kind: CaseKind::Review,
                reference_code: None,
                jurisdiction_label: None,
                practice_area: None,
                sensitivity: crate::Sensitivity::Normal,
                default_ai_policy: crate::AiPolicy::Off,
            })
            .expect("dosya")
        };
        let case = make_case("Dosya A");
        let other = make_case("Dosya B");
        let gone = make_case("Silinmiş dosya");
        db.soft_delete_case(&gone.id).expect("sil");
        let p = db
            .create_precedent(&precedent("Yargıtay", Some("2024/1"), Some("2025/2")))
            .expect("emsal");
        let q = db
            .create_precedent(&precedent("Danıştay", Some("2024/9"), Some("2025/8")))
            .expect("emsal");
        let note = db
            .create_precedent_note(
                &p.id,
                &NewPrecedentNote {
                    case_id_optional: Some(case.id.clone()),
                    useful_passage_anchor: Some("Ek-3 s.14".into()),
                    similarity_note: "benzer".into(),
                    distinguishing_note: "farklı".into(),
                    user_conclusion: "kullanılabilir".into(),
                },
            )
            .expect("dosyaya özel not");
        let library = db
            .create_precedent_note(
                &p.id,
                &NewPrecedentNote {
                    case_id_optional: None,
                    useful_passage_anchor: None,
                    similarity_note: "kütüphane notu".into(),
                    distinguishing_note: String::new(),
                    user_conclusion: String::new(),
                },
            )
            .expect("kütüphane notu");

        // Doğuş: konu ve kapsam kanıtlanabilir olmalı.
        let write = |id: &str,
                     precedent: &str,
                     scoped: Option<&str>,
                     anchor: Option<&str>,
                     similarity: &str,
                     at: &str| {
            db.conn()
                .execute(
                    "INSERT INTO precedent_notes
                       (id,precedent_id,case_id_optional,useful_passage_anchor,similarity_note,
                        distinguishing_note,user_conclusion,created_at)
                     VALUES (?1,?2,?3,?4,?5,'','',?6)",
                    rusqlite::params![id, precedent, scoped, anchor, similarity, at],
                )
                .map_err(StorageError::from)
        };
        note_error(
            write(
                "n-ghost",
                "olmayan",
                None,
                None,
                "a",
                "2026-03-02T00:00:00Z",
            ),
            "olmayan emsal",
        );
        note_error(
            write(
                "n-ghost-case",
                &p.id,
                Some("olmayan"),
                None,
                "a",
                "2026-03-02T00:00:00Z",
            ),
            "olmayan dosya",
        );
        note_error(
            write(
                "n-gone",
                &p.id,
                Some(gone.id.as_str()),
                None,
                "a",
                "2026-03-02T00:00:00Z",
            ),
            "silinmiş dosya",
        );
        note_error(
            write("", &p.id, None, None, "a", "2026-03-02T00:00:00Z"),
            "boş kimlik",
        );
        note_error(write("n-no-date", &p.id, None, None, "a", ""), "boş zaman");
        note_error(
            write("n-raw-date", &p.id, None, None, "a", "dün"),
            "damga değil",
        );
        note_error(
            write(
                "n-untrimmed",
                &p.id,
                None,
                None,
                " boşluklu ",
                "2026-03-02T00:00:00Z",
            ),
            "kırpılmamış metin",
        );
        note_error(
            write(
                "n-blank-anchor",
                &p.id,
                None,
                Some("   "),
                "a",
                "2026-03-02T00:00:00Z",
            ),
            "boşluk çapa",
        );

        // Yazıldıktan sonra kapsam, konu, metin ve zaman donar.
        for (label, sql) in [
            (
                "özel→kütüphane",
                format!(
                    "UPDATE precedent_notes SET case_id_optional=NULL WHERE id='{}'",
                    note.id
                ),
            ),
            (
                "başka dosya",
                format!(
                    "UPDATE precedent_notes SET case_id_optional='{}' WHERE id='{}'",
                    other.id, note.id
                ),
            ),
            (
                "başka emsal",
                format!(
                    "UPDATE precedent_notes SET precedent_id='{}' WHERE id='{}'",
                    q.id, note.id
                ),
            ),
            (
                "kütüphane→dosya",
                format!(
                    "UPDATE precedent_notes SET case_id_optional='{}' WHERE id='{}'",
                    case.id, library.id
                ),
            ),
            (
                "benzerlik metni",
                format!(
                    "UPDATE precedent_notes SET similarity_note='değişti' WHERE id='{}'",
                    note.id
                ),
            ),
            (
                "ayırt edici metin",
                format!(
                    "UPDATE precedent_notes SET distinguishing_note='değişti' WHERE id='{}'",
                    note.id
                ),
            ),
            (
                "sonuç metni",
                format!(
                    "UPDATE precedent_notes SET user_conclusion='değişti' WHERE id='{}'",
                    note.id
                ),
            ),
            (
                "zaman geri",
                format!(
                    "UPDATE precedent_notes SET created_at='2020-01-01T00:00:00Z' WHERE id='{}'",
                    note.id
                ),
            ),
            (
                "sonradan çapa",
                format!(
                    "UPDATE precedent_notes SET useful_passage_anchor='Başka yer' WHERE id='{}'",
                    note.id
                ),
            ),
        ] {
            note_error(
                db.conn().execute(&sql, []).map_err(StorageError::from),
                label,
            );
        }
        // Değişmeyen yazma takılmaz (v35 dersi).
        db.conn()
            .execute(
                "UPDATE precedent_notes SET similarity_note='benzer' WHERE id=?1",
                [&note.id],
            )
            .expect("değişmeyen yazma");
        assert_eq!(db.list_precedent_notes(&p.id).expect("liste").len(), 2);
        // Not kapsamı dosya zinciri değildir: tarama alanı eklenmez.
        assert_eq!(db.scope_violations().expect("tarama").total(), 0);
    }

    #[test]
    fn citation_check_keeps_dimensions_separate() {
        let db = db();
        let p = db
            .create_precedent(&precedent("Yargıtay", Some("2024/1"), Some("2025/2")))
            .expect("emsal");
        let check = db
            .record_citation_check(&NewCitationCheck {
                case_id: "c1".into(),
                input_document_version_id: "version-1".into(),
                extracted_citation: "Yargıtay 1. HD 2024/1".into(),
                candidate_precedent_id: Some(p.id.clone()),
                identity_match: "unknown".into(),
                quote_text: None,
                reason_codes: vec!["text_missing".into()],
            })
            .expect("kontrol");
        assert_eq!(check.identity_match, "unknown");
        assert_eq!(check.quote_match, "not_checked");
        assert_ne!(check.identity_match, "mismatch");
        assert_eq!(
            db.list_citation_checks("c1", "version-1")
                .expect("liste")
                .len(),
            1
        );
        // Aynı sürüm kimliği **başka** dosyada bu satırı göstermez (v37):
        // kapsam iki anahtarlıdır.
        assert!(db
            .list_citation_checks("c2", "version-1")
            .expect("liste")
            .is_empty());
    }

    /// v37: atıf kontrolü **kendi dosyasının** sürümüne yazılır. Ölçülen kusur
    /// (düzeltme öncesi, gerçek SQLite v36): A dosyası adına B dosyasının
    /// sürümüne kontrol yazıldı (`Ok`) ve `list_citation_checks('v9')` **B
    /// dosyasının** ekranında A'nın belgesinden çıkarılmış metni gösterdi.
    /// Var olmayan sürüm kimliği ise denetim izi olarak kalabilir (0033/0034
    /// gevşekliği) — kapı yalnız **var olan çapraz** sürümü reddeder.
    #[test]
    fn citation_check_cannot_reference_another_cases_version() {
        let db = db();
        db.conn()
            .execute_batch(
                "INSERT INTO cases (id,title,case_kind,status,sensitivity,default_ai_policy,created_at,updated_at)
                 VALUES ('c1','Kira','review','active','normal','off','2026-01-01T00:00:00Z','2026-01-01T00:00:00Z'),
                        ('c2','Diger','review','active','normal','off','2026-01-01T00:00:00Z','2026-01-01T00:00:00Z');
                 INSERT INTO blobs (id,storage_id,cipher_version,encrypted_size,wrapped_key_ref,created_at)
                 VALUES ('b1','aa11',1,10,'ref','2026-01-01T00:00:00Z');
                 INSERT INTO documents (id,case_id,display_name,created_at,updated_at)
                 VALUES ('d1','c1','Kira sozlesmesi','2026-01-01T00:00:00Z','2026-01-01T00:00:00Z'),
                        ('d9','c2','Diger dosya belgesi','2026-01-01T00:00:00Z','2026-01-01T00:00:00Z');
                 INSERT INTO document_versions
                   (id,document_id,case_id,version_no,blob_id,original_sha256,byte_size,detected_mime,imported_at)
                 VALUES ('v1','d1','c1',1,'b1','aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa',10,'application/pdf','2026-01-01T00:00:00Z'),
                        ('v9','d9','c2',1,'b1','eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee',10,'application/pdf','2026-01-01T00:00:00Z');",
            )
            .expect("zincir");
        let new = |case: &str, version: &str| NewCitationCheck {
            case_id: case.into(),
            input_document_version_id: version.into(),
            extracted_citation: "gizli tutanak metni".into(),
            candidate_precedent_id: None,
            identity_match: "unknown".into(),
            quote_text: None,
            reason_codes: vec![],
        };
        // Çapraz yazma reddedilir; satır **hiç** yazılmaz.
        assert_eq!(
            db.record_citation_check(&new("c1", "v9"))
                .expect_err("çapraz sürüm kapıda durmalı")
                .code(),
            "E_NOT_FOUND"
        );
        let count = |db: &Database| -> i64 {
            db.conn()
                .query_row("SELECT count(*) FROM citation_checks", [], |r| r.get(0))
                .expect("sayım")
        };
        assert_eq!(count(&db), 0, "reddedilen yazma iz bırakmaz");
        // Kendi sürümüne yazmak serbest; satır dosyasını taşır.
        let check = db
            .record_citation_check(&new("c1", "v1"))
            .expect("kendi dosyası");
        assert_eq!(check.case_id, "c1");
        assert_eq!(check.input_document_version_id, "v1");
        assert_eq!(db.list_citation_checks("c1", "v1").expect("liste").len(), 1);
        // Aynı sürüm kimliği başka dosyanın listesinde görünmez.
        assert!(db
            .list_citation_checks("c2", "v1")
            .expect("liste")
            .is_empty());
        // Var olmayan sürüm kimliği denetim izinde kalır (çökme yok).
        let ghost = db
            .record_citation_check(&new("c1", "olmayan-surum"))
            .expect("denetim izi");
        assert_eq!(ghost.case_id, "c1");
        assert_eq!(count(&db), 2);
    }

    #[test]
    fn meaning_review_requires_note_for_negative_verdicts() {
        let db = db();
        let p = db
            .create_precedent(&precedent("Yargıtay", Some("2024/9"), Some("2025/9")))
            .expect("emsal");
        let check = db
            .record_citation_check(&NewCitationCheck {
                case_id: "c1".into(),
                input_document_version_id: "v-meaning".into(),
                extracted_citation: "Yargıtay 1. HD 2024/9".into(),
                candidate_precedent_id: Some(p.id.clone()),
                identity_match: "unknown".into(),
                quote_text: None,
                reason_codes: vec![],
            })
            .expect("kontrol");

        assert_eq!(
            db.review_citation_meaning(&check.id, "misleading", "   ")
                .unwrap_err()
                .code(),
            "E_DB_SETTING"
        );
        assert_eq!(
            db.review_citation_meaning(&check.id, "sahte", "not")
                .unwrap_err()
                .code(),
            "E_DB_SETTING"
        );

        let accurate = db
            .review_citation_meaning(&check.id, "accurate", "")
            .expect("doğru");
        assert_eq!(accurate.meaning_review, "accurate");
        assert!(accurate.meaning_reviewed_at.is_some());

        let misleading = db
            .review_citation_meaning(&check.id, "misleading", "Kararın sonucu tersine çevrilmiş.")
            .expect("yanıltıcı");
        assert_eq!(misleading.meaning_note, "Kararın sonucu tersine çevrilmiş.");
    }

    #[test]
    fn citation_context_returns_quote_surroundings() {
        let db = db();
        let p = db
            .create_precedent(&precedent("Yargıtay", Some("2024/7"), Some("2025/8")))
            .expect("emsal");
        let quote = "kiracı temerrüde düşmedikçe tahliye istenemez";
        let body = format!("Öncesi metin. {quote} Sonrası metin.");
        db.add_precedent_text(
            &p.id,
            &NewPrecedentText {
                source_kind: "paste".into(),
                text: body,
                document_version_id: None,
            },
        )
        .expect("metin");
        let check = db
            .record_citation_check(&NewCitationCheck {
                case_id: "c1".into(),
                input_document_version_id: "v-context".into(),
                extracted_citation: quote.into(),
                candidate_precedent_id: Some(p.id.clone()),
                identity_match: "unknown".into(),
                quote_text: None,
                reason_codes: vec![],
            })
            .expect("kontrol");

        let context = db.citation_context(&check.id, 12).expect("bağlam");
        assert!(context.found, "{context:?}");
        assert_eq!(context.quote, quote);
        assert!(context.before.ends_with("metin. "), "{context:?}");
        assert!(context.after.starts_with(" Sonrası"), "{context:?}");
        assert_eq!(context.state, "match");
    }

    #[test]
    fn citation_context_is_honest_without_full_text_or_candidate() {
        let db = db();
        let p = db
            .create_precedent(&precedent("Yargıtay", Some("2024/3"), None))
            .expect("emsal");
        let no_text = db
            .record_citation_check(&NewCitationCheck {
                case_id: "c1".into(),
                input_document_version_id: "v".into(),
                extracted_citation: "uzun bir alıntı metni burada".into(),
                candidate_precedent_id: Some(p.id),
                identity_match: "unknown".into(),
                quote_text: None,
                reason_codes: vec![],
            })
            .expect("kontrol");
        let context = db.citation_context(&no_text.id, 10).expect("bağlam");
        assert!(!context.found);
        assert_eq!(context.state, "not_checked");

        let no_candidate = db
            .record_citation_check(&NewCitationCheck {
                case_id: "c1".into(),
                input_document_version_id: "v2".into(),
                extracted_citation: "başka alıntı".into(),
                candidate_precedent_id: None,
                identity_match: "unknown".into(),
                quote_text: None,
                reason_codes: vec![],
            })
            .expect("kontrol");
        let context = db.citation_context(&no_candidate.id, 10).expect("bağlam");
        assert!(!context.found);
        assert_eq!(context.reason.as_deref(), Some("no_candidate"));
    }

    /// Yetkisiz yazım (çekirdeği atlayan SQL) için kapı yardımcısı: satır
    /// **kanıtlanabilir** olmalı, yoksa `E_DB_INTEGRITY`.
    fn integrity_error(result: Result<usize, StorageError>, label: &str) {
        match result {
            Err(StorageError::Integrity(message)) => assert!(
                message.contains("citation_checks"),
                "{label}: mesaj tabloyu adlandırmıyor: {message}"
            ),
            other => panic!("{label}: beklenen E_DB_INTEGRITY, ölçülen: {other:?}"),
        }
    }

    /// v46: atıf kontrolü satırı **kanıtlanabilir** olmalı. Ölçüldü (v45):
    /// var olmayan emsal bağı, boşluktan alıntı, bozuk `reason_codes` ve
    /// «doğuştan incelenmiş» satır düz SQL ile yazılabiliyordu; bağlam paneli
    /// (`citation_context`) ve rozetler bu satırları gerçek sanıyordu.
    #[test]
    fn a_citation_check_cannot_be_written_without_a_provable_subject() {
        let db = db();
        let p = db
            .create_precedent(&precedent("Yargıtay", Some("2024/1"), Some("2025/2")))
            .expect("emsal");
        let write = |id: &str,
                     quote: &str,
                     candidate: Option<&str>,
                     reasons: &str,
                     meaning: &str,
                     note: &str,
                     stamp: Option<&str>| {
            db.conn()
                .execute(
                    "INSERT INTO citation_checks
                       (id,case_id,input_document_version_id,extracted_citation,candidate_precedent_id,
                        identity_match,quote_match,meaning_review,meaning_note,meaning_reviewed_at,
                        reason_codes,created_at)
                     VALUES (?1,'c1','v1',?2,?3,'unknown','not_checked',?4,?5,?6,?7,
                             '2026-01-01T00:00:00Z')",
                    rusqlite::params![id, quote, candidate, meaning, note, stamp, reasons],
                )
                .map_err(StorageError::from)
        };
        write(
            "cc-ok",
            "kiracı temerrüde düşmedikçe tahliye istenemez",
            Some(&p.id),
            "[\"quote_verified\"]",
            "not_reviewed",
            "",
            None,
        )
        .expect("meşru satır yazılır");
        integrity_error(
            write(
                "cc-missing",
                "alıntı",
                Some("p-yok"),
                "[]",
                "not_reviewed",
                "",
                None,
            ),
            "var olmayan emsal kimliği",
        );
        integrity_error(
            write(
                "cc-blank",
                " \t\n ",
                Some(&p.id),
                "[]",
                "not_reviewed",
                "",
                None,
            ),
            "boşluktan alıntı",
        );
        integrity_error(
            write(
                "cc-badjson",
                "alıntı",
                Some(&p.id),
                "bozuk",
                "not_reviewed",
                "",
                None,
            ),
            "bozuk reason_codes",
        );
        integrity_error(
            write(
                "cc-object",
                "alıntı",
                Some(&p.id),
                "{\"a\":1}",
                "not_reviewed",
                "",
                None,
            ),
            "reason_codes nesne",
        );
        integrity_error(
            write(
                "cc-number",
                "alıntı",
                Some(&p.id),
                "[1,2]",
                "not_reviewed",
                "",
                None,
            ),
            "reason_codes sayı dizisi",
        );
        integrity_error(
            write(
                "cc-early",
                "alıntı",
                Some(&p.id),
                "[]",
                "accurate",
                "",
                Some("2026-02-02T00:00:00Z"),
            ),
            "doğuştan incelenmiş",
        );
        // Aynı kusurun **damgasız** biçimi: yalnız `meaning_review` kuralı
        // yakalar (damga koşulu bu satırda boşta kalır) — M5 mutasyonunun tek
        // başına yük taşıdığını ölçmek için.
        integrity_error(
            write(
                "cc-early-bare",
                "alıntı",
                Some(&p.id),
                "[]",
                "accurate",
                "",
                None,
            ),
            "doğuştan incelenmiş (damgasız)",
        );
        integrity_error(
            write(
                "cc-junk",
                "alıntı",
                Some(&p.id),
                "[]",
                "yanlis",
                "",
                Some("2026-02-02T00:00:00Z"),
            ),
            "kapalı küme dışı anlam hükmü",
        );
        integrity_error(
            write(
                "cc-note",
                "alıntı",
                Some(&p.id),
                "[]",
                "not_reviewed",
                "gerekçe",
                None,
            ),
            "incelenmemiş satırda gerekçe",
        );
        integrity_error(
            write(
                "cc-stamp",
                "alıntı",
                Some(&p.id),
                "[]",
                "not_reviewed",
                "",
                Some("2026-02-02T00:00:00Z"),
            ),
            "incelenmemiş satırda damga",
        );
        let written: i64 = db
            .conn()
            .query_row("SELECT count(*) FROM citation_checks", [], |row| row.get(0))
            .expect("sayım");
        assert_eq!(written, 1, "yalnız meşru satır yazıldı");
    }

    /// v46: satır hangi alıntıyı hangi emsalle ölçtüyse öyle kalır. Ölçüldü
    /// (v45): `quote_match` `match`→`mismatch` çevrilebiliyor, emsal bağı
    /// p1→p2 taşınabiliyor, alıntı metni değiştirilebiliyordu — rozet p1'in
    /// ölçümünü gösterirken bağlam paneli p2'nin metnini okuyordu.
    #[test]
    fn a_citation_checks_subject_and_verdict_are_immutable() {
        let db = db();
        let p1 = db
            .create_precedent(&precedent("Yargıtay", Some("2024/1"), Some("2025/2")))
            .expect("emsal");
        let p2 = db
            .create_precedent(&precedent("Yargıtay", Some("2024/3"), Some("2025/4")))
            .expect("emsal");
        let check = db
            .record_citation_check(&NewCitationCheck {
                case_id: "c1".into(),
                input_document_version_id: "v1".into(),
                extracted_citation: "kiracı temerrüde düşmedikçe tahliye istenemez".into(),
                candidate_precedent_id: Some(p1.id.clone()),
                identity_match: "match".into(),
                quote_text: None,
                reason_codes: vec!["quote_verified".into()],
            })
            .expect("kontrol");
        let updates = [
            (
                "id",
                "UPDATE citation_checks SET id='cc-baska' WHERE id=?1".to_string(),
            ),
            (
                "extracted_citation",
                "UPDATE citation_checks SET extracted_citation='başka alıntı' WHERE id=?1"
                    .to_string(),
            ),
            (
                "candidate_precedent_id",
                format!(
                    "UPDATE citation_checks SET candidate_precedent_id='{}' WHERE id=?1",
                    p2.id
                ),
            ),
            (
                "candidate_precedent_id (silme)",
                "UPDATE citation_checks SET candidate_precedent_id=NULL WHERE id=?1".to_string(),
            ),
            (
                "identity_match",
                "UPDATE citation_checks SET identity_match='mismatch' WHERE id=?1".to_string(),
            ),
            (
                "quote_match",
                "UPDATE citation_checks SET quote_match='mismatch' WHERE id=?1".to_string(),
            ),
            (
                "reason_codes",
                "UPDATE citation_checks SET reason_codes='[\"uydurma\"]' WHERE id=?1".to_string(),
            ),
            (
                "created_at",
                "UPDATE citation_checks SET created_at='2020-01-01T00:00:00Z' WHERE id=?1"
                    .to_string(),
            ),
        ];
        for (label, sql) in updates {
            let result = db
                .conn()
                .execute(&sql, [check.id.as_str()])
                .map_err(StorageError::from);
            integrity_error(result, label);
        }
        // Aynı değeri yeniden yazmak değişiklik değildir; kapı takılmaz.
        db.conn()
            .execute(
                "UPDATE citation_checks SET quote_match=quote_match WHERE id=?1",
                [check.id.as_str()],
            )
            .expect("değişmeyen yazma serbest");
        // Avukatın anlam incelemesi tek meşru güncelleme yoludur.
        let reviewed = db
            .review_citation_meaning(&check.id, "accurate", "")
            .expect("anlam incelemesi");
        assert_eq!(reviewed.meaning_review, "accurate");
        assert!(reviewed.meaning_reviewed_at.is_some());
    }

    /// v46: anlam hükmü kendi kanıtını taşır — kapalı küme, gerekçe ve damga.
    /// Ölçüldü (v45): gerekçesiz `misleading`, damgasız `accurate` ve kapalı küme
    /// dışı değer (`'yanlis'`) düz SQL ile yazılabiliyordu; rozet ham belirteci
    /// basıyor, avukatın gerekçesi kayıtta hiç olmuyordu.
    #[test]
    fn a_citation_meaning_cannot_claim_what_the_row_does_not_support() {
        let db = db();
        let check = db
            .record_citation_check(&NewCitationCheck {
                case_id: "c1".into(),
                input_document_version_id: "v1".into(),
                extracted_citation: "kiracı temerrüde düşmedikçe tahliye istenemez".into(),
                candidate_precedent_id: None,
                identity_match: "unknown".into(),
                quote_text: None,
                reason_codes: vec![],
            })
            .expect("kontrol");
        let set = |sql: &str| {
            db.conn()
                .execute(sql, [check.id.as_str()])
                .map_err(StorageError::from)
        };
        integrity_error(
            set("UPDATE citation_checks SET meaning_review='accurate' WHERE id=?1"),
            "damgasız inceleme",
        );
        integrity_error(
            set("UPDATE citation_checks SET meaning_review='misleading',
                        meaning_reviewed_at='2026-02-02T00:00:00Z' WHERE id=?1"),
            "gerekçesiz yanıltıcı",
        );
        integrity_error(
            set(
                "UPDATE citation_checks SET meaning_review='off_context', meaning_note='   ',
                        meaning_reviewed_at='2026-02-02T00:00:00Z' WHERE id=?1",
            ),
            "boşluk gerekçe",
        );
        integrity_error(
            set("UPDATE citation_checks SET meaning_review='tamam',
                        meaning_reviewed_at='2026-02-02T00:00:00Z' WHERE id=?1"),
            "kapalı küme dışı",
        );
        integrity_error(
            set("UPDATE citation_checks SET meaning_note='hükmü olmayan gerekçe' WHERE id=?1"),
            "incelenmemiş satırda gerekçe",
        );
        integrity_error(
            set(
                "UPDATE citation_checks SET meaning_reviewed_at='2026-02-02T00:00:00Z' WHERE id=?1",
            ),
            "incelenmemiş satırda damga",
        );
        // Meşru yollar: gerekçeli 'misleading' ve gerekçeli 'accurate'.
        let misleading = db
            .review_citation_meaning(&check.id, "misleading", "kararın kapsamı farklı")
            .expect("gerekçeli yanıltıcı");
        assert_eq!(misleading.meaning_review, "misleading");
        let accurate = db
            .review_citation_meaning(&check.id, "accurate", "")
            .expect("gerekçesiz 'accurate' serbest");
        assert_eq!(accurate.meaning_review, "accurate");
    }

    /// v46: eski kasalarda kalmış **tutarsız** atıf satırları sayılır (silinmez).
    /// Ölçüldü (v45): 8 bozuk satırın hiçbiri `scope_violations()` alanında
    /// görünmüyordu — tarama yalnız kapsam sütununa bakıyordu.
    #[test]
    fn the_scan_counts_citation_checks_whose_verdict_cannot_be_trusted() {
        let db = db();
        let p = db
            .create_precedent(&precedent("Yargıtay", Some("2024/1"), Some("2025/2")))
            .expect("emsal");
        let numberless = db
            .create_precedent(&precedent("Yargıtay", None, None))
            .expect("numarasız emsal");
        db.record_citation_check(&NewCitationCheck {
            case_id: "c1".into(),
            input_document_version_id: "v1".into(),
            extracted_citation: "kiracı temerrüde düşmedikçe tahliye istenemez".into(),
            candidate_precedent_id: Some(p.id.clone()),
            identity_match: "unknown".into(),
            quote_text: None,
            reason_codes: vec![],
        })
        .expect("temiz satır");
        // v46 öncesi biçimde bozuk satırlar: kapıları düşür, yaz, geri kur.
        let names = db
            .scope_trigger_names("citation_checks")
            .expect("tetikleyiciler");
        assert!(names.len() >= 5, "beklenen kapılar kurulu değil: {names:?}");
        let mut bodies = Vec::new();
        for name in &names {
            if let Some(sql) = db.trigger_sql(name).expect("gövde") {
                bodies.push(sql);
            }
            db.conn()
                .execute_batch(&format!("DROP TRIGGER {name};"))
                .expect("düşür");
        }
        db.conn()
            .execute_batch(&format!(
                "INSERT INTO citation_checks
                   (id,case_id,input_document_version_id,extracted_citation,candidate_precedent_id,
                    identity_match,quote_match,meaning_review,meaning_note,meaning_reviewed_at,
                    reason_codes,created_at)
                 VALUES
                   ('cc-dangling','c1','v1','alıntı','p-yok','unknown','not_checked','not_reviewed',
                    '',NULL,'[]','2026-01-01T00:00:00Z'),
                   ('cc-noreason','c1','v1','alıntı','{p}','unknown','not_checked','misleading',
                    '', '2026-02-02T00:00:00Z','[]','2026-01-01T00:00:00Z'),
                   ('cc-nostamp','c1','v1','alıntı','{p}','unknown','not_checked','accurate',
                    '',NULL,'[]','2026-01-01T00:00:00Z'),
                   ('cc-jargon','c1','v1','alıntı','{p}','unknown','not_checked','yanlis',
                    '','2026-02-02T00:00:00Z','[]','2026-01-01T00:00:00Z'),
                   ('cc-ghost','c1','v1','alıntı','{p}','unknown','not_checked','not_reviewed',
                    'hükmü olmayan gerekçe',NULL,'[]','2026-01-01T00:00:00Z'),
                   ('cc-nocand','c1','v1','alıntı',NULL,'match','not_checked','not_reviewed',
                    '',NULL,'[]','2026-01-01T00:00:00Z'),
                   ('cc-noquote','c1','v1','alıntı','{p}','unknown','match','not_reviewed',
                    '',NULL,'[]','2026-01-01T00:00:00Z'),
                   ('cc-nonum','c1','v1','alıntı','{pn}','match','not_checked','not_reviewed',
                    '',NULL,'[]','2026-01-01T00:00:00Z')",
                p = p.id,
                pn = numberless.id
            ))
            .expect("bozuk satırlar");
        db.conn()
            .execute_batch(&format!("{};", bodies.join(";\n")))
            .expect("geri kur");
        let counts = db.scope_violations().expect("tarama");
        assert_eq!(
            counts.citation_checks, 8,
            "sekiz sınıf sayılır: bağı çözülemeyen emsal, gerekçesiz hüküm, damgasız inceleme, \
             kapalı küme dışı değer, incelenmemiş satırda gerekçe, adaysız künye hükmü, \
             alıntısız/metinsiz emsale alıntı hükmü, numarasız emsale künye hükmü"
        );
        let total: i64 = db
            .conn()
            .query_row("SELECT count(*) FROM citation_checks", [], |row| row.get(0))
            .expect("sayım");
        assert_eq!(total, 9, "satırlar silinmez");
    }

    /// v59: alıntı hükmü **ölçümden** doğar, elle yazılmaz. Ölçüldü (v58):
    /// çağıran `quote_match` alanına istediğini yazabiliyordu — doğrulama
    /// düğmesi ayrı, kayıt ayrıydı; satırda **hangi pasajın** ölçüldüğü bile
    /// yoktu. Artık satır alıntıyı (`quote_text`) taşır ve hüküm
    /// `verify_precedent_quote`un sonucudur; rozet ile bağlam paneli aynı
    /// pasaj için aynı hükmü verir.
    #[test]
    fn quote_verdict_is_measured_from_the_text_not_claimed() {
        let db = db();
        let p = db
            .create_precedent(&precedent("Yargıtay", Some("2024/1"), Some("2025/2")))
            .expect("emsal");
        db.add_precedent_text(&p.id, &text_of(KARAR))
            .expect("metin");
        let bare = db
            .create_precedent(&precedent("Yargıtay", Some("2024/9"), Some("2025/9")))
            .expect("metinsiz emsal");
        let base = |cand: Option<&str>, citation: &str, quote: Option<&str>| NewCitationCheck {
            case_id: "c1".into(),
            input_document_version_id: "v1".into(),
            extracted_citation: citation.into(),
            candidate_precedent_id: cand.map(str::to_string),
            identity_match: "unknown".into(),
            quote_text: quote.map(str::to_string),
            reason_codes: vec![],
        };
        // (1) metinde olan alıntı → `match`; gerekçe kodu eklenmez.
        let found = db
            .record_citation_check(&base(
                Some(&p.id),
                "Yargıtay 1. HD 2024/1",
                Some("Gerekçede ödeme yapılmadığı belirtildi"),
            ))
            .expect("eşleşen");
        assert_eq!(found.quote_match, "match");
        assert_eq!(
            found.quote_text.as_deref(),
            Some("Gerekçede ödeme yapılmadığı belirtildi")
        );
        assert!(found.reason_codes.is_empty(), "{:?}", found.reason_codes);
        // (2) metinde olmayan alıntı → `mismatch`; nedeni kayıtta.
        let absent = db
            .record_citation_check(&base(
                Some(&p.id),
                "Yargıtay 1. HD 2024/1",
                Some("tamamen uydurma bir cümle burada"),
            ))
            .expect("eşleşmeyen");
        assert_eq!(absent.quote_match, "mismatch");
        assert!(
            absent.reason_codes.iter().any(|c| c == "not_found"),
            "{:?}",
            absent.reason_codes
        );
        // (3) tam metni olmayan aday → ölçüm yapılamaz: `not_checked`.
        let no_text = db
            .record_citation_check(&base(
                Some(&bare.id),
                "Yargıtay 9. HD 2024/9",
                Some("Gerekçede ödeme yapılmadığı belirtildi"),
            ))
            .expect("metinsiz");
        assert_eq!(no_text.quote_match, "not_checked");
        assert!(
            no_text.reason_codes.iter().any(|c| c == "no_full_text"),
            "{:?}",
            no_text.reason_codes
        );
        // (4) aday yok → `not_checked` (`no_candidate`).
        let no_cand = db
            .record_citation_check(&base(
                None,
                "Yargıtay 1. HD 2024/1",
                Some("Gerekçede ödeme yapılmadığı belirtildi"),
            ))
            .expect("adaysız");
        assert_eq!(no_cand.quote_match, "not_checked");
        assert!(
            no_cand.reason_codes.iter().any(|c| c == "no_candidate"),
            "{:?}",
            no_cand.reason_codes
        );
        // (5) alıntı metni yoksa ölçülecek pasaj yoktur (`no_quote`).
        let no_quote = db
            .record_citation_check(&base(Some(&p.id), "Yargıtay 1. HD 2024/1", None))
            .expect("alıntısız");
        assert_eq!(no_quote.quote_match, "not_checked");
        assert!(no_quote.quote_text.is_none());
        assert!(
            no_quote.reason_codes.iter().any(|c| c == "no_quote"),
            "{:?}",
            no_quote.reason_codes
        );
        // (6) `MIN_QUOTE_CHARS` altındaki alıntı ölçülmez.
        let short = db
            .record_citation_check(&base(Some(&p.id), "Yargıtay 1. HD 2024/1", Some("ödeme")))
            .expect("kısa");
        assert_eq!(short.quote_match, "not_checked");
        assert!(
            short.reason_codes.iter().any(|c| c == "quote_too_short"),
            "{:?}",
            short.reason_codes
        );
        // (7) üst sınırın üzerindeki alıntı metni yazılmaz (şema da 4000 der).
        let long = "a".repeat(MAX_QUOTE_TEXT_CHARS + 1);
        assert!(db
            .record_citation_check(&base(Some(&p.id), "Yargıtay 1. HD 2024/1", Some(&long)))
            .is_err());
        // Rozet ile bağlam paneli **aynı** pasaj için **aynı** hükmü verir.
        let context = db.citation_context(&found.id, 10).expect("bağlam");
        assert_eq!(context.state, "match");
        assert!(context.found);
        assert_eq!(context.quote, "Gerekçede ödeme yapılmadığı belirtildi");
        // v59 şema kapısı aynı kanıtı doğrudan SQL'de de ister.
        let bare2 = db
            .create_precedent(&precedent("Yargıtay", None, None))
            .expect("numarasız emsal");
        let insert =
            |id: &str, cand: Option<&str>, identity: &str, quote: &str, qtext: Option<&str>| {
                let cand = match cand {
                    Some(v) => format!("'{v}'"),
                    None => "NULL".to_string(),
                };
                let qtext = match qtext {
                    Some(v) => format!("'{v}'"),
                    None => "NULL".to_string(),
                };
                format!(
                    "INSERT INTO citation_checks
                   (id,case_id,input_document_version_id,extracted_citation,
                    candidate_precedent_id,identity_match,quote_match,quote_text,
                    meaning_review,meaning_note,meaning_reviewed_at,reason_codes,
                    created_at)
                 VALUES ('{id}','c1','v1','Yargıtay 1. HD 2024/1',
                         {cand},'{identity}','{quote}',{qtext},'not_reviewed','',NULL,
                         '[]','2026-01-01T00:00:00Z')"
                )
            };
        let check = |sql: String, label: &str| match db
            .conn()
            .execute(&sql, [])
            .map_err(StorageError::from)
        {
            Err(StorageError::Integrity(message)) => {
                assert!(message.contains("citation_checks"), "{label}: {message}")
            }
            other => panic!("{label}: beklenen E_DB_INTEGRITY, ölçülen: {other:?}"),
        };
        check(
            insert("cc-a1", None, "match", "unknown", None),
            "adaysız künye hükmü",
        );
        check(
            insert("cc-a2", Some(&p.id), "unknown", "match", None),
            "alıntı metni olmadan alıntı hükmü",
        );
        check(
            insert(
                "cc-a3",
                Some(&bare.id),
                "unknown",
                "match",
                Some("Gerekçede ödeme"),
            ),
            "metinsiz emsale alıntı hükmü",
        );
        check(
            insert("cc-a4", Some(&bare2.id), "match", "unknown", None),
            "numarasız emsale künye hükmü",
        );
        check(
            insert(
                "cc-a5",
                Some(&p.id),
                "unknown",
                "not_checked",
                Some("  kırpılmamış"),
            ),
            "kırpılmamış alıntı metni",
        );
        check(
            insert("cc-a6", Some(&p.id), "unknown", "unknown", Some("   ")),
            "yalnız boşluk alıntı metni",
        );
        // Meşru satır doğrudan SQL'de de geçer (kapı yalnız kanıtsızı durdurur).
        db.conn()
            .execute(
                &insert(
                    "cc-ok",
                    Some(&p.id),
                    "match",
                    "not_checked",
                    Some("Gerekçede ödeme yapılmadığı belirtildi"),
                ),
                [],
            )
            .expect("meşru satır");
        let total: i64 = db
            .conn()
            .query_row(
                "SELECT count(*) FROM citation_checks WHERE id LIKE 'cc-%'",
                [],
                |row| row.get(0),
            )
            .expect("sayım");
        assert_eq!(total, 1, "yalnız meşru satır yazıldı");
    }

    /// v59: kapalı kümeler **çekirdekte** de denetlenir. Alıntı hükmü artık
    /// çağırandan alınmadığı için geçersiz değer yazmanın yolu yoktur;
    /// türetilen hüküm her zaman kapalı kümenin elemanıdır.
    #[test]
    fn invalid_match_values_rejected() {
        let db = db();
        let mut check = NewCitationCheck {
            case_id: "c1".into(),
            input_document_version_id: "v".into(),
            extracted_citation: "x".into(),
            candidate_precedent_id: None,
            identity_match: "sahte".into(),
            quote_text: None,
            reason_codes: vec![],
        };
        assert!(db.record_citation_check(&check).is_err());
        check.identity_match = "unknown".into();
        let row = db.record_citation_check(&check).expect("meşru");
        assert!(
            matches!(
                row.quote_match.as_str(),
                "match" | "mismatch" | "not_checked" | "unknown"
            ),
            "türetilen hüküm kapalı küme dışına çıkamaz: {}",
            row.quote_match
        );
        assert_eq!(row.quote_match, "not_checked");
    }

    #[test]
    fn unknown_case_still_works_without_case_scope() {
        let db = db();
        let case = db
            .create_case(&NewCase {
                title: "Dosya".into(),
                case_kind: CaseKind::Review,
                reference_code: None,
                jurisdiction_label: None,
                practice_area: None,
                sensitivity: crate::Sensitivity::Normal,
                default_ai_policy: crate::AiPolicy::Off,
            })
            .expect("case");
        let p = db
            .create_precedent(&precedent("Yargıtay", Some("2024/9"), Some("2025/9")))
            .expect("emsal");
        let note = db
            .create_precedent_note(
                &p.id,
                &NewPrecedentNote {
                    case_id_optional: Some(case.id.clone()),
                    useful_passage_anchor: None,
                    similarity_note: "aynı konu".into(),
                    distinguishing_note: String::new(),
                    user_conclusion: String::new(),
                },
            )
            .expect("not");
        assert_eq!(note.case_id_optional.as_deref(), Some(case.id.as_str()));
    }

    // ---- F12-T05: tam metin ve metin içi alıntı doğrulama ----

    const KARAR: &str = "Yargıtay 1. Hukuk Dairesi\n\nMahkeme, itirazın reddine karar verdi.\nGerekçede ödeme yapılmadığı belirtildi.";

    fn text_of(text: &str) -> NewPrecedentText {
        NewPrecedentText {
            source_kind: "paste".into(),
            text: text.into(),
            document_version_id: None,
        }
    }

    #[test]
    fn text_acquisition_records_hash_and_char_count() {
        let db = db();
        let p = db
            .create_precedent(&precedent("Yargıtay", Some("2024/1"), Some("2025/2")))
            .expect("emsal");
        let version = db
            .add_precedent_text(&p.id, &text_of(KARAR))
            .expect("metin");
        assert_eq!(version.verification_state, "text_verified");
        assert!(version.has_text);
        assert_eq!(
            version.char_count,
            i64::try_from(KARAR.chars().count()).unwrap()
        );
        assert_eq!(version.body_hash.len(), 64);
        assert_eq!(version.source_kind, "paste");

        let listed = db.precedent_versions(&p.id).expect("sürümler");
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].id, version.id);

        // Boş metin ve bilinmeyen kaynak türü reddedilir.
        assert!(db.add_precedent_text(&p.id, &text_of("   ")).is_err());
        let mut bad = text_of("kısa metin");
        bad.source_kind = "clipboard".into();
        assert!(db.add_precedent_text(&p.id, &bad).is_err());
    }

    #[test]
    fn quote_without_full_text_is_not_checked() {
        let db = db();
        let p = db
            .create_precedent(&precedent("Yargıtay", Some("2024/2"), Some("2025/3")))
            .expect("emsal");
        let result = db
            .verify_precedent_quote(&p.id, "itirazın reddine karar verdi")
            .expect("doğrulama");
        assert_eq!(result.state, "not_checked");
        assert_eq!(result.reason.as_deref(), Some("no_full_text"));
        assert!(result.version_id.is_none());
        // "Doğrulanamadı" hiçbir zaman "uydu" hükmü üretmez.
        assert_ne!(result.state, "mismatch");
    }

    #[test]
    fn exact_quote_reports_position_in_original_text() {
        let db = db();
        let p = db
            .create_precedent(&precedent("Yargıtay", Some("2024/3"), Some("2025/4")))
            .expect("emsal");
        db.add_precedent_text(&p.id, &text_of(KARAR))
            .expect("metin");
        let result = db
            .verify_precedent_quote(&p.id, "itirazın reddine karar verdi")
            .expect("doğrulama");
        assert_eq!(result.state, "match");
        assert_eq!(result.method.as_deref(), Some("exact"));
        let expected = KARAR.find("itirazın reddine karar verdi").unwrap();
        assert_eq!(result.matched_start, Some(char_offset(KARAR, expected)));
        assert_eq!(result.occurrences, 1);
    }

    #[test]
    fn line_break_difference_matches_loosely_with_method() {
        let db = db();
        let p = db
            .create_precedent(&precedent("Yargıtay", Some("2024/4"), Some("2025/5")))
            .expect("emsal");
        db.add_precedent_text(&p.id, &text_of(KARAR))
            .expect("metin");
        // Alıntı kısa: yanlış kesinlik üretmemek için doğrulanmaz.
        let result = db
            .verify_precedent_quote(&p.id, "reddine")
            .expect("doğrulama");
        assert_eq!(result.state, "not_checked");
        assert_eq!(result.reason.as_deref(), Some("quote_too_short"));

        // Birebir geçen alıntı.
        let result = db
            .verify_precedent_quote(&p.id, "Gerekçede ödeme yapılmadığı belirtildi")
            .expect("doğrulama");
        assert_eq!(result.state, "match");
        assert_eq!(result.method.as_deref(), Some("exact"));

        let spaced = "itirazın reddine karar\nverdi. Gerekçede";
        let result = db.verify_precedent_quote(&p.id, spaced).expect("doğrulama");
        assert_eq!(result.state, "match");
        assert_eq!(result.method.as_deref(), Some("whitespace"));
        let expected = KARAR.find("itirazın reddine karar").unwrap();
        assert_eq!(result.matched_start, Some(char_offset(KARAR, expected)));
    }

    #[test]
    fn altered_quote_is_mismatch_not_fake_decision() {
        let db = db();
        let p = db
            .create_precedent(&precedent("Yargıtay", Some("2024/5"), Some("2025/6")))
            .expect("emsal");
        db.add_precedent_text(&p.id, &text_of(KARAR))
            .expect("metin");
        let result = db
            .verify_precedent_quote(&p.id, "itirazın kabulüne karar verdi")
            .expect("doğrulama");
        assert_eq!(result.state, "mismatch");
        assert_eq!(result.reason.as_deref(), Some("not_found"));
        assert!(result.matched_start.is_none());
        // Sonuç yalnız "bulunamadı"dır; "uydurulmuş" damgası yok.
        assert!(!result.state.contains("fake"));
    }

    #[test]
    fn turkish_diacritics_fold_is_reported_as_loose_match() {
        let db = db();
        let p = db
            .create_precedent(&precedent("Yargıtay", Some("2024/6"), Some("2025/7")))
            .expect("emsal");
        db.add_precedent_text(&p.id, &text_of(KARAR))
            .expect("metin");
        let result = db
            .verify_precedent_quote(&p.id, "itirazin reddine karar verdi")
            .expect("doğrulama");
        assert_eq!(result.state, "match");
        assert_eq!(result.method.as_deref(), Some("turkish_fold"));
        assert!(result.matched_start.is_some());
    }

    #[test]
    fn quote_broken_by_a_hyphen_at_line_end_is_found_as_a_loose_match() {
        let db = db();
        let p = db
            .create_precedent(&precedent("Yargıtay", Some("2024/8"), Some("2025/9")))
            .expect("emsal");
        let body = "Kira bedel-\nlini ödemeyen kiracı hakkında tahliye kararı verildi.";
        db.add_precedent_text(&p.id, &text_of(body)).expect("metin");
        let result = db
            .verify_precedent_quote(&p.id, "kira bedellini ödemeyen kiracı")
            .expect("doğrulama");
        assert_eq!(result.state, "match");
        assert_eq!(result.method.as_deref(), Some("dehyphenated"));
        assert_eq!(result.matched_start, Some(0));
        // Kaynak aralığı tireyi ve satır sonunu **içerir**: 32 karakter;
        // yazılan alıntı 30 karakterdir. Uzunluk alıntıdan türetilmez.
        assert_eq!(result.matched_length, Some(32));
        assert_eq!(result.occurrences, 1);
    }

    /// Karar metni PDF'ten geldiğinde font `fl` ligatürü (`taraﬂar`) üretir.
    /// Alıntı düz harflerle yazılmış olsa da **kendi katmanında** bulunur ve
    /// kaynak aralık ligatürü **tek karakter** olarak kapsar.
    #[test]
    fn ligature_in_the_decision_text_is_found_as_a_loose_match() {
        let db = db();
        let p = db
            .create_precedent(&precedent("Yargıtay", Some("2024/9"), Some("2025/10")))
            .expect("emsal");
        let body = "Sözleşme taraﬂar arasında kurulmuştur.";
        db.add_precedent_text(&p.id, &text_of(body)).expect("metin");
        let result = db
            .verify_precedent_quote(&p.id, "taraflar arasında kurulmuştur")
            .expect("doğrulama");
        assert_eq!(result.state, "match");
        assert_eq!(result.method.as_deref(), Some("ligature"));
        let start = usize::try_from(result.matched_start.expect("başlangıç")).expect("start");
        let length = usize::try_from(result.matched_length.expect("uzunluk")).expect("uzunluk");
        let sliced: String = body.chars().skip(start).take(length).collect();
        assert_eq!(sliced, "taraﬂar arasında kurulmuştur");
    }

    /// F12-T14z — tipografik tire ailesi: satır sonunda `‐` (U+2010) ya da
    /// `‑` (U+2011) varsa kelime birleştirilir; en tire (`–`) çizgi işaretidir,
    /// birleştirilmez.
    #[test]
    fn quote_broken_with_a_typographic_hyphen_is_found_as_a_loose_match() {
        let db = db();
        let p = db
            .create_precedent(&precedent("Yargıtay", Some("2024/11"), Some("2025/12")))
            .expect("emsal");
        let body = "Kira bedel\u{2010}\nlini ödemeyen kiracı hakkında tahliye kararı verildi.";
        db.add_precedent_text(&p.id, &text_of(body)).expect("metin");
        let result = db
            .verify_precedent_quote(&p.id, "kira bedellini ödemeyen kiracı")
            .expect("doğrulama");
        assert_eq!(result.state, "match");
        assert_eq!(result.method.as_deref(), Some("dehyphenated"));
        assert_eq!(result.matched_length, Some(32), "kaynak aralığı");
        assert_eq!(result.occurrences, 1);

        // En tire tire değildir: birleştirme yok, alıntı bulunamaz.
        let p2 = db
            .create_precedent(&precedent("Yargıtay", Some("2024/12"), Some("2026/1")))
            .expect("emsal");
        let dashed = "Kira bedel\u{2013}\nlini ödemeyen kiracı hakkında tahliye kararı verildi.";
        db.add_precedent_text(&p2.id, &text_of(dashed))
            .expect("metin");
        let missed = db
            .verify_precedent_quote(&p2.id, "kira bedellini ödemeyen kiracı")
            .expect("doğrulama");
        assert_eq!(missed.state, "mismatch");
        assert_eq!(missed.reason.as_deref(), Some("not_found"));
    }

    /// F12-T14ad (birim): görünmez katman harfleri **korur**, karakteri atar,
    /// boşlukları tekler ve konumu **kaynak** indeksine eşler. Boşluk katmanı
    /// karakteri korur — sıra bu yüzden `whitespace` → `invisible` → `ligature`.
    #[test]
    fn invisible_tier_keeps_letters_and_maps_to_source_indices() {
        let mapped = invisible_with_map("a\u{200B}b  \u{00AD}c");
        assert_eq!(mapped.text, "ab c");
        assert_eq!(mapped.map, vec![0, 2, 3, 6]);
        assert_eq!(
            tier_mapped("bedel\u{200B}lini", QuoteTier::Whitespace).text,
            "bedel\u{200B}lini",
            "boşluk katmanı görünmez karakteri korur"
        );
        assert_eq!(
            tier_mapped("bedel\u{200B}lini", QuoteTier::Invisible).text,
            "bedellini"
        );
        assert_eq!(
            tier_mapped("bedel\u{200B}lini", QuoteTier::Ligature).text,
            "bedellini",
            "ligatür katmanı da görünmez karakteri yok sayar (bileşim)"
        );
        let order = QuoteTier::ORDER;
        assert_eq!(order[1].method(), "whitespace");
        assert_eq!(order[2].method(), "invisible");
        assert_eq!(
            order[3].method(),
            "decomposed",
            "F12-T14af: ayrışmış harf, görünmezden sonra ve ligatürden önce"
        );
        assert_eq!(order[4].method(), "ligature");
    }

    /// F12-T14af/F12-T14aq (birim): ayrışmış katman `s` + `U+0327` çiftini
    /// **tek** harfe birleştirir, konumu tabanın kaynak indeksine eşler;
    /// tablo kapalıdır (`e` + `U+0309` hook above gibi karşılıksız işaret
    /// birleşmez) ve görünmez katman bu işi yapmaz.
    #[test]
    fn decomposed_tier_composes_turkish_letters_and_maps_to_source_indices() {
        let mapped = decomposed_with_map("a s\u{327}  b");
        assert_eq!(mapped.text, "a ş b");
        assert_eq!(mapped.map, vec![0, 1, 2, 4, 6]);
        assert_eq!(
            tier_mapped("bedel\u{200B}s\u{327}art", QuoteTier::Invisible).text,
            "bedels\u{327}art",
            "görünmez katman ayrışmış harfi birleştirmez (kendi işi değil)"
        );
        assert_eq!(
            tier_mapped("bedel\u{200B}s\u{327}art", QuoteTier::Decomposed).text,
            "bedelşart",
            "ayrışmış katman görünmez karakteri de yok sayar"
        );
        // F12-T14aq: tablo Türkçe dışı Latin harflerini de birleştirir
        // (`s` + akut = `ś`).
        assert_eq!(decomposed_with_map("s\u{301}art").text, "śart");
        // F12-T14ar: hook above artık ailede (`e` + `U+0309` = `ẻ`); Latin
        // Extended-B/Additional ve **zincir** de birleşir — kaynak aralığı
        // tüm kod noktalarını kapsar (`ễ` = 3, `ș` = 2).
        assert_eq!(decomposed_with_map("e\u{309}kle").text, "ẻkle");
        let chained = decomposed_with_map("Nguye\u{302}\u{303}n");
        assert_eq!(chained.text, "Nguyễn");
        assert_eq!(chained.map, vec![0, 1, 2, 3, 4, 7]);
        assert_eq!(chained.ends, vec![1, 2, 3, 4, 7, 8]);
        let comma = decomposed_with_map("s\u{326}is\u{326}li");
        assert_eq!(comma.text, "șișli");
        assert_eq!(comma.map, vec![0, 2, 3, 5, 6]);
        assert_eq!(comma.ends, vec![2, 3, 5, 6, 7]);
        // Tabloda olmayan taban birleşmez (aile kapalı).
        assert_eq!(decomposed_with_map("q\u{301}").text, "q\u{301}");
        // Aynı taban, farklı işaret → farklı harf (u+diaeresis = ü).
        assert_eq!(decomposed_with_map("hu\u{308}kme").text, "hükme");
        assert_eq!(decomposed_with_map("ho\u{308}kme").text, "hökme");
        assert_ne!(
            decomposed_with_map("hu\u{308}kme").text,
            decomposed_with_map("ho\u{308}kme").text
        );
    }

    /// **F12-T14as (birim) — kanonik işaret sırası konum eşlemesiyle.** Kaynak
    /// işaretleri ters sırada yazsa da (`o`+alt nokta+boynuz) ardışık koşu
    /// ccc'ye göre dizilir ve tek harfe iner; `map` tabanın kaynak indeksini,
    /// `ends` kümenin tamamını taşır. Aile dışı işaret sıralamaya girmez.
    #[test]
    fn decomposed_map_covers_canonicalized_mark_order() {
        let mapped = decomposed_with_map("Alacaklı o\u{323}\u{31b}");
        assert_eq!(mapped.text, "Alacaklı ợ");
        assert_eq!(mapped.map, vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
        assert_eq!(mapped.ends, vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 12]);
        // Hook above (230) horn'dan (216) önce yazılmış → kanonik sıra
        // boynuzu öne alır: `phở` tek harf, kaynak aralığı 5 kod noktası.
        let pho = decomposed_with_map("pho\u{309}\u{31b}");
        assert_eq!(pho.text, "phở");
        assert_eq!(pho.map, vec![0, 1, 2]);
        assert_eq!(pho.ends, vec![1, 2, 5]);
        // Eşit ccc sırası korunur: akut+şapka `é`+şapka kalır; artık işaret
        // (şapka) kaynakta ikinci sırada olduğu için indeksi 2'dir.
        let equal = decomposed_with_map("e\u{301}\u{302}");
        assert_eq!(equal.text, "é\u{302}");
        assert_eq!(equal.map, vec![0, 2]);
        assert_eq!(equal.ends, vec![3, 3]);
        // Aile dışı işaret (U+0305) koşuyu böler: sıralama/birleşme yok.
        assert_eq!(
            decomposed_with_map("o\u{305}\u{31b}").text,
            "o\u{305}\u{31b}"
        );
    }

    /// Üç yol (tek alıntı, metin içi, kütüphane) aynı etiketi verir; bulunan
    /// aralık **kaynak** karakterleridir (görünmez karakter uzunluğa dahil).
    #[test]
    fn precedent_quote_paths_report_the_invisible_method() {
        let db = db();
        let p = db
            .create_precedent(&precedent("Yargıtay", Some("2024/13"), Some("2026/2")))
            .expect("emsal");
        let body = "Kira bedel\u{200B}ini ödemeyen kiracı hakkında tahliye kararı verildi.";
        db.add_precedent_text(&p.id, &text_of(body)).expect("metin");
        // Alıntı **harfçe aynı** yazılır: görünmez katman harfleri korur, harf
        // farkı olsaydı katman `turkish_fold` olurdu (aşağıda pinleniyor).
        let quote = "Kira bedelini ödemeyen kiracı";

        let single = db.verify_precedent_quote(&p.id, quote).expect("tek alıntı");
        assert_eq!(single.state, "match");
        assert_eq!(single.method.as_deref(), Some("invisible"));
        let start = usize::try_from(single.matched_start.expect("başlangıç")).expect("start");
        let length = usize::try_from(single.matched_length.expect("uzunluk")).expect("uzunluk");
        let sliced: String = body.chars().skip(start).take(length).collect();
        assert_eq!(
            sliced, "Kira bedel\u{200B}ini ödemeyen kiracı",
            "kaynak aralığı görünmez karakteri kapsar"
        );
        assert_eq!(single.occurrences, 1);

        // Sıra pini: harf farkı varsa görünmez katman devreye girmez —
        // katman `turkish_fold` olur (görünmez katman harfleri **korur**).
        let lowered = db
            .verify_precedent_quote(&p.id, "kira bedelini ödemeyen kiracı")
            .expect("harf farkı");
        assert_eq!(lowered.method.as_deref(), Some("turkish_fold"));

        let report = db
            .check_in_text_quotes_in_precedent(
                &p.id,
                &PrecedentInTextInput {
                    text: format!("“{quote}” deniyor."),
                },
            )
            .expect("metin içi");
        assert_eq!(report.quotes[0].state, "normalized");
        assert_eq!(report.quotes[0].method.as_deref(), Some("invisible"));

        let library = db
            .check_in_text_quotes_across_library(&PrecedentInTextInput {
                text: format!("“{quote}” deniyor."),
            })
            .expect("kütüphane");
        assert_eq!(library.quotes[0].state, "found");
        assert_eq!(library.quotes[0].matches[0].method.as_str(), "invisible");
    }

    /// F12-T14aa — **kütüphane** araması da PDF'ten kopyalanmış sorguyu
    /// birleştirir: sorgu `kira bedel‐\nlini ödemeyen` iken düz yazılmış
    /// (`bedellini`) ve tireli belge birlikte bulunur, konum **kaynak
    /// aralığıdır** (tire + satır sonu dahil) ve snippet eşleşmeyi gösterir.
    /// `Tam` kipi noktalamaya duyarlı kalır (yalnız tireyi aynen yazan belge).
    #[test]
    fn library_search_joins_a_query_copied_with_a_line_break_hyphen() {
        let db = db();
        let flat_body = "Kira bedellini ödemeyen kiracı hakkında tahliye kararı verildi.";
        let broken_body = "Kira bedel-\nlini ödemeyen kiracı hakkında tahliye kararı verildi.";
        let flat = db
            .create_precedent(&precedent("Yargıtay", Some("2024/31"), Some("2025/32")))
            .expect("emsal");
        db.add_precedent_text(&flat.id, &text_of(flat_body))
            .expect("metin");
        let broken = db
            .create_precedent(&precedent("Yargıtay", Some("2024/33"), Some("2025/34")))
            .expect("emsal");
        db.add_precedent_text(&broken.id, &text_of(broken_body))
            .expect("metin");

        let copied = "kira bedel-\nlini ödemeyen";
        for mode in [SearchMode::Phrase, SearchMode::Flexible] {
            let page = db
                .search_precedents(&library_query(copied, mode, None))
                .expect("arama");
            assert_eq!(
                page.matched, 2,
                "{mode:?}: kopyalanmış sorgu düz ve tireli emsali bulmalı"
            );
            // Düz emsal: konum doğrudan eşleşme, uzunluk kaynak aralığı.
            let flat_hit = page
                .hits
                .iter()
                .find(|hit| hit.precedent_id == flat.id)
                .expect("düz emsal");
            let start = usize::try_from(flat_hit.match_start.expect("konum")).expect("start");
            let length = usize::try_from(flat_hit.match_length.expect("uzunluk")).expect("uzunluk");
            let sliced: String = flat_body.chars().skip(start).take(length).collect();
            assert_eq!(
                sliced, "Kira bedellini ödemeyen",
                "{mode:?}: düz kaynak aralığı"
            );
            // Tireli emsal: kaynak aralığı tireyi ve satır sonunu **içerir**.
            let broken_hit = page
                .hits
                .iter()
                .find(|hit| hit.precedent_id == broken.id)
                .expect("tireli emsal");
            let start = usize::try_from(broken_hit.match_start.expect("konum")).expect("start");
            let length =
                usize::try_from(broken_hit.match_length.expect("uzunluk")).expect("uzunluk");
            let sliced: String = broken_body.chars().skip(start).take(length).collect();
            assert_eq!(
                sliced, "Kira bedel-\nlini ödemeyen",
                "{mode:?}: kaynak aralığı tire + satır sonu dahil"
            );
            assert!(
                broken_hit.snippet.contains("bedel-\nlini"),
                "{mode:?}: snippet eşleşmeyi göstermeli"
            );
        }

        // `Tam` noktalamaya duyarlı: sorgu birleştirilmez → yalnız tireli emsal.
        let exact = db
            .search_precedents(&library_query(copied, SearchMode::Exact, None))
            .expect("arama");
        assert_eq!(exact.matched, 1, "Tam: yalnız birebir tireli emsal");
        assert_eq!(exact.hits[0].precedent_id, broken.id);
    }

    #[test]
    fn a_real_hyphen_is_not_joined_in_precedent_quotes() {
        let db = db();
        let p = db
            .create_precedent(&precedent("Yargıtay", Some("2024/9"), Some("2025/10")))
            .expect("emsal");
        db.add_precedent_text(
            &p.id,
            &text_of("Kredi-kartı borcunu ödemeyen davacı hakkında icra takibi başlatıldı."),
        )
        .expect("metin");
        // Satır sonu yok: bu gerçek bir tiredir, birleştirilmez.
        let result = db
            .verify_precedent_quote(&p.id, "kredikartı borcunu ödemeyen davacı")
            .expect("doğrulama");
        assert_eq!(result.state, "mismatch");
        assert_eq!(result.reason.as_deref(), Some("not_found"));
        assert!(result.matched_start.is_none());
    }

    #[test]
    fn soft_hyphen_is_not_a_writing_difference() {
        let db = db();
        let p = db
            .create_precedent(&precedent("Yargıtay", Some("2024/10"), Some("2025/11")))
            .expect("emsal");
        let body = "Kira bedel\u{00AD}lini ödemeyen kiracı hakkında tahliye kararı verildi.";
        db.add_precedent_text(&p.id, &text_of(body)).expect("metin");
        // Alıntı harfçe aynı yazılır (K ↔ k farkı olsaydı katman
        // `turkish_fold` olurdu); yumuşak tire **görünmez biçim karakteridir**
        // ve F12-T14ad'den beri kendi katmanında raporlanır.
        let result = db
            .verify_precedent_quote(&p.id, "Kira bedellini ödemeyen kiracı")
            .expect("doğrulama");
        assert_eq!(result.state, "match");
        assert_eq!(result.method.as_deref(), Some("invisible"));
        // Görünmez tire de kaynak aralığına dahildir (31 karakter).
        assert_eq!(result.matched_length, Some(31));
    }

    #[test]
    fn exact_match_stays_strongest_next_to_a_hyphenated_copy() {
        let db = db();
        let p = db
            .create_precedent(&precedent("Yargıtay", Some("2024/11"), Some("2025/12")))
            .expect("emsal");
        let body = "Karar bedellini ödedi. Metinde bedel-\nlini diye de yazıldı.";
        db.add_precedent_text(&p.id, &text_of(body)).expect("metin");
        let result = db
            .verify_precedent_quote(&p.id, "bedellini ödedi")
            .expect("doğrulama");
        assert_eq!(result.state, "match");
        assert_eq!(result.method.as_deref(), Some("exact"));
        assert_eq!(
            result.matched_start,
            Some(char_offset(body, body.find("bedellini").unwrap()))
        );
        assert_eq!(result.matched_length, Some(15));
    }

    #[test]
    fn citation_context_uses_the_source_span_not_the_quote_length() {
        let db = db();
        let p = db
            .create_precedent(&precedent("Yargıtay", Some("2024/12"), Some("2025/13")))
            .expect("emsal");
        let quote = "ödeme yapılmadığı";
        let body = "Gerekçede ödeme    yapılmadığı belirtildi.";
        db.add_precedent_text(&p.id, &text_of(body)).expect("metin");
        let check = db
            .record_citation_check(&NewCitationCheck {
                case_id: "c1".into(),
                input_document_version_id: "v-span".into(),
                extracted_citation: quote.into(),
                candidate_precedent_id: Some(p.id.clone()),
                identity_match: "unknown".into(),
                quote_text: None,
                reason_codes: vec![],
            })
            .expect("kontrol");
        let verification = db.verify_precedent_quote(&p.id, quote).expect("doğrulama");
        assert_eq!(verification.method.as_deref(), Some("whitespace"));
        // Kaynakta dört boşluk var: aralık 20, alıntı 17 karakter.
        assert_eq!(verification.matched_length, Some(20));
        let context = db.citation_context(&check.id, 8).expect("bağlam");
        assert!(context.found, "{context:?}");
        // Sonraki bağlam alıntının kuyruğunu **tekrarlamaz**.
        assert!(context.after.starts_with(" belirti"), "{context:?}");

        let p2 = db
            .create_precedent(&precedent("Yargıtay", Some("2024/13"), Some("2025/14")))
            .expect("emsal");
        let hyphenated = "Kira bedel-\nlini ödemeyen kiracı hakkında tahliye kararı verildi.";
        db.add_precedent_text(&p2.id, &text_of(hyphenated))
            .expect("metin");
        let check2 = db
            .record_citation_check(&NewCitationCheck {
                case_id: "c1".into(),
                input_document_version_id: "v-span-2".into(),
                extracted_citation: "kira bedellini ödemeyen kiracı".into(),
                candidate_precedent_id: Some(p2.id.clone()),
                identity_match: "unknown".into(),
                quote_text: None,
                reason_codes: vec![],
            })
            .expect("kontrol");
        let context2 = db.citation_context(&check2.id, 6).expect("bağlam");
        assert!(context2.found, "{context2:?}");
        assert_eq!(context2.state, "match");
        // Tire + satır sonu atlanır; bağlam kelimenin ortasından başlamaz.
        assert!(context2.after.starts_with(" hakkı"), "{context2:?}");
    }

    #[test]
    fn newest_text_version_is_used() {
        let db = db();
        let p = db
            .create_precedent(&precedent("Yargıtay", Some("2024/7"), Some("2025/8")))
            .expect("emsal");
        db.add_precedent_text(
            &p.id,
            &text_of("İlk sürümde bu cümle vardı: itiraz reddedildi."),
        )
        .expect("v1");
        let newest = db
            .add_precedent_text(
                &p.id,
                &text_of("Yeni sürüm: itirazın reddine karar verildi."),
            )
            .expect("v2");
        let result = db
            .verify_precedent_quote(&p.id, "itirazın reddine karar verildi")
            .expect("doğrulama");
        assert_eq!(result.state, "match");
        assert_eq!(result.version_id.as_deref(), Some(newest.id.as_str()));
        // Eski sürümde kalan alıntı artık **eski sürüm** etiketiyle bulunur.
        let old = db
            .verify_precedent_quote(&p.id, "bu cümle vardı")
            .expect("doğrulama");
        assert_eq!(old.state, "match");
        assert_eq!(old.method.as_deref(), Some("exact"));
        assert!(old.version_id.as_deref() != Some(newest.id.as_str()));
    }

    #[test]
    fn quote_found_only_in_an_old_version_is_reported_with_that_version() {
        let db = db();
        let p = db
            .create_precedent(&precedent("Yargıtay", Some("2024/20"), Some("2025/21")))
            .expect("emsal");
        let old = db
            .add_precedent_text(
                &p.id,
                &text_of("Eski nüsha: kira bedellini ödemeyen kiracı hakkında tahliye kararı."),
            )
            .expect("v1");
        db.add_precedent_text(
            &p.id,
            &text_of("Yeni nüsha: itirazın reddine karar verildi."),
        )
        .expect("v2");
        let result = db
            .verify_precedent_quote(&p.id, "kira bedellini ödemeyen kiracı")
            .expect("doğrulama");
        // Güncel metinde geçmiyor ama emsal **aynı karar**: kayıp bilgi gizlenmez.
        assert_eq!(result.state, "match");
        assert_eq!(result.method.as_deref(), Some("exact"));
        assert_eq!(result.version_id.as_deref(), Some(old.id.as_str()));
    }

    #[test]
    fn exact_match_in_an_old_version_beats_a_loose_match_in_the_current_one() {
        let db = db();
        let p = db
            .create_precedent(&precedent("Yargıtay", Some("2024/22"), Some("2025/23")))
            .expect("emsal");
        let old = db
            .add_precedent_text(&p.id, &text_of("Karar: itirazın reddine karar verdi."))
            .expect("v1");
        // Güncel metinde çift boşluk var → yalnız `whitespace` katmanı.
        db.add_precedent_text(&p.id, &text_of("Karar: itirazın  reddine karar verdi."))
            .expect("v2");
        let result = db
            .verify_precedent_quote(&p.id, "itirazın reddine karar verdi")
            .expect("doğrulama");
        // Katman sırası belge tarafıyla aynı: önce bütün katmanlar güncelde,
        // sonra eski sürümler — ama **birebir** her zaman zayıf katmanı yener.
        assert_eq!(result.method.as_deref(), Some("exact"));
        assert_eq!(result.version_id.as_deref(), Some(old.id.as_str()));
    }

    #[test]
    fn current_version_wins_when_the_quote_is_in_both_versions() {
        let db = db();
        let p = db
            .create_precedent(&precedent("Yargıtay", Some("2024/24"), Some("2025/25")))
            .expect("emsal");
        db.add_precedent_text(
            &p.id,
            &text_of("itirazın reddine karar verdi. itirazın reddine karar verdi."),
        )
        .expect("v1");
        let newest = db
            .add_precedent_text(&p.id, &text_of("Son karar: itirazın reddine karar verdi."))
            .expect("v2");
        let result = db
            .verify_precedent_quote(&p.id, "itirazın reddine karar verdi")
            .expect("doğrulama");
        assert_eq!(result.state, "match");
        assert_eq!(result.version_id.as_deref(), Some(newest.id.as_str()));
        // `occurrences` güncel sürümün metninden sayılır (eski sürümdeki tekrar
        // sayıya eklenmez).
        assert_eq!(result.occurrences, 1);
        assert_eq!(result.versions_scanned, 1);
        assert_eq!(result.historical_versions_scanned, 0);
        assert!(!result.found_in_old_version);
        assert!(!result.historical_truncated);
    }

    #[test]
    fn the_same_passage_in_two_old_versions_is_one_location_on_the_precedent_side_too() {
        let db = db();
        let p = db
            .create_precedent(&precedent("Yargıtay", Some("2024/28"), Some("2025/29")))
            .expect("emsal");
        db.add_precedent_text(&p.id, &text_of("İlk nüsha: itirazın reddine karar verdi."))
            .expect("v1");
        let second = db
            .add_precedent_text(
                &p.id,
                &text_of("İkinci nüsha: itirazın reddine karar verdi."),
            )
            .expect("v2");
        // Güncel metinde cümle çıkarıldı: alıntı yalnız eski sürümlerde.
        db.add_precedent_text(&p.id, &text_of("Güncel metin, cümle çıkarıldı."))
            .expect("v3");
        let result = db
            .verify_precedent_quote(&p.id, "itirazın reddine karar verdi")
            .expect("doğrulama");
        assert_eq!(result.state, "match");
        // Emsal tarafı zaten en yeni eşleşen sürümü seçer ve `occurrences`ı tek
        // sürümden sayar; belge tarafı (`intext_quotes`) artık aynı hükmü verir.
        assert_eq!(result.version_id.as_deref(), Some(second.id.as_str()));
        assert_eq!(result.occurrences, 1, "sürüm kopyası sayıya eklenmez");
        assert!(result.found_in_old_version);
        assert_eq!(result.versions_scanned, 2);
        assert_eq!(result.historical_versions_scanned, 1);
    }

    #[test]
    fn historical_scan_is_bounded_and_says_so() {
        let db = db();
        let p = db
            .create_precedent(&precedent("Yargıtay", Some("2024/26"), Some("2025/27")))
            .expect("emsal");
        // v1 (en eski) yalnız burada geçen alıntıyı taşır; sonra 7 sürüm daha.
        db.add_precedent_text(
            &p.id,
            &text_of("En eski nüsha: kira bedellini ödemeyen kiracı."),
        )
        .expect("v1");
        for index in 2..=8 {
            db.add_precedent_text(
                &p.id,
                &text_of(&format!("Nüsha {index}: itiraz reddedildi.")),
            )
            .expect("sürüm");
        }
        let result = db
            .verify_precedent_quote(&p.id, "kira bedellini ödemeyen kiracı")
            .expect("doğrulama");
        // 5 eski sürüm taranır (v8..v4); v1 sınırın ötesinde kalır.
        assert_eq!(result.state, "mismatch");
        assert!(result.historical_truncated, "kesme sessiz olmamalı");
        assert_eq!(result.historical_versions_scanned, 5);
        assert_eq!(result.versions_scanned, 6);
        // Sınır içinde kalan bir alıntı bulunur ve kesme yine bildirilir.
        let found = db
            .verify_precedent_quote(&p.id, "Nüsha 5: itiraz reddedildi")
            .expect("doğrulama");
        assert_eq!(found.state, "match");
        assert!(found.found_in_old_version);
        assert!(found.historical_truncated);
    }

    #[test]
    fn citation_context_reads_the_version_that_matched() {
        let db = db();
        let p = db
            .create_precedent(&precedent("Yargıtay", Some("2024/28"), Some("2025/29")))
            .expect("emsal");
        let quote = "kira bedellini ödemeyen kiracı";
        db.add_precedent_text(
            &p.id,
            &text_of("Eski nüsha gerekçesi: kira bedellini ödemeyen kiracı hakkında tahliyeye karar verildi."),
        )
        .expect("v1");
        db.add_precedent_text(&p.id, &text_of("Yeni nüsha: hüküm bozuldu."))
            .expect("v2");
        let check = db
            .record_citation_check(&NewCitationCheck {
                case_id: "c1".into(),
                input_document_version_id: "v-old".into(),
                extracted_citation: quote.into(),
                candidate_precedent_id: Some(p.id.clone()),
                identity_match: "unknown".into(),
                quote_text: None,
                reason_codes: vec![],
            })
            .expect("kontrol");
        let verification = db.verify_precedent_quote(&p.id, quote).expect("doğrulama");
        assert!(verification.found_in_old_version);
        let context = db.citation_context(&check.id, 6).expect("bağlam");
        // Bağlam **eşleşen** sürümün metninden gelir; güncel metne karışmaz.
        assert!(context.found, "{context:?}");
        assert!(context.before.ends_with(": "), "{context:?}");
        assert!(context.after.starts_with(" hakkı"), "{context:?}");
    }

    #[test]
    fn unscanned_states_report_zero_versions() {
        let db = db();
        let p = db
            .create_precedent(&precedent("Yargıtay", Some("2024/30"), Some("2025/31")))
            .expect("emsal");
        let no_text = db
            .verify_precedent_quote(&p.id, "itirazın reddine karar verdi")
            .expect("doğrulama");
        assert_eq!(no_text.state, "not_checked");
        assert_eq!(no_text.versions_scanned, 0);
        assert!(!no_text.found_in_old_version);

        db.add_precedent_text(&p.id, &text_of("Karar: itirazın reddine karar verdi."))
            .expect("metin");
        let too_short = db
            .verify_precedent_quote(&p.id, "reddine")
            .expect("doğrulama");
        assert_eq!(too_short.reason.as_deref(), Some("quote_too_short"));
        assert_eq!(too_short.versions_scanned, 0);
    }

    #[test]
    fn fold_matches_evidence_normalize() {
        for sample in [
            "İtirazın REDDİNE karar",
            "Şişli'deki ğ harfi",
            "  ÖDEME   yapılmadı \n",
            "Âdet üzere îkâz",
            "Kredi-kartı borcuna ilişkin itiraz reddedildi.",
            "itirazın reddine, karar verildi",
        ] {
            assert_eq!(
                normalize_with_map(sample).text,
                dim_evidence::normalize(sample),
                "sadeleştirme ayrıştı: {sample}"
            );
        }
        let mapped = normalize_with_map("AB cd");
        assert_eq!(mapped.map.len(), mapped.text.chars().count());
        assert_eq!(mapped.text, "ab cd");
    }

    #[test]
    fn dehyphenation_joins_only_a_word_broken_at_one_line_end() {
        // Satır sonu tiresi birleşir, harfler de sadeleşir.
        let joined = dehyphenate_with_map("Kira bedel-\nLİNİ ödendi");
        assert_eq!(joined.text, "kira bedellini odendi");
        assert_eq!(joined.map.len(), joined.text.chars().count());
        // `\r\n` de tek satır sonudur.
        assert_eq!(
            dehyphenate_with_map("bedel-\r\nlini").text,
            "bedellini",
            "CRLF birleşmeli"
        );
        // Gerçek tire (satır sonu yok) korunur.
        assert_eq!(
            dehyphenate_with_map("kredi-kartı").text,
            "kredi-karti",
            "satır sonu olmayan tire korunmalı"
        );
        // Paragraf/sayfa ayrımı (iki satır sonu) birleştirilmez.
        assert_eq!(
            dehyphenate_with_map("madde-\n\nAşağıdaki").text,
            "madde- asagidaki",
            "paragraf ayrımı birleştirilmemeli"
        );
        // Yumuşak tire görünmez: her yerde atılır.
        assert_eq!(dehyphenate_with_map("be\u{00AD}del").text, "bedel");
        // Tire metnin sonundaysa korunur (birleşecek harf yok).
        assert_eq!(dehyphenate_with_map("bedel-").text, "bedel-");
    }

    #[test]
    fn bibliography_formats_complete_record_with_version_access_date() {
        let db = db();
        let p = db
            .create_precedent(&precedent("Yargıtay", Some("2024/123"), Some("2025/456")))
            .expect("emsal");
        db.add_precedent_text(&p.id, &text_of("Karar metni burada."))
            .expect("metin");

        let bib = db.precedent_bibliography(&p.id).expect("künye");
        assert!(bib.missing.is_empty(), "eksik: {:?}", bib.missing);
        assert!(bib.warnings.is_empty(), "uyarı: {:?}", bib.warnings);
        assert!(
            bib.text.starts_with(
                "Yargıtay 1. Hukuk Dairesi, 01.06.2025, E. 2024/123, K. 2025/456, “Kira alacağı”. \
             Kaynak: https://example.invalid/karar (erişim: "
            ),
            "metin: {}",
            bib.text
        );
        assert_eq!(bib.access_basis, "version");
        assert!(bib.has_full_text);
        assert_eq!(
            bib.source_url.as_deref(),
            Some("https://example.invalid/karar")
        );
        // Erişim tarihi tam metnin edinim zamanından gelir (bugün, GG.AA.YYYY).
        assert_eq!(bib.accessed_at.len(), 10);
        assert_eq!(&bib.accessed_at[2..3], ".");
        assert_eq!(&bib.accessed_at[5..6], ".");
    }

    #[test]
    fn bibliography_lists_missing_fields_without_inventing() {
        let db = db();
        let bare = NewPrecedent {
            court: "Danıştay".into(),
            chamber: None,
            docket_no: None,
            decision_no: None,
            application_no: None,
            decision_date: None,
            title: None,
            source_url: None,
            user_tags: vec![],
            legal_issue: None,
        };
        let p = db.create_precedent(&bare).expect("emsal");

        let bib = db.precedent_bibliography(&p.id).expect("künye");
        assert_eq!(bib.text, "Danıştay");
        assert_eq!(
            bib.missing,
            vec![
                "karar tarihi",
                "esas numarası",
                "karar numarası",
                "başlık",
                "kaynak bağlantısı",
            ]
        );
        assert_eq!(bib.access_basis, "record");
        assert!(!bib.has_full_text);
        assert!(bib.warnings[0].starts_with("Künye eksik: "));
        assert!(bib
            .warnings
            .iter()
            .any(|w| w.contains("Tam metin edinimi yok")));
        // Tarih/numara uydurulmadı.
        assert!(!bib.text.contains("E. "));
        assert!(!bib.text.contains("Kaynak:"));
    }

    #[test]
    fn bibliography_keeps_legacy_non_iso_date_verbatim_and_warns() {
        // v56'dan **sonra** bu durum yalnız eski kasalarda doğabilir: çekirdek
        // Türkçe tarihi ISO'ya çevirir ve şema kapısı ISO olmayanı reddeder.
        // Okuyucu sözleşmesi değişmedi — tarih uydurulmaz, olduğu gibi yazılır
        // ve uyarı düşer. Eski satırı üretmek için kapı **bilinçli** düşürülür
        // (v52'nin aynı deseni: okuma davranışı ölçülmeye devam eder).
        let db = db();
        db.conn()
            .execute_batch("DROP TRIGGER precedent_identity_guard_bi;")
            .expect("kapı düşürüldü");
        db.conn()
            .execute(
                "INSERT INTO precedents
                   (id,court,chamber,docket_no,decision_no,application_no,decision_date,
                    title,source_url,user_tags,legal_issue,completeness,created_at)
                 VALUES ('p-legacy','Yargıtay','1. Hukuk Dairesi','2024/9','2025/9',NULL,
                         '01.06.2025','Kira alacağı','https://example.invalid/karar','[]',
                         'Temerrüt','complete','2026-01-01T00:00:00Z')",
                [],
            )
            .expect("eski satır yazıldı");

        let bib = db.precedent_bibliography("p-legacy").expect("künye");
        assert!(bib
            .text
            .starts_with("Yargıtay 1. Hukuk Dairesi, 01.06.2025, E. 2024/9"));
        assert!(bib.warnings.iter().any(|w| w.contains("ISO (YYYY-AA-GG)")));

        // Çekirdek yol artık **sessiz ve doğru**: aynı girdi ISO'ya çevrilir,
        // uyarı düşmez (davranış değişikliği v56'da belgelendi).
        let normalized = db
            .create_precedent(&precedent("Yargıtay", Some("2024/10"), Some("2025/10")))
            .expect("emsal");
        let bib = db.precedent_bibliography(&normalized.id).expect("künye");
        assert!(!bib.warnings.iter().any(|w| w.contains("ISO (YYYY-AA-GG)")));
    }

    #[test]
    fn bibliography_unknown_precedent_is_not_found() {
        let db = db();
        assert_eq!(
            db.precedent_bibliography("yok-boyle-emsal")
                .unwrap_err()
                .code(),
            "E_NOT_FOUND"
        );
    }

    #[test]
    fn iso_to_tr_date_rejects_malformed_values() {
        assert_eq!(iso_to_tr_date("2025-06-01").as_deref(), Some("01.06.2025"));
        assert_eq!(
            iso_to_tr_date("2025-06-01T10:00:00Z").as_deref(),
            Some("01.06.2025")
        );
        assert!(iso_to_tr_date("2025-13-01").is_none());
        assert!(iso_to_tr_date("2025-06-32").is_none());
        assert!(iso_to_tr_date("01.06.2025").is_none());
        assert!(iso_to_tr_date("2025-6-1").is_none());
        assert!(iso_to_tr_date("").is_none());
    }

    fn library_query(text: &str, mode: SearchMode, limit: Option<u32>) -> PrecedentSearchQuery {
        PrecedentSearchQuery {
            text: text.into(),
            mode,
            limit,
        }
    }

    fn case_for_search(db: &Database) -> String {
        db.create_case(&NewCase {
            title: "Kira".into(),
            case_kind: CaseKind::Review,
            reference_code: None,
            jurisdiction_label: None,
            practice_area: None,
            sensitivity: crate::Sensitivity::Normal,
            default_ai_policy: crate::AiPolicy::Off,
        })
        .expect("dosya")
        .id
    }

    /// F12-T10 kabul testi: kütüphane araması **yalnız** emsalleri tarar;
    /// aynı belirteç dosya belgelerinde bulunmaz ve emsal metni segment
    /// tablosuna hiç yazılmaz.
    #[test]
    fn library_search_is_scoped_and_never_reads_case_documents() {
        let db = db();
        let kira = db
            .create_precedent(&precedent("Yargıtay", Some("2024/123"), Some("2025/456")))
            .expect("emsal");
        db.add_precedent_text(
            &kira.id,
            &text_of("Gerekçede ÖZEL-BELİRTEÇ-9137 geçer ve kira bedeli tartışılır."),
        )
        .expect("metin");
        let idari = db
            .create_precedent(&precedent("Danıştay", Some("2024/9"), Some("2025/9")))
            .expect("emsal");
        db.add_precedent_text(&idari.id, &text_of("İdari işlemin iptaline karar verildi."))
            .expect("metin");

        let page = db
            .search_precedents(&library_query("ÖZEL-BELİRTEÇ-9137", SearchMode::Auto, None))
            .expect("kütüphane araması");
        assert_eq!(page.scope, PRECEDENT_SEARCH_SCOPE);
        assert_eq!(page.scope, "precedent_library");
        assert_eq!(page.scanned, 2);
        assert_eq!(page.matched, 1);
        assert_eq!(page.hits.len(), 1);
        assert_eq!(page.hits[0].precedent_id, kira.id);
        assert_eq!(page.hits[0].match_source, "full_text");
        assert!(page.hits[0].snippet.contains("ÖZEL-BELİRTEÇ-9137"));
        assert!(page.hits[0].match_start.is_some());
        // Snippet tam metni taşımaz: kararın tamamı değil, pencere döner.
        assert!(page.hits[0].snippet.chars().count() <= 242);

        let case_id = case_for_search(&db);
        let documents = db
            .search_page(
                &case_id,
                &SearchQuery::auto("ÖZEL-BELİRTEÇ-9137"),
                &SearchFilters::default(),
                20,
                None,
                true,
            )
            .expect("dosya araması");
        assert_eq!(documents.scope, "case");
        assert_eq!(documents.hits.len(), 0);
        let leaked: i64 = db
            .conn()
            .query_row(
                "SELECT count(*) FROM text_segments WHERE raw_text LIKE '%ÖZEL-BELİRTEÇ-9137%'",
                [],
                |row| row.get(0),
            )
            .expect("sayım");
        assert_eq!(leaked, 0, "emsal metni dosya aramasına sızmamalı");
    }

    /// Tam metni olmayan kayıt sessizce atlanmaz; sayısı ve nedeni bildirilir.
    #[test]
    fn library_search_reports_records_without_full_text() {
        let db = db();
        let with_text = db
            .create_precedent(&precedent("Yargıtay", Some("2024/1"), Some("2025/2")))
            .expect("emsal");
        db.add_precedent_text(&with_text.id, &text_of("Kira bedeli ödenmedi."))
            .expect("metin");
        db.create_precedent(&precedent("Yargıtay", Some("2024/55"), Some("2025/55")))
            .expect("metinsiz emsal");

        let page = db
            .search_precedents(&library_query("2024/55", SearchMode::Docket, None))
            .expect("arama");
        assert_eq!(page.mode, "docket");
        assert_eq!(page.scanned, 1, "yalnız tam metni olan kayıt taranır");
        assert_eq!(page.without_text, 1);
        assert_eq!(page.matched, 0);
        assert!(page.notes.iter().any(|n| n.contains("tam metni yok")));
        assert!(page
            .notes
            .iter()
            .any(|n| n.contains("yönünde") || n.contains("hükmü değildir")));
    }

    /// Türkçe katlama ile eşleşme + eşleşme çevresinden pencere.
    #[test]
    fn library_search_folds_turkish_and_keeps_context_window() {
        let db = db();
        let p = db
            .create_precedent(&precedent("Yargıtay", Some("2024/3"), Some("2025/4")))
            .expect("emsal");
        let mut body = String::new();
        for _ in 0..40 {
            body.push_str("dolgu metni ");
        }
        body.push_str("İtirazın reddine karar verildi.");
        for _ in 0..40 {
            body.push_str(" sonrası");
        }
        db.add_precedent_text(&p.id, &text_of(&body))
            .expect("metin");

        let folded = db
            .search_precedents(&library_query(
                "itirazin reddine",
                SearchMode::Flexible,
                None,
            ))
            .expect("katlamalı arama");
        assert_eq!(folded.hits.len(), 1);
        let hit = &folded.hits[0];
        assert!(hit.snippet.contains("İtirazın reddine"));
        assert!(hit.snippet.starts_with('…'), "pencere metnin ortasından");
        let start = hit.match_start.expect("konum") as usize;
        assert!(start > 0);
        // Konum gerçekten eşleşmenin başını gösteriyor.
        let at: String = body.chars().skip(start).take(8).collect();
        assert!(at.starts_with("İtirazın"));

        // Birebir arama Türkçe karakterle de aynı yeri bulur.
        let exact = db
            .search_precedents(&library_query("İtirazın reddine", SearchMode::Exact, None))
            .expect("birebir arama");
        assert_eq!(exact.hits.len(), 1);
    }

    /// F12-T14s: kütüphane araması kesme işareti yazımını eşitler ve **konumu**
    /// bulur — `'` yazan sorgu `’` yazan kararda üç kipte de eşleşir,
    /// `match_start` gerçek aralığı gösterir; işaret **silinmez** (eksik
    /// kesme işaretli sorgu eşleşmez).
    #[test]
    fn library_search_matches_apostrophe_variants_and_locates_the_match() {
        let db = db();
        let p = db
            .create_precedent(&precedent(
                "Anayasa Mahkemesi",
                Some("2024/77"),
                Some("2025/78"),
            ))
            .expect("emsal");
        let mut body = String::new();
        for _ in 0..40 {
            body.push_str("dolgu metni ");
        }
        body.push_str("Anayasa’nın 2. maddesi iptal edildi.");
        for _ in 0..40 {
            body.push_str(" sonrası");
        }
        db.add_precedent_text(&p.id, &text_of(&body))
            .expect("metin");

        let query = "Anayasa'nın 2. maddesi";
        for mode in [SearchMode::Exact, SearchMode::Phrase, SearchMode::Flexible] {
            let page = db
                .search_precedents(&library_query(query, mode, None))
                .expect("arama");
            assert_eq!(page.matched, 1, "kip {mode:?} kesme işaretini eşitlemeli");
            let hit = &page.hits[0];
            assert!(
                hit.snippet.contains("Anayasa’nın 2. maddesi"),
                "kip {mode:?} snippet eşleşmeyi göstermeli"
            );
            let start = hit.match_start.expect("eşleşme konumu") as usize;
            let at: String = body.chars().skip(start).take(12).collect();
            assert!(
                at.starts_with("Anayasa’nın"),
                "kip {mode:?} konum gerçek eşleşmeyi göstermeli: {at}"
            );
            assert_eq!(
                hit.match_length,
                Some(query.chars().count() as i64),
                "kip {mode:?} uzunluk sorgu uzunluğu"
            );
        }

        // Kesme işareti silinmez: işaretsiz sorgu işaretli metni bulmaz.
        let without = db
            .search_precedents(&library_query(
                "Anayasanın 2. maddesi",
                SearchMode::Exact,
                None,
            ))
            .expect("arama");
        assert_eq!(without.matched, 0, "eksik kesme işareti eşleşmemeli");
    }

    /// F12-T14t: `İfade`/`Esnek` eşleştiricisi belirteçleri **bitişik** sayar
    /// ve araya noktalama girebilir; konum katmanı bu köprüyü kurmazsa
    /// eşleşme bulunur ama `match_start`/`match_length` boş kalır, snippet
    /// metnin başından gösterilir. `Tam` kipi noktalamaya duyarlı kalır.
    #[test]
    fn library_search_locates_matches_bridged_across_punctuation() {
        let db = db();
        let p = db
            .create_precedent(&precedent("Yargıtay", Some("2024/91"), Some("2025/92")))
            .expect("emsal");
        let mut body = String::new();
        for _ in 0..40 {
            body.push_str("dolgu metni ");
        }
        body.push_str("Kredi-kartı borcuna ilişkin itiraz reddedildi.");
        for _ in 0..40 {
            body.push_str(" sonrası");
        }
        db.add_precedent_text(&p.id, &text_of(&body))
            .expect("metin");

        for mode in [SearchMode::Phrase, SearchMode::Flexible] {
            let page = db
                .search_precedents(&library_query("kredi kartı", mode, None))
                .expect("arama");
            assert_eq!(
                page.matched, 1,
                "kip {mode:?} noktalama köprüsüyle eşleşmeli"
            );
            let hit = &page.hits[0];
            assert!(
                hit.snippet.contains("Kredi-kartı"),
                "kip {mode:?} snippet eşleşmeyi göstermeli"
            );
            assert!(
                hit.snippet.starts_with('…'),
                "kip {mode:?} pencere metnin ortasından olmalı"
            );
            let start = hit.match_start.expect("eşleşme konumu") as usize;
            assert!(start > 0);
            let at: String = body.chars().skip(start).take(11).collect();
            assert_eq!(
                at, "Kredi-kartı",
                "kip {mode:?} konum gerçek aralığı göstermeli"
            );
            assert_eq!(
                hit.match_length,
                Some(11),
                "kip {mode:?} uzunluk kaynak aralığı (noktalama dahil)"
            );
        }

        // `Esnek` son belirteçte öneği kabul eder; konum tam belirteci kapsar.
        let prefix = db
            .search_precedents(&library_query("kredi kart", SearchMode::Flexible, None))
            .expect("arama");
        assert_eq!(prefix.matched, 1);
        assert_eq!(prefix.hits[0].match_length, Some(11));

        // `Tam` kipi noktalamaya duyarlı kalır: boşluklu sorgu tireli metni bulmaz.
        let exact = db
            .search_precedents(&library_query("kredi kartı", SearchMode::Exact, None))
            .expect("arama");
        assert_eq!(exact.matched, 0, "Tam kipi noktalamaya duyarlı kalmalı");
    }

    /// F12-T14t (birim): konum katmanı belirteç köprüsünü **yalnız** belirteç
    /// kiplerinde kurar; `Tam` kipi noktalamaya duyarlı kalır ve köprü yalnız
    /// **bitişik** belirteçlerde çalışır (uydurma konum yok).
    #[test]
    fn punctuation_bridge_layer_is_mode_scoped_and_never_invents_positions() {
        let text = "Mahkeme kredi-kartı borcuna ilişkin itirazı reddetti.";
        // "Mahkeme " = 8 karakter; "kredi-kartı" = 11 karakter.
        assert_eq!(
            locate_in_text(text, "kredi kartı", SearchMode::Phrase),
            Some((8, 11))
        );
        assert_eq!(
            locate_in_text(text, "kredi kartı", SearchMode::Flexible),
            Some((8, 11))
        );
        // `Tam` kipi noktalamaya duyarlı: tire ile boşluk eşitlenmez.
        assert_eq!(locate_in_text(text, "kredi kartı", SearchMode::Exact), None);
        // `İfade` son belirteçte önek kabul etmez; `Esnek` kabul eder ve konum
        // eşleşen **tam** belirteci kapsar (eşleştiriciyle aynı kural).
        assert_eq!(locate_in_text(text, "kredi kart", SearchMode::Phrase), None);
        assert_eq!(
            locate_in_text(text, "kredi kart", SearchMode::Flexible),
            Some((8, 11))
        );
        // Virgülle ayrılmış belirteçler de köprülenir.
        assert_eq!(
            locate_in_text(
                "itirazın reddine, karar verildi",
                "reddine karar",
                SearchMode::Phrase
            ),
            Some((9, 14))
        );
        // Belirteçler bitişik değilse konum **uydurulmaz**.
        assert_eq!(
            locate_in_text(
                "itirazın reddine ve karar verildi",
                "reddine karar",
                SearchMode::Phrase
            ),
            None
        );
        // Künye (docket) kipi metin konumu üretmez.
        assert_eq!(
            locate_in_text(text, "kredi kartı", SearchMode::Docket),
            None
        );
    }

    /// F12-T14u: satır sonunda tire ile bölünmüş kelime tek belirteç olarak
    /// arandığında (`bedellini`) `İfade`/`Esnek` kipinde eşleşir ve konum
    /// **kaynak aralığını** (tire + satır sonu dahil) verir; `Tam` kipi
    /// noktalamaya duyarlı kalır. Gerçek tire ve paragraf ayrımı birleştirilmez.
    #[test]
    fn library_search_locates_words_broken_across_a_line() {
        let db = db();
        let p = db
            .create_precedent(&precedent("Yargıtay", Some("2024/95"), Some("2025/96")))
            .expect("emsal");
        let mut body = String::new();
        for _ in 0..40 {
            body.push_str("dolgu metni ");
        }
        body.push_str(
            "Sözleşmede öngörülen bedel-\nlini ödemesi yapılmadı. Kredi-kartı borcu da vardı.",
        );
        for _ in 0..40 {
            body.push_str(" sonrası");
        }
        db.add_precedent_text(&p.id, &text_of(&body))
            .expect("metin");

        for mode in [SearchMode::Phrase, SearchMode::Flexible] {
            let page = db
                .search_precedents(&library_query("bedellini", mode, None))
                .expect("arama");
            assert_eq!(
                page.matched, 1,
                "kip {mode:?} satır sonu tiresini birleştirmeli"
            );
            let hit = &page.hits[0];
            assert!(
                hit.snippet.contains("bedel-\nlini"),
                "kip {mode:?} snippet kaynağı göstermeli"
            );
            assert!(
                hit.snippet.starts_with('…'),
                "kip {mode:?} pencere metnin ortasından olmalı"
            );
            let start = hit.match_start.expect("eşleşme konumu") as usize;
            let at: String = body.chars().skip(start).take(11).collect();
            assert_eq!(
                at, "bedel-\nlini",
                "kip {mode:?} konum kaynak aralığını göstermeli"
            );
            assert_eq!(
                hit.match_length,
                Some(11),
                "kip {mode:?} uzunluk kaynak aralığı (tire ve satır sonu dahil)"
            );
        }

        // `Tam` kipi noktalamaya duyarlı kalır.
        let exact = db
            .search_precedents(&library_query("bedellini", SearchMode::Exact, None))
            .expect("arama");
        assert_eq!(
            exact.matched, 0,
            "Tam kipi satır sonu tiresini birleştirmemeli"
        );

        // Satır sonu olmayan tire gerçektir; kelime birleştirilmez.
        let real = db
            .search_precedents(&library_query("kredikartı", SearchMode::Phrase, None))
            .expect("arama");
        assert_eq!(real.matched, 0, "gerçek tire birleştirilmemeli");
    }

    /// F12-T14ab — **kütüphane araması ligatürü açar ve konumu kaynak
    /// aralığından verir:** emsal tam metni PDF'ten geldiği için `taraﬂar`
    /// (`U+FB02`) yazar; avukat `taraflar` arar. Arama doğrulaması ve konum
    /// yolu dosya aramasıyla ortaktır (`SearchMatcher` + `locate_in_text`) —
    /// ligatür açılmadan eşleşme **0** dönüyordu (sessiz yanlış negatif).
    #[test]
    fn library_search_opens_pdf_ligatures_and_keeps_the_source_range() {
        let db = db();
        let ligatured = db
            .create_precedent(&precedent("Yargıtay", Some("2024/96"), Some("2025/97")))
            .expect("emsal");
        let mut body = String::new();
        for _ in 0..40 {
            body.push_str("dolgu metni ");
        }
        body.push_str("Sözleşmenin tara\u{FB02}ar arasında kurulmuştur.");
        db.add_precedent_text(&ligatured.id, &text_of(&body))
            .expect("metin");
        let plain = db
            .create_precedent(&precedent("Danıştay", Some("2024/97"), Some("2025/98")))
            .expect("emsal");
        db.add_precedent_text(
            &plain.id,
            &text_of("Sözleşmenin taraflar arasında kurulduğu kabul edilmiştir."),
        )
        .expect("metin");

        for mode in [SearchMode::Exact, SearchMode::Phrase, SearchMode::Flexible] {
            let page = db
                .search_precedents(&library_query("taraflar", mode, None))
                .expect("arama");
            assert_eq!(
                page.matched, 2,
                "kip {mode:?}: ligatürlü ve düz emsal birlikte bulunmalı"
            );
            let hit = page
                .hits
                .iter()
                .find(|hit| hit.precedent_id == ligatured.id)
                .expect("ligatürlü emsal");
            let start = hit.match_start.expect("eşleşme konumu");
            let at: String = body
                .chars()
                .skip(usize::try_from(start).expect("start"))
                .take(7)
                .collect();
            assert_eq!(
                at, "tara\u{FB02}ar",
                "kip {mode:?}: konum kaynak aralığını göstermeli"
            );
            assert_eq!(
                hit.match_length,
                Some(7),
                "kip {mode:?}: uzunluk kaynak karakter sayısıdır"
            );
            assert!(
                hit.snippet.contains("tara\u{FB02}ar"),
                "kip {mode:?}: snippet kaynağı gösterir"
            );
        }

        // Ligatürlü sorgu düz metni de bulur (PDF'ten kopyalama yönü).
        let copied = db
            .search_precedents(&library_query("tara\u{FB02}ar", SearchMode::Phrase, None))
            .expect("arama");
        assert_eq!(copied.matched, 2, "ligatürlü sorgu iki yönlü eşleşmeli");

        // Noktalama köprüsü + ligatür birlikte: `taraflar arasında` sorgusu
        // `taraﬂar, arasında` metninde bulunur ve konum **kaynak aralığıdır**
        // (ligatür tek glif; virgül ve boşluk dahil 17 karakter).
        let bridged = db
            .create_precedent(&precedent("Sayıştay", Some("2024/98"), Some("2025/99")))
            .expect("emsal");
        db.add_precedent_text(
            &bridged.id,
            &text_of("Sözleşmenin tara\u{FB02}ar, arasında kurulduğu kabul edilmiştir."),
        )
        .expect("metin");
        let page = db
            .search_precedents(&library_query(
                "taraflar arasında",
                SearchMode::Phrase,
                None,
            ))
            .expect("arama");
        let hit = page
            .hits
            .iter()
            .find(|hit| hit.precedent_id == bridged.id)
            .expect("köprü + ligatür");
        let start = usize::try_from(hit.match_start.expect("eşleşme konumu")).expect("start");
        let at: String = "Sözleşmenin tara\u{FB02}ar, arasında kurulduğu kabul edilmiştir."
            .chars()
            .skip(start)
            .take(17)
            .collect();
        assert_eq!(
            at, "tara\u{FB02}ar, arasında",
            "köprü konumu kaynak aralığı"
        );
        assert_eq!(hit.match_length, Some(17), "köprü uzunluğu kaynak aralığı");
    }

    /// F12-T14ac — kütüphane araması **görünmez biçim karakterlerini** yok
    /// sayar: emsal metni PDF/DOCX'ten geldiğinde kelimenin içine `U+200B`
    /// (sıfır genişlikli boşluk) ya da `U+00AD` (yumuşak tire) girebilir;
    /// görünmez oldukları için kullanıcı farkı göremez. Üç kip de bulmalı ve
    /// konum **kaynak aralığı** olmalı (görünmez karakter dahil 9 karakter).
    #[test]
    fn library_search_ignores_invisible_format_characters_and_keeps_the_source_range() {
        let db = db();
        let zwsp_text = "Sözleşmenin tara\u{200B}flar arasında kurulmuştur.";
        let zwsp = db
            .create_precedent(&precedent("Yargıtay", Some("2024/96"), Some("2025/97")))
            .expect("emsal");
        db.add_precedent_text(&zwsp.id, &text_of(zwsp_text))
            .expect("metin");
        let shy = db
            .create_precedent(&precedent("Danıştay", Some("2024/97"), Some("2025/98")))
            .expect("emsal");
        db.add_precedent_text(
            &shy.id,
            &text_of("Sözleşmenin tara\u{00AD}flar arasında kurulmuştur."),
        )
        .expect("metin");
        let plain = db
            .create_precedent(&precedent("Sayıştay", Some("2024/98"), Some("2025/99")))
            .expect("emsal");
        db.add_precedent_text(
            &plain.id,
            &text_of("Sözleşmenin taraflar arasında kurulmuştur."),
        )
        .expect("metin");

        for mode in [SearchMode::Exact, SearchMode::Phrase, SearchMode::Flexible] {
            let page = db
                .search_precedents(&library_query("taraflar", mode, None))
                .expect("arama");
            assert_eq!(
                page.matched, 3,
                "kip {mode:?}: görünmez karakter eşleşmeyi bölmemeli"
            );
            let hit = page
                .hits
                .iter()
                .find(|hit| hit.precedent_id == zwsp.id)
                .expect("zwsp emsali");
            assert_eq!(
                hit.match_start,
                Some(12),
                "kip {mode:?}: konum kaynağı göstermeli"
            );
            assert_eq!(
                hit.match_length,
                Some(9),
                "kip {mode:?}: uzunluk kaynak karakter sayısıdır"
            );
            assert!(
                hit.snippet.contains("tara\u{200B}flar"),
                "kip {mode:?}: snippet kaynağı gösterir"
            );
        }

        // PDF'ten kopyalanan görünmez karakterli sorgu da üç kipte bulur.
        for mode in [SearchMode::Exact, SearchMode::Phrase, SearchMode::Flexible] {
            let page = db
                .search_precedents(&library_query("tara\u{200B}flar", mode, None))
                .expect("arama");
            assert_eq!(page.matched, 3, "kip {mode:?}: kopyalanmış sorgu");
        }
    }

    /// F12-T14u (birim): konum katmanı satır sonu tiresini **yalnız** belirteç
    /// kiplerinde birleştirir; `Tam` noktalamaya duyarlı kalır, harf
    /// sadeleştirmesi kipin kuralından gelir (`İfade` harfleri korur).
    #[test]
    fn line_break_hyphen_layer_is_mode_scoped_and_keeps_source_range() {
        let text = "Sözleşmede bedel-\nlini ödenmedi.";
        // "Sözleşmede " = 11 karakter; "bedel-\nlini" = 11 karakter.
        assert_eq!(
            locate_in_text(text, "bedellini", SearchMode::Phrase),
            Some((11, 11))
        );
        assert_eq!(
            locate_in_text(text, "bedellini", SearchMode::Flexible),
            Some((11, 11))
        );
        assert_eq!(locate_in_text(text, "bedellini", SearchMode::Exact), None);
        // Gerçek tire birleştirilmez.
        assert_eq!(
            locate_in_text("kredi-kartı borcu", "kredikartı", SearchMode::Phrase),
            None
        );
        // İki satır sonu paragraf ayrımıdır.
        assert_eq!(
            locate_in_text("bedel-\n\nlini", "bedellini", SearchMode::Phrase),
            None
        );
        // `İfade` harfleri sadeleştirmez; `Esnek` sadeleştirir.
        assert_eq!(
            locate_in_text("şir-\nket kaydı", "sirket", SearchMode::Phrase),
            None
        );
        assert_eq!(
            locate_in_text("şir-\nket kaydı", "sirket", SearchMode::Flexible),
            Some((0, 8))
        );
        // Yumuşak tire görünmez: konum kaynak aralığını verir.
        assert_eq!(
            locate_in_text("bedel\u{00AD}lini ödendi", "bedellini", SearchMode::Phrase),
            Some((0, 10))
        );
    }

    /// **F12-T14ag (kırmızı-önce):** eşleşmenin **son** karakteri ayrışmış
    /// (NFD) Türkçe harfse kaynak aralığı birleşen işareti de kapsamalıdır.
    /// T14af'ın dürüst sınırı (d): metnin en sonundaki ayrışmış harfte aralık
    /// son işareti kaçırıyordu (±1); aynı sınıf belirteç köprüsünde her yerde.
    #[test]
    fn decomposed_final_letter_keeps_the_combining_mark_in_the_source_span() {
        // Metnin en sonu: `ş` = s + U+0327. "Karar " 6, "bedelş" kaynakta 7.
        assert_eq!(
            locate_in_text("Karar bedels\u{327}", "bedelş", SearchMode::Phrase),
            Some((6, 7)),
            "metin sonundaki birleşen işaret aralığa dahil olmalı"
        );
        // Negatif kontrol: son karakter **birleşik** (NFC) harfse uzunluk bir
        // artmaz — küme kuralı yalnız gerçek birleşen işarette devreye girer.
        assert_eq!(
            locate_in_text("Karar bedel", "karar bedel", SearchMode::Phrase),
            Some((0, 11)),
            "birleşik harfte fazladan uzunluk yok"
        );
        // Sondaki satır sonu yutulmaz: kaynak "Karar bedels\u{327}\n" → 7.
        assert_eq!(
            locate_in_text("Karar bedels\u{327}\n", "bedelş", SearchMode::Phrase),
            Some((6, 7)),
            "yalnız birleşen işaret sayılır, sondaki satır sonu değil"
        );
        // Belirteç köprüsü (araya tire girdi): son belirteç ayrışmış biter.
        assert_eq!(
            locate_in_text("Karar - bedels\u{327}", "karar bedelş", SearchMode::Phrase),
            Some((0, 15)),
            "köprü konumu son harfin işaretini kapsamalı"
        );
    }

    /// T14ag'in dürüst sınırları (b) ve (c): küme kuralı `compose_precomposed`
    /// tablosuyla sınırlıydı. Türkçe olmayan aksan (`s` + `U+0301` = `ś`) ve
    /// aynı harften sonra gelen **ikinci** birleşen işaret de görsel olarak
    /// önceki karaktere aittir; kaynak aralığı ikisini de kapsar. Virgül küme
    /// sayılmaz (negatif kontrol), NFC harfte fazladan uzunluk yoktur.
    /// F12-T14aq notu: aksan artık **harf kimliğidir** — `ś` ayrışmış yazımı
    /// `s` sorgusuyla eşleşmez; aralık ölçümü birleşik iğneyle yapılır.
    #[test]
    fn combining_marks_outside_the_turkish_table_extend_the_source_span() {
        assert_eq!(
            locate_in_text("Karar bedels\u{301}", "bedelś", SearchMode::Phrase),
            Some((6, 7)),
            "Türkçe olmayan aksan (s + U+0301) aralığa dahil olmalı"
        );
        assert_eq!(
            locate_in_text("Karar bedels\u{327}\u{301}", "bedelş", SearchMode::Phrase),
            Some((6, 8)),
            "ardışık iki birleşen işaret tek kümede kapanır"
        );
        assert_eq!(
            locate_in_text("Karar bedels\u{327}, dedi.", "bedelş", SearchMode::Phrase),
            Some((6, 7)),
            "virgül kümeye girmez"
        );
        // Harf katlaması gereken eşleşme (büyük harf) `mapped_span` yolundan
        // geçer; eşleşme metnin ortasında bitse de işaret aralığa girer.
        assert_eq!(
            locate_in_text("Karar BEDELS\u{301} dedi.", "bedelś", SearchMode::Phrase),
            Some((6, 7)),
            "katlanmış eşleşmede sondaki işaret kaçmaz"
        );
        assert_eq!(
            locate_in_text("Karar bedels\u{327}\u{302}", "bedelş", SearchMode::Phrase),
            Some((6, 8)),
            "tabanla birleşmeyen ikinci işaret de kümeye girer"
        );
        assert_eq!(
            locate_in_text("Karar bedelş.", "bedelş", SearchMode::Phrase),
            Some((6, 6)),
            "NFC harfte fazladan uzunluk yok"
        );
    }

    /// **F12-T14ai (kırmızı-önce):** konumlayıcının **boşluk katlama** ve
    /// **harf katlama** katmanları da uzunluğu **kaynak aralığından** okur.
    /// T14ah sonrası kalan iki katman hâlâ sadeleştirilmiş koordinatı
    /// döndürüyordu: kaynakta birden çok boşluk tek boşluğa katlanınca aralık
    /// kısa kalıyor (son harf vurgudan düşüyor), `I`→`i` harf katlaması
    /// katlanmış boşlukla birleşince fark büyüyor.
    #[test]
    fn folded_position_layers_report_the_source_span() {
        // Boşluk katlama katmanı: kaynakta `\n` + boşluk iki karakterdir,
        // sadeleştirmede tek boşluk. Eşleşme `kira`da başlar (6), kaynakta
        // `bedelini` ile birlikte 14 karakter sürer.
        assert_eq!(
            locate_in_text(
                "Karar kira\n bedelini ödedi.",
                "kira bedelini",
                SearchMode::Phrase
            ),
            Some((6, 14)),
            "katlanmış boşluk kaynak aralığında iki karakterdir"
        );
        // Harf katlama katmanı: yalnız `fold_char` (`I`→`i`) eşitler (Türkçe
        // küçük harf `ı` üretir), kaynakta satır sonu + iki boşluk vardır.
        assert_eq!(
            locate_in_text("KARAR\n  KIRA bedeli", "karar kira", SearchMode::Exact),
            Some((0, 12)),
            "harf katlama katmanı kaynak aralığını döndürmeli"
        );
        // Harf katlama + ayrışmış (NFD) son harf: birleşen işaret de aralığa
        // girer (kaynak 12, katlanmış 11).
        assert_eq!(
            locate_in_text("KIRA bedels\u{327}", "kira bedels", SearchMode::Exact),
            Some((0, 12)),
            "katlama katmanı birleşen işareti kapsar"
        );
        // Negatif kontrol: tek boşluklu kaynakta fazladan uzunluk yok.
        assert_eq!(
            locate_in_text(
                "Karar kira bedelini ödedi.",
                "kira bedelini",
                SearchMode::Phrase
            ),
            Some((6, 13)),
            "tek boşlukta aralık değişmez"
        );
    }

    /// Esas/karar numarası künyeden de bulunur; metinde numara geçmese bile
    /// sonuç `metadata` olarak işaretlenir ve konum uydurulmaz.
    #[test]
    fn library_search_docket_mode_matches_metadata_only() {
        let db = db();
        let p = db
            .create_precedent(&precedent("Yargıtay", Some("2024/777"), Some("2025/888")))
            .expect("emsal");
        db.add_precedent_text(
            &p.id,
            &text_of("Metinde numara geçmiyor; yalnız gerekçe var."),
        )
        .expect("metin");

        let page = db
            .search_precedents(&library_query("2024/777 E.", SearchMode::Docket, None))
            .expect("arama");
        assert_eq!(page.hits.len(), 1);
        assert_eq!(page.hits[0].match_source, "metadata");
        assert!(page.hits[0].match_start.is_none());

        let other_year = db
            .search_precedents(&library_query("2023/777 E.", SearchMode::Docket, None))
            .expect("arama");
        assert_eq!(other_year.matched, 0);
    }

    #[test]
    fn library_search_limits_results_but_reports_total_matches() {
        let db = db();
        for index in 0..4 {
            let p = db
                .create_precedent(&precedent(
                    "Yargıtay",
                    Some(&format!("2024/{index}")),
                    Some(&format!("2025/{index}")),
                ))
                .expect("emsal");
            db.add_precedent_text(
                &p.id,
                &text_of(&format!("Karar {index} ORTAKKELIME içerir.")),
            )
            .expect("metin");
        }
        let page = db
            .search_precedents(&library_query("ORTAKKELIME", SearchMode::Auto, Some(2)))
            .expect("arama");
        assert_eq!(page.matched, 4);
        assert_eq!(page.hits.len(), 2);
        assert!(page.truncated);
        assert!(page.notes.iter().any(|n| n.contains("ilk 2")));

        let clamped = db
            .search_precedents(&library_query("ORTAKKELIME", SearchMode::Auto, Some(9_999)))
            .expect("arama");
        assert_eq!(clamped.limit, MAX_PRECEDENT_SEARCH_LIMIT);
        assert_eq!(clamped.hits.len(), 4);
        assert!(!clamped.truncated);
    }

    #[test]
    fn library_search_rejects_empty_query() {
        let db = db();
        assert_eq!(
            db.search_precedents(&library_query("   ", SearchMode::Auto, None))
                .unwrap_err()
                .code(),
            "E_SEARCH_QUERY"
        );
    }

    /// Belge sürümü + ayrıştırma koşusu + sayfalar kurar (F12-T13 testleri).
    /// `pages` = (metin, `text_origin`) çiftleri.
    fn document_version_with_pages(db: &Database, pages: &[(&str, &str)], status: &str) -> String {
        let case = db
            .create_case(&NewCase {
                title: "Kira".into(),
                case_kind: CaseKind::Review,
                reference_code: None,
                jurisdiction_label: None,
                practice_area: None,
                sensitivity: crate::Sensitivity::Normal,
                default_ai_policy: crate::AiPolicy::Off,
            })
            .expect("case");
        let blob = db
            .create_blob_record(&format!("st-f12-{}", uuid::Uuid::now_v7()), 10, "aad")
            .expect("blob");
        let doc = db
            .create_document(&case.id, "Karar", "pdf", None, "unknown")
            .expect("belge");
        let version = db
            .add_version(
                &doc.id,
                &case.id,
                &blob,
                &"e".repeat(64),
                10,
                "application/pdf",
            )
            .expect("sürüm");
        let run = db
            .start_parse_run(&version.id, &case.id, "pymupdf", "1.24", "{}")
            .expect("koşu");
        let new_pages: Vec<crate::NewPage> = pages
            .iter()
            .enumerate()
            .map(|(index, (text, origin))| crate::NewPage {
                index: i64::try_from(index).unwrap_or(0),
                text: (*text).to_string(),
                origin: (*origin).to_string(),
                ..Default::default()
            })
            .collect();
        if !new_pages.is_empty() {
            db.store_pages(&run.id, &case.id, &new_pages)
                .expect("sayfalar");
        }
        db.finish_parse_run(&run.id, status, &[]).expect("bitir");
        version.id
    }

    #[test]
    fn document_text_transfer_joins_pages_and_verifies_quotes() {
        let db = db();
        let p = db
            .create_precedent(&precedent("Yargıtay", Some("2024/71"), Some("2025/72")))
            .expect("emsal");
        let version_id = document_version_with_pages(
            &db,
            &[
                ("Birinci sayfa metni.", "native"),
                ("İkinci sayfa metni.", "native"),
            ],
            "succeeded",
        );

        let result = db
            .precedent_text_from_document(&p.id, &version_id)
            .expect("aktarım");
        assert!(result.written);
        assert_eq!(result.pages, 2);
        assert_eq!(result.ocr_pages, 0);
        assert_eq!(result.empty_pages, 0);
        assert_eq!(result.engine, "pymupdf");
        assert_eq!(result.parse_status, "succeeded");
        assert_eq!(result.version.source_kind, "document");
        assert_eq!(
            result.version.document_version_id.as_deref(),
            Some(version_id.as_str())
        );
        assert_eq!(
            result.char_count,
            i64::try_from(
                "Birinci sayfa metni.\n\nİkinci sayfa metni."
                    .chars()
                    .count()
            )
            .expect("sayı")
        );
        assert!(result.version.has_text);

        // Alıntı doğrulaması gerçek metin üzerinde çalışır: sayfa sınırı aşılsa da
        // (çift satır sonu) ikinci sayfadaki ifade bulunur.
        let verification = db
            .verify_precedent_quote(&p.id, "İkinci sayfa metni")
            .expect("doğrulama");
        assert_eq!(verification.state, "match");

        // Denetim: hangi koşudan geldiği yazılır, metin yazılmaz.
        let metadata: String = db
            .conn()
            .query_row(
                "SELECT metadata_allowlist FROM audit_events WHERE operation='text_from_document' ORDER BY sequence DESC LIMIT 1",
                [],
                |row| row.get(0),
            )
            .expect("denetim");
        assert!(metadata.contains(&result.parse_run_id));
        assert!(!metadata.contains("Birinci sayfa metni"));
    }

    #[test]
    fn document_text_transfer_reports_ocr_and_empty_pages() {
        let db = db();
        let p = db
            .create_precedent(&precedent("Yargıtay", Some("2024/81"), Some("2025/82")))
            .expect("emsal");
        let version_id = document_version_with_pages(
            &db,
            &[
                ("Taranmış sayfa.", "ocr"),
                ("   ", "native"),
                ("", "native"),
            ],
            "partial",
        );
        let result = db
            .precedent_text_from_document(&p.id, &version_id)
            .expect("aktarım");
        assert_eq!(result.pages, 3);
        assert_eq!(result.ocr_pages, 1);
        assert_eq!(result.empty_pages, 2);
        assert!(
            result.notes.iter().any(|n| n.contains("1 sayfa OCR")),
            "OCR notu yok: {:?}",
            result.notes
        );
        assert!(result.notes.iter().any(|n| n.contains("2 sayfa metinsiz")));
        assert!(result.notes.iter().any(|n| n.contains("kısmi")));
        // Boş sayfa metne girmedi; metin yalnız OCR sayfasından.
        assert_eq!(
            result.char_count,
            i64::try_from("Taranmış sayfa.".chars().count()).unwrap()
        );
    }

    #[test]
    fn document_text_transfer_refuses_without_parseable_source() {
        let db = db();
        let p = db
            .create_precedent(&precedent("Yargıtay", Some("2024/91"), Some("2025/92")))
            .expect("emsal");

        // Hiç ayrıştırma yok.
        let case = db
            .create_case(&NewCase {
                title: "Kira".into(),
                case_kind: CaseKind::Review,
                reference_code: None,
                jurisdiction_label: None,
                practice_area: None,
                sensitivity: crate::Sensitivity::Normal,
                default_ai_policy: crate::AiPolicy::Off,
            })
            .expect("case");
        let blob = db.create_blob_record("st-none", 10, "aad").expect("blob");
        let doc = db
            .create_document(&case.id, "Ham", "pdf", None, "unknown")
            .expect("belge");
        let unparsed = db
            .add_version(
                &doc.id,
                &case.id,
                &blob,
                &"f".repeat(64),
                10,
                "application/pdf",
            )
            .expect("sürüm");
        assert_eq!(
            db.precedent_text_from_document(&p.id, &unparsed.id)
                .unwrap_err()
                .code(),
            "E_PRECEDENT_SOURCE"
        );

        // Yalnız **başarısız** koşu var: metin yok sayılır, yazılmaz.
        let failed = document_version_with_pages(&db, &[("Metin", "native")], "failed");
        assert_eq!(
            db.precedent_text_from_document(&p.id, &failed)
                .unwrap_err()
                .code(),
            "E_PRECEDENT_SOURCE"
        );

        // Sayfalar var ama hepsi boş.
        let empty = document_version_with_pages(&db, &[("  ", "native")], "succeeded");
        assert_eq!(
            db.precedent_text_from_document(&p.id, &empty)
                .unwrap_err()
                .code(),
            "E_PRECEDENT_SOURCE"
        );

        assert!(
            db.precedent_versions(&p.id).expect("sürümler").is_empty(),
            "başarısız aktarım sürüm yazmamalı"
        );
    }

    #[test]
    fn document_text_transfer_does_not_duplicate_same_hash() {
        let db = db();
        let p = db
            .create_precedent(&precedent("Yargıtay", Some("2024/101"), Some("2025/102")))
            .expect("emsal");
        let version_id =
            document_version_with_pages(&db, &[("Aynı karar metni.", "native")], "succeeded");

        let first = db
            .precedent_text_from_document(&p.id, &version_id)
            .expect("ilk");
        assert!(first.written);
        let second = db
            .precedent_text_from_document(&p.id, &version_id)
            .expect("ikinci");
        assert!(!second.written);
        assert_eq!(second.version.id, first.version.id);
        assert!(second.notes.iter().any(|n| n.contains("zaten kayıtlı")));
        assert_eq!(db.precedent_versions(&p.id).expect("sürümler").len(), 1);
    }

    #[test]
    fn document_text_transfer_rejects_unknown_ids() {
        let db = db();
        let p = db
            .create_precedent(&precedent("Yargıtay", Some("2024/111"), Some("2025/112")))
            .expect("emsal");
        let version_id = document_version_with_pages(&db, &[("Metin.", "native")], "succeeded");
        assert_eq!(
            db.precedent_text_from_document("yok", &version_id)
                .unwrap_err()
                .code(),
            "E_NOT_FOUND"
        );
        assert_eq!(
            db.precedent_text_from_document(&p.id, "yok")
                .unwrap_err()
                .code(),
            "E_NOT_FOUND"
        );
        assert_eq!(
            db.precedent_text_from_document(&p.id, "   ")
                .unwrap_err()
                .code(),
            "E_NOT_FOUND"
        );
    }
}

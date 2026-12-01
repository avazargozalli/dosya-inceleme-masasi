use thiserror::Error;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("veritabanı açılamadı")]
    Open,
    #[error("kasa anahtarı yanlış veya veritabanı bozuk")]
    BadKey,
    #[error("migrasyon {version} checksum'ı değişmiş; dosya sonradan düzenlenmiş")]
    MigrationChecksum { version: u32 },
    #[error("migrasyon {version} uygulanamadı: {source}")]
    Migration {
        version: u32,
        #[source]
        source: rusqlite::Error,
    },
    #[error("şema sürümü beklenenden yeni: {found} > {expected}")]
    SchemaTooNew { found: u32, expected: u32 },
    #[error("güncelleme öncesi yedek alınamadı veya doğrulanamadı: {reason}")]
    MigrationBackup { reason: String },
    #[error("veri v{restored_version} sürümüne geri döndü (güvenlik kopyası: {safety_copy}) ama kasa yeniden açılamadı: {reason}")]
    RollbackReopen {
        restored_version: u32,
        safety_copy: String,
        reason: String,
    },
    #[error("diskte yeterli yer yok: {reason}")]
    DiskFull { reason: String },
    #[error(
        "yazılan dosya doğrulanamadı (hedef değiştirilmedi): beklenen sha256 {expected}, geri okunan {actual}"
    )]
    WriteVerify { expected: String, actual: String },
    #[error("kasa yanında dolu bir WAL dosyası var: kasa başka bir süreçte açık olabilir. Uygulamayı kapatıp kasayı bir kez açın, sonra geri dönüşü tekrarlayın")]
    RollbackWalBusy,
    #[error("kasa yanında yarım kalmış bir işlem günlüğü var (kasa düzgün kapanmamış): uygulamayı kapatıp kasayı bir kez açın, sonra geri dönüşü tekrarlayın")]
    RollbackJournalBusy,
    #[error("kasa dosyası okunamadı: dosya sistemi hatası (disk dolu ya da birim koptu olabilir): {reason}")]
    VaultIo { reason: String },
    #[error("yedek doğrulanamadı, hiçbir şey geri yüklenmedi: {reason}")]
    BackupInvalid { reason: String },
    #[error("hedef klasör boş değil; geri yükleme mevcut dosyaların üzerine yazmaz")]
    RestoreDestNotEmpty,
    #[error("bütünlük kontrolü başarısız: {0}")]
    Integrity(String),
    /// Veritabanı düzeyindeki dosya kapsamı kapısı (şema v31): bir satır, üst
    /// kaydının dosyasından farklı bir dosyaya yazılmak istendi ve tetikleyici
    /// reddetti. Çekirdek kapıları bunu daha erken (`E_NOT_FOUND`) yakalar; bu
    /// kod yalnız **doğrudan SQL** yazan yolu durdurur.
    #[error("dosya kapsamı ihlali: {table} satırı üst kaydının dosyasına bağlı değil")]
    ScopeViolation { table: String },
    #[error("SQL hatası: {0}")]
    Sql(rusqlite::Error),

    #[error("G/Ç hatası: {0}")]
    Io(#[from] std::io::Error),
    /// Gönderim maskesi sözleşmesi: terim biçimi, yer tutucu çakışması ya da
    /// okunamayan aralık haritası. **Neden** kararlı kod olarak taşınır
    /// (`E_MASK_TERM`, `E_MASK_TERMS_LIMIT`, `E_MASK_PLACEHOLDER`, `E_MASK_MAP`).
    #[error("gönderim maskesi reddedildi: {0}")]
    MaskRejected(&'static str),
    /// Karartma planından gönderim maskesi türetilemedi: plan bayat, geometri
    /// çözülemiyor ya da bölge metni kanıtlanamıyor. **Neden** taşır; eksik
    /// maskeyle gönderim yapılmaz.
    #[error("karartma planı gönderime uygulanamadı: {reason}")]
    PlanMaskInvalid { reason: String },
    /// Karartma planı sözleşmesi: planın bağlandığı çıktı sürümü kaynak
    /// sürümün **alt sürümü değil** ya da başka dosyaya ait. **Neden** taşır;
    /// yanlış bağ sicile yazılmaz.
    #[error("karartma planı bağı geçersiz: {reason}")]
    RedactionPlanInvalid { reason: String },
    #[error("geçersiz ayar değeri")]
    InvalidSetting,
    /// Notun kaynak listesi sözleşmesi (F07-T10 eki): kimlik biçimi, varlık,
    /// dosya aidiyeti, doğrulanmışlık ve sayı sınırı. **Neden** taşır; not
    /// doğrulanmamış kaynak kimliğiyle yazılmaz (INV-02).
    #[error("not kaynağı geçersiz: {reason}")]
    NoteSourceInvalid { reason: String },
    /// Çapa "kanıt" olarak kullanılamaz (`ambiguous`/`unresolved`): alıntı
    /// doğrulanmış bir konuma bağlı değil. `InvalidSetting`ten ayrıdır çünkü
    /// neden **kaynağın kendisidir**, istek biçimi değil.
    #[error("kaynak doğrulanmış değil; işaret bağlanmaz")]
    AnchorNotUsable,
    /// Olay tarihi sözleşmesi (şartname F08-T03): değer seçilen **kesinliğe**
    /// uymuyor (ay için gün, yıl için ay taşınamaz) ya da aralık sırası ters.
    /// **Neden** taşır; eksik gün uydurulmaz.
    #[error("olay tarihi geçersiz: {0}")]
    EventDateInvalid(&'static str),
    /// Dışa aktarma kaynak izi sözleşmesi (şartname §16.3/§433): kalem
    /// bilinmeyen/başka dosyaya ait bir sürümü gösteriyor, maskesiz/maskeli
    /// dışında bir durum taşıyor ya da biçim kuralını çiğniyor. **Neden**
    /// taşır; yanlış iz sicile yazılmaz (hiç yazmamak yanlış yazmaktan iyidir).
    #[error("dışa aktarma kaynağı geçersiz: {reason}")]
    ExportSourceInvalid { reason: String },
    /// Dışa aktarma **makbuzu** sözleşmesi (0060): tür, hedef türü, hedef yol,
    /// çıktı özeti ya da damga biçimi geçersiz. `ExportSourceInvalid`ten
    /// ayrıdır: orası **kalem/kaynak** izinin, burası makbuzun kendi
    /// alanlarının kuralıdır; ikisi ayrı hata koduyla raporlanır.
    #[error("dışa aktarma makbuzu geçersiz: {reason}")]
    ExportReceiptInvalid { reason: String },
    /// Kasa ayarı sözleşmesi: kapsam/anahtar/değer biçimi. `InvalidSetting`ten
    /// ayrıdır çünkü **neden** taşır (hangi anahtar, hangi kural).
    #[error("geçersiz kasa ayarı: {reason}")]
    SettingInvalid { reason: String },
    #[error("geçersiz etiket: boş, kontrol karakterli veya 40 karakterden uzun")]
    InvalidTag,
    /// Dosya tarafları sözleşmesi: bilinmeyen tür, boş/sınır üstü alan,
    /// yinelenen rol ya da birleştirme kuralı. **Neden** taşır.
    #[error("dosya tarafı işlemi geçersiz: {reason}")]
    ActorInvalid { reason: String },
    #[error("geçersiz arama filtresi: {0}")]
    SearchFilter(String),
    #[error("geçersiz arama sorgusu: {0}")]
    SearchQuery(String),
    #[error("arama imleci geçersiz ya da bu sorguya ait değil")]
    SearchCursor,
    #[error("{0}")]
    ChecklistRule(String),
    #[error("kayıt bulunamadı")]
    NotFound,
    #[error("kayıt başka bir oturumda değişmiş: beklenen sürüm {expected}, bulunan {actual}")]
    Conflict { expected: i64, actual: i64 },
    #[error("kasa kilitli")]
    VaultLocked,
    #[error("not geçmişi: {0}")]
    NoteHistory(String),
    #[error("alıntı segment metninde bulunamadı")]
    QuoteNotFound,
    #[error("alıntı birden fazla yerde geçiyor; konum belirsiz")]
    QuoteAmbiguous,
    #[error("alıntı hash'i içerikle uyuşmuyor")]
    QuoteHashMismatch,
    #[error("geçerli aktarım onayı yok")]
    AiConsent,
    /// Onay **vardı** ama bağlandığı varış yeri (uç nokta/model) artık
    /// yürürlükteki profille aynı değil: onay yenilenmeden çalıştırılamaz.
    /// `E_AI_CONSENT`ten ayrıdır — kullanıcıya "onay yok" değil "onay
    /// yenilenmeli" denir.
    #[error("sağlayıcının varış yeri (uç nokta/model) değişti; onay yenilenmeli")]
    AiProviderChanged,
    /// Onay **maskeye bağlıdır** (şartname §763 — «maskelemenin kaldırılması
    /// izni genişletir»): çalıştırmanın maskesi onaylanan maskeyle aynı değil.
    /// `E_AI_CONSENT`ten ayrıdır — kullanıcıya "onay yok" değil "maske değişti,
    /// onay yenilenmeli" denir.
    #[error("maskenin onaylanan maske tanımıyla eşleşmiyor; onay yenilenmeli")]
    AiMaskChanged,
    /// Onay bu sürümden **önce** alınmış (maske bağı yok): onaylanan maske
    /// bilinmediği için hiçbir gönderim yapılmaz — yeniden onay gerekir.
    #[error("onay maske bağını taşımıyor (eski onay); yeniden onay gerekir")]
    AiConsentUnbound,
    /// Onay **amaca özgüdür** (şartname §13.5): onaylanan amaç, çalıştırmanın
    /// görev türünü belirler. Tanınmayan amaç ne onaya yazılır ne de bir
    /// göreve eşlenir — bilinmeyen amaç sessizce "özet" koşmaz.
    #[error("aktarım onayı tanınmayan amaç taşıyor: «{0}»")]
    AiPurpose(String),
    #[error("sağlayıcı profili bulunamadı")]
    AiProvider,
    #[error("AI kapalı: sağlayıcı bağlanmadan aktarım onayı alınamaz")]
    AiOff,
    /// Aktarım makbuzu sicili: bilinmeyen durum ya da sonuçlanmış makbuzu
    /// yeniden yazma girişimi. Makbuz geriye dönük değiştirilemez.
    #[error("aktarım makbuzu: {0}")]
    AiReceipt(String),
    /// Görünen yanıt sicili (şartname §06.3 `ai_messages`): rol/durum kapalı
    /// küme dışında, içerik boş ya da kontrol karakterli, kaynak başvurusu
    /// biçimsiz. **Neden** taşır; kusurlu satır sicile yazılmaz.
    #[error("model yanıtı sicili: {0}")]
    AiMessageInvalid(&'static str),
    #[error("künye listesi: {0}")]
    Manifest(String),
    #[error("kaynak kullanım koşulu: {0}")]
    Terms(String),
    #[error("izinsiz toplu karar korpusu dağıtılmaz: {0}")]
    CorpusNotPermitted(String),
    #[error("emsal tam metni kaynaktan üretilemedi: {0}")]
    PrecedentSource(String),
    #[error("aday şeması geçersiz: {0}")]
    AiSchema(String),
    #[error("soru metni geçersiz: {0}")]
    AiQuestion(String),
    #[error("yanıtın dayanağı doğrulanmadı; sınırlı yanıt inceleme kuyruğuna gönderilmez: {0}")]
    AiAnswerLimited(String),
    #[error("çelişki iki doğrulanmış kaynakla sunulmalı: {0}")]
    AiContradiction(String),
    #[error("adaydaki alıntı kaynak olarak kullanılamaz: {0}")]
    AiQuote(String),
    #[error("alıntı denetimi için metin çok uzun (en çok 50.000 karakter)")]
    QuoteTextTooLong,
    #[error("metinde çok fazla alıntı var (en çok 30)")]
    QuoteTooMany,
    #[error("taranacak metin kapsamı çok büyük (20.000 sayfa); belge seçerek deneyin")]
    QuoteScopeTooLarge,
    #[error("iş kiralaması geçersiz: {0}")]
    JobLease(String),
    #[error("iş durumu bu işleme uygun değil: {0}")]
    JobState(String),
    #[error("iş ilerlemesi geçersiz: {0}")]
    JobProgress(String),
    #[error("ayrıştırma ayarları geçersiz: {0}")]
    JobOptions(String),
    #[error(
        "migrasyon {version} yabancı anahtar ihlali bıraktı ({violations} satır); geri alındı"
    )]
    MigrationForeignKeys { version: u32, violations: i64 },
}

/// SQLite hatası disk dolması mı?
///
/// SQLCipher bu hatayı bazen `SQLITE_ERROR` birincil koduyla bildiriyor
/// (`code: Unknown, extended_code: 1`) ve yalnız mesajda "database or disk is
/// full" yazıyor; bu yüzden kod kadar mesaj da denetlenir. Başka hiçbir SQLite
/// mesajı "is full" içermez.
pub(crate) fn sql_is_disk_full(err: &rusqlite::Error) -> bool {
    match err {
        rusqlite::Error::SqliteFailure(inner, message) => {
            inner.code == rusqlite::ErrorCode::DiskFull
                || message
                    .as_deref()
                    .is_some_and(|text| text.to_ascii_lowercase().contains("is full"))
        }
        _ => false,
    }
}

impl From<rusqlite::Error> for StorageError {
    /// Disk dolması ayrı koda (`E_DISK_FULL`) düşer: kullanıcıya "disk dolu"
    /// demek ile "SQL hatası" demek arasındaki fark, yedek alma sırasındaki
    /// müdahaleyi belirler. Diğer SQL hataları eskisi gibi.
    fn from(value: rusqlite::Error) -> Self {
        if sql_is_disk_full(&value) {
            return Self::DiskFull {
                reason: value.to_string(),
            };
        }
        // Şema v31 kapsam tetikleyicileri `RAISE(ABORT, 'DIM_SCOPE:<tablo>')`
        // kullanır. Önek **sabittir** (yerelleştirilmiş metin değil): başka bir
        // SQLite hatası bu koda düşmez.
        if let rusqlite::Error::SqliteFailure(_, Some(message)) = &value {
            if let Some(table) = message.strip_prefix("DIM_SCOPE:") {
                return Self::ScopeViolation {
                    table: table.to_string(),
                };
            }
            // Şema v44: tablo **dosya kapsamı** değil **kayıt bütünlüğü**
            // kapısıdır (`precedent_versions` çakışma işareti). Ayrı önek,
            // ayrı kod: kullanıcıya "dosya kapsamı ihlali" demek yanlış olurdu.
            if let Some(table) = message.strip_prefix("DIM_INTEGRITY:") {
                return Self::Integrity(format!("veri bütünlüğü kapısı: {table}"));
            }
        }
        Self::Sql(value)
    }
}

impl StorageError {
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Open => "E_DB_OPEN",
            Self::BadKey => "E_DB_KEY",
            Self::MigrationChecksum { .. } => "E_DB_MIGRATION_CHECKSUM",
            Self::Migration { .. } => "E_DB_MIGRATION",
            Self::SchemaTooNew { .. } => "E_DB_SCHEMA_NEWER",
            Self::MigrationBackup { .. } => "E_DB_MIGRATION_BACKUP",
            Self::RollbackReopen { .. } => "E_DB_ROLLBACK_REOPEN",
            Self::DiskFull { .. } => "E_DISK_FULL",
            Self::WriteVerify { .. } => "E_WRITE_VERIFY",
            Self::RollbackWalBusy => "E_DB_ROLLBACK_WAL",
            Self::RollbackJournalBusy => "E_DB_ROLLBACK_JOURNAL",
            Self::VaultIo { .. } => "E_DB_IO",
            Self::BackupInvalid { .. } => "E_BACKUP_INVALID",
            Self::RestoreDestNotEmpty => "E_RESTORE_DEST_NOT_EMPTY",
            Self::Integrity(_) => "E_DB_INTEGRITY",
            Self::ScopeViolation { .. } => "E_DB_SCOPE",
            Self::Sql(_) => "E_DB_SQL",
            Self::Io(_) => "E_IO",
            Self::MaskRejected(code) => code,
            Self::PlanMaskInvalid { .. } => "E_MASK_PLAN",
            Self::RedactionPlanInvalid { .. } => "E_REDACTION_PLAN",
            Self::InvalidSetting => "E_DB_SETTING",
            Self::NoteSourceInvalid { .. } => "E_NOTE_SOURCE",
            Self::AnchorNotUsable => "E_ANCHOR_NOT_USABLE",
            Self::EventDateInvalid(_) => "E_EVENT_DATE",
            Self::ExportSourceInvalid { .. } => "E_EXPORT_SOURCE",
            Self::ExportReceiptInvalid { .. } => "E_EXPORT_RECEIPT",
            Self::SettingInvalid { .. } => "E_DB_SETTING",
            Self::InvalidTag => "E_TAG_INVALID",
            Self::ActorInvalid { .. } => "E_DB_ACTOR",
            Self::SearchFilter(_) => "E_SEARCH_FILTER",
            Self::SearchQuery(_) => "E_SEARCH_QUERY",
            Self::SearchCursor => "E_SEARCH_CURSOR",
            Self::ChecklistRule(_) => "E_CHECKLIST_RULE",
            Self::NotFound => "E_NOT_FOUND",
            Self::Conflict { .. } => "E_ROW_VERSION",
            Self::VaultLocked => "E_VAULT_LOCKED",
            Self::NoteHistory(_) => "E_NOTE_HISTORY",
            Self::QuoteNotFound => "E_QUOTE_NOT_FOUND",
            Self::QuoteAmbiguous => "E_QUOTE_AMBIGUOUS",
            Self::QuoteHashMismatch => "E_QUOTE_HASH",
            Self::AiConsent => "E_AI_CONSENT",
            Self::AiProviderChanged => "E_AI_PROVIDER_CHANGED",
            Self::AiMaskChanged => "E_AI_MASK_CHANGED",
            Self::AiConsentUnbound => "E_AI_CONSENT_UNBOUND",
            Self::AiPurpose(_) => "E_AI_PURPOSE",
            Self::AiProvider => "E_AI_PROVIDER",
            Self::AiOff => "E_AI_OFF",
            Self::AiReceipt(_) => "E_AI_RECEIPT",
            Self::AiMessageInvalid(_) => "E_AI_MESSAGE",
            Self::Manifest(_) => "E_MANIFEST",
            Self::Terms(_) => "E_TERMS",
            Self::CorpusNotPermitted(_) => "E_CORPUS_NOT_PERMITTED",
            Self::PrecedentSource(_) => "E_PRECEDENT_SOURCE",
            Self::AiSchema(_) => "E_AI_SCHEMA",
            Self::AiQuestion(_) => "E_AI_QUESTION",
            Self::AiAnswerLimited(_) => "E_AI_ANSWER_LIMITED",
            Self::AiContradiction(_) => "E_AI_CONTRADICTION",
            Self::AiQuote(_) => "E_AI_QUOTE",
            Self::QuoteTextTooLong => "E_QUOTE_TEXT",
            Self::QuoteTooMany => "E_QUOTE_TOO_MANY",
            Self::QuoteScopeTooLarge => "E_QUOTE_SCOPE",
            Self::JobLease(_) => "E_JOB_LEASE",
            Self::JobState(_) => "E_JOB_STATE",
            Self::JobProgress(_) => "E_JOB_PROGRESS",
            Self::JobOptions(_) => "E_JOB_OPTIONS",
            Self::MigrationForeignKeys { .. } => "E_DB_MIGRATION_FK",
        }
    }
}

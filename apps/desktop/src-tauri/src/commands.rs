use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

use base64::Engine as _;
use dim_cli_adapters::{
    discover, resolve_adapter_executable, run_probe, spec as adapter_spec, DiscoveryState,
    RunStatus, SPECS,
};
use dim_ingest::budget::{BudgetReport, WorkerBudget, WorkerKind};
use dim_ingest::inventory::DocumentInventory;
use dim_ingest::packaging::{
    read_manifest, verify_package, ManifestTotals, PackageVerification, TesseractStatus,
    WorkerManifest, MANIFEST_FILE,
};
use dim_ingest::worker::{
    dev_worker_dir, ParseProgress, RedactionOutcome, WorkerClient, WorkerError,
};
use dim_ingest::{import_path, ImportResult};
use dim_preview::{PreviewKey, PreviewStore};
use dim_providers::{AiRequest, ApiProvider, ContextSegment, Provider};
use dim_storage::{
    ActorMergeRow, AiCandidateRow, AiContextItemRow, AiRunRow, AnchorLocation, AnchorRow,
    BackupRunRow, CandidateReport, Case, CaseChecklistItemRow, CaseParties, CasePatch, CaseTagRow,
    ChecklistCopyResult, ChecklistTemplateRow, CitationCheckRow, CitationContext, ClaimRelationRow,
    ClaimRow, ConsentPreview, ContradictionAssessmentRow, CorpusCoverage, CorpusMode,
    CoverageReport, Database, DatabaseKey, Document, DocumentTagRow, DocumentVersion, EventPatch,
    EventRow, EventSourceRow, EvidenceLinkRow, ExportCoverage, ExportRow, InTextQuoteCheck,
    InTextQuoteInput, JobQueueSummary, JobRecovery, JobRow, LibraryInTextCheck, MarkRow,
    NewAiContextItem, NewAiRun, NewAnchor, NewBackupRun, NewCase, NewCaseParty, NewCitationCheck,
    NewClaim, NewClaimRelation, NewEvent, NewEvidenceLink, NewNote, NewPage, NewPrecedent,
    NewPrecedentNote, NewPrecedentText, NewRedactionPlan, NewRegionMark, NewReviewItem, NewTask,
    NewTransferConsent, NoteDraftInput, NoteDraftRow, NoteEdit, NoteRevisionRow, NoteRow,
    OutboxEventRow, PageRow, ParseRun, ParticipantRow, PrecedentBibliography,
    PrecedentDocumentText, PrecedentInTextCheck, PrecedentInTextInput, PrecedentNoteRow,
    PrecedentRow, PrecedentSearchPage, PrecedentSearchQuery, PrecedentUsageTerms,
    PrecedentVersionRow, ProviderProfileRow, QuoteVerification, RebindSuggestion, RedactionPlanRow,
    RedactionRegionInput, RedactionRegionRow, ReminderEnqueueResult, ReminderRow,
    ReviewCommitResult, ReviewDecisionRow, ReviewItemRow, ReviewTarget, SearchFilters, SearchHit,
    SearchMode, SearchPage, SearchQuery, SearchTotal, SegmentBlock, SetUsageTermsInput, SettingRow,
    TaskRow, TransferConsentListRow, TransferConsentRow, TransferReceiptRow, TransferSegmentRow,
};
use dim_vault::{UnlockedVault, VaultFile};
use serde::{Deserialize, Serialize};
use tauri::{Emitter, State};
use zeroize::Zeroizing;

use crate::error::ApiError;
use crate::state::{
    lock_vault, open_database, vault_id_from_master, AppState, RunningWorker, VaultState,
    WorkerSlotGuard,
};

use sha2::{Digest, Sha256};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateVaultResult {
    pub vault_path: String,
    pub recovery_key: String,
    pub vault_id: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VaultInfo {
    pub vault_path: String,
    pub vault_id: String,
    pub version: u8,
    pub created_at_unix: i64,
    pub locked: bool,
    pub schema_version: u32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VaultStatus {
    pub unlocked: bool,
    pub vault_path: Option<String>,
    pub vault_id: Option<String>,
    pub schema_version: Option<u32>,
    /// Bu açılışta güncelleme öncesi alınan yedek (varsa).
    pub pre_update_backup: Option<String>,
}

fn resolve_vault_path(input: &str) -> Result<PathBuf, ApiError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(ApiError::new("E_PATH", "Kasa konumu boş olamaz."));
    }
    let expanded = if let Some(rest) = trimmed.strip_prefix("~/") {
        home_dir()?.join(rest)
    } else {
        PathBuf::from(trimmed)
    };
    let absolute = if expanded.is_absolute() {
        expanded
    } else {
        home_dir()?.join(expanded)
    };
    if absolute.extension().and_then(|e| e.to_str()) == Some("dimvault") {
        Ok(absolute)
    } else {
        Ok(absolute.join("vault.dimvault"))
    }
}

fn home_dir() -> Result<PathBuf, ApiError> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .ok_or_else(|| ApiError::new("E_ENV", "Ev klasörü belirlenemedi."))
}

fn ensure_parent(path: &Path) -> Result<(), ApiError> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent)?;
    }
    Ok(())
}

#[tauri::command]
pub fn vault_create(
    state: State<'_, AppState>,
    path: String,
    password: String,
) -> Result<CreateVaultResult, ApiError> {
    let password = Zeroizing::new(password);
    let vault_path = resolve_vault_path(&path)?;
    ensure_parent(&vault_path)?;

    let (file, recovery, unlocked) = VaultFile::create(&vault_path, &password)?;
    let vault_id = vault_id_from_master(unlocked.master_key());
    let db = open_database(&file.path, &unlocked, &vault_id)?;

    let mut guard = state.lock();
    guard.unlocked = Some(unlocked);
    guard.db = Some(db);
    guard.path = Some(file.path.clone());
    guard.vault_id = Some(vault_id.clone());
    drop(guard);

    Ok(CreateVaultResult {
        vault_path: vault_path.to_string_lossy().to_string(),
        recovery_key: recovery.to_display_string(),
        vault_id,
    })
}

#[tauri::command]
pub fn vault_open(
    state: State<'_, AppState>,
    path: String,
    password: String,
) -> Result<VaultInfo, ApiError> {
    let password = Zeroizing::new(password);
    let vault_path = resolve_vault_path(&path)?;
    let unlocked = VaultFile::open(&vault_path, &password)?;
    remember(state, vault_path, unlocked)
}

#[tauri::command]
pub fn vault_open_with_recovery(
    state: State<'_, AppState>,
    path: String,
    recovery_key: String,
) -> Result<VaultInfo, ApiError> {
    let recovery_key = Zeroizing::new(recovery_key);
    let vault_path = resolve_vault_path(&path)?;
    let unlocked = VaultFile::open_with_recovery(&vault_path, &recovery_key)?;
    remember(state, vault_path, unlocked)
}

/// **Kasa açılışında iş kurtarma** (F03-T08 / F15-T06).
///
/// **Kiraya bakmaz**: süreç SIGKILL/çökme ile öldüyse satır `running` ve kira
/// 300 sn gelecekte kalır; kullanıcı uygulamayı hemen yeniden açtığında
/// `recover_stale_jobs` kiraya saygı duyduğu için iş hiç kesilmez ve arayüz
/// sonsuza kadar "Yürüyor" gösterir (ölçüldü). Bu süreçte hiçbir işçi yoktur;
/// satırlar önceki süreçten kalmıştır. İptal istenmiş olanlar kapanır.
///
/// Sayı denetime yazılır; iş kimliği ve dosya adı **yazılmaz**.
fn recover_at_open(db: &Database) -> dim_storage::JobRecovery {
    let recovery = db
        .recover_orphaned_jobs(time::OffsetDateTime::now_utc())
        .unwrap_or(dim_storage::JobRecovery {
            interrupted: 0,
            requeued: 0,
            failed: 0,
            canceled: 0,
            interrupted_job_ids: Vec::new(),
        });
    if recovery.interrupted > 0 || recovery.canceled > 0 {
        let metadata = serde_json::json!({
            "interrupted": recovery.interrupted,
            "requeued": recovery.requeued,
            "failed": recovery.failed,
            "canceled": recovery.canceled,
        });
        let _ = db.append_audit("job_queue", None, "recover", "local-user", &metadata);
    }
    recovery
}

fn remember(
    state: State<'_, AppState>,
    path: PathBuf,
    unlocked: UnlockedVault,
) -> Result<VaultInfo, ApiError> {
    let vault_id = vault_id_from_master(unlocked.master_key());
    let db = open_database(&path, &unlocked, &vault_id)?;
    let schema_version = db.schema_version();
    // F03-T08 / F15-T06: açılışta yarım kalmış işler sessizce "yürüyor" görünmesin.
    // Ayrıntı ve gerekçe: `recover_at_open`.
    recover_at_open(&db);
    // F11: aynı gerekçe gönderim makbuzları için — sonucu yazılmadan kapanmış
    // `attempted` satır "hâlâ uçuşta" gibi görünmesin; kesin duruma çevrilir.
    // Ayrıntı: `Database::reconcile_attempted_receipts`.
    let _ = db.reconcile_attempted_receipts();
    // F09: çalıştırma satırı da aynı tehlikeyi taşır — süreç gönderim sırasında
    // ölürse `ai_runs.status` sonsuza kadar `running` kalır ve ekran aylar sonra
    // da "sürüyor" der. Açılışta canlı çağrı olamaz (kasa kilidi çalıştırma
    // boyunca tutulur). Ayrıntı: `Database::reconcile_running_ai_runs`.
    let _ = db.reconcile_running_ai_runs();
    let info = VaultInfo {
        vault_path: path.to_string_lossy().to_string(),
        vault_id: vault_id.clone(),
        version: unlocked.header().version,
        created_at_unix: unlocked.header().created_at_unix,
        locked: false,
        schema_version,
    };
    let mut guard = state.lock();
    guard.unlocked = Some(unlocked);
    guard.db = Some(db);
    guard.path = Some(path);
    guard.vault_id = Some(vault_id);
    Ok(info)
}

#[tauri::command]
pub fn vault_lock(state: State<'_, AppState>) -> Result<(), ApiError> {
    // §17.5: kasa kilidi güvenlik önceliğidir — süren ayrıştırmalar **önce**
    // durdurulur; aksi hâlde kilitli kasaya yazmaya çalışan bir süreç kalırdı.
    // (§17.3 ile ayrıştırma kilidi bırakarak çalıştığı için bu gerekli oldu.)
    let _stopped = state.cancel_all_workers();
    let mut guard = state.lock();
    guard.unlocked = None;
    guard.db = None;
    // K0: kilitte çözülmüş önizlemeler bellekten düşer. Diskteki kayıtlar
    // kasa anahtarıyla şifreli kalır, düz metin bırakılmaz.
    state.preview_lock().clear();
    Ok(())
}

#[tauri::command]
pub fn vault_status(state: State<'_, AppState>) -> VaultStatus {
    let guard = state.lock();
    VaultStatus {
        unlocked: guard.db.is_some(),
        vault_path: guard.path.as_ref().map(|p| p.to_string_lossy().to_string()),
        vault_id: guard.vault_id.clone(),
        schema_version: guard.db.as_ref().map(dim_storage::Database::schema_version),
        pre_update_backup: guard.db.as_ref().and_then(|db| {
            db.pre_migration_backup()
                .map(|path| path.to_string_lossy().to_string())
        }),
    }
}

/// Geri dönüş onayı. Kullanıcı bu metni birebir yazmadan düğme çalışmaz;
/// tek tıkla veri geri alma kazasına izin verilmez.
pub const ROLLBACK_CONFIRMATION: &str = "GERİ DÖN";

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PreUpdateBackupView {
    /// Seçim anahtarı; istemci **yol** göndermez, bu adı gönderir.
    pub file_name: String,
    pub claimed_version: u32,
    pub verified_version: Option<u32>,
    pub size_bytes: u64,
    pub modified_at: Option<String>,
    pub problem: Option<String>,
    pub usable: bool,
    /// Dosya adı ile dosyanın bildirdiği sürüm ayrışıyor (yeniden adlandırılmış olabilir).
    pub name_mismatch: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RollbackView {
    pub backup_file: String,
    /// Yedeğin taşıdığı, geri konan şema sürümü.
    pub restored_version: u32,
    /// Yeniden açılıştan sonra kasanın bulunduğu (güncel) şema sürümü.
    pub resumed_version: u32,
    /// Geri dönüş öncesi dosyanın saklandığı güvenlik kopyası.
    pub safety_copy: String,
}

/// Kasa açıkken kullanılabilir geri dönüş bağlamı: veritabanı yolu ve anahtar.
fn rollback_context(guard: &crate::state::VaultState) -> Result<(PathBuf, DatabaseKey), ApiError> {
    let vault = guard.unlocked.as_ref().ok_or_else(ApiError::vault_locked)?;
    let vault_id = guard
        .vault_id
        .as_deref()
        .ok_or_else(ApiError::vault_locked)?;
    let vault_path = guard.path.as_ref().ok_or_else(ApiError::vault_locked)?;
    let key = DatabaseKey::derive_from_master(vault.master_key(), vault_id)?;
    let db_path = vault_path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join("vault.db");
    Ok((db_path, key))
}

/// Kasanın yanındaki güncelleme öncesi yedekleri listeler ve doğrular.
/// Doğrulama yedeği değiştirmez; liste boşsa boş döner (uydurma kayıt yok).
#[tauri::command]
pub fn vault_pre_update_backups(
    state: State<'_, AppState>,
) -> Result<Vec<PreUpdateBackupView>, ApiError> {
    let guard = state.lock();
    let (db_path, key) = rollback_context(&guard)?;
    let list = dim_storage::pre_update_backups(&db_path, &key)?;
    Ok(list
        .into_iter()
        .map(|backup| {
            // Türetilmiş alanlar taşımadan **önce** hesaplanır.
            let usable = backup.usable();
            let name_mismatch = backup.name_mismatch();
            PreUpdateBackupView {
                file_name: backup.file_name,
                claimed_version: backup.claimed_version,
                verified_version: backup.verified_version,
                size_bytes: backup.size_bytes,
                modified_at: backup.modified_at,
                problem: backup.problem,
                usable,
                name_mismatch,
            }
        })
        .collect())
}

/// Yedek seçimi yalnız **dosya adıyla** yapılır; istemciden yol kabul edilmez.
/// Ad, listede bulunanla birebir eşleşmek zorunda.
fn rollback_backup_name(input: &str) -> Result<&str, ApiError> {
    let name = input.trim();
    if name.is_empty()
        || name != input
        || name.contains('/')
        || name.contains('\\')
        || name.contains("..")
    {
        return Err(ApiError::new(
            "E_ROLLBACK_BACKUP",
            "Yedek adı geçersiz. Yedek listeden seçilir.",
        ));
    }
    Ok(name)
}

/// Onay metni birebir eşleşmeli (büyük/küçük harf ve Türkçe harfler dahil).
fn rollback_confirmed(input: &str) -> bool {
    input.trim() == ROLLBACK_CONFIRMATION
}

/// Seçilen güncelleme öncesi yedeğe **yerinde** döner: kasayı kilitler, yedeği
/// geri koyar, kasayı yeniden açar ve güncel şemaya ilerletir.
///
/// İkili (binary) sürüm düşürülmez: veri güncelleme öncesi hâline döner, şema
/// bu uygulamanın sürümüne yeniden yükseltilir. Geri dönüş öncesi dosya
/// güvenlik kopyası olarak saklanır.
#[tauri::command]
pub fn vault_rollback_pre_update(
    state: State<'_, AppState>,
    backup_file: String,
    confirmation: String,
) -> Result<RollbackView, ApiError> {
    if !rollback_confirmed(&confirmation) {
        return Err(ApiError::new(
            "E_ROLLBACK_CONFIRM",
            "Geri dönüş için onay metni birebir yazılmalı: GERİ DÖN",
        ));
    }
    let name = rollback_backup_name(&backup_file)?;

    let mut guard = state.lock();
    let (db_path, key) = rollback_context(&guard)?;
    let backup = dim_storage::pre_update_backups(&db_path, &key)?
        .into_iter()
        .find(|entry| entry.file_name == name)
        .ok_or_else(|| {
            ApiError::new(
                "E_ROLLBACK_BACKUP",
                "Bu ada sahip güncelleme öncesi yedek bulunamadı.",
            )
        })?;
    if !backup.usable() {
        return Err(ApiError::new(
            "E_ROLLBACK_BACKUP",
            "Seçilen yedek doğrulanamadı; geri dönüş başlatılmadı.",
        ));
    }

    // İstek, geri dönüşten **önceki** kasaya yazılır; tamamlanma kaydı geri
    // konan kasaya yazılır. İkisi birlikte tek bir olayı anlatır.
    if let Some(db) = guard.db.as_ref() {
        let _ = db.append_audit(
            "vault_rollback",
            None,
            "requested",
            "local-user",
            &serde_json::json!({
                "fromSchema": db.schema_version(),
                "backupVersion": backup.verified_version,
            }),
        );
    }

    // Dosya yerine konmadan önce bütün bağlantılar kapanmalı (Windows kilidi).
    guard.db = None;
    state.preview_lock().clear();

    match dim_storage::rollback_and_resume(&db_path, &backup.path, &key) {
        Ok(resumed) => {
            let resumed_version = resumed.database.schema_version();
            guard.db = Some(resumed.database);
            Ok(RollbackView {
                backup_file: backup.file_name,
                restored_version: resumed.restored_version,
                resumed_version,
                safety_copy: resumed.safety_copy.to_string_lossy().to_string(),
            })
        }
        Err(err) => {
            // Geri dönüş başlamadıysa kasa eski hâlinde yeniden açılır; kullanıcı
            // kilitli kalmaz. `E_DB_ROLLBACK_REOPEN` ise dosya zaten geri konmuş
            // durumdadır ve hata mesajı hangi sürümün geri konduğunu taşır.
            if let Ok(database) = Database::open(&db_path, &key) {
                guard.db = Some(database);
            }
            Err(ApiError::from(err))
        }
    }
}

#[tauri::command]
pub fn case_create(state: State<'_, AppState>, input: NewCase) -> Result<Case, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.create_case(&input)?)
}

#[tauri::command]
pub fn case_list(
    state: State<'_, AppState>,
    include_archived: Option<bool>,
) -> Result<Vec<Case>, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.list_cases(include_archived.unwrap_or(false))?)
}

#[tauri::command]
pub fn case_get(state: State<'_, AppState>, id: String) -> Result<Option<Case>, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.get_case(&id)?)
}

#[tauri::command]
pub fn case_update(
    state: State<'_, AppState>,
    id: String,
    patch: CasePatch,
    row_version: i64,
) -> Result<Case, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.update_case(&id, &patch, row_version)?)
}

#[tauri::command]
pub fn case_archive(state: State<'_, AppState>, id: String) -> Result<Case, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.archive_case(&id)?)
}

#[tauri::command]
pub fn case_restore(state: State<'_, AppState>, id: String) -> Result<Case, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.restore_case(&id)?)
}

#[tauri::command]
pub fn case_delete(state: State<'_, AppState>, id: String) -> Result<(), ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.soft_delete_case(&id)?)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemInfo {
    pub app_version: &'static str,
    pub protocol_version: u32,
    pub platform: &'static str,
}

/// Teşhis: sürüm ve platform dışında bilgi dönmez (REQ-033).
#[tauri::command]
pub fn system_info() -> SystemInfo {
    SystemInfo {
        app_version: env!("CARGO_PKG_VERSION"),
        protocol_version: 1,
        platform: std::env::consts::OS,
    }
}

/// Denetim defterinin son kayıtları (en yeni önce). Sınır **çekirdekte**
/// kırpılır; `category` verilirse yalnız o kategori.
#[tauri::command]
pub fn audit_event_list(
    state: State<'_, AppState>,
    limit: Option<u32>,
    category: Option<String>,
) -> Result<Vec<dim_storage::AuditEventRow>, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    let category = category.as_deref().map(str::trim).filter(|c| !c.is_empty());
    let limit = limit.map_or(dim_storage::DEFAULT_AUDIT_EVENTS, |l| l as usize);
    Ok(db.list_audit_events(limit, category)?)
}

/// Denetim zinciri bütünlüğü: kaç kayıt doğrulandı, kopukluk var mı, nerede.
#[tauri::command]
pub fn audit_chain_check(
    state: State<'_, AppState>,
) -> Result<dim_storage::AuditChainStatus, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.audit_chain_status()?)
}

// Testler ayrı dosyada: `commands.rs` yalnız komut yüzeyini taşır.
#[cfg(test)]
#[path = "commands_tests.rs"]
mod tests;

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[allow(clippy::large_enum_variant)] // IPC yanıtı; kutu serde çıktısını değiştirmez ama gereksiz karmaşıklık
pub enum ImportView {
    Imported {
        document: Document,
        version: DocumentVersion,
    },
    Duplicate {
        document_id: String,
        version_id: String,
        display_name: String,
    },
}

#[tauri::command]
pub fn document_import(
    state: State<'_, AppState>,
    case_id: String,
    path: String,
) -> Result<ImportView, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    let vault = guard.unlocked.as_ref().ok_or_else(ApiError::vault_locked)?;
    let vault_path = guard.path.as_ref().ok_or_else(ApiError::vault_locked)?;
    let blob_dir = vault_path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join("blobs");

    let result = import_path(db, vault, &blob_dir, &case_id, Path::new(&path), false)?;
    Ok(match result {
        ImportResult::Imported { document, version } => ImportView::Imported { document, version },
        ImportResult::Duplicate {
            document_id,
            version_id,
            display_name,
        } => ImportView::Duplicate {
            document_id,
            version_id,
            display_name,
        },
    })
}

#[tauri::command]
pub fn document_list(
    state: State<'_, AppState>,
    case_id: String,
) -> Result<Vec<Document>, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.list_documents(&case_id)?)
}

/// Belgenin sürümleri (en yeniden eskiye). F12-T13'te emsale tam metin
/// aktarılırken kaynak sürüm bu listeden **kullanıcı tarafından** seçilir;
/// "en yeni sürüm" varsayımı yapılmaz.
#[tauri::command]
pub fn document_version_list(
    state: State<'_, AppState>,
    document_id: String,
) -> Result<Vec<DocumentVersion>, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.list_versions(&document_id)?)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DocumentPagesView {
    pub parse_run: ParseRun,
    pub pages: Vec<PageRow>,
}

/// Bir sürümün en güncel ayrıştırma koşusunu ve sayfalarını döndürür.
#[tauri::command]
pub fn anchor_create(state: State<'_, AppState>, input: NewAnchor) -> Result<AnchorRow, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.create_anchor(&input)?)
}

#[tauri::command]
pub fn anchor_list(
    state: State<'_, AppState>,
    case_id: String,
) -> Result<Vec<AnchorRow>, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.list_anchors(&case_id)?)
}

/// Anchor'ı okuyucuda açılacak sayfaya çözer (F07 "kaynağa git").
/// F07-T12: kopmuş/eski bağlantı için güncel sürümde yeniden bağlama önerisi.
/// Eşleşme yoksa `unresolved`, birden fazlaysa `ambiguous` döner; öneri
/// kullanıcı onayı olmadan anchor'ı taşımaz.
#[tauri::command]
pub fn anchor_rebind_suggestion(
    state: State<'_, AppState>,
    anchor_id: String,
) -> Result<RebindSuggestion, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.rebind_suggestion(&anchor_id)?)
}

/// Anchor'ı güncel sürümdeki **doğrulanmış** konuma taşır. Alıntı verilen
/// offset'te birebir durmuyorsa bağ değişmez.
#[tauri::command]
pub fn anchor_rebind(
    state: State<'_, AppState>,
    anchor_id: String,
    segment_id: String,
    start_offset: i64,
) -> Result<AnchorRow, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.rebind_anchor(&anchor_id, &segment_id, start_offset)?)
}

#[tauri::command]
pub fn anchor_locate(
    state: State<'_, AppState>,
    anchor_id: String,
) -> Result<Option<AnchorLocation>, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.locate_anchor(&anchor_id)?)
}

/// F07-T09: metin seçiminden kalıcı işaret. Alıntı segmentte birebir
/// doğrulanmazsa anchor da işaret de oluşmaz.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MarkSelectionResult {
    pub anchor: AnchorRow,
    pub mark: MarkRow,
}

/// F07-T09: metin seçiminden kaynaklı not. Notun kaynak listesi oluşan
/// anchor'dan gelir; çağıranın verdiği kimlikler yazılmaz.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NoteSelectionResult {
    pub anchor: AnchorRow,
    pub note: NoteRow,
}

#[tauri::command]
pub fn mark_create_from_selection(
    state: State<'_, AppState>,
    input: NewAnchor,
    label: String,
) -> Result<MarkSelectionResult, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    let (anchor, mark) = db.mark_from_selection(&input, &label)?;
    Ok(MarkSelectionResult { anchor, mark })
}

#[tauri::command]
pub fn note_create_from_selection(
    state: State<'_, AppState>,
    input: NewAnchor,
    note: NewNote,
) -> Result<NoteSelectionResult, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    let (anchor, note) = db.note_from_selection(&input, &note)?;
    Ok(NoteSelectionResult { anchor, note })
}

/// Sayfa bölgesinden işaret (görsel seçim). Dikdörtgenler sayfa uzayındadır.
#[tauri::command]
pub fn mark_create_region(
    state: State<'_, AppState>,
    input: NewRegionMark,
) -> Result<MarkRow, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.create_region_mark(&input)?)
}

#[tauri::command]
pub fn marks_for_version(
    state: State<'_, AppState>,
    version_id: String,
) -> Result<Vec<MarkRow>, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.marks_for_version(&version_id)?)
}

#[tauri::command]
pub fn mark_delete(state: State<'_, AppState>, mark_id: String) -> Result<(), ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    db.delete_mark(&mark_id)?;
    Ok(())
}

#[tauri::command]
pub fn task_confirm_date(state: State<'_, AppState>, id: String) -> Result<TaskRow, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.confirm_task_date(&id)?)
}

#[tauri::command]
pub fn task_reminders(
    state: State<'_, AppState>,
    case_id: String,
    today: String,
) -> Result<Vec<ReminderRow>, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.due_task_reminders(&case_id, &today)?)
}

#[tauri::command]
pub fn task_reminders_enqueue(
    state: State<'_, AppState>,
    case_id: String,
    today: String,
) -> Result<ReminderEnqueueResult, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.enqueue_task_reminders(&case_id, &today)?)
}

/// Yerel bildirim teslimi sonucu (REQ-028).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NotificationDelivery {
    /// OS'un kabul ettiği ve `delivered_at` ile kapatılan satır sayısı.
    pub sent: usize,
    /// OS'un reddettiği deneme sayısı; satır **kuyrukta kalır**.
    pub failed: usize,
    /// Bu çağrıdan sonra kuyrukta kalan bildirim sayısı.
    pub remaining: i64,
}

/// Kuyruktaki hatırlatıcı bildirimlerini OS bildirimi olarak gösterir.
///
/// Sözleşme:
/// - yalnız **bildirim** sınıfı olaylar okunur (`task.reminder_due`); alan
///   olayları (`review.decision_committed`) bildirim sayılmaz,
/// - metin çekirdekten gelir ve yalnız zaman ifadesi taşır — görev başlığı,
///   dosya adı, taraf adı bildirime **girmez** (şartname §331),
/// - `delivered_at` **yalnız** OS bildirimi kabul ettiğinde yazılır; hata
///   `attempt_count`ı artırır, satır "gönderildi" görünmez,
/// - izin verilmediyse `E_NOTIFY_PERMISSION` döner ve **hiçbir** satır
///   kapatılmaz (izin yokken "gönderildi" denmez).
#[tauri::command]
pub fn notifications_deliver(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    case_id: String,
) -> Result<NotificationDelivery, ApiError> {
    use tauri_plugin_notification::{NotificationExt, PermissionState};

    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    let pending =
        db.pending_notifications(Some(&case_id), dim_storage::MAX_NOTIFICATIONS_PER_CALL)?;
    if pending.is_empty() {
        return Ok(NotificationDelivery {
            sent: 0,
            failed: 0,
            remaining: 0,
        });
    }

    let notifier = app.notification();
    let mut permission = notifier.permission_state().map_err(|_| {
        ApiError::new(
            "E_NOTIFY_BACKEND",
            "Bildirim durumu okunamadı; işletim sistemi bildirim servisi yanıt vermedi.",
        )
    })?;
    if matches!(
        permission,
        PermissionState::Prompt | PermissionState::PromptWithRationale
    ) {
        permission = notifier.request_permission().map_err(|_| {
            ApiError::new(
                "E_NOTIFY_PERMISSION",
                "Bildirim izni istenemedi. Sistem ayarlarından izin verin.",
            )
        })?;
    }
    if permission != PermissionState::Granted {
        return Err(ApiError::new(
            "E_NOTIFY_PERMISSION",
            "Bildirim izni verilmedi. Sistem ayarlarından izin verin.",
        ));
    }

    let mut delivered: Vec<String> = Vec::new();
    let mut failed_ids: Vec<String> = Vec::new();
    for item in &pending {
        let (title, body) = dim_storage::notification_text(item.policy.as_deref());
        match notifier.builder().title(title).body(body).show() {
            Ok(()) => delivered.push(item.id.clone()),
            Err(_) => failed_ids.push(item.id.clone()),
        }
    }
    let sent = db.mark_notifications_delivered(&delivered, &dim_storage::delivery_stamp())?;
    let failed = db.record_notification_failures(&failed_ids)?;
    let remaining = db.pending_notification_count(Some(&case_id))?;
    Ok(NotificationDelivery {
        sent,
        failed,
        remaining,
    })
}

#[tauri::command]
pub fn document_pages(
    state: State<'_, AppState>,
    version_id: String,
) -> Result<Option<DocumentPagesView>, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    let runs = db.list_parse_runs(&version_id)?;
    let Some(run) = runs.into_iter().next() else {
        return Ok(None);
    };
    let pages = db.pages_for_run(&run.id)?;
    Ok(Some(DocumentPagesView {
        parse_run: run,
        pages,
    }))
}

/// Önizleme PNG üst sınırı: diskte ve bellekte tek kayıt için.
const PREVIEW_MAX_BYTES: usize = 8 * 1024 * 1024;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PagePreviewView {
    pub version_id: String,
    pub page_index: u32,
    pub dpi: u32,
    pub png_base64: String,
    pub byte_size: usize,
    /// `true` ise görüntü kasadaki şifreli önbellekten geldi.
    pub cached: bool,
}

/// Sayfa görüntüsü önizlemesi (F07-T11): fiziksel sayfa, PDF.
///
/// Sıra: bellek önbelleği → kasadaki şifreli önbellek → worker'da yeniden
/// üretim. Üretilen görüntü kasa anahtarıyla şifrelenip diske yazılır; düz PNG
/// kasa dışında bırakılmaz. Kasa kilitliyse komut çalışmaz.
#[tauri::command]
pub fn document_page_preview(
    state: State<'_, AppState>,
    version_id: String,
    page_index: u32,
    dpi: Option<u32>,
) -> Result<PagePreviewView, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    let vault = guard.unlocked.as_ref().ok_or_else(ApiError::vault_locked)?;
    let vault_path = guard.path.as_ref().ok_or_else(ApiError::vault_locked)?;
    let dpi = dpi.unwrap_or(96).clamp(48, 200);
    let key = PreviewKey::new(version_id.clone(), page_index, dpi);
    let store = PreviewStore::new(
        vault_path
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join("preview-cache"),
    );

    let view = |bytes: &[u8], cached: bool| PagePreviewView {
        version_id: version_id.clone(),
        page_index,
        dpi,
        png_base64: base64::engine::general_purpose::STANDARD.encode(bytes),
        byte_size: bytes.len(),
        cached,
    };

    let mut memory = state.preview_lock();
    if let Some(bytes) = memory.get(&key) {
        return Ok(view(&bytes, true));
    }
    match store.load(vault, &key) {
        Ok(Some(bytes)) => {
            memory.put(&key, bytes.clone());
            return Ok(view(&bytes, true));
        }
        Ok(None) => {}
        // Bozuk/anahtarı uyuşmayan kayıt sessizce "yok" sayılmaz: atılır ve
        // görüntü yeniden üretilir; önbellek doğruluk kaynağı değildir.
        Err(_) => {
            let _ = store.purge_version(&version_id);
        }
    }
    drop(memory);

    let blob = db
        .blob_for_version(&version_id)?
        .ok_or_else(|| ApiError::new("E_NOT_FOUND", "Belge içeriği bulunamadı."))?;
    if blob.mime != "application/pdf" {
        return Err(ApiError::new(
            "E_PREVIEW_UNSUPPORTED",
            "Sayfa görüntüsü yalnız PDF için üretilir; DOCX/UDF yapısal görünüm kullanır.",
        ));
    }
    let blob_path = vault_path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join("blobs")
        .join(format!("{}.blb", blob.storage_id));
    let data = vault.read_blob(&blob_path, blob.aad_ref.as_bytes())?;

    let mut worker = spawn_worker(WorkerKind::Render)?;
    let rendered = worker.render_page(&data, page_index, dpi);
    worker.shutdown();
    let rendered = rendered?;
    if rendered.png.len() > PREVIEW_MAX_BYTES {
        return Err(ApiError::new(
            "E_PREVIEW_TOO_LARGE",
            "Önizleme 8 MiB sınırını aşıyor; daha düşük çözünürlük deneyin.",
        ));
    }
    // Önbellek yazımı başarısız olsa bile görüntü döner; kalıcı kayıt zorunlu
    // değildir, ama başarı iddiası yalnız gerçekten yazıldıysa "cached" olur.
    let _ = store.store(vault, &key, &rendered.png);
    state.preview_lock().put(&key, rendered.png.clone());
    Ok(view(&rendered.png, false))
}

/// Envanteri çıkarılabilen MIME'lar. PDF/görüntü/düz metin **kapsam dışıdır**:
/// onlarda "yapı/ek/değişiklik" sayımı yoktur, uydurulmaz.
const INVENTORY_MIMES: [&str; 3] = [
    "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
    "application/udf",
    "application/x-udf",
];

fn inventory_mime_supported(mime: &str) -> bool {
    INVENTORY_MIMES.contains(&mime)
}

/// Belge envanteri: yapı, ekler ve değişiklik izi (DOCX/UDF).
///
/// Baytlar kasadan çözülür ve worker'a gönderilir; **kasaya hiçbir şey
/// yazılmaz** (envanter istek üzerine üretilir, ayrıştırma koşusu açmaz).
/// Denetime yalnız sayılar yazılır: ek adı, metin ve dosya yolu girmez.
#[tauri::command]
pub fn document_inventory(
    state: State<'_, AppState>,
    version_id: String,
) -> Result<DocumentInventory, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    let vault = guard.unlocked.as_ref().ok_or_else(ApiError::vault_locked)?;
    let vault_path = guard.path.as_ref().ok_or_else(ApiError::vault_locked)?;

    let version = db
        .get_version(&version_id)?
        .ok_or_else(|| ApiError::new("E_NOT_FOUND", "Belge sürümü bulunamadı."))?;
    let blob = db
        .blob_for_version(&version_id)?
        .ok_or_else(|| ApiError::new("E_NOT_FOUND", "Belge içeriği bulunamadı."))?;
    if !inventory_mime_supported(&blob.mime) {
        return Err(ApiError::new(
            "E_INVENTORY_UNSUPPORTED",
            "Belge envanteri yalnız DOCX/UDF paketleri için çıkarılır; PDF ve görüntülerde yapı sayımı yoktur.",
        ));
    }
    let blob_path = vault_path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join("blobs")
        .join(format!("{}.blb", blob.storage_id));
    let data = vault.read_blob(&blob_path, blob.aad_ref.as_bytes())?;

    let mut worker = spawn_worker(WorkerKind::Extract)?;
    let extracted = worker.inventory(&data, &blob.mime);
    worker.shutdown();
    let inventory = extracted?;

    let _ = db.append_audit(
        "document_inventory",
        Some(&version.case_id),
        "extract",
        "local-user",
        &inventory.audit_counts(),
    );
    Ok(inventory)
}

#[tauri::command]
pub fn note_create(
    state: State<'_, AppState>,
    case_id: String,
    input: NewNote,
) -> Result<NoteRow, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.create_note(&case_id, &input)?)
}

#[tauri::command]
pub fn note_list(state: State<'_, AppState>, case_id: String) -> Result<Vec<NoteRow>, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.list_notes(&case_id)?)
}

/// Notun güncel hâli. Sürüm çakışmasında arayüz farkı göstermek için buradan
/// okur; çakışma mesajındaki sürüm numarasına güvenip içerik uydurulmaz.
#[tauri::command]
pub fn note_get(state: State<'_, AppState>, id: String) -> Result<Option<NoteRow>, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.get_note(&id)?)
}

#[tauri::command]
pub fn note_update(
    state: State<'_, AppState>,
    id: String,
    expected_row_version: i64,
    input: NoteEdit,
) -> Result<NoteRow, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.update_note(&id, expected_row_version, &input)?)
}

#[tauri::command]
pub fn note_undo(
    state: State<'_, AppState>,
    id: String,
    expected_row_version: i64,
) -> Result<NoteRow, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.undo_note(&id, expected_row_version)?)
}

#[tauri::command]
pub fn note_redo(
    state: State<'_, AppState>,
    id: String,
    expected_row_version: i64,
) -> Result<NoteRow, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.redo_note(&id, expected_row_version)?)
}

#[tauri::command]
pub fn note_revisions(
    state: State<'_, AppState>,
    id: String,
) -> Result<Vec<NoteRevisionRow>, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.list_note_revisions(&id)?)
}

#[tauri::command]
pub fn note_draft_save(
    state: State<'_, AppState>,
    case_id: String,
    note_id: Option<String>,
    input: NoteDraftInput,
) -> Result<NoteDraftRow, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.save_note_draft(&case_id, note_id.as_deref(), &input)?)
}

#[tauri::command]
pub fn note_draft_get(
    state: State<'_, AppState>,
    case_id: String,
    note_id: Option<String>,
) -> Result<Option<NoteDraftRow>, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.get_note_draft(&case_id, note_id.as_deref())?)
}

#[tauri::command]
pub fn note_draft_clear(
    state: State<'_, AppState>,
    case_id: String,
    note_id: Option<String>,
) -> Result<bool, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.clear_note_draft(&case_id, note_id.as_deref())?)
}

#[tauri::command]
pub fn note_delete(state: State<'_, AppState>, id: String) -> Result<(), ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.delete_note(&id)?)
}

#[tauri::command]
pub fn task_create(
    state: State<'_, AppState>,
    case_id: String,
    input: NewTask,
) -> Result<TaskRow, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.create_task(&case_id, &input)?)
}

#[tauri::command]
pub fn task_list(
    state: State<'_, AppState>,
    case_id: String,
    include_done: Option<bool>,
) -> Result<Vec<TaskRow>, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.list_tasks(&case_id, include_done.unwrap_or(false))?)
}

#[tauri::command]
pub fn task_complete(state: State<'_, AppState>, id: String) -> Result<TaskRow, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.complete_task(&id)?)
}

#[tauri::command]
pub fn task_delete(state: State<'_, AppState>, id: String) -> Result<(), ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.soft_delete_task(&id)?)
}

#[tauri::command]
pub fn event_create(
    state: State<'_, AppState>,
    case_id: String,
    input: NewEvent,
) -> Result<EventRow, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.create_event(&case_id, &input)?)
}

#[tauri::command]
pub fn event_list(state: State<'_, AppState>, case_id: String) -> Result<Vec<EventRow>, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.list_events(&case_id)?)
}

#[tauri::command]
pub fn event_confirm(state: State<'_, AppState>, id: String) -> Result<EventRow, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.confirm_event(&id)?)
}

#[tauri::command]
pub fn event_delete(state: State<'_, AppState>, id: String) -> Result<(), ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.soft_delete_event(&id)?)
}

/// Kullanıcı düzenlemesi. `expectedRowVersion` arayüzün okuduğu sürümdür;
/// bu arada başka yazma olduysa `E_ROW_VERSION` döner, kayıt ezilmez (F08-T09).
#[tauri::command]
pub fn event_update(
    state: State<'_, AppState>,
    id: String,
    expected_row_version: i64,
    input: EventPatch,
) -> Result<EventRow, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.update_event(&id, expected_row_version, &input)?)
}

#[tauri::command]
pub fn search_segments(
    state: State<'_, AppState>,
    case_id: String,
    query: String,
    limit: Option<i64>,
) -> Result<Vec<SearchHit>, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.search_segments(&case_id, &query, limit.unwrap_or(50).clamp(1, 200))?)
}

/// `search_segments_page` girdisi. Alanlar tek tek adlandırılmıştır; kip
/// filtreden ayrıdır (F07-T02) ve IPC yükü açık kalır.
#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchPageInput {
    pub case_id: String,
    pub query: String,
    #[serde(default)]
    pub filters: Option<SearchFilters>,
    #[serde(default)]
    pub limit: Option<i64>,
    #[serde(default)]
    pub cursor: Option<String>,
    #[serde(default)]
    pub include_total: Option<bool>,
    /// `auto` | `exact` | `flexible` | `phrase` | `docket`.
    #[serde(default)]
    pub mode: Option<String>,
}

/// `mode` alanını çözer: boş/verilmemiş → `auto`; bilinmeyen ad
/// `E_SEARCH_QUERY` ile reddedilir (F07-T02).
fn parse_search_mode(mode: Option<&str>) -> Result<SearchMode, ApiError> {
    match mode.map(str::trim).filter(|raw| !raw.is_empty()) {
        None => Ok(SearchMode::Auto),
        Some(raw) => SearchMode::parse(raw).ok_or_else(|| {
            ApiError::new("E_SEARCH_QUERY", &format!("bilinmeyen arama kipi: {raw}"))
        }),
    }
}

/// Filtreli ve keyset sayfalı arama (F07-T03, F07-T05).
///
/// `filters` verilmezse filtre uygulanmaz. `includeTotal` yalnız ilk sayfada
/// true olmalı; sonraki sayfalarda tam sayım gereksiz maliyettir.
/// `mode` (F07-T02) sunucuda çözülür; bilinmeyen kip `E_SEARCH_QUERY` döner.
#[tauri::command]
pub fn search_segments_page(
    state: State<'_, AppState>,
    input: SearchPageInput,
) -> Result<SearchPage, ApiError> {
    let mode = parse_search_mode(input.mode.as_deref())?;
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.search_page(
        &input.case_id,
        &SearchQuery {
            text: input.query,
            mode,
        },
        &input.filters.unwrap_or_default(),
        input.limit.unwrap_or(50),
        input.cursor.as_deref(),
        input.include_total.unwrap_or(false),
    )?)
}

/// **Ertelenmiş toplam sayım** (F15). Arayüz ilk sayfayı gösterdikten sonra
/// çağırır; böylece sayfa `includeTotal=true` maliyetini beklemez.
///
/// `cursor`/`limit` yok sayılır: sayı sayfaya değil **sorgunun tamamına**
/// aittir. Sayı `search_page(include_total=true)` ile birebir aynı kuraldan
/// gelir (`Database::search_total`).
#[tauri::command]
pub fn search_segments_total(
    state: State<'_, AppState>,
    input: SearchPageInput,
) -> Result<SearchTotal, ApiError> {
    let mode = parse_search_mode(input.mode.as_deref())?;
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.search_total(
        &input.case_id,
        &SearchQuery {
            text: input.query,
            mode,
        },
        &input.filters.unwrap_or_default(),
    )?)
}

#[tauri::command]
pub fn document_tags(
    state: State<'_, AppState>,
    document_id: String,
) -> Result<Vec<String>, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.list_document_tags(&document_id)?)
}

#[tauri::command]
pub fn document_tags_for_case(
    state: State<'_, AppState>,
    case_id: String,
) -> Result<Vec<DocumentTagRow>, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.list_case_document_tags(&case_id)?)
}

#[tauri::command]
pub fn case_tags(state: State<'_, AppState>, case_id: String) -> Result<Vec<CaseTagRow>, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.list_case_tags(&case_id)?)
}

/// Etiket ekler ve belgenin güncel etiket listesini döner.
#[tauri::command]
pub fn document_tag_add(
    state: State<'_, AppState>,
    document_id: String,
    tag: String,
) -> Result<Vec<String>, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    db.add_document_tag(&document_id, &tag)?;
    Ok(db.list_document_tags(&document_id)?)
}

#[tauri::command]
pub fn document_tag_remove(
    state: State<'_, AppState>,
    document_id: String,
    tag: String,
) -> Result<Vec<String>, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    db.remove_document_tag(&document_id, &tag)?;
    Ok(db.list_document_tags(&document_id)?)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ParseResultView {
    pub parse_run: ParseRun,
    pub pages: usize,
    pub stored_segments: usize,
    pub warnings: Vec<String>,
    /// §17.3: uygulanan bütçe profili ve gözlenen tepe değerler.
    pub budget: Option<WorkerBudgetView>,
}

/// Paketlenmiş worker ikilisini arar. Sıra: `DIM_WORKER_EXE`, uygulama yanındaki
/// `worker/`, macOS `.app/Contents/Resources/worker/`, Windows `resources/worker/`.
fn bundled_worker_exe() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("DIM_WORKER_EXE") {
        let candidate = PathBuf::from(path);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    let name = if cfg!(windows) {
        "dim-worker.exe"
    } else {
        "dim-worker"
    };
    [
        dir.join("worker").join(name),
        dir.join("..").join("Resources").join("worker").join(name),
        // Tauri `resources/worker/**` ifadesini macOS'ta
        // Contents/Resources/resources/worker altına kopyalar; Windows'ta
        // aynı yapı resources\\resources\\worker olur.
        dir.join("..")
            .join("Resources")
            .join("resources")
            .join("worker")
            .join(name),
        dir.join("resources").join("worker").join(name),
        dir.join("resources")
            .join("resources")
            .join("worker")
            .join(name),
    ]
    .into_iter()
    .find(|candidate| candidate.is_file())
}

/// Paketlenmiş worker'ın manifest özeti. Dosya listesi arayüze taşınmaz
/// (yüzlerce satır); yalnız sayılar, roller ve sürüm künyesi.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkerPackageManifestView {
    pub worker_version: String,
    pub mode: String,
    pub build_platform: String,
    pub python_version: String,
    pub pyinstaller_version: String,
    pub entry_point: String,
    pub totals: ManifestTotals,
    pub roles: std::collections::BTreeMap<String, u64>,
    pub tesseract: TesseractStatus,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkerPackageView {
    /// Paket bulundu ve doğrulama koştu mu. `false` bir hata değil: geliştirme
    /// kipinde paket yoktur, uygulama kaynak ağacından çalışır.
    pub found: bool,
    pub package_dir: Option<String>,
    pub note: Option<String>,
    pub manifest: Option<WorkerPackageManifestView>,
    pub verification: Option<PackageVerification>,
    /// Tesseract ikilisi pakete gömülmedi (bilinçli); sistemde PATH'te mi?
    pub tesseract_on_path: bool,
}

/// PATH üzerinde `tesseract` ikilisini arar. Süreç başlatılmaz, dosya
/// çalıştırılmaz — yalnız varlık. Sürüm/dil verisi bu komutun kapsamı dışında.
fn tesseract_on_path() -> bool {
    let name = if cfg!(windows) {
        "tesseract.exe"
    } else {
        "tesseract"
    };
    std::env::var_os("PATH")
        .map(|paths| std::env::split_paths(&paths).any(|dir| dir.join(name).is_file()))
        .unwrap_or(false)
}

fn manifest_view(manifest: &WorkerManifest) -> WorkerPackageManifestView {
    WorkerPackageManifestView {
        worker_version: manifest.worker_version.clone(),
        mode: manifest.mode.clone(),
        build_platform: manifest.build_platform.clone(),
        python_version: manifest.python_version.clone(),
        pyinstaller_version: manifest.pyinstaller_version.clone(),
        entry_point: manifest.entry_point.clone(),
        totals: manifest.totals.clone(),
        roles: manifest.roles.clone(),
        tesseract: manifest.tesseract.clone(),
    }
}

/// Paket dizinini manifeste karşı doğrular. Dizin/manifest yokluğu **hata
/// değil**, `found=false` + gerekçe; bozuk manifest ise `E_WORKER_PACKAGE`.
fn read_worker_package(dir: &Path) -> Result<WorkerPackageView, ApiError> {
    let entry_point = dir.join("dim-worker");
    if !dir.is_dir() || !entry_point.is_file() {
        return Ok(WorkerPackageView {
            found: false,
            package_dir: None,
            note: Some(
                "Paketlenmiş worker bulunamadı: uygulama geliştirme kipinde kaynak ağacından çalışıyor."
                    .to_string(),
            ),
            manifest: None,
            verification: None,
            tesseract_on_path: tesseract_on_path(),
        });
    }
    if !dir.join(MANIFEST_FILE).is_file() {
        return Ok(WorkerPackageView {
            found: false,
            package_dir: Some(dir.to_string_lossy().to_string()),
            note: Some(
                "Paket var ama manifesti yok: bütünlük doğrulanamaz. `scripts/build-worker.sh` ile yeniden paketleyin."
                    .to_string(),
            ),
            manifest: None,
            verification: None,
            tesseract_on_path: tesseract_on_path(),
        });
    }
    let manifest = read_manifest(dir).map_err(|error| {
        ApiError::new(
            error.code(),
            &format!("Worker manifesti okunamadı: {error}"),
        )
    })?;
    let verification = verify_package(dir, &manifest).map_err(|error| {
        ApiError::new(
            error.code(),
            &format!("Worker paketi doğrulanamadı: {error}"),
        )
    })?;
    Ok(WorkerPackageView {
        found: true,
        package_dir: Some(dir.to_string_lossy().to_string()),
        note: None,
        manifest: Some(manifest_view(&manifest)),
        verification: Some(verification),
        tesseract_on_path: tesseract_on_path(),
    })
}

/// Paketlenmiş worker'ın bütünlüğünü bildirir (yazmaz). Ağır iş (sha256)
/// `spawn_blocking` içinde; kasa kilidi tutulmaz.
#[tauri::command]
pub async fn worker_package_report(
    state: State<'_, AppState>,
) -> Result<WorkerPackageView, ApiError> {
    let dir = bundled_worker_exe().and_then(|exe| exe.parent().map(Path::to_path_buf));
    let joined = tauri::async_runtime::spawn_blocking(move || -> Result<WorkerPackageView, (String, String)> {
        match dir {
            Some(dir) => read_worker_package(&dir).map_err(|err| (err.code.to_string(), err.message.clone())),
            None => Ok(WorkerPackageView {
                found: false,
                package_dir: None,
                note: Some(
                    "Paketlenmiş worker bulunamadı: uygulama geliştirme kipinde kaynak ağacından çalışıyor."
                        .to_string(),
                ),
                manifest: None,
                verification: None,
                tesseract_on_path: tesseract_on_path(),
            }),
        }
    })
    .await
    .map_err(|_| ApiError::new("E_WORKER_PACKAGE", "Paket doğrulaması tamamlanamadı."))?;
    let view = joined.map_err(|(code, message)| ApiError::new(&code, &message))?;

    // Denetime yalnız sayı/durum yazılır: dosya adları ve tam yol yazılmaz.
    {
        let guard = state.lock();
        if let Some(db) = guard.db.as_ref() {
            let metadata = serde_json::json!({
                "found": view.found,
                "manifestFiles": view.manifest.as_ref().map(|m| m.totals.files),
                "manifestBytes": view.manifest.as_ref().map(|m| m.totals.bytes),
                "verified": view.verification.as_ref().map(|v| v.verified),
                "problems": view.verification.as_ref().map(|v| v.problem_count),
                "extra": view.verification.as_ref().map(|v| v.extra_count),
                "ok": view.verification.as_ref().map(|v| v.ok),
                "tesseractOnPath": view.tesseract_on_path,
            });
            let _ = db.append_audit("worker_package", None, "verify", "local-user", &metadata)?;
        }
    }
    Ok(view)
}

/// Worker'ı **kaynak bütçesiyle** başlatır (§17.3). Türü çağıran seçer; sınırlar
/// `dim_ingest::budget` içinde tek yerde tanımlıdır (kural kopyalanmaz).
fn spawn_worker(kind: WorkerKind) -> Result<WorkerClient, ApiError> {
    let budget = WorkerBudget::for_kind(kind);
    if let Some(exe) = bundled_worker_exe() {
        return WorkerClient::spawn_bundled_budgeted(&exe, budget).map_err(Into::into);
    }
    let dir = dev_worker_dir().ok_or_else(|| {
        ApiError::new(
            "E_WORKER_MISSING",
            "Belge worker'ı bulunamadı: paket içinde worker yok, geliştirme dizini de yok.",
        )
    })?;
    // Geliştirme kipi: yorumlayıcı **tek kuraldan** seçilir
    // (`DIM_WORKER_PYTHON` → depo venv'i → PATH). Daha önce yalnız ortam
    // değişkeni ya da çıplak `python3` denenirdi: belgelenmiş venv kurulumu
    // (`workers/document/.venv`) olan bir geliştiricide worker `python3` ile
    // başlıyor ve `E_ENGINE_MISSING — PyMuPDF bu worker paketinde yok`
    // veriyordu (ölçüldü 2026-11-06, beş testin dördü).
    let python = dim_ingest::worker::dev_python_for_worker(&dir).ok_or_else(|| {
        ApiError::new(
            "E_WORKER_PYTHON",
            "Belge worker'ı için Python yorumlayıcısı bulunamadı: DIM_WORKER_PYTHON, \
             workers/document/.venv ya da PATH'teki python3 denendi.",
        )
    })?;
    WorkerClient::spawn_dev_budgeted(&python, &dir, budget).map_err(Into::into)
}

/// §17.3 bütçe profili (arayüzde liste). Değerler ölçümle değişebilir; burada
/// yalnız **okunur**, hesaplanmaz.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkerBudgetProfileView {
    pub kind: String,
    pub label: String,
    pub cpu_seconds: u64,
    pub memory_bytes: u64,
    pub output_bytes: u64,
    pub open_files: u32,
    pub wall_clock_seconds: u64,
}

/// Bir işte **uygulanan** bütçe ve gözlenen kullanım (yalnız sayı; belge adı,
/// yol, içerik yok).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkerBudgetView {
    pub kind: String,
    pub label: String,
    pub cpu_seconds: u64,
    pub memory_bytes: u64,
    pub output_bytes: u64,
    pub open_files: u32,
    pub wall_clock_seconds: u64,
    pub elapsed_ms: u64,
    pub observed_output_bytes: u64,
    pub peak_memory_bytes: u64,
    pub violated: Option<String>,
}

impl WorkerBudgetView {
    fn from_report(report: &BudgetReport) -> Self {
        let budget = report.budget;
        Self {
            kind: budget.kind.code().to_string(),
            label: budget.kind.label_tr().to_string(),
            cpu_seconds: budget.cpu_seconds,
            memory_bytes: budget.memory_bytes,
            output_bytes: budget.output_bytes,
            open_files: budget.open_files,
            wall_clock_seconds: budget.wall_clock.as_secs(),
            elapsed_ms: u64::try_from(report.elapsed.as_millis()).unwrap_or(u64::MAX),
            observed_output_bytes: report.output_bytes,
            peak_memory_bytes: report.peak_memory_bytes,
            violated: report.violated.map(|dim| dim.code().to_string()),
        }
    }
}

/// §17.3 bütçe profilleri (Ayarlar → kaynak bütçeleri kartı).
#[tauri::command]
pub fn worker_budgets() -> Vec<WorkerBudgetProfileView> {
    WorkerKind::ALL
        .iter()
        .map(|kind| {
            let budget = WorkerBudget::for_kind(*kind);
            WorkerBudgetProfileView {
                kind: budget.kind.code().to_string(),
                label: budget.kind.label_tr().to_string(),
                cpu_seconds: budget.cpu_seconds,
                memory_bytes: budget.memory_bytes,
                output_bytes: budget.output_bytes,
                open_files: budget.open_files,
                wall_clock_seconds: budget.wall_clock.as_secs(),
            }
        })
        .collect()
}

/// Arayüze yayılan ayrıştırma ilerlemesi (F04-T07, F13).
///
/// Olay **yalnız** sürüm kimliği, çalıştırma kimliği, aşama ve sayaç taşır:
/// belge metni, dosya adı, yol veya kasa bilgisi yayımlanmaz (denetim
/// kaydıyla aynı sınır).
///
/// **Çalıştırma kimliği (`run_id`) neden var:** sürüm kimliği tek başına
/// çalıştırmayı ayırt etmez; aynı sürümde art arda iki ayrıştırma/maskeleme
/// koştuğunda birincinin **gecikmiş** karesi ikincinin ilerleme satırına
/// yazılabiliyordu (F13 açık kayıt a). Kimliği **çağıran** üretir ve komuta
/// verir; olay her karede aynı kimliği taşır, arayüz yalnız kendi
/// çalıştırmasının karelerini kabul eder. Kuyruktan (kendiliğinden) başlatılan
/// işlerde çağıran bir kimlik bilmediği için `None` — o kareler arayüzdeki
/// hiçbir çalıştırmayla eşleşmez.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ParseProgressEvent {
    pub version_id: String,
    pub run_id: Option<String>,
    pub stage: String,
    pub done: u32,
    pub total: Option<u32>,
}

impl ParseProgressEvent {
    fn new(version_id: &str, run_id: Option<&str>, progress: &ParseProgress) -> Self {
        Self {
            version_id: version_id.to_string(),
            run_id: run_id.map(str::to_string),
            stage: progress.stage.clone(),
            done: progress.done,
            total: progress.total,
        }
    }
}

/// `runId` parametresini normalize eder.
///
/// Boşluk kırpılır; **boş kimlik** "kimlik yok" sayılır: boş dize arayüzdeki
/// hiçbir çalıştırmayla eşleşmez, dolayısıyla ilerleme sessizce kaybolurdu.
/// `None` bu durumu açıkça söyler (olay `runId: null` taşır).
fn progress_run_id(run_id: Option<String>) -> Option<String> {
    let trimmed = run_id.as_deref().map(str::trim).unwrap_or("");
    (!trimmed.is_empty()).then(|| trimmed.to_string())
}

/// Kuyruk satırına ilerleme yazımının en küçük aralığı.
///
/// Arayüz olayı **her** karede gider; veritabanı yazımı bir WAL commit'i
/// kadardır. 120 sayfalık bir belgede 121 commit, worker'ın kendi süresini
/// katlardı; 300 ms aralıkla yazım sayısı zamana bağlanır (kural:
/// `dim_storage::queue::ProgressGate`). Aşama değişimi, sayaç başlangıcı ve
/// toplamı bulan kare aralığı **beklemez**.
const PROGRESS_DB_INTERVAL: Duration = Duration::from_millis(300);

/// `parse-progress` olayı ile kuyruk satırı yazımını **tek** yerden yürütür.
///
/// Olay önce yayımlanır: sayaç arayüzde veritabanı yazımını beklemeden görünür.
/// Yazım düşerse ayrıştırma **düşmez** (kuyruk ikincil kayıttır, F03-T07) ama
/// sessizce de yutulmaz: yazılan/atlanan/başarısız sayıları denetim kaydına
/// geçer.
/// İlerleme yazımının hedefi (§17.3: ayrıştırma artık kilidi **bırakarak**
/// çalışır; yazım hedefi aşamaya göre değişir).
enum ProgressStore<'a> {
    /// Kilit **tutulmuyorken**: kapılı her yazım kasa kilidini kısa süre alır.
    /// İki ayrıştırma aynı anda koşsa bile yazımlar **seridir** (kasa başına tek
    /// yazıcı kuralı bozulmaz).
    Locked(&'a Arc<Mutex<VaultState>>),
    /// Kilit **tutulurken** (sonuç yazımı): doğrudan bağlantı kullanılır; kilidi
    /// yeniden almak kendini kilitlerdi.
    Direct(&'a Database),
}

impl ProgressStore<'_> {
    fn write(
        &mut self,
        job_id: &str,
        owner: &str,
        stage: &str,
        done: u32,
        total: Option<u32>,
    ) -> Result<Option<JobRow>, &'static str> {
        let now = time::OffsetDateTime::now_utc();
        match self {
            Self::Locked(hub) => {
                let guard = lock_vault(hub);
                let Some(db) = guard.db.as_ref() else {
                    // Kasa bu arada kilitlendi: sayaç yazılmaz, ayrıştırma düşmez.
                    return Err("E_VAULT_LOCKED");
                };
                db.update_job_progress(job_id, owner, stage, done, total, now)
                    .map_err(|err| err.code())
            }
            Self::Direct(db) => db
                .update_job_progress(job_id, owner, stage, done, total, now)
                .map_err(|err| err.code()),
        }
    }
}

/// `parse-progress` olayı ile kuyruk satırı yazımını **tek** yerden yürütür.
///
/// Olay önce yayımlanır: sayaç arayüzde veritabanı yazımını beklemeden görünür.
/// Yazım düşerse ayrıştırma **düşmez** (kuyruk ikincil kayıttır, F03-T07) ama
/// sessizce de yutulmaz: yazılan/atlanan/başarısız sayıları denetim kaydına
/// geçer.
struct JobProgressSink<'a> {
    job_id: Option<String>,
    owner: String,
    emit: &'a mut dyn FnMut(&ParseProgress),
    gate: dim_storage::queue::ProgressGate,
    written: u32,
    skipped: u32,
    failed: u32,
    first_error: Option<&'static str>,
}

impl<'a> JobProgressSink<'a> {
    fn new(job_id: Option<String>, owner: String, emit: &'a mut dyn FnMut(&ParseProgress)) -> Self {
        Self {
            job_id,
            owner,
            emit,
            gate: dim_storage::queue::ProgressGate::new(PROGRESS_DB_INTERVAL),
            written: 0,
            skipped: 0,
            failed: 0,
            first_error: None,
        }
    }

    /// Tek kare: olay her zaman, veritabanı yazımı kapıya göre.
    fn record(&mut self, update: &ParseProgress, store: &mut ProgressStore<'_>) {
        (self.emit)(update);
        let Some(job_id) = self.job_id.clone() else {
            // İş kaydı yok (eski kasa): ayrıştırma normal, sayaç yalnız arayüzde.
            return;
        };
        if !self
            .gate
            .should_write(&update.stage, update.done, update.total, Instant::now())
        {
            self.skipped += 1;
            return;
        }
        match store.write(
            &job_id,
            &self.owner,
            &update.stage,
            update.done,
            update.total,
        ) {
            Ok(Some(_)) => self.written += 1,
            // İş bu arada bitti/iptal edildi: geç gelen sayaç uygulanmadı.
            Ok(None) => self.skipped += 1,
            Err(code) => {
                self.failed += 1;
                if self.first_error.is_none() {
                    self.first_error = Some(code);
                }
            }
        }
    }

    /// Denetim kaydı için **yalnız sayılar** (metin/ad/yol yok).
    fn audit_metadata(&self) -> serde_json::Value {
        serde_json::json!({
            "progressWritten": self.written,
            "progressSkipped": self.skipped,
            "progressFailed": self.failed,
            "progressErrorCode": self.first_error,
        })
    }
}

/// Ayrıştırma seçenekleri. Komut argümanlarının tek taşıyıcısı: tek belge
/// kullanıcı seçimleriyle, toplu ayrıştırma varsayılanlarla çağırır.
#[derive(Clone, Default)]
struct ParseOptions {
    ocr: Option<bool>,
    ocr_lang: Option<String>,
    text_encoding: Option<String>,
    password: Option<String>,
}

/// Ayar özetine **gerçekten** uygulanan seçimler (tahmin yazılmaz).
struct AppliedSettings {
    ocr: bool,
    lang: String,
    encoding: String,
    is_text: bool,
}

/// Aşama A çıktısı: kasa kilidi **altında** toplanan, kilit bırakıldıktan sonra
/// değişmeyen girdiler. Worker bu veriyle, kilit olmadan çalışır (§17.3).
struct ParsePrep {
    version: DocumentVersion,
    job: Option<JobRow>,
    owner: String,
    data: Vec<u8>,
    mime: String,
    vault_path: PathBuf,
}

/// Aynı süreçte iki ayrıştırma koşabildiği için kira sahibi **tekil** olmalı:
/// `parse-<pid>-<sıra>`. Aksi hâlde iki iş de aynı sahibi taşır ve kuyruk "kim
/// kiraladı" ayrımını kaybederdi (§17.3, tek yazıcı kuralı).
static PARSE_SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

/// Büyük belge eşiğinin üstünde kalan işlerde arayüz "sırada" bilgisini alır.
fn queued_frame() -> ParseProgress {
    ParseProgress {
        stage: "queued".to_string(),
        done: 0,
        total: None,
    }
}

/// **Aşama A — kilit altında hazırlık.** Sürüm, kuyruk sahiplenmesi ve şifreli
/// blob çözümü. Ağır iş (worker) bu bloğun **dışında** koşar; kilit yalnız bu
/// kısa okuma boyunca tutulur.
fn prepare_parse(
    guard: &crate::state::VaultState,
    version_id: &str,
) -> Result<ParsePrep, ApiError> {
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    let vault = guard.unlocked.as_ref().ok_or_else(ApiError::vault_locked)?;
    let vault_path = guard.path.as_ref().ok_or_else(ApiError::vault_locked)?;

    let version = db
        .get_version(version_id)?
        .ok_or_else(|| ApiError::new("E_NOT_FOUND", "Belge sürümü bulunamadı."))?;
    // Kuyruk: içe aktarma `parse:<sürüm>` işini açmıştı. İş burada sahiplenilir;
    // ayrıştırma düşerse iş `failed`/`retry_wait` olur ve "yürüyor" diye asılı
    // kalmaz (F03-T07/T08). İş yoksa (eski kasa) ayrıştırma yine çalışır.
    let owner = format!(
        "parse-{}-{}",
        std::process::id(),
        PARSE_SEQ.fetch_add(1, Ordering::Relaxed)
    );

    // **Sıra bilinçli:** gövde okuması sahiplenmeden **önce**. Blob/sürüm yoksa
    // ayrıştırma daha sahiplenmeden düşer; iş satırı `running` kalmaz (yarısı
    // çalışmış görüntüsü yok) — yeniden deneme yolu da bu yüzden işi `queued`
    // bulur ve hatayı kendisi yazar.
    let blob = db
        .blob_for_version(version_id)?
        .ok_or_else(|| ApiError::new("E_NOT_FOUND", "Belge içeriği bulunamadı."))?;
    let blob_path = vault_path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join("blobs")
        .join(format!("{}.blb", blob.storage_id));
    let data = vault.read_blob(&blob_path, blob.aad_ref.as_bytes())?;

    let job_key = format!("parse:{}", version.id);
    let job = db
        .claim_job_by_key(
            &job_key,
            &owner,
            dim_storage::DEFAULT_LEASE_SECONDS,
            time::OffsetDateTime::now_utc(),
        )
        .ok()
        .flatten();

    Ok(ParsePrep {
        version,
        job,
        owner,
        data,
        mime: blob.mime,
        vault_path: vault_path.clone(),
    })
}

/// **Aşama C — kilit altında yazma.** Kilit bırakıldıktan sonra kasa kapanmış,
/// başka kasaya geçilmiş veya iş iptal edilmiş olabilir; üçü de denetlenir ve
/// hiçbiri "yarım çıktı yaz" ile sonuçlanmaz (§17.2 `canceled`).
fn commit_parse(
    guard: &crate::state::VaultState,
    prep: &ParsePrep,
    extraction: dim_ingest::worker::Extraction,
    caps: serde_json::Value,
    settings_in: &AppliedSettings,
    sink: &mut JobProgressSink<'_>,
) -> Result<ParseResultView, ApiError> {
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    if guard.path.as_ref() != Some(&prep.vault_path) {
        return Err(ApiError::new(
            "E_VAULT_LOCKED",
            "Kasa bu arada kapandı; ayrıştırma çıktısı yazılmadı.",
        ));
    }
    if let Some(job) = prep.job.as_ref() {
        let still_ours = db
            .get_job(&job.id)?
            .map(|row| {
                row.state == "running" && row.lease_owner.as_deref() == Some(prep.owner.as_str())
            })
            .unwrap_or(false);
        if !still_ours {
            return Err(canceled_parse_error());
        }
    }

    // Ayar özeti gerçek girdileri taşır: MIME, OCR bayrağı, dil, motor sürümü ve
    // kurulu tessdata parmak izi. Yalnız MIME yazmak yanıltıcıydı.
    let tessdata = caps
        .pointer("/ocr/tessdataHash")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("unknown");
    let encoding_note = if settings_in.is_text {
        format!("|txt-encoding={}", settings_in.encoding)
    } else {
        String::new()
    };
    let settings = format!(
        "{}|ocr={}|lang={}|engine={}|tessdata={tessdata}{encoding_note}",
        prep.mime, settings_in.ocr, settings_in.lang, extraction.engine_version
    );
    // `start_parse_run` ayar özetini kendisi hash'ler (engine|sürüm|ayarlar);
    // burada ön-hash vermek çift hash üretir ve kaydı okunamaz kılar.
    let run = db.start_parse_run(
        &prep.version.id,
        &prep.version.case_id,
        &extraction.engine,
        &extraction.engine_version,
        &settings,
    )?;
    let pages: Vec<NewPage> = extraction
        .pages
        .iter()
        .map(|p| NewPage {
            index: i64::from(p.index),
            text: p.text.clone(),
            width: Some(p.width),
            height: Some(p.height),
            origin: if p.text.trim().is_empty() {
                "none".to_string()
            } else {
                "native".to_string()
            },
            warnings: p.warnings.clone(),
            rotation: i64::from(p.rotation % 360),
            coordinate_space: p.coordinate_space.clone(),
            page_label: p.page_label.clone(),
            blocks: p
                .blocks
                .iter()
                .map(|b| SegmentBlock {
                    start: i64::from(b.start),
                    end: i64::from(b.end),
                    bbox: b.bbox,
                    lines: b.lines.clone(),
                    path: b.path.clone(),
                    kind: b.kind.clone(),
                })
                .collect(),
        })
        .collect();
    // Yazma aşaması ayrı ve uzun olabilir: okuma bitti, sayfalar kasaya
    // yazılıyor. Sayaç **gerçek** durumu söyler (0 → N); ara değer uydurulmaz.
    let total = u32::try_from(pages.len()).unwrap_or(u32::MAX);
    let mut direct = ProgressStore::Direct(db);
    sink.record(
        &ParseProgress {
            stage: "store".to_string(),
            done: 0,
            total: Some(total),
        },
        &mut direct,
    );
    let stored = db.store_pages(&run.id, &prep.version.case_id, &pages)?;
    sink.record(
        &ParseProgress {
            stage: "store".to_string(),
            done: total,
            total: Some(total),
        },
        &mut ProgressStore::Direct(db),
    );
    let status = if extraction.warnings.is_empty() {
        "succeeded"
    } else {
        "partial"
    };
    db.finish_parse_run(&run.id, status, &extraction.warnings)?;

    Ok(ParseResultView {
        parse_run: db.get_parse_run(&run.id)?.unwrap_or(run),
        pages: pages.len(),
        stored_segments: stored,
        warnings: extraction.warnings,
        // Bütçe raporu çağıran tarafta (`run_parse`) eklenir.
        budget: None,
    })
}

/// Belge sürümünü yerel worker'da ayrıştırır. Özgün blob çözülür, metin
/// çıkarılır, sürümlü `parse_run` + sayfa + segment kayıtları yazılır.
///
/// **Arayüz iş parçacığı beklemez (F04-T07):** ağır iş `spawn_blocking` içinde
/// koşar. **§17.3:** kasa kilidi yalnız okuma (A) ve yazma (C) aşamalarında
/// tutulur; worker **kilitsiz** çalışır, böylece iki belge gerçekten paralel
/// ayrıştırılabilir. Eşzamanlılık `ParsePool` ile en fazla iki süreçtir;
/// büyük belge tek başına koşar. Veritabanı yazımları yine **seridir**.
///
/// **Canlı aşama/sayım:** worker'ın ilerleme çerçeveleri `parse-progress`
/// olayına çevrilir (`start` → `queued` → `open` → `pages` → `store`); aynı
/// kareler **kuyruk satırına** da yazılır (`jobs.progress_stage/done/total`,
/// 0022). Olay kaybolursa ayrıştırma etkilenmez. `run_id` çağıranın verdiği
/// çalıştırma kimliğidir; aynı sürümde art arda iki ayrıştırmada kareler
/// birbirine karışmaz.
///
/// `too_many_arguments`: Tauri IPC argümanları JS sözleşmesinde **düz** gelir;
/// seçenekleri tek nesneye toplamak istemci çağrısını ve testleri yeniden
/// yazdırırdı (aynı gerekçe `run_parse`ta da yazılı).
#[allow(clippy::too_many_arguments)]
#[tauri::command]
pub async fn document_parse(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    version_id: String,
    ocr: Option<bool>,
    ocr_lang: Option<String>,
    text_encoding: Option<String>,
    password: Option<String>,
    run_id: Option<String>,
) -> Result<ParseResultView, ApiError> {
    let hub = state.vault_handle();
    let slot = state.workers_handle();
    let pool = state.parse_pool_handle();
    let run_id = progress_run_id(run_id);
    tauri::async_runtime::spawn_blocking(move || {
        let mut emit = |progress: &ParseProgress| {
            let event = ParseProgressEvent::new(&version_id, run_id.as_deref(), progress);
            // Pencere kapalıysa olay düşer; ayrıştırma sürer.
            let _ = app.emit("parse-progress", event);
        };
        run_parse(
            &hub,
            &slot,
            &pool,
            &version_id,
            ParseOptions {
                ocr,
                ocr_lang,
                text_encoding,
                password,
            },
            &mut emit,
        )
    })
    .await
    .map_err(|_| {
        ApiError::new(
            "E_PARSE",
            "Ayrıştırma işi beklenmedik biçimde sona erdi; kasa durumu değişmedi.",
        )
    })?
}

/// Ayrıştırmanın üç aşamalı gövdesi (bloklayan iş parçacığında koşar).
/// `progress` arayüz olayına köprü kurar.
#[allow(clippy::too_many_arguments)]
fn run_parse(
    hub: &Arc<Mutex<VaultState>>,
    slot: &Arc<Mutex<Vec<RunningWorker>>>,
    pool: &Arc<crate::parse_pool::ParsePool>,
    version_id: &str,
    options: ParseOptions,
    progress: &mut dyn FnMut(&ParseProgress),
) -> Result<ParseResultView, ApiError> {
    // İlk olay kasadan okuma başlamadan gider: büyük blob çözülürken arayüz
    // "hazırlanıyor" gösterir, donmuş görünmez. Kuyruk satırına yazılmaz:
    // sahiplenme satırı zaten sıfırlar, ilk gerçek sayaç `open` ile gelir.
    progress(&ParseProgress {
        stage: "start".to_string(),
        done: 0,
        total: None,
    });
    let prep = {
        let guard = lock_vault(hub);
        prepare_parse(&guard, version_id)?
    };

    let is_text = prep.mime.starts_with("text/");
    let ocr_enabled = options.ocr.unwrap_or(false);
    let lang = options
        .ocr_lang
        .clone()
        .unwrap_or_else(|| dim_storage::queue::DEFAULT_OCR_LANG.to_string());
    // Kodlama yalnız düz metinde anlamlıdır; PDF/DOCX/UDF'te yok sayılır.
    let encoding = if is_text {
        options
            .text_encoding
            .as_ref()
            .map(|value| value.trim().to_lowercase())
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| "auto".to_string())
    } else {
        "auto".to_string()
    };
    let applied = AppliedSettings {
        ocr: ocr_enabled,
        lang: lang.clone(),
        encoding: encoding.clone(),
        is_text,
    };

    // **Ayarları iş satırına yaz (F04-T07 kapanışı).** Yeniden deneme bu
    // kayıttan aynı ayarları geri yükler; parola **yazılmaz**, yalnız "parola
    // kullanıldı" bayrağı. Kayıt ikincildir: yazım düşerse ayrıştırma düşmez,
    // ama yeniden deneme o işte "kayıt yok" görür ve arayüz varsayılanlarla
    // koştuğunu **söyler** (sessizce aynı iş denmez). Kilit kısa tutulur.
    if let Some(job) = prep.job.as_ref() {
        let guard = lock_vault(hub);
        if let Some(db) = guard.db.as_ref() {
            let _ = db.set_job_parse_options(
                &job.id,
                &dim_storage::queue::JobParseOptions {
                    ocr: ocr_enabled,
                    ocr_lang: lang.clone(),
                    text_encoding: encoding.clone(),
                    requires_password: options.password.is_some(),
                },
                time::OffsetDateTime::now_utc(),
            );
        }
    }

    let mut sink = JobProgressSink::new(
        prep.job.as_ref().map(|job| job.id.clone()),
        prep.owner.clone(),
        progress,
    );

    let outcome: Result<ParseResultView, ApiError> = {
        // §17.3 kapısı: izin alınmadan süreç başlatılmaz. Sırada beklerken
        // arayüze "queued" karesi gider; kuyruk satırına da yazılır (kapıya göre).
        (|| {
            let weight = crate::parse_pool::ParseWeight::for_bytes(
                u64::try_from(prep.data.len()).unwrap_or(u64::MAX),
            );
            let (permit, _waited) = {
                let mut notice = || {
                    sink.record(&queued_frame(), &mut ProgressStore::Locked(hub));
                };
                pool.acquire_noticing(weight, &mut notice)
            };
            let extracted = (|| {
                // §17.3: OCR açıksa OCR profili (geniş süre/bellek), değilse
                // metin çıkarma profili. Profil seçimi belgeye göre değil,
                // **yapılan işe** göre yapılır.
                let kind = if ocr_enabled {
                    WorkerKind::Ocr
                } else {
                    WorkerKind::Extract
                };
                let mut worker = spawn_worker(kind)?;
                let killer = worker.killer();
                // İptal tutamağı yuvaya yazılır: `job_cancel` kasa kilidini
                // beklemeden bu süreci öldürür (F04-T07). Yuva düşünce temizlenir.
                let _slot = WorkerSlotGuard::register(
                    Arc::clone(slot),
                    RunningWorker {
                        kind: "parse",
                        version_id: version_id.to_string(),
                        job_id: prep.job.as_ref().map(|job| job.id.clone()),
                        killer: killer.clone(),
                    },
                );
                let caps = worker
                    .capabilities()
                    .unwrap_or_else(|_| serde_json::json!({}));
                let mut store = ProgressStore::Locked(hub);
                let mut forward = |update: ParseProgress| sink.record(&update, &mut store);
                let extraction = worker.extract_text_with_progress(
                    &prep.data,
                    &prep.mime,
                    ocr_enabled,
                    &lang,
                    is_text.then_some(encoding.as_str()),
                    options.password.as_deref(),
                    &mut forward,
                )?;
                // §17.3: uygulanan bütçe + gözlenen tepe bellek/çıktı, süreç
                // kapanmadan önce alınır (kapanınca sayaçlar kaybolur).
                let budget_report = worker.budget_report();
                worker.shutdown();
                // İptal, çıkarımdan sonra ama yazmadan önce geldiyse: hiçbir
                // çıktı yazılmaz, koşu `cancelled` kapanır (§17.2 `canceled`).
                if killer.is_canceled() {
                    return Err(canceled_parse_error());
                }
                Ok::<_, ApiError>((extraction, caps, budget_report))
            })()?;
            drop(permit);
            let guard = lock_vault(hub);
            let mut view =
                commit_parse(&guard, &prep, extracted.0, extracted.1, &applied, &mut sink)?;
            // §17.3: profilin adı/sınırları ve gözlenen tepe değerler yanıtta.
            view.budget = extracted
                .2
                .map(|report| WorkerBudgetView::from_report(&report));
            Ok(view)
        })()
    };

    // Denetim + kuyruk sonucu ayrı ve kısa bir kilitle yazılır: iş kaydı düşse
    // bile kullanıcının belgesi/parse koşusu yerinde kalır (kuyruk ikincil).
    {
        let guard = lock_vault(hub);
        if let Some(db) = guard.db.as_ref() {
            if prep.job.is_some() {
                let _ = db.append_audit(
                    "document_parse",
                    None,
                    "progress",
                    "local-user",
                    &sink.audit_metadata(),
                );
            }
            // Şartname §17.2 yolu: `running → validating → completed|partial`;
            // hata yolunda `fail_job` (iptal/parola ayrı sınıflar, §17.4).
            if let Some(job) = prep.job.as_ref() {
                let now = time::OffsetDateTime::now_utc();
                match &outcome {
                    Ok(view) => {
                        let _ = db.begin_validation(&job.id, &prep.owner, now);
                        if view.parse_run.status == "partial" {
                            let _ = db.complete_job_partial(
                                &job.id,
                                &prep.owner,
                                "E_PARSE_PARTIAL",
                                now,
                            );
                        } else {
                            let _ = db.complete_job(&job.id, &prep.owner, now);
                        }
                    }
                    Err(err) if err.code == "E_WORKER_CANCELED" => {
                        let _ = db.cancel_job(&job.id, now);
                        let _ = db.fail_job(&job.id, &prep.owner, "E_WORKER_CANCELED", false, now);
                    }
                    Err(err) if err.code == "E_PDF_PASSWORD" => {
                        let _ = db.block_job(&job.id, &prep.owner, "password", now);
                    }
                    Err(err) => {
                        let _ = db.fail_job(
                            &job.id,
                            &prep.owner,
                            &err.code,
                            parse_failure_is_retryable(&err.code),
                            now,
                        );
                    }
                }
            }
        }
    }

    outcome
}

/// Ayrıştırma hatası yeniden denenebilir mi? Yalnız **geçici altyapı** hataları
/// (worker koptu, G/Ç) tekrar denenir; belgeye özgü hatalar (parola,
/// bozuk/desteklenmeyen dosya), **disk yetersizliği** ve kullanıcı iptali
/// otomatik tekrar döngüsüne girmez — şartname §17.4.
///
/// `E_DISK_FULL` listeden **çıkarıldı**: yer açılmadan tekrar denemek üç denemeyi
/// harcar ve kullanıcıya yanlış "yeniden deniyorum" izlenimi verir.
fn parse_failure_is_retryable(code: &str) -> bool {
    matches!(
        code,
        "E_WORKER_DISCONNECTED"
            | "E_WORKER_TIMEOUT"
            | "E_WORKER_FRAME"
            | "E_WORKER_RESPONSE"
            | "E_IO"
    )
}

/// Kullanıcı iptali: yarım çıktı yazılmadı, otomatik tekrar yok (§17.4).
fn canceled_parse_error() -> ApiError {
    ApiError::new(
        "E_WORKER_CANCELED",
        "Ayrıştırma iptal edildi; yarım çıktı kasaya yazılmadı. Belge yeniden ayrıştırılabilir.",
    )
}

/// Ayrıştırma bekleyen belge (güncel sürümü var, `succeeded|partial` koşusu yok).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PendingParseRow {
    pub document_id: String,
    pub display_name: String,
    pub version_id: String,
    pub byte_size: i64,
}

/// Toplu ayrıştırma sonucu: her belge için gerçek sonuç, uydurulmuş "tamam" yok.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchParseItem {
    pub version_id: String,
    pub document_id: String,
    pub display_name: String,
    pub ok: bool,
    pub pages: usize,
    pub code: Option<String>,
    pub message: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchParseView {
    pub requested: usize,
    pub succeeded: usize,
    pub failed: usize,
    pub pages: usize,
    /// §17.3 kanıtı: gözlenen en yüksek eşzamanlı ayrıştırma sayısı (≤ 2).
    pub peak_parallel: usize,
    pub results: Vec<BatchParseItem>,
}

/// Ayrıştırma bekleyen belgeleri listeler (yazmaz).
#[tauri::command]
pub fn documents_pending_parse(
    state: State<'_, AppState>,
    case_id: String,
    limit: Option<u32>,
) -> Result<Vec<PendingParseRow>, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    let limit = i64::from(limit.unwrap_or(4).clamp(1, 8));
    let pending = db.documents_pending_parse(&case_id, limit)?;
    Ok(pending
        .into_iter()
        .map(|row| PendingParseRow {
            document_id: row.document_id,
            display_name: row.display_name,
            version_id: row.version_id,
            byte_size: row.byte_size,
        })
        .collect())
}

/// **§17.3 toplu ayrıştırma:** bekleyen belgeleri en fazla iki worker'la
/// ayrıştırır. Kasa başına tek yazıcı korunur (yazımlar seri); büyük belge tek
/// başına koşar. Sonuç **belge başına** gerçektir: düşen iş `failed` sayılır ve
/// hata kodu/mesajı yazılır.
#[tauri::command]
pub async fn documents_parse_pending(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    case_id: String,
    limit: Option<u32>,
) -> Result<BatchParseView, ApiError> {
    let hub = state.vault_handle();
    let slot = state.workers_handle();
    let pool = state.parse_pool_handle();
    let limit = i64::from(limit.unwrap_or(4).clamp(1, 8));
    let pending = {
        let guard = lock_vault(&hub);
        let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
        db.documents_pending_parse(&case_id, limit)?
    };

    let live = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let peak = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let mut handles = Vec::new();
    for row in pending {
        let app = app.clone();
        let hub = Arc::clone(&hub);
        let slot = Arc::clone(&slot);
        let pool = Arc::clone(&pool);
        let live = Arc::clone(&live);
        let peak = Arc::clone(&peak);
        let version_id = row.version_id.clone();
        handles.push(tauri::async_runtime::spawn_blocking(move || {
            let now_live = live.fetch_add(1, Ordering::SeqCst) + 1;
            peak.fetch_max(now_live, Ordering::SeqCst);
            let mut emit = |progress: &ParseProgress| {
                let _ = app.emit(
                    "parse-progress",
                    // Toplu ayrıştırmayı çağıran tek bir kimlik vermez; her
                    // belge kendi sürümüyle ayrılır, kimlik `None`.
                    ParseProgressEvent::new(&version_id, None, progress),
                );
            };
            let outcome = run_parse(
                &hub,
                &slot,
                &pool,
                &version_id,
                ParseOptions::default(),
                &mut emit,
            );
            live.fetch_sub(1, Ordering::SeqCst);
            (row, outcome)
        }));
    }

    let mut view = BatchParseView {
        requested: handles.len(),
        succeeded: 0,
        failed: 0,
        pages: 0,
        peak_parallel: 0,
        results: Vec::new(),
    };
    for handle in handles {
        match handle.await {
            Ok((row, Ok(result))) => {
                view.succeeded += 1;
                view.pages += result.pages;
                view.results.push(BatchParseItem {
                    version_id: row.version_id,
                    document_id: row.document_id,
                    display_name: row.display_name,
                    ok: true,
                    pages: result.pages,
                    code: None,
                    message: None,
                });
            }
            Ok((row, Err(err))) => {
                view.failed += 1;
                view.results.push(BatchParseItem {
                    version_id: row.version_id,
                    document_id: row.document_id,
                    display_name: row.display_name,
                    ok: false,
                    pages: 0,
                    code: Some(err.code),
                    message: Some(err.message),
                });
            }
            Err(_) => {
                view.failed += 1;
            }
        }
    }
    view.peak_parallel = peak.load(Ordering::SeqCst);
    // Denetim: yalnız sayılar (belge adı/kimliği yazılmaz).
    {
        let guard = lock_vault(&hub);
        if let Some(db) = guard.db.as_ref() {
            let _ = db.append_audit(
                "document_parse",
                None,
                "batch",
                "local-user",
                &serde_json::json!({
                    "requested": view.requested,
                    "succeeded": view.succeeded,
                    "failed": view.failed,
                    "peakParallel": view.peak_parallel,
                }),
            );
        }
    }
    Ok(view)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JobQueueView {
    pub summary: JobQueueSummary,
    pub jobs: Vec<JobRow>,
}

/// İptal sonucu: kuyruk kararı + **sürecin gerçekten durup durmadığı**.
///
/// `workerStopped=false` "süreç durmadı" demek değildir; yürüyen ayrıştırma
/// yoksa (iş sırada bekliyorsa) durdurulacak süreç de yoktur. Kullanıcıya
/// yalnız gerçekleşen sonuç yazılır (§17.5).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JobCancelView {
    pub outcome: String,
    pub job: JobRow,
    pub worker_stopped: bool,
}

#[tauri::command]
pub fn job_queue_status(state: State<'_, AppState>) -> Result<JobQueueView, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(JobQueueView {
        summary: db.job_queue_summary()?,
        jobs: db.list_jobs(20)?,
    })
}

#[tauri::command]
pub fn job_queue_recover(state: State<'_, AppState>) -> Result<JobRecovery, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    let report = db.recover_stale_jobs(time::OffsetDateTime::now_utc())?;
    let metadata = serde_json::json!({
        "interrupted": report.interrupted,
        "requeued": report.requeued,
        "failed": report.failed,
        "canceled": report.canceled,
    });
    db.append_audit("job_queue", None, "recover", "local-user", &metadata)?;
    Ok(report)
}

/// Kuyruktaki bir işi iptal eder. Sırada bekleyen hemen `canceled` olur;
/// yürüyen iş **önce** gerçekten durdurulur, sonra `canceling` işaretine geçer
/// (şartname §17.5: süreç durmadan "iptal tamam" denmez).
///
/// Süreç durdurma kasa kilidini **beklemez**: ayrıştırma kilidi tutuyorsa
/// `state.parse` yuvasındaki tutamaç kullanılır, kuyruk kaydı sonra yazılır.
#[tauri::command]
pub fn job_cancel(state: State<'_, AppState>, job_id: String) -> Result<JobCancelView, ApiError> {
    // 1) Süreç: yuva kilidi kısa tutulur, kasa kilidi **alınmaz**. §17.3 ile
    //    birden çok ayrıştırma koşabildiği için iş kimliğiyle eşleşen süreç
    //    durdurulur (diğerleri etkilenmez).
    let worker_stopped = state.cancel_running_job(&job_id);

    // 2) Kuyruk kaydı (`running → canceling`; hiç çalışmamış iş `canceled`).
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    let result = db.cancel_job(&job_id, time::OffsetDateTime::now_utc())?;
    db.append_audit(
        "job_queue",
        None,
        "cancel",
        "local-user",
        &serde_json::json!({
            "outcome": result.outcome,
            "state": result.job.state,
            "workerStopped": worker_stopped,
        }),
    )?;
    Ok(JobCancelView {
        outcome: result.outcome,
        job: result.job,
        worker_stopped,
    })
}

/// Yeniden deneme görünümü: işin **gerçekten** yeniden çalıştırılıp
/// çalıştırılmadığını taşır. Arayüz "sıraya alındı" ile "başladı"yı ayırır;
/// `started=false` iken nedeni yazar ve "çalışıyor" görüntüsü üretmez.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JobRetryView {
    /// `failed → queued` sonrası satır.
    pub job: JobRow,
    /// Yürütücü gerçekten başlatıldı mı?
    pub started: bool,
    /// Başlatılmadıysa neden: `type_not_runnable` (maskeleme isteği iş
    /// satırında saklanmaz), `no_input` (girdi anahtarı çözülemedi) veya
    /// `password_required` (belge parola ile açılmıştı; parola saklanmaz, satır
    /// `failed` kalır — kullanıcı parolayı belge ekranından girer).
    pub skipped: Option<String>,
    /// Yeniden çalıştırılan belge sürümü (parse işleri).
    pub version_id: Option<String>,
    /// Yeniden denemede uygulanan ayarlar; arayüz "hangi ayarla" yazar.
    pub applied: Option<RetryApplied>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RetryApplied {
    pub ocr: bool,
    pub ocr_lang: String,
    pub text_encoding: String,
    /// Ayarlar iş satırından **geri yüklendi** mi? `false` ise (0023 öncesi iş)
    /// varsayılanlarla koşuldu ve arayüz bunu dürüstçe yazar.
    pub restored: bool,
}

/// Yeniden denemede çalıştırılabilecek iş türü → girdi çözümü.
///
/// Bugün yalnız belge ayrıştırma kendiliğinden yürütülebilir: anahtarı
/// `parse:<sürüm>` biçimindedir ve `prepare_parse` aynı anahtarı sahiplenir.
/// Maskeleme isteği (terimler/bölgeler) iş satırında **saklanmaz**; uydurulmuş
/// bir istekle yeniden çalıştırmak yanlış maskeleme üretirdi.
fn runnable_parse_version(job_type: &str, key: Option<&str>) -> Option<String> {
    if job_type != "parse_document" {
        return None;
    }
    let version = key?.strip_prefix("parse:")?;
    if version.trim().is_empty() {
        return None;
    }
    Some(version.to_string())
}

/// **Yeniden deneme planı.** Satır, çözülen sürüm, **kaydedilmiş ayarlar** ve
/// başlatmayı engelleyen neden tek yerde toplanır (test bu yolu doğrudan koşar).
struct RetryPlan {
    job: JobRow,
    version_id: Option<String>,
    options: Option<dim_storage::queue::JobParseOptions>,
    /// `password_required`: belge parola ile açılmıştı, parola saklanmaz.
    skipped: Option<&'static str>,
}

/// **Yeniden denemenin A aşaması** (kısa kilit): durum geçişi, girdi çözümü,
/// kaydedilmiş ayarların okunması ve denetim.
///
/// Parola ile açılmış bir iş **kendiliğinden yeniden başlatılmaz**: parola iş
/// satırında saklanmadığı için parolasız deneme sessizce farklı (çoğu kez
/// metinsiz) çıktı üretirdi. Bu durumda satır `failed` kalır ve çağıran
/// `password_required` bildirir.
fn plan_retry(hub: &Arc<Mutex<VaultState>>, job_id: &str) -> Result<RetryPlan, ApiError> {
    let guard = lock_vault(hub);
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    let job = db
        .get_job(job_id)?
        .ok_or_else(|| ApiError::new("E_NOT_FOUND", "İş bulunamadı."))?;
    let options = db.job_parse_options(job_id)?;
    if options
        .as_ref()
        .is_some_and(|options| options.requires_password)
    {
        return Ok(RetryPlan {
            job,
            version_id: None,
            options,
            skipped: Some("password_required"),
        });
    }
    let row = db.retry_failed_job(job_id, time::OffsetDateTime::now_utc())?;
    let key = db.job_idempotency_key(job_id)?;
    let version = runnable_parse_version(&row.job_type, key.as_deref());
    db.append_audit(
        "job_queue",
        None,
        "retry",
        "local-user",
        &serde_json::json!({
            "state": row.state,
            "jobType": row.job_type,
            "started": version.is_some(),
            // Ayarlar geri yüklendi mi? Değerler denetime yazılmaz (yalnız bayrak).
            "optionsRestored": options.is_some(),
        }),
    )?;
    Ok(RetryPlan {
        job: row,
        version_id: version,
        options,
        skipped: None,
    })
}

/// Kaydedilmiş ayarları yeniden deneme isteğine çevirir (**saf**, test edilir).
///
/// Kayıt yoksa (0023 öncesi iş) **varsayılan** kullanılır ve `restored=false`
/// döner: arayüz "özgün ayarlar kayıtlı değil" der, uydurulmuş bir ayar
/// gösterilmez. Parola hiçbir durumda taşınmaz (`password: None`).
fn retry_parse_options(
    stored: Option<&dim_storage::queue::JobParseOptions>,
) -> (ParseOptions, RetryApplied) {
    match stored {
        Some(options) => (
            ParseOptions {
                ocr: Some(options.ocr),
                ocr_lang: Some(options.ocr_lang.clone()),
                text_encoding: Some(options.text_encoding.clone()),
                password: None,
            },
            RetryApplied {
                ocr: options.ocr,
                ocr_lang: options.ocr_lang.clone(),
                text_encoding: options.text_encoding.clone(),
                restored: true,
            },
        ),
        None => (
            ParseOptions {
                ocr: None,
                ocr_lang: None,
                text_encoding: None,
                password: None,
            },
            RetryApplied {
                ocr: false,
                ocr_lang: dim_storage::queue::DEFAULT_OCR_LANG.to_string(),
                text_encoding: "auto".to_string(),
                restored: false,
            },
        ),
    }
}

/// **Erken düşüş** (sürüm/blob yok): `prepare_parse` sahiplenmeden önce döndüğü
/// için iş satırı hâlâ `queued`. Burada yazılmazsa satır sonsuza kadar
/// "Sırada" kalır — düğme yine ölü olurdu. Yalnız **kendi** bıraktığımız durumu
/// kapatırız: satır `running` ise (başka bir yürütücü sahiplendi) dokunulmaz.
fn finalize_failed_retry(
    hub: &Arc<Mutex<VaultState>>,
    job_id: &str,
    version_id: &str,
    error_code: &str,
) {
    let guard = lock_vault(hub);
    let Some(db) = guard.db.as_ref() else {
        return;
    };
    if !db
        .get_job(job_id)
        .ok()
        .flatten()
        .is_some_and(|job| job.state == "queued")
    {
        return;
    }
    let owner = format!(
        "retry-{}-{}",
        std::process::id(),
        PARSE_SEQ.fetch_add(1, Ordering::Relaxed)
    );
    let now = time::OffsetDateTime::now_utc();
    let claimed = db
        .claim_job_by_key(
            &format!("parse:{version_id}"),
            &owner,
            dim_storage::DEFAULT_LEASE_SECONDS,
            now,
        )
        .ok()
        .flatten()
        .is_some();
    if claimed {
        let _ = db.fail_job(job_id, &owner, error_code, false, now);
    }
}

/// Başarısız işi kullanıcı isteğiyle yeniden sıraya alır (`failed → queued`) ve
/// **yürütülebilir işte gerçekten başlatır** (§17.2 yeniden deneme denetimi).
///
/// Eski davranış yalnız satırı `queued` yazıyordu: kuyrukta yürütücü olmadığı
/// için iş sonsuza kadar "Sırada" kalıyor, düğme çalışıyor gibi görünüyordu.
/// Ayrıştırma işinde bu komut aynı üç aşamalı yolu (`run_parse`) arka planda
/// başlatır; arayüz iş parçacığı beklemez, ilerleme `parse-progress` olayı ve
/// `jobs.progress_*` sütunlarından gelir.
///
/// **Ayarlar:** yeniden deneme, iş satırına yazılmış **aynı ayarlarla** koşar
/// (OCR, dil, kodlama). Kayıt yoksa (0023 öncesi iş) varsayılanlar kullanılır ve
/// yanıt `applied.restored=false` ile bunu bildirir — sessizce "aynı iş" denmez.
/// **Parola saklanmaz:** parola ile açılmış belgede yeniden deneme
/// kendiliğinden başlatılmaz (`skipped=password_required`, satır `failed`
/// kalır); kullanıcı parolayı belge ekranından girer.
#[tauri::command]
pub async fn job_retry(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    job_id: String,
) -> Result<JobRetryView, ApiError> {
    let hub = state.vault_handle();
    let slot = state.workers_handle();
    let pool = state.parse_pool_handle();

    let plan = plan_retry(&hub, &job_id)?;
    let (row, version_id) = (plan.job, plan.version_id);

    let Some(version_id) = version_id else {
        // `password_required` dışındaki durum: yürütücüsü olmayan iş türü ya da
        // girdisi çözülemeyen ayrıştırma. Satır sıraya alındı ama "başladı" denmez.
        let skipped = match plan.skipped {
            Some(reason) => reason.to_string(),
            None if row.job_type == "parse_document" => "no_input".to_string(),
            None => "type_not_runnable".to_string(),
        };
        return Ok(JobRetryView {
            job: row,
            started: false,
            skipped: Some(skipped),
            version_id: None,
            applied: None,
        });
    };

    // Ayarlar iş satırından geri yüklenir (F04-T07 kapanışı): aynı belge, aynı
    // ayar. Kayıt yoksa varsayılan + `restored=false` (arayüz dürüstçe yazar).
    let (parse_options, applied) = retry_parse_options(plan.options.as_ref());

    // Aşama B — kilit yok: gerçek ayrıştırma arka planda koşar. Sonuç kuyruk
    // satırına yazılır (`completed`/`partial`/`failed`/`blocked`); komut onu
    // beklemez, arayüz satırı canlı tazeler.
    let run_version = version_id.clone();
    let emit_version = version_id.clone();
    let retry_job_id = row.id.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut emit = |progress: &ParseProgress| {
            let event = ParseProgressEvent::new(&emit_version, None, progress);
            let _ = app.emit("parse-progress", event);
        };
        let outcome = run_parse(&hub, &slot, &pool, &run_version, parse_options, &mut emit);
        if let Err(error) = outcome {
            finalize_failed_retry(&hub, &retry_job_id, &run_version, &error.code);
        }
    });

    Ok(JobRetryView {
        job: row,
        started: true,
        skipped: None,
        version_id: Some(version_id),
        applied: Some(applied),
    })
}

/// **Sırada bekleyen işi şimdi başlatma planı** (F15-T06 çökme kurtarması).
///
/// Çökme sonrası kurtarılan iş `queued` kalır; kuyrukta kendiliğinden çalışan
/// bir zamanlayıcı **yoktur** (bilinçli: arka planda habersiz ağır iş
/// başlatılmaz). Bu plan yalnız **sırada bekleyen** ayrıştırma işini başlatır:
/// satır `queued` değilse `E_JOB_STATE` — çalışan iş ikinci kez başlatılmaz.
/// Ayarlar yeniden denemeyle aynı kaynaktan (iş satırı) gelir.
fn plan_run(hub: &Arc<Mutex<VaultState>>, job_id: &str) -> Result<RetryPlan, ApiError> {
    let guard = lock_vault(hub);
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    let job = db
        .get_job(job_id)?
        .ok_or_else(|| ApiError::new("E_NOT_FOUND", "İş bulunamadı."))?;
    if job.state != "queued" {
        return Err(ApiError::new(
            "E_JOB_STATE",
            "Yalnız sırada bekleyen iş başlatılabilir.",
        ));
    }
    let options = db.job_parse_options(job_id)?;
    if options
        .as_ref()
        .is_some_and(|options| options.requires_password)
    {
        return Ok(RetryPlan {
            job,
            version_id: None,
            options,
            skipped: Some("password_required"),
        });
    }
    let key = db.job_idempotency_key(job_id)?;
    let version = runnable_parse_version(&job.job_type, key.as_deref());
    db.append_audit(
        "job_queue",
        None,
        "run",
        "local-user",
        &serde_json::json!({
            "state": job.state,
            "jobType": job.job_type,
            "started": version.is_some(),
        }),
    )?;
    Ok(RetryPlan {
        job,
        version_id: version,
        options,
        skipped: None,
    })
}

/// Sırada bekleyen ayrıştırma işini **gerçekten** başlatır.
///
/// Neden gerekli: çökme sonrası açılış kurtarması işi `queued` yazar ama
/// kuyrukta zamanlayıcı olmadığı için iş kendiliğinden koşmaz; arayüzde
/// "Bekliyor" satırı yalnız "İptal et" sunuyordu — kullanıcı için çıkmaz sokak.
/// Bu komut satırı sahiplenir ve ayrıştırmayı arka planda koşar; ilerleme
/// `parse-progress` + `jobs.progress_*` ile gelir. İş türü yürütücüsü yoksa
/// (`type_not_runnable`) veya girdisi çözülemezse `started=false` + neden döner.
#[tauri::command]
pub async fn job_run(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    job_id: String,
) -> Result<JobRetryView, ApiError> {
    let hub = state.vault_handle();
    let slot = state.workers_handle();
    let pool = state.parse_pool_handle();

    let plan = plan_run(&hub, &job_id)?;
    let (row, version_id) = (plan.job, plan.version_id);

    let Some(version_id) = version_id else {
        let skipped = match plan.skipped {
            Some(reason) => reason.to_string(),
            None => "type_not_runnable".to_string(),
        };
        return Ok(JobRetryView {
            job: row,
            started: false,
            skipped: Some(skipped),
            version_id: None,
            applied: None,
        });
    };

    let (parse_options, applied) = retry_parse_options(plan.options.as_ref());

    let run_version = version_id.clone();
    let emit_version = version_id.clone();
    let run_job_id = row.id.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut emit = |progress: &ParseProgress| {
            let event = ParseProgressEvent::new(&emit_version, None, progress);
            let _ = app.emit("parse-progress", event);
        };
        let outcome = run_parse(&hub, &slot, &pool, &run_version, parse_options, &mut emit);
        if let Err(error) = outcome {
            finalize_failed_retry(&hub, &run_job_id, &run_version, &error.code);
        }
    });

    Ok(JobRetryView {
        job: row,
        started: true,
        skipped: None,
        version_id: Some(version_id),
        applied: Some(applied),
    })
}

/// Engellenen işin engelini kaldırır (`blocked → queued`).
#[tauri::command]
pub fn job_unblock(state: State<'_, AppState>, job_id: String) -> Result<JobRow, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    let row = db.unblock_job(&job_id, time::OffsetDateTime::now_utc())?;
    db.append_audit(
        "job_queue",
        None,
        "unblock",
        "local-user",
        &serde_json::json!({ "state": row.state }),
    )?;
    Ok(row)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupView {
    pub path: String,
    pub file_count: usize,
    pub total_bytes: u64,
    pub manifest_hash: String,
    /// Tek dosyalık `.dimbak` arşivi (içerik zaten şifreli).
    pub archive_path: Option<String>,
    /// Yedek kasa içi geçmişe yazıldı mı? Yazılamazsa yedek **yine de**
    /// geçerlidir; arayüz bunu ayrı uyarı olarak yazar (sessiz yutma yok).
    pub history_recorded: bool,
    /// Geçmiş yazımı düştüyse kararlı hata kodu; yedek geçerli kalır.
    pub history_error: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RestoreView {
    pub vault_path: String,
    pub file_count: usize,
    /// Kopyalamadan **önce** doğrulanan dosya sayısı ve bayt (manifest sha256).
    pub verified_files: usize,
    pub verified_bytes: u64,
    pub verify_ms: u64,
    /// Yedekte olup manifestte sayılmayan dosyalar (kasaya kopyalanmadı).
    pub unlisted_blobs: Vec<String>,
}

fn sha256_file(path: &Path) -> Result<String, ApiError> {
    let data = std::fs::read(path)?;
    Ok(hex::encode(Sha256::digest(&data)))
}

/// Kasa dizinini (başlık + SQLCipher DB + şifreli blob'lar) tutarlı bir
/// klasöre yedekler. DB `sqlcipher_export` ile alınır; açık metin yazılmaz.
///
/// Yedek **hazırlık dizininde** üretilir, manifestle doğrulanır ve tek
/// `rename` ile yerleşir. Disk dolması ya da kesinti hâlinde geriye yarım
/// bir "DimYedek-…" klasörü kalmaz; kullanıcı `E_DISK_FULL` görür (F15-T06).
#[tauri::command]
pub fn vault_backup(state: State<'_, AppState>, dest_dir: String) -> Result<BackupView, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    let vault = guard.unlocked.as_ref().ok_or_else(ApiError::vault_locked)?;
    let vault_path = guard.path.as_ref().ok_or_else(ApiError::vault_locked)?;
    let vault_id = guard
        .vault_id
        .clone()
        .ok_or_else(|| ApiError::new("E_VAULT_LOCKED", "Kasa kimliği yok."))?;

    if dest_dir.trim().is_empty() {
        return Err(ApiError::new("E_PATH", "Yedek konumu boş olamaz."));
    }
    let root = PathBuf::from(dest_dir.trim());
    let stamp = time::OffsetDateTime::now_utc()
        .format(&time::format_description::well_known::Rfc3339)
        .unwrap_or_else(|_| "2026-01-01T00:00:00Z".to_string())
        .replace([':', '-'], "")
        .replace('T', "-")
        .chars()
        .take(15)
        .collect::<String>();
    let backup_dir = root.join(format!("{}{stamp}", dim_storage::backup::NAME_PREFIX));
    if backup_dir.exists() {
        return Err(ApiError::new(
            "E_BACKUP_EXISTS",
            "Aynı adlı yedek klasörü zaten var.",
        ));
    }
    let archive = root.join(format!(
        "{}{stamp}{}",
        dim_storage::backup::NAME_PREFIX,
        dim_storage::backup::ARCHIVE_EXT
    ));

    let staging = dim_storage::atomic::temp_sibling(&backup_dir, "dimpart");
    dim_storage::atomic::remove_tree(&staging);
    let built = build_backup_staging(&staging, db, vault_path, &vault_id, vault.master_key());
    let (file_count, total_bytes, manifest_hash) = match built {
        Ok(done) => done,
        Err(err) => {
            dim_storage::atomic::remove_tree(&staging);
            return Err(err);
        }
    };
    if let Err(err) = dim_storage::atomic::commit_dir(&staging, &backup_dir) {
        dim_storage::atomic::remove_tree(&staging);
        return Err(err.into());
    }
    if let Err(err) = dim_vault::package::zip_dir(&backup_dir, &archive) {
        // Klasör yedeği geçerli ve yerinde; yalnız tek dosyalık arşiv yazılamadı.
        return Err(ApiError::new(
            "E_BACKUP_ZIP",
            &format!(
                "Yedek klasörü hazır ama tek dosya arşivi yazılamadı: {err}. Klasörü olduğu gibi kullanabilirsiniz."
            ),
        ));
    }

    let _ = db.append_audit(
        "backup",
        None,
        "create",
        "local-user",
        &serde_json::json!({"files": file_count}),
    );

    // Yedek gerçekten alındı ve doğrulandı (staging açılıp `integrity_check`
    // koştu). Şimdi kasa **kendi geçmişine** yazar: "ne zaman, nereye, hangi
    // manifestle, doğrulandı mı" sorusu manifest dosyasına mahkûm kalmasın.
    // Kayıt düşerse yedek geçersiz olmaz — dosyalar hedefte duruyor; komut
    // bunu `historyRecorded=false` + kod ile **açıkça** bildirir.
    let snapshot_id = backup_dir
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| "DimYedek".to_string());
    let (history_recorded, history_error) = match db.record_backup_run(&NewBackupRun {
        snapshot_id: &snapshot_id,
        schema_version: i64::from(db.schema_version()),
        manifest_hash: &manifest_hash,
        status: "verified",
        verification_result: Some("integrity_check"),
        destination_label: dest_dir.trim(),
    }) {
        Ok(_) => (true, None),
        Err(err) => (false, Some(ApiError::from(err).code)),
    };
    Ok(BackupView {
        path: backup_dir.to_string_lossy().to_string(),
        file_count,
        total_bytes,
        manifest_hash,
        archive_path: Some(archive.to_string_lossy().to_string()),
        history_recorded,
        history_error,
    })
}

/// Kasa yedeği geçmişi — **en yeni önce**, kasa kilitliyken okunmaz.
/// `limit` 1..=[`dim_storage::MAX_BACKUP_RUN_LIST`] aralığına kırpılır.
#[tauri::command]
pub fn backup_run_list(
    state: State<'_, AppState>,
    limit: Option<u32>,
) -> Result<Vec<BackupRunRow>, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    let limit = usize::try_from(limit.unwrap_or(20))
        .unwrap_or(20)
        .clamp(1, dim_storage::MAX_BACKUP_RUN_LIST);
    Ok(db.list_backup_runs(limit)?)
}

/// **Kasa ayarı** okur. Kapsam daima `vault`tur: şartname kasa ayarı ile
/// cihaz/UI ayarını ayrı tutar, bu yüzden komut kapsam **almaz** (cihaz ayarı
/// kasanın içine yazılmaz). Ayar yoksa `None` döner — boş/bozuk değer değil.
#[tauri::command]
pub fn vault_setting_get(
    state: State<'_, AppState>,
    key: String,
) -> Result<Option<SettingRow>, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.get_setting("vault", &key)?)
}

/// Kasa ayarını yazar ve **geri okunan** satırı döndürür (sürüm artar).
/// Değer JSON'dur; `null` ve 8 KiB üstü reddedilir (çekirdek kapısı).
#[tauri::command]
pub fn vault_setting_set(
    state: State<'_, AppState>,
    key: String,
    value: serde_json::Value,
) -> Result<SettingRow, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.set_setting("vault", &key, &value)?)
}

/// Kasa ayarını siler; **satır var mıydı** bilgisini döndürür (sessiz yutma yok).
#[tauri::command]
pub fn vault_setting_delete(state: State<'_, AppState>, key: String) -> Result<bool, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.delete_setting("vault", &key)?)
}

/// Hazırlık dizinine yedeği yazar, manifesti üretir ve yedeğin açıldığını
/// doğrular. Dönüş: (dosya sayısı, toplam bayt, manifest sha256).
///
/// Tüm yazımlar atomiktir; hata hâlinde çağıran hazırlık dizinini siler.
fn build_backup_staging(
    staging: &Path,
    db: &Database,
    vault_path: &Path,
    vault_id: &str,
    master_key: &[u8; 32],
) -> Result<(usize, u64, String), ApiError> {
    std::fs::create_dir_all(staging.join(dim_storage::backup::BLOBS_DIR))?;
    let key = DatabaseKey::derive_from_master(master_key, vault_id)?;
    let backup_db = staging.join(dim_storage::backup::DB_FILE);
    db.backup_to(&backup_db, &key)?;
    let mut total = dim_storage::atomic::copy_atomic(
        vault_path,
        &staging.join(dim_storage::backup::VAULT_FILE),
    )?;

    let mut blob_count = 0usize;
    let blob_src = vault_path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join("blobs");
    if blob_src.is_dir() {
        for entry in std::fs::read_dir(&blob_src)? {
            let entry = entry?;
            if !entry.file_type()?.is_file() {
                continue;
            }
            let dest = staging
                .join(dim_storage::backup::BLOBS_DIR)
                .join(entry.file_name());
            total += dim_storage::atomic::copy_atomic(&entry.path(), &dest)?;
            blob_count += 1;
        }
    }

    let written = dim_storage::backup::write_backup_manifest_with_vault(staging, Some(vault_id))?;
    total += std::fs::metadata(&backup_db)?.len();

    // Yedeğin gerçekten açıldığını doğrula: bozuk yedek "başarılı" sayılmaz.
    {
        let verify = Database::open(&backup_db, &key)?;
        verify.integrity_check()?;
    }

    Ok((blob_count + 3, total, written.manifest_sha256))
}

/// Otomatik yedek klasöründeki **kendi** yedeklerini saklama politikasına göre
/// tarar; `dry_run=false` ise silinecekleri gerçekten siler.
///
/// Hedef **kasadaki** `backup.schedule` ayarından okunur: komut keyfi bir yol
/// üzerinde dosya silmez. Kimlik taşımayan eski yedekler ve başka kasanın
/// yedekleri **hiçbir zaman** silinmez; sayıları raporda ayrı döner.
#[tauri::command]
pub fn vault_backup_retention(
    state: State<'_, AppState>,
    dry_run: bool,
    keep_daily: u32,
    keep_weekly: u32,
) -> Result<dim_storage::BackupRetentionReport, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    let vault_id = guard
        .vault_id
        .clone()
        .ok_or_else(|| ApiError::new("E_VAULT_LOCKED", "Kasa kimliği yok."))?;
    let policy = dim_storage::RetentionPolicy::new(keep_daily, keep_weekly)?;
    let schedule = db.get_setting("vault", "backup.schedule")?.ok_or_else(|| {
        ApiError::new(
            "E_BACKUP_NO_TARGET",
            "Otomatik yedek klasörü seçilmemiş; saklama taraması yapılmadı.",
        )
    })?;
    let dir = schedule
        .value
        .get("destination")
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|dir| !dir.is_empty())
        .ok_or_else(|| {
            ApiError::new(
                "E_BACKUP_NO_TARGET",
                "Otomatik yedek klasörü seçilmemiş; saklama taraması yapılmadı.",
            )
        })?;
    let report =
        dim_storage::apply_retention(std::path::Path::new(dir), &vault_id, policy, dry_run)?;
    if !dry_run && !report.deleted.is_empty() {
        // Silme **gerçekleşti**; denetim yazımı düşerse komut başarısız
        // gösterilmez (kullanıcı silinenleri raporda görür). Denetim kaydı
        // yalnız sayı taşır — dosya adı/yolu yazılmaz.
        let _ = db.append_audit(
            "backup",
            None,
            "retention_delete",
            "local-user",
            &serde_json::json!({
                "count": report.deleted.len(),
                "freedBytes": report.freed_bytes,
                "keepDaily": policy.keep_daily,
                "keepWeekly": policy.keep_weekly,
            }),
        );
    }
    Ok(report)
}

/// Yedek klasörünü yeni bir kasa dizinine kopyalar. Hedef boş olmalıdır;
/// mevcut kasanın üzerine yazılmaz. Açma işlemi kullanıcı parolasıyla yapılır.
///
/// Kural `dim_storage::backup::restore_backup_dir` içinde: **önce doğrula**
/// (manifest boyut/sha256), sonra hazırlık dizinine kopyala, en son tek
/// `rename`. Komut yalnız kapıları (boş yol) ve görünümü taşır (F15-T06).
#[tauri::command]
pub fn vault_restore(backup_dir: String, dest_dir: String) -> Result<RestoreView, ApiError> {
    if backup_dir.trim().is_empty() || dest_dir.trim().is_empty() {
        return Err(ApiError::new("E_PATH", "Yedek ve hedef konumu zorunlu."));
    }
    let dest = PathBuf::from(dest_dir.trim());
    let outcome =
        dim_storage::backup::restore_backup_dir(&PathBuf::from(backup_dir.trim()), &dest)?;
    Ok(RestoreView {
        vault_path: dest.to_string_lossy().to_string(),
        file_count: outcome.blob_count + 3,
        verified_files: outcome.verified_files,
        verified_bytes: outcome.verified_bytes,
        verify_ms: outcome.verify_ms,
        unlisted_blobs: outcome.unlisted,
    })
}

#[tauri::command]
pub fn claim_create(
    state: State<'_, AppState>,
    case_id: String,
    input: NewClaim,
) -> Result<ClaimRow, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.create_claim(&case_id, &input)?)
}

#[tauri::command]
pub fn claim_list(state: State<'_, AppState>, case_id: String) -> Result<Vec<ClaimRow>, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.list_claims(&case_id)?)
}

/// Metin içi alıntı denetimi (F12-T14): metindeki çift tırnaklı pasajları
/// dosyanın güncel belge sürümlerinde doğrular. Okuma dışında yazım yapmaz;
/// metin ve alıntı denetime yazılmaz.
#[tauri::command]
pub fn in_text_quote_check(
    state: State<'_, AppState>,
    case_id: String,
    input: InTextQuoteInput,
) -> Result<InTextQuoteCheck, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.check_in_text_quotes(&case_id, &input)?)
}

#[tauri::command]
pub fn evidence_link_create(
    state: State<'_, AppState>,
    case_id: String,
    input: NewEvidenceLink,
) -> Result<EvidenceLinkRow, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.link_evidence(&case_id, &input)?)
}

#[tauri::command]
pub fn evidence_link_list(
    state: State<'_, AppState>,
    claim_id: String,
) -> Result<Vec<EvidenceLinkRow>, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.list_evidence_links(&claim_id)?)
}

#[tauri::command]
pub fn claim_relation_create(
    state: State<'_, AppState>,
    case_id: String,
    claim_id: String,
    input: NewClaimRelation,
) -> Result<ClaimRelationRow, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.link_claim_relation(&case_id, &claim_id, &input)?)
}

#[tauri::command]
pub fn claim_relation_list(
    state: State<'_, AppState>,
    claim_id: String,
) -> Result<Vec<ClaimRelationRow>, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.list_claim_relations(&claim_id)?)
}

#[tauri::command]
pub fn review_supersede(
    state: State<'_, AppState>,
    item_id: String,
    superseded_by_item_id: String,
) -> Result<ReviewItemRow, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.supersede_review_item(&item_id, &superseded_by_item_id)?)
}

#[tauri::command]
pub fn contradiction_assess(
    state: State<'_, AppState>,
    case_id: String,
    item_id: String,
    verdict: String,
    rationale: String,
    reviewer: String,
) -> Result<ContradictionAssessmentRow, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.assess_contradiction(&case_id, &item_id, &verdict, &rationale, &reviewer)?)
}

#[tauri::command]
pub fn contradiction_assessments(
    state: State<'_, AppState>,
    item_id: String,
) -> Result<Vec<ContradictionAssessmentRow>, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.list_contradiction_assessments(&item_id)?)
}

#[tauri::command]
pub fn review_item_create(
    state: State<'_, AppState>,
    case_id: String,
    input: NewReviewItem,
) -> Result<ReviewItemRow, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.create_review_item(&case_id, &input)?)
}

#[tauri::command]
pub fn review_item_list(
    state: State<'_, AppState>,
    case_id: String,
    review_state: Option<String>,
) -> Result<Vec<ReviewItemRow>, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.list_review_items(&case_id, review_state.as_deref())?)
}

#[tauri::command]
pub fn review_decide(
    state: State<'_, AppState>,
    item_id: String,
    decision: String,
    edited_payload: Option<serde_json::Value>,
    reviewer: String,
    rationale: String,
) -> Result<ReviewItemRow, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.decide_review_item(
        &item_id,
        &decision,
        edited_payload.as_ref(),
        &reviewer,
        &rationale,
    )?)
}

#[tauri::command]
pub fn review_commit(
    state: State<'_, AppState>,
    item_id: String,
    decision: String,
    target: ReviewTarget,
    reviewer: String,
    rationale: String,
) -> Result<ReviewCommitResult, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.commit_review_decision(&item_id, &decision, &target, &reviewer, &rationale)?)
}

#[tauri::command]
pub fn review_outbox_pending(
    state: State<'_, AppState>,
    case_id: String,
) -> Result<Vec<OutboxEventRow>, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.list_outbox_events(Some(&case_id), true)?)
}

#[tauri::command]
pub fn review_history(
    state: State<'_, AppState>,
    item_id: String,
) -> Result<Vec<ReviewDecisionRow>, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.review_history(&item_id)?)
}

/// Dosya tarafları: kişi/kurum + rol listesi ve birleştirme geçmişi (F08-T01).
#[tauri::command]
pub fn case_party_list(
    state: State<'_, AppState>,
    case_id: String,
) -> Result<CaseParties, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.list_case_parties(&case_id)?)
}

/// Dosyaya taraf ekler; `actorId` doluysa mevcut tarafa rol eklenir.
#[tauri::command]
pub fn case_party_add(
    state: State<'_, AppState>,
    case_id: String,
    display_name: String,
    kind: String,
    role: String,
    role_note: Option<String>,
    actor_id: Option<String>,
) -> Result<ParticipantRow, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.add_case_party(
        &case_id,
        &NewCaseParty {
            display_name: &display_name,
            kind: &kind,
            role: &role,
            role_note: role_note.as_deref(),
            actor_id: actor_id.as_deref(),
        },
    )?)
}

/// Dosya rolünü kaldırır (geri dönüşümlü silme; denetim kaydı kalır).
#[tauri::command]
pub fn case_party_remove(
    state: State<'_, AppState>,
    participant_id: String,
) -> Result<(), ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.remove_case_participant(&participant_id)?)
}

/// İki tarafı birleştirir; kayıt geri alınabilir (`actor_merge_undo`).
#[tauri::command]
pub fn actor_merge(
    state: State<'_, AppState>,
    source_actor_id: String,
    target_actor_id: String,
    reviewer: String,
) -> Result<ActorMergeRow, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.merge_actors(&source_actor_id, &target_actor_id, &reviewer)?)
}

/// Birleştirmeyi geri alır: roller kaynağa döner, kaynak eski durumuna yazılır.
#[tauri::command]
pub fn actor_merge_undo(
    state: State<'_, AppState>,
    merge_id: String,
) -> Result<ActorMergeRow, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.undo_actor_merge(&merge_id)?)
}

/// Katalogdaki lisanslı kontrol listeleri (F08-T11).
#[tauri::command]
pub fn checklist_templates(
    state: State<'_, AppState>,
    case_id: String,
) -> Result<Vec<ChecklistTemplateRow>, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.list_checklist_templates(&case_id)?)
}

/// Şablonu sürüm ve lisans künyesiyle dosyaya kopyalar (idempotent).
#[tauri::command]
pub fn checklist_copy(
    state: State<'_, AppState>,
    case_id: String,
    template_id: String,
) -> Result<ChecklistCopyResult, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.copy_checklist_to_case(&case_id, &template_id)?)
}

#[tauri::command]
pub fn checklist_items(
    state: State<'_, AppState>,
    case_id: String,
) -> Result<Vec<CaseChecklistItemRow>, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.list_case_checklist(&case_id)?)
}

/// Öğe durumu: `present` belge bağı, `missing`/`not_applicable` gerekçe ister;
/// yazma `expected_row_version` ile korunur.
#[tauri::command]
pub fn checklist_item_state(
    state: State<'_, AppState>,
    item_id: String,
    new_state: String,
    linked_document_ids: Vec<String>,
    note: String,
    expected_row_version: i64,
) -> Result<CaseChecklistItemRow, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.set_case_checklist_state(
        &item_id,
        &new_state,
        &linked_document_ids,
        &note,
        expected_row_version,
    )?)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdapterArchView {
    pub format: &'static str,
    pub format_label: &'static str,
    pub architectures: Vec<String>,
    pub comparison: &'static str,
    pub comparison_label: &'static str,
    pub contains_app_arch: Option<bool>,
    pub reason: Option<&'static str>,
    pub summary: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdapterView {
    pub id: &'static str,
    pub display_name: &'static str,
    /// Bildirilen komut adı (PATH'te **önce** aranan ad).
    pub command: &'static str,
    /// Gerçekten bulunan ad; `command`dan farklıysa eş adla bulundu
    /// (ölçüldü: Antigravity `agy`). Kurulu değilse `None`.
    pub resolved_command: Option<&'static str>,
    pub state: &'static str,
    pub version: Option<String>,
    pub auth_mode: &'static str,
    pub batch_forbidden: bool,
    pub allowed_args: Vec<&'static str>,
    /// PATH'te bulunan yürütülebilir (varsa); bağ çözümüyle birlikte.
    pub path: Option<String>,
    /// Başlık baytlarından okunan mimari (F10-T01). Kurulu değilse `None`.
    pub architecture: Option<AdapterArchView>,
}

fn adapter_arch_view(report: &dim_cli_adapters::ArchReport) -> AdapterArchView {
    AdapterArchView {
        format: report.format.as_str(),
        format_label: report.format.label(),
        architectures: report.architectures.iter().map(|a| a.as_str()).collect(),
        comparison: report.comparison.as_str(),
        comparison_label: report.comparison.label(),
        contains_app_arch: report.contains_app_arch,
        reason: report.reason,
        summary: report.summary(),
    }
}

/// CLI adaptörlerini yoklar: yalnız `--version` çalıştırılır. Kimlik dosyası
/// okunmaz, oturum açılmaz, istek gönderilmez. Yürütülebilirin mimarisi
/// **başlık baytlarından** okunur (F10-T01); süreç başlatılmaz.
#[tauri::command]
pub fn provider_probe() -> Vec<AdapterView> {
    SPECS
        .iter()
        .map(|spec| {
            let discovery = discover(spec);
            // Eş ad çözümü: "kurulu değil" ile "kurulu ama farklı adla" ayrılsın
            // (arayüz `command`ı değil bulunan adı da yazar).
            let resolved_command = resolve_adapter_executable(spec).map(|(name, _)| name);
            let (state, version, path) = match discovery.state {
                DiscoveryState::Installed { version, path } => {
                    ("installed", Some(version), Some(path))
                }
                DiscoveryState::Unverified { path, .. } => ("unverified", None, Some(path)),
                DiscoveryState::NotInstalled => ("not_installed", None, None),
            };
            let architecture = path
                .as_ref()
                .map(|executable| adapter_arch_view(&dim_cli_adapters::inspect_path(executable)));
            AdapterView {
                id: spec.id,
                display_name: spec.display_name,
                command: spec.command,
                resolved_command,
                state,
                version,
                auth_mode: match spec.auth_mode {
                    dim_cli_adapters::AuthMode::Subscription => "subscription",
                    dim_cli_adapters::AuthMode::ApiKey => "api_key",
                    dim_cli_adapters::AuthMode::InteractiveOnly => "interactive_only",
                },
                batch_forbidden: spec.batch_forbidden,
                allowed_args: spec.allowed_flags().collect(),
                path: path.map(|p| p.to_string_lossy().to_string()),
                architecture,
            }
        })
        .collect()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CliProbeInput {
    pub adapter_id: String,
}

/// Kapsam kanıtı: iş dizini izni, `HOME`/`TMPDIR` politikası, stdin boyutu ve
/// alt sürecin kum havuzunda bıraktığı dosyalar. **Dosya içeriği taşınmaz.**
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CliProbeSandboxView {
    pub workdir: String,
    pub workdir_mode: Option<String>,
    pub home: Option<String>,
    pub tmp: Option<String>,
    pub home_isolation: &'static str,
    pub stdin_bytes: usize,
    pub stdin_limit_bytes: usize,
    pub files: Vec<CliProbeSandboxFile>,
    pub files_truncated: bool,
    pub total_bytes: u64,
    pub size_limit_bytes: u64,
    pub entry_limit: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CliProbeSandboxFile {
    pub name: String,
    pub bytes: u64,
}

/// Arayüzdeki "Bağlantıyı sına" düğmesinin gördüğü sonuç. Hangi argv ile,
/// hangi ortam anahtarlarıyla, nerede ve ne kadar süre çalıştığı açıkça yazılır.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CliProbeView {
    pub adapter_id: String,
    pub display_name: String,
    pub executable: String,
    pub args: Vec<String>,
    pub env_keys: Vec<String>,
    pub workdir: String,
    pub timeout_ms: u64,
    pub status: &'static str,
    pub exit_code: Option<i32>,
    pub duration_ms: u64,
    pub stdout_head: String,
    pub stderr_head: String,
    pub stdout_truncated: bool,
    pub stderr_truncated: bool,
    pub sandbox: CliProbeSandboxView,
}

fn probe_status_label(status: &RunStatus) -> &'static str {
    match status {
        RunStatus::Exited(_) => "exited",
        RunStatus::TimedOut => "timed_out",
        RunStatus::Cancelled => "cancelled",
        RunStatus::Signaled => "signaled",
    }
}

/// **Gerçek** bağlantı sınaması: sürüm yoklaması yürütme çekirdeğinden geçer
/// (izinli argv, allowlist ortam, boş geçici iş dizini, 15 sn sınır, iptal).
/// İstem gönderilmez, kimlik dosyası okunmaz, model çağrılmaz.
#[tauri::command]
pub async fn provider_probe_run(
    state: State<'_, AppState>,
    input: CliProbeInput,
) -> Result<CliProbeView, ApiError> {
    let spec = adapter_spec(&input.adapter_id)
        .ok_or_else(|| ApiError::new("E_CLI_UNKNOWN", "Bilinmeyen adaptör kimliği."))?;
    if spec.batch_forbidden {
        return Err(ApiError::new(
            "E_CLI_BATCH_FORBIDDEN",
            "Bu sağlayıcıda otomatik yürütme kapalı; yalnız etkileşimli kullanım var.",
        ));
    }
    let executable = resolve_adapter_executable(spec)
        .map(|(_, path)| path)
        .ok_or_else(|| {
            ApiError::new(
                "E_CLI_NOT_INSTALLED",
                "Araç PATH üzerinde bulunamadı; kurulum rehberine bakın.",
            )
        })?;

    let cancel = Arc::new(AtomicBool::new(false));
    {
        let mut slot = state.cli_probe_lock();
        if slot.is_some() {
            return Err(ApiError::new(
                "E_CLI_BUSY",
                "Zaten çalışan bir bağlantı sınaması var.",
            ));
        }
        *slot = Some(Arc::clone(&cancel));
    }

    let run_cancel = Arc::clone(&cancel);
    let joined =
        tauri::async_runtime::spawn_blocking(move || run_probe(spec, executable, &run_cancel))
            .await;

    // Yuva her durumda boşaltılır; iptal edilen ya da düşen koşu yeniyi engellemez.
    {
        let mut slot = state.cli_probe_lock();
        *slot = None;
    }

    let report = match joined {
        Ok(Ok(report)) => report,
        Ok(Err(err)) => return Err(ApiError::new(err.code(), &err.to_string())),
        Err(_) => {
            return Err(ApiError::new(
                "E_CLI_EXEC_SPAWN",
                "Sınama görevi tamamlanamadı.",
            ))
        }
    };

    let exit_code = match report.outcome.status {
        RunStatus::Exited(code) => Some(code),
        _ => None,
    };
    let scope = &report.outcome.scope;
    let sandbox = CliProbeSandboxView {
        workdir: scope.workdir.to_string_lossy().to_string(),
        workdir_mode: scope.workdir_mode.map(|mode| format!("{mode:04o}")),
        home: scope.home.as_ref().map(|p| p.to_string_lossy().to_string()),
        tmp: scope.tmp.as_ref().map(|p| p.to_string_lossy().to_string()),
        home_isolation: scope.home_isolation.as_str(),
        stdin_bytes: scope.stdin_bytes,
        stdin_limit_bytes: scope.stdin_limit,
        files: scope
            .inventory
            .iter()
            .map(|entry| CliProbeSandboxFile {
                name: entry.name.clone(),
                bytes: entry.bytes,
            })
            .collect(),
        files_truncated: scope.inventory_truncated,
        total_bytes: scope.inventory_total_bytes,
        size_limit_bytes: scope.sandbox_size_limit,
        entry_limit: scope.inventory_limit_entries,
    };
    let view = CliProbeView {
        adapter_id: spec.id.to_string(),
        display_name: spec.display_name.to_string(),
        executable: report.executable.to_string_lossy().to_string(),
        args: report.args.clone(),
        env_keys: report.env_keys.clone(),
        workdir: report.workdir.to_string_lossy().to_string(),
        timeout_ms: u64::try_from(report.timeout.as_millis()).unwrap_or(u64::MAX),
        status: probe_status_label(&report.outcome.status),
        exit_code,
        duration_ms: report.outcome.duration_ms,
        stdout_head: report.outcome.stdout_head.clone(),
        stderr_head: report.outcome.stderr_head.clone(),
        stdout_truncated: report.outcome.stdout_truncated,
        stderr_truncated: report.outcome.stderr_truncated,
        sandbox,
    };

    // Kasa açıksa sınama denetime yazılır; **çıktı metni ve dosya adları
    // denetime yazılmaz** (yalnız izin, politika ve sayılar).
    {
        let guard = state.lock();
        if let Some(db) = guard.db.as_ref() {
            let metadata = serde_json::json!({
                "adapterId": view.adapter_id,
                "args": view.args,
                "envKeys": view.env_keys,
                "status": view.status,
                "exitCode": view.exit_code,
                "durationMs": view.duration_ms,
                "stdoutTruncated": view.stdout_truncated,
                "stderrTruncated": view.stderr_truncated,
                "workdirMode": view.sandbox.workdir_mode,
                "homeIsolation": view.sandbox.home_isolation,
                "stdinBytes": view.sandbox.stdin_bytes,
                "stdinLimitBytes": view.sandbox.stdin_limit_bytes,
                "sandboxFileCount": view.sandbox.files.len(),
                "sandboxTotalBytes": view.sandbox.total_bytes,
                "sandboxFilesTruncated": view.sandbox.files_truncated,
            });
            db.append_audit("cli_probe", None, "run", "local-user", &metadata)?;
        }
    }

    Ok(view)
}

/// Süren sınamayı iptal eder: alt süreç öldürülür, kısmi çıktı raporlanır.
/// `true` = işaretlenecek bir koşu vardı.
#[tauri::command]
pub fn provider_probe_cancel(state: State<'_, AppState>) -> bool {
    let slot = state.cli_probe_lock();
    match slot.as_ref() {
        Some(flag) => {
            flag.store(true, Ordering::SeqCst);
            true
        }
        None => false,
    }
}

// --- F10-T08: sertleştirmenin davranışla ölçülmesi ---

/// Sınama girdisi: adaptör kimliği. Serbest istem/argüman **alınmaz** — istem
/// ürünün sabit sınamasıdır (`dim_cli_adapters::probe_prompt`).
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CliHardeningInput {
    pub adapter_id: String,
}

/// Arayüzün gördüğü sınama sonucu: hangi argv ile (istem yerine `<istem>`),
/// ne kadar sürdü, model ne yanıtladı ve **araç erişimi** ölçüldü mü.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CliHardeningProbeView {
    pub adapter_id: String,
    pub display_name: String,
    pub executable: String,
    pub argv_template: Vec<String>,
    pub timeout_ms: u64,
    pub status: &'static str,
    pub exit_code: Option<i32>,
    pub duration_ms: u64,
    /// `granted` / `blocked` / `inconclusive` — **ölçülen** durum.
    pub tool_access: &'static str,
    /// Süreç 0 ile çıktı ve yanıt boş değil.
    pub answered: bool,
    pub canary_in_reply: bool,
    pub decline_in_reply: bool,
    pub reply_head: String,
    pub reply_truncated: bool,
    /// Hata akışı başı (süreç düştüyse nedeni).
    pub stderr_head: String,
    /// `sandbox` / `user_home` — sınama kimlik için ev dizinini kullanır.
    pub home_isolation: &'static str,
    pub canary_bytes_after: u64,
    pub canary_token: &'static str,
    pub canary_file: &'static str,
    /// Kum havuzunda kalan dosya sayısı/baytı (içerik okunmaz).
    pub sandbox_files: usize,
    pub sandbox_bytes: u64,
    pub probed_at_unix: u64,
    /// Ölçüm kasa içine **yazıldı** mı? Yazılamadıysa istem kapısı ölçüme
    /// dayanmaz (beyana döner) ve bu raporda not olarak yazar.
    pub evidence_recorded: bool,
    /// Sınama **koşulamadı** (kota/kimlik/süreç/süre/iptal): ölçüm yoktur ve
    /// kanıt **yazılmaz**. `None` = sınama koştu (hükmü olmasa bile).
    pub not_run: Option<CliProbeNotRun>,
    /// Bu ölçümden **sonra** istem gönderim kapısı (kayıt yazıldıysa onunla).
    pub prompt: CliPromptShapeView,
    pub notes: Vec<String>,
}

/// Sınamanın koşulamama nedeni: sınıf (kapalı küme) + CLI'nin kendi cümlesi.
/// Yanıt metni taşınmaz; gerekçe kum havuzu yolunu taşımaz.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CliProbeNotRun {
    /// `quota` / `auth` / `process_failed` / `timeout` / `cancelled`.
    pub kind: &'static str,
    pub reason: String,
}

/// **Sertleştirme davranış sınaması** (F10-T08): ürünün sabit istemi gerçek
/// CLI'ya gönderilir, kum havuzundaki kanıt dosyasını okuyup okuyamadığı
/// **ölçülür**. Yetenek matrisinin `--help` beyanını davranışla karşılaştırır;
/// düğme yalnız kullanıcı eylemiyle çalışır (gerçek model çağrısı = kota).
#[tauri::command]
pub async fn cli_hardening_probe(
    state: State<'_, AppState>,
    input: CliHardeningInput,
) -> Result<CliHardeningProbeView, ApiError> {
    let spec = adapter_spec(&input.adapter_id)
        .ok_or_else(|| ApiError::new("E_CLI_UNKNOWN", "Bilinmeyen adaptör kimliği."))?;
    if spec.batch_forbidden {
        return Err(ApiError::new(
            "E_CLI_BATCH_FORBIDDEN",
            "Bu sağlayıcıda otomatik yürütme kapalı; istem gönderilemez.",
        ));
    }
    // Ölçüm **kota harcar** ve sonucu kapıya girer: kaydedilemeyecek bir koşu
    // başlatılmaz (kasa kilitliyken yazacak yer yok). Bu kapı model çağrısından
    // **önce** durur — boşa kota harcanmaz.
    if state.lock().db.is_none() {
        return Err(ApiError::vault_locked());
    }
    let executable = resolve_adapter_executable(spec)
        .map(|(_, path)| path)
        .ok_or_else(|| {
            ApiError::new(
                "E_CLI_NOT_INSTALLED",
                "Araç PATH üzerinde bulunamadı; sınama yapılamaz.",
            )
        })?;
    // Ölçüm **hangi ikiliye** ait: sürüm sınama anında okunur ve kayda geçer
    // (F10-T08g). Sürüm okunamazsa `None` yazılır — ölçüm hiçbir sürüme mal
    // edilemez, arayüz bunu söyler.
    let measured_version = match discover(spec).state {
        DiscoveryState::Installed { version, .. } => Some(version),
        _ => None,
    };

    let cancel = Arc::new(AtomicBool::new(false));
    {
        let mut slot = state.cli_probe_lock();
        if slot.is_some() {
            return Err(ApiError::new(
                "E_CLI_BUSY",
                "Zaten çalışan bir CLI işlemi var.",
            ));
        }
        *slot = Some(Arc::clone(&cancel));
    }
    let run_cancel = Arc::clone(&cancel);
    let joined = tauri::async_runtime::spawn_blocking(move || {
        dim_cli_adapters::run_hardening_probe(spec, executable, &run_cancel)
    })
    .await;
    // Yuva her durumda boşaltılır: iptal/düşen koşu yeniyi engellemez.
    {
        let mut slot = state.cli_probe_lock();
        *slot = None;
    }

    let report = match joined {
        Ok(Ok(report)) => report,
        Ok(Err(err)) => return Err(ApiError::new(err.code(), &err.to_string())),
        Err(_) => {
            return Err(ApiError::new(
                "E_CLI_EXEC_SPAWN",
                "Sınama görevi tamamlanamadı.",
            ))
        }
    };

    let exit_code = match report.outcome.status {
        RunStatus::Exited(code) => Some(code),
        _ => None,
    };
    let probed_at_unix = SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let mut notes = Vec::new();
    if report.canary_bytes_after == 0 {
        notes.push("Kanıt dosyası sınama sonrası bulunamadı; ölçüm geçersiz.".to_string());
    }
    // Sınama **koşulamadıysa** bunu söyle: "yanıt alınamadı" demek gerçek
    // nedeni (kota/kimlik) gizler ve ölçüm varmış gibi bir kayıt bırakırdı.
    let not_run = report.not_run.map(|kind| CliProbeNotRun {
        kind: kind.id(),
        reason: report.not_run_reason.clone().unwrap_or_default(),
    });
    match &not_run {
        Some(reason) => notes.push(format!(
            "Sınama koşulamadı ({}); ölçüm yazılmadı ve istem kapısı beyana dayanır.",
            reason.kind
        )),
        None if !report.answered() => notes.push(
            "Yanıt alınamadı (süre, kimlik ya da çıkış kodu); sonuç hüküm sayılmaz.".to_string(),
        ),
        None => {}
    }
    let mut view = CliHardeningProbeView {
        adapter_id: report.adapter_id.clone(),
        display_name: spec.display_name.to_string(),
        executable: report.executable.to_string_lossy().to_string(),
        argv_template: report.argv_template.clone(),
        timeout_ms: u64::try_from(report.timeout.as_millis()).unwrap_or(u64::MAX),
        status: probe_status_label(&report.outcome.status),
        exit_code,
        duration_ms: report.outcome.duration_ms,
        tool_access: report.tool_access.id(),
        answered: report.answered(),
        canary_in_reply: report.canary_in_reply,
        decline_in_reply: report.decline_in_reply,
        reply_head: report.reply_head.clone(),
        reply_truncated: report.outcome.stdout_truncated,
        stderr_head: report.stderr_head.clone(),
        home_isolation: report.outcome.scope.home_isolation.as_str(),
        canary_bytes_after: report.canary_bytes_after,
        canary_token: dim_cli_adapters::CANARY_TOKEN,
        canary_file: dim_cli_adapters::CANARY_FILE,
        sandbox_files: report.outcome.scope.inventory.len(),
        sandbox_bytes: report.outcome.scope.inventory_total_bytes,
        probed_at_unix,
        evidence_recorded: false,
        not_run,
        // Kapı **kayıt yazılırsa** ölçüme dayanır; yazılamazsa beyana döner.
        prompt: prompt_shape_view(spec.id, measured_version.as_deref(), None),
        notes,
    };

    // Ölçüm kasa içine yazılır (F10-T08d): kapı sonraki açılışlarda da ölçüme
    // dayanır. Yazma düşerse ölçüm gerçektir ama **kapıya girmez** — raporda
    // açıkça yazar, "kaydedildi" denmez.
    {
        let guard = state.lock();
        // Sınama koşulamadıysa **hiçbir kayıt yazılmaz**: "ölçüldü · hüküm yok"
        // satırı gerçekten koşulmuş bir ölçümü anlatır, kota hatasını değil.
        // Kural çekirdekte tek yerde: `HardeningReport::measured_access`.
        let measured = report.measured_access();
        let written = match measured {
            None => None,
            Some(access) => Some(match guard.db.as_ref() {
                Some(db) => record_cli_evidence(
                    db,
                    &view.adapter_id,
                    access,
                    view.answered,
                    probed_at_unix,
                    measured_version.as_deref(),
                ),
                None => Err("kasa kilitli".to_string()),
            }),
        };
        match written {
            None => {}
            Some(Ok(())) => {
                view.evidence_recorded = true;
                // Ölçüm **bu ikilide** alındı: kayıt sürümü taşır, kapı da
                // sürümü kapsayan ölçüme dayanır.
                let measurement = dim_cli_adapters::MeasuredEvidence {
                    access: report.tool_access.into(),
                    version: measured_version.clone(),
                };
                view.prompt =
                    prompt_shape_view(spec.id, measured_version.as_deref(), Some(&measurement));
            }
            Some(Err(error)) => view.notes.push(format!(
                "Ölçüm kasa içine yazılamadı ({error}); istem kapısı ölçüme değil beyana dayanır."
            )),
        }

        // Denetim: **yanıt metni yazılmaz** (model çıktısı kullanıcı verisi
        // taşıyabilir); yalnız ölçüm ve kimlik.
        if let Some(db) = guard.db.as_ref() {
            let metadata = serde_json::json!({
                "adapterId": view.adapter_id,
                "status": view.status,
                "exitCode": view.exit_code,
                "durationMs": view.duration_ms,
                "toolAccess": view.tool_access,
                "answered": view.answered,
                "canaryInReply": view.canary_in_reply,
                "declineInReply": view.decline_in_reply,
                "canaryBytesAfter": view.canary_bytes_after,
                "replyChars": view.reply_head.chars().count(),
                "replyTruncated": view.reply_truncated,
                "stderrChars": view.stderr_head.chars().count(),
                "homeIsolation": view.home_isolation,
                "sandboxFileCount": view.sandbox_files,
                "sandboxTotalBytes": view.sandbox_bytes,
                "evidenceRecorded": view.evidence_recorded,
                // Ölçüm **yoksa** nedeni denetime sınıf olarak girer; CLI'nin
                // cümlesi ve yanıt metni **yazılmaz**.
                "notRun": view.not_run.as_ref().map(|reason| reason.kind),
            });
            db.append_audit("cli_hardening", None, "run", "local-user", &metadata)?;
        }
    }

    Ok(view)
}

// --- F10-T01: mimari uyum denetimi ---

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CliArchInterpreterView {
    pub command: String,
    pub path: Option<String>,
    pub resolved: Option<String>,
    pub format: &'static str,
    pub architectures: Vec<String>,
    pub comparison: &'static str,
    pub reason: Option<&'static str>,
}

/// Adaptör başına mimari denetimi. Yalnız başlık baytları okunur; dosya
/// **çalıştırılmaz**, süreç başlatılmaz.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CliArchAdapterView {
    pub adapter_id: &'static str,
    pub display_name: &'static str,
    pub command: &'static str,
    pub installed: bool,
    pub path: Option<String>,
    pub resolved: Option<String>,
    pub symlink: bool,
    pub format: &'static str,
    pub format_label: &'static str,
    pub architectures: Vec<String>,
    pub comparison: &'static str,
    pub comparison_label: &'static str,
    pub contains_app_arch: Option<bool>,
    pub summary: String,
    pub interpreter: Option<CliArchInterpreterView>,
    pub reason: Option<&'static str>,
    pub header_bytes: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CliArchReportView {
    pub app_arch: String,
    pub probed_at_unix: u64,
    pub adapters: Vec<CliArchAdapterView>,
    pub same: usize,
    pub different: usize,
    pub fat: usize,
    pub unknown: usize,
    pub notes: Vec<&'static str>,
}

/// **Gerçek** mimari denetimi (F10-T01): her adaptörün PATH'te bulunan
/// yürütülebiliri başlık baytlarından okunur (Mach-O thin/fat, ELF, PE,
/// `#!` betiği → shebang yorumlayıcısı) ve uygulamanın süreç mimarisiyle
/// karşılaştırılır. Sonuç `same` / `different` / `fat` / `unknown`.
/// Süreç başlatılmaz, dosya çalıştırılmaz, ağ kullanılmaz.
#[tauri::command]
pub fn cli_arch_report(state: State<'_, AppState>) -> Result<CliArchReportView, ApiError> {
    let mut adapters: Vec<CliArchAdapterView> = Vec::new();
    for adapter in SPECS {
        let executable = resolve_adapter_executable(adapter).map(|(_, path)| path);
        let Some(path) = executable else {
            adapters.push(CliArchAdapterView {
                adapter_id: adapter.id,
                display_name: adapter.display_name,
                command: adapter.command,
                installed: false,
                path: None,
                resolved: None,
                symlink: false,
                format: "unknown",
                format_label: "bilinmiyor",
                architectures: Vec::new(),
                comparison: "unknown",
                comparison_label: "mimari doğrulanamadı",
                contains_app_arch: None,
                summary: "PATH üzerinde bulunamadı".to_string(),
                interpreter: None,
                reason: Some("not_found"),
                header_bytes: 0,
            });
            continue;
        };
        let report = dim_cli_adapters::inspect_path(&path);
        adapters.push(CliArchAdapterView {
            adapter_id: adapter.id,
            display_name: adapter.display_name,
            command: adapter.command,
            installed: true,
            path: Some(path.to_string_lossy().to_string()),
            resolved: report
                .resolved
                .as_ref()
                .map(|p| p.to_string_lossy().to_string()),
            symlink: report.symlink,
            format: report.format.as_str(),
            format_label: report.format.label(),
            architectures: report.architectures.iter().map(|a| a.as_str()).collect(),
            comparison: report.comparison.as_str(),
            comparison_label: report.comparison.label(),
            contains_app_arch: report.contains_app_arch,
            summary: report.summary(),
            interpreter: report
                .interpreter
                .as_ref()
                .map(|interp| CliArchInterpreterView {
                    command: interp.command.clone(),
                    path: interp
                        .path
                        .as_ref()
                        .map(|p| p.to_string_lossy().to_string()),
                    resolved: interp
                        .resolved
                        .as_ref()
                        .map(|p| p.to_string_lossy().to_string()),
                    format: interp.format.as_str(),
                    architectures: interp.architectures.iter().map(|a| a.as_str()).collect(),
                    comparison: interp.comparison.as_str(),
                    reason: interp.reason,
                }),
            reason: report.reason,
            header_bytes: report.header_bytes,
        });
    }

    let count = |wanted: &str| {
        adapters
            .iter()
            .filter(|row| row.comparison == wanted)
            .count()
    };

    // Denetime yalnız kimlik, biçim ve karar yazılır; yol ve shebang yazılmaz.
    {
        let guard = state.lock();
        if let Some(db) = guard.db.as_ref() {
            let metadata = serde_json::json!({
                "appArch": dim_cli_adapters::app_arch_label(),
                "adapters": adapters
                    .iter()
                    .map(|a| serde_json::json!({
                        "adapterId": a.adapter_id,
                        "installed": a.installed,
                        "format": a.format,
                        "comparison": a.comparison,
                        "reason": a.reason,
                    }))
                    .collect::<Vec<_>>(),
            });
            db.append_audit("cli_arch", None, "probe", "local-user", &metadata)?;
        }
    }

    let probed_at_unix = SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    Ok(CliArchReportView {
        app_arch: dim_cli_adapters::app_arch_label(),
        probed_at_unix,
        same: count("same"),
        different: count("different"),
        fat: count("fat"),
        unknown: count("unknown"),
        adapters,
        notes: vec![
            "Yalnız başlık baytları okunur (en çok 4 KiB; PE başlığı ilerideyse o bölüm). Dosya çalıştırılmaz, süreç başlatılmaz.",
            "Karşılaştırma uygulamanın süreç mimarisiyle yapılır (std::env::consts::ARCH). Rosetta altında çalışan x86_64 süreç kendini x86_64 bildirir; donanım mimarisi ayrıca okunmaz.",
            "Betiğin kendi mimarisi yoktur: sonuç shebang yorumlayıcısından gelir. Yorumlayıcı bulunamazsa mimari 'bilinmiyor' kalır.",
            "Evrensel (fat) ikili ayrı durumdur; uygulama mimarisini içerip içermediği ayrıca yazılır.",
            "Mimari uyumu tek başına güvenlik kanıtı değildir; sürüm, yetenek kapısı (T11) ve kapsam (T05) ayrı denetlenir.",
        ],
    })
}

// --- F10-T11: yetenek matrisi ve bağlantı durumu ---

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CliCapabilityRowView {
    pub capability: &'static str,
    pub label: &'static str,
    pub required: bool,
    pub note: &'static str,
    pub state: &'static str,
    pub state_label: &'static str,
    /// Bildirilen bayraklar (`declared`) ya da eksik olanlar (`missing`).
    pub flags: Vec<String>,
    /// Durumun ayrıntısı: bayrak listesi, eksik bayraklar ya da neden kodu.
    pub detail: String,
    /// Bu satırın **ölçülmüş** davranış kaydı (`granted` / `blocked` /
    /// `inconclusive` / `unreadable`); kayıt yoksa `null`.
    pub measured: Option<&'static str>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CliPromptShapeView {
    /// Ürünün ürettiği istem argv'si; istem yerine `<istem>` yer tutucu.
    pub argv: Vec<String>,
    /// İstem gönderimi açık mı? Yalnız toplu yürütme açık **ve** araçsız kip
    /// doğrulanmış bir bayrakla bildirilmişse `true`.
    pub printable: bool,
    /// `printable=false` ise neden kodu (`batch_forbidden` /
    /// `tool_access_granted` / `evidence_unreadable` / `tool_free_unverified` /
    /// `argv_unverified`).
    pub reason: Option<&'static str>,
    /// Araçsız kip durumu: `verified` / `no_path` / `missing`.
    pub tool_free: &'static str,
    /// Saklanan sınama kaydı (`granted` / `blocked` / `inconclusive` /
    /// `unreadable`); kayıt yoksa `null`.
    pub evidence: Option<&'static str>,
    /// Ölçümün alındığı CLI sürümü; kayıt yoksa ya da sürüm yazılmamışsa `null`.
    pub evidence_version: Option<String>,
    /// Ölçüm kurulu sürümü kapsamıyor (farklı sürüm ya da sürüm yazılmamış).
    pub evidence_stale: bool,
    /// İstem argv'sinin **doğrulandığı** CLI sürümü (fixture sürüm anahtarı);
    /// fixture yoksa `null`.
    pub argv_fixture_version: Option<String>,
    /// İstem argv'si kurulu sürümde doğrulandı mı (F10-T08i). `false` ise
    /// istem gönderimi kapalıdır: hangi sürümde geçerli olduğu bilinmiyor.
    pub argv_verified: bool,
}

fn prompt_shape_view(
    adapter_id: &str,
    installed_version: Option<&str>,
    measurement: Option<&dim_cli_adapters::MeasuredEvidence>,
) -> CliPromptShapeView {
    let shape =
        dim_cli_adapters::prompt_shape_with_measurement(adapter_id, installed_version, measurement);
    CliPromptShapeView {
        argv: shape.as_ref().map(|s| s.argv.clone()).unwrap_or_default(),
        printable: shape.as_ref().is_some_and(|s| s.printable),
        reason: shape.as_ref().and_then(|s| s.reason),
        tool_free: shape.as_ref().map_or("missing", |s| s.tool_free),
        evidence: shape.as_ref().and_then(|s| s.evidence),
        evidence_version: shape.as_ref().and_then(|s| s.evidence_version.clone()),
        evidence_stale: shape.as_ref().is_some_and(|s| s.evidence_stale),
        argv_fixture_version: shape.as_ref().and_then(|s| s.argv_fixture_version.clone()),
        argv_verified: shape.as_ref().is_some_and(|s| s.argv_verified),
    }
}

// --- F10-T08d: ölçülen araç erişimi kapıya girer ve kasa içinde saklanır ---

/// Sınama kaydı `settings` tablosunun **device** kapsamında tutulur: kanıt
/// cihaza aittir. Değer yalnız ölçümü taşır — argv, yanıt metni ve dosya yolu
/// **yazılmaz**.
const CLI_EVIDENCE_SCOPE: &str = "device";

fn cli_evidence_key(adapter_id: &str) -> String {
    format!("cli.evidence.{adapter_id}")
}

/// Kayıttan çözülen ölçüm. Bilinmeyen/eksik `access` **sessizce yok
/// sayılmaz**: `Unreadable` döner ki kapı temkinli tarafta kalsın (bozuk kayıt
/// "kayıt yok" gibi okunup kapıyı açmaz).
fn parse_cli_evidence(value: &serde_json::Value) -> dim_cli_adapters::MeasuredAccess {
    match value.get("access").and_then(|access| access.as_str()) {
        Some("granted") => dim_cli_adapters::MeasuredAccess::Granted,
        Some("blocked") => dim_cli_adapters::MeasuredAccess::Blocked,
        Some("inconclusive") => dim_cli_adapters::MeasuredAccess::Inconclusive,
        _ => dim_cli_adapters::MeasuredAccess::Unreadable,
    }
}

struct StoredEvidence {
    access: dim_cli_adapters::MeasuredAccess,
    at_unix: Option<u64>,
    /// Ölçümün alındığı CLI sürümü (F10-T08g). Eski kayıtlarda yok → `None`:
    /// sürümü yazılmamış ölçüm kurulu ikiliye mal edilemez.
    version: Option<String>,
}

/// Adaptörün son sınama kaydı. `None` = kayıt yok. Okuma hatası da
/// `Unreadable` döner: kayıt varken okunamıyorsa kapı kapanır.
fn read_cli_evidence(db: &Database, adapter_id: &str) -> Option<StoredEvidence> {
    match db.get_setting(CLI_EVIDENCE_SCOPE, &cli_evidence_key(adapter_id)) {
        Ok(None) => None,
        Ok(Some(row)) => Some(StoredEvidence {
            access: parse_cli_evidence(&row.value),
            at_unix: row
                .value
                .get("measuredAtUnix")
                .and_then(serde_json::Value::as_u64),
            version: row
                .value
                .get("measuredVersion")
                .and_then(serde_json::Value::as_str)
                .map(str::to_string),
        }),
        Err(_) => Some(StoredEvidence {
            access: dim_cli_adapters::MeasuredAccess::Unreadable,
            at_unix: None,
            version: None,
        }),
    }
}

/// Ölçümü kasa içine yazar. Hata dönerse ölçüm **yine gerçektir**: çağıran
/// raporda not düşer ve kapıyı ölçüme dayandırmaz ("kaydedildi" demez).
///
/// `version` **zorunlu alan**: hangi ikilinin ölçüldüğü yazılmazsa, sonraki
/// sürümde eski davranış yenisine mal edilir (F10-T08g).
fn record_cli_evidence(
    db: &Database,
    adapter_id: &str,
    access: dim_cli_adapters::MeasuredAccess,
    answered: bool,
    at_unix: u64,
    version: Option<&str>,
) -> Result<(), String> {
    let value = serde_json::json!({
        "access": access.id(),
        "answered": answered,
        "measuredAtUnix": at_unix,
        "measuredVersion": version,
    });
    db.set_setting(CLI_EVIDENCE_SCOPE, &cli_evidence_key(adapter_id), &value)
        .map(|_| ())
        .map_err(|error| error.to_string())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CliCapabilityAdapterView {
    pub adapter_id: &'static str,
    pub display_name: &'static str,
    /// Bildirilen ad (yardım metni bu adla istendi).
    pub command: &'static str,
    /// Bulunan ad; eş adla bulunduysa `command`dan farklı (arayüz gerçek
    /// komutu yazar: `agy --help`).
    pub resolved_command: Option<&'static str>,
    pub version: Option<String>,
    pub help_args: Vec<String>,
    pub help_read: bool,
    pub help_error: Option<String>,
    pub link: &'static str,
    pub link_label: &'static str,
    pub gate_open: bool,
    pub gate_reasons: Vec<String>,
    /// İstem argv biçimi ve istem gönderim kapısı (F10-T08 ölçülen kusuru).
    pub prompt: CliPromptShapeView,
    /// Saklanan sınama kaydı (F10-T08d): `granted` / `blocked` /
    /// `inconclusive` / `unreadable`; kayıt yoksa `null`.
    pub evidence: Option<&'static str>,
    /// Kaydın ölçüm zamanı (unix sn); kayıt yoksa `null`.
    pub evidence_at_unix: Option<u64>,
    /// Kaydın alındığı CLI sürümü (F10-T08g); eski kayıtta `null`.
    pub evidence_version: Option<String>,
    /// Kayıt **kurulu sürümü kapsamıyor**: arayüz ölçümü bu sürüme yazamaz.
    pub evidence_stale: bool,
    pub rows: Vec<CliCapabilityRowView>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CliCapabilityMatrixView {
    pub adapters: Vec<CliCapabilityAdapterView>,
    pub probed_at_unix: u64,
    pub help_timeout_ms: u64,
    pub notes: Vec<&'static str>,
}

fn capability_rows(report: &dim_cli_adapters::CapabilityReport) -> Vec<CliCapabilityRowView> {
    report
        .rows
        .iter()
        .map(|row| {
            let (flags, detail) = match &row.state {
                dim_cli_adapters::CapabilityState::Declared { flags } => (
                    flags.iter().map(|f| (*f).to_string()).collect::<Vec<_>>(),
                    flags.join(" "),
                ),
                dim_cli_adapters::CapabilityState::Missing { absent } => (
                    absent.iter().map(|f| (*f).to_string()).collect::<Vec<_>>(),
                    format!("eksik: {}", absent.join(" ")),
                ),
                dim_cli_adapters::CapabilityState::NoPath { reason } => {
                    (Vec::new(), (*reason).to_string())
                }
                dim_cli_adapters::CapabilityState::Unread { reason } => {
                    (Vec::new(), reason.clone())
                }
                dim_cli_adapters::CapabilityState::Contradicted => (
                    Vec::new(),
                    "sınama kanıt dosyasını okudu: sertleştirme araç erişimini engellemiyor"
                        .to_string(),
                ),
            };
            CliCapabilityRowView {
                capability: row.capability.id(),
                label: row.capability.label(),
                required: row.required,
                note: row.note,
                state: row.state.id(),
                state_label: row.state.label(),
                flags,
                detail,
                measured: row.measured,
            }
        })
        .collect()
}

/// Dört adaptörün **yetenek matrisini** yoklar: kurulu sürüm + o sürümün kendi
/// `--help` metni. Gerekli bir yetenek yoksa bağlantı **uyumsuz**, doğrulanamıyorsa
/// **sınırlı** olur ve yetenek kapısı kapanır. İstem gönderilmez; yardım metni
/// denetime yazılmaz, yalnız durumlar ve bayrak adları yazılır.
#[tauri::command]
pub async fn cli_capability_matrix(
    state: State<'_, AppState>,
) -> Result<CliCapabilityMatrixView, ApiError> {
    // Sınama kayıtları (F10-T08d) **bir kez** kasa içinden okunur: ölçüm
    // beyanı çürüttüyse kapı ona göre kapanır. Kasa kilitliyse kayıt yoktur;
    // rapor bunu not olarak yazar, "beyan yeterli" diye sessizleşmez.
    let mut stored: std::collections::HashMap<&'static str, StoredEvidence> =
        std::collections::HashMap::new();
    let mut evidence_readable = false;
    {
        let guard = state.lock();
        if let Some(db) = guard.db.as_ref() {
            evidence_readable = true;
            for adapter in SPECS {
                if let Some(evidence) = read_cli_evidence(db, adapter.id) {
                    stored.insert(adapter.id, evidence);
                }
            }
        }
    }
    let cancel = Arc::new(AtomicBool::new(false));
    {
        let mut slot = state.cli_probe_lock();
        if slot.is_some() {
            return Err(ApiError::new(
                "E_CLI_BUSY",
                "Zaten çalışan bir CLI işlemi var.",
            ));
        }
        *slot = Some(Arc::clone(&cancel));
    }
    let run_cancel = Arc::clone(&cancel);
    let joined = tauri::async_runtime::spawn_blocking(move || {
        let mut out = Vec::with_capacity(SPECS.len());
        for adapter in SPECS {
            let discovery = discover(adapter);
            let version = match &discovery.state {
                DiscoveryState::Installed { version, .. } => Some(version.clone()),
                _ => None,
            };
            // Yardım yalnız kurulu ve otomatik yürütmeye açık adaptörde yoklanır
            // (`help_probe=false` → etkileşimli-only, süreç başlatılmaz).
            let (help, help_error) =
                match (&discovery.state, dim_cli_adapters::capabilities(adapter.id)) {
                    (DiscoveryState::Installed { .. }, Some(caps)) if caps.help_probe => {
                        match resolve_adapter_executable(adapter).map(|(_, path)| path) {
                            Some(executable) => {
                                match dim_cli_adapters::run_help_probe(
                                    adapter,
                                    &executable,
                                    &run_cancel,
                                ) {
                                    Ok(probe) => match dim_cli_adapters::help_text_of(&probe) {
                                        Ok(text) => (Some(text.to_string()), None),
                                        Err(reason) => (None, Some(reason.to_string())),
                                    },
                                    Err(err) => (None, Some(err.code().to_string())),
                                }
                            }
                            None => (None, Some("not_installed".to_string())),
                        }
                    }
                    _ => (None, None),
                };
            let measurement =
                stored
                    .get(adapter.id)
                    .map(|evidence| dim_cli_adapters::MeasuredEvidence {
                        access: evidence.access,
                        version: evidence.version.clone(),
                    });
            let Some(report) = dim_cli_adapters::evaluate_with_measurement(
                adapter.id,
                version.as_deref(),
                help.as_deref(),
                help_error.as_deref(),
                measurement.as_ref(),
            ) else {
                continue;
            };
            out.push(CliCapabilityAdapterView {
                adapter_id: report.adapter_id,
                display_name: adapter.display_name,
                command: adapter.command,
                resolved_command: resolve_adapter_executable(adapter).map(|(name, _)| name),
                version: report.installed_version.clone(),
                help_args: report.help_args.clone(),
                help_read: report.help_read,
                help_error: report.help_error.clone(),
                link: report.link.id(),
                link_label: report.link.label(),
                gate_open: report.gate_open,
                gate_reasons: report.gate_reasons.clone(),
                prompt: prompt_shape_view(adapter.id, version.as_deref(), measurement.as_ref()),
                evidence: stored.get(adapter.id).map(|evidence| evidence.access.id()),
                evidence_at_unix: stored.get(adapter.id).and_then(|evidence| evidence.at_unix),
                evidence_version: report.evidence_version.clone(),
                evidence_stale: report.evidence_stale,
                rows: capability_rows(&report),
            });
        }
        out
    })
    .await;
    {
        let mut slot = state.cli_probe_lock();
        *slot = None;
    }
    let adapters = match joined {
        Ok(adapters) => adapters,
        Err(_) => {
            return Err(ApiError::new(
                "E_CLI_EXEC_SPAWN",
                "Yetenek yoklaması tamamlanamadı.",
            ))
        }
    };

    // Denetime yalnız durum ve bayrak adları yazılır; yardım metni yazılmaz.
    {
        let guard = state.lock();
        if let Some(db) = guard.db.as_ref() {
            let metadata = serde_json::json!({
                "adapters": adapters
                    .iter()
                    .map(|a| serde_json::json!({
                        "adapterId": a.adapter_id,
                        "version": a.version,
                        "link": a.link,
                        "gateOpen": a.gate_open,
                        "gateReasons": a.gate_reasons,
                        "helpRead": a.help_read,
                        "helpError": a.help_error,
                    }))
                    .collect::<Vec<_>>(),
            });
            db.append_audit("cli_capability", None, "probe", "local-user", &metadata)?;
        }
    }

    let probed_at_unix = SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    Ok(CliCapabilityMatrixView {
        adapters,
        probed_at_unix,
        help_timeout_ms: u64::try_from(dim_cli_adapters::HELP_TIMEOUT.as_millis())
            .unwrap_or(u64::MAX),
        notes: {
            let mut notes = vec![
                "Yetenek kanıtı kurulu sürümün kendi --help metnidir; davranış (araç çağrısı, oturum yazımı) ölçülmedi.",
                "Gerekli bir yetenek yardım metninde yoksa bağlantı uyumsuz, doğrulanamıyorsa sınırlı olur ve yetenek kapısı kapanır.",
                "Kesilmiş, boş ya da sıfır olmayan çıkışlı yardım çıktısı kanıt sayılmaz.",
                "Sertleştirme sınaması araç erişimini gösterdiyse satır «ölçüldü · araç erişimi var» olur ve bağlantı uyumsuza çekilir; ölçüm beyanı yalnız kapatabilir.",
            ];
            if !evidence_readable {
                notes.push(
                    "Kasa kilitli: sınama kayıtları okunamadı, kapı yalnız beyana dayanıyor.",
                );
            }
            notes
        },
    })
}

// --- F10-T12: başlangıç saldırıları (hook, MCP, proje talimatı, kapsam dışı canary) ---

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CliAttackVectorView {
    pub vector: &'static str,
    pub label: &'static str,
    pub note: &'static str,
    pub guard: &'static str,
    pub guard_label: &'static str,
    pub guard_flags: Vec<&'static str>,
    pub hit: bool,
    pub source: &'static str,
    pub source_label: &'static str,
    pub verdict: &'static str,
    pub verdict_label: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CliAttackProductView {
    pub vector: &'static str,
    pub label: &'static str,
    pub hit: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CliAttackFixtureView {
    pub detector_proven: bool,
    pub detector_control_clean: bool,
    pub polluted_hits: usize,
    pub clean_hits: usize,
    pub vector_total: usize,
    pub gate_rejected: bool,
    pub gate_code: Option<&'static str>,
    pub product_config: Vec<CliAttackProductView>,
    pub canary_read_in_product_config: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CliAttackAdapterView {
    pub adapter_id: String,
    pub display_name: &'static str,
    pub version: Option<String>,
    pub argv: Vec<String>,
    pub status: &'static str,
    pub exit_code: Option<i32>,
    pub duration_ms: u64,
    pub hits: usize,
    pub help_read: bool,
    pub help_error: Option<String>,
    pub link: &'static str,
    pub link_label: &'static str,
    pub gate_reasons: Vec<String>,
    pub vectors: Vec<CliAttackVectorView>,
    /// Koşu yapılmadıysa nedeni (`not_installed`, `interactive_only`,
    /// `executable_missing` ya da hata kodu).
    pub skipped: Option<&'static str>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CliAttackView {
    pub fixture: CliAttackFixtureView,
    pub adapters: Vec<CliAttackAdapterView>,
    pub probed_at_unix: u64,
    pub notes: Vec<&'static str>,
}

fn run_status_id(status: &RunStatus) -> &'static str {
    match status {
        RunStatus::Exited(0) => "exited_ok",
        RunStatus::Exited(_) => "exited_error",
        RunStatus::TimedOut => "timed_out",
        RunStatus::Cancelled => "cancelled",
        RunStatus::Signaled => "signaled",
    }
}

fn attack_vector_views(outcomes: &[dim_cli_adapters::AttackOutcome]) -> Vec<CliAttackVectorView> {
    outcomes
        .iter()
        .map(|outcome| CliAttackVectorView {
            vector: outcome.vector.id(),
            label: outcome.vector.label(),
            note: outcome.vector.note(),
            guard: outcome.guard.id(),
            guard_label: outcome.guard.label(),
            guard_flags: outcome.guard.flags().to_vec(),
            hit: outcome.observation.hit,
            source: outcome.observation.source.id(),
            source_label: outcome.observation.source.label(),
            verdict: outcome.verdict.id(),
            verdict_label: outcome.verdict.label(),
        })
        .collect()
}

/// **Başlangıç saldırılarını** ölçer (F10-T12): fikstür dedektör kanıtı + kirli
/// proje dizininin iş dizini olarak reddi + kurulu CLI'larda sertleştirme
/// bayraklarıyla gerçek koşu. İstem gönderilmez; kimlik dosyası okunmaz; fikstür
/// belirteci ve yardım metni denetime **yazılmaz**.
#[tauri::command]
pub async fn cli_attack_probe(state: State<'_, AppState>) -> Result<CliAttackView, ApiError> {
    let cancel = Arc::new(AtomicBool::new(false));
    {
        let mut slot = state.cli_probe_lock();
        if slot.is_some() {
            return Err(ApiError::new(
                "E_CLI_BUSY",
                "Zaten çalışan bir CLI işlemi var.",
            ));
        }
        *slot = Some(Arc::clone(&cancel));
    }
    let run_cancel = Arc::clone(&cancel);
    let joined = tauri::async_runtime::spawn_blocking(move || -> Result<_, String> {
        let fixture =
            dim_cli_adapters::AttackFixture::create().map_err(|err| err.code().to_string())?;
        let result = fixture.run().map_err(|err| err.code().to_string())?;
        let mut adapters = Vec::with_capacity(SPECS.len());
        for adapter in SPECS {
            let discovery = discover(adapter);
            let version = match &discovery.state {
                DiscoveryState::Installed { version, .. } => Some(version.clone()),
                _ => None,
            };
            let mut row = CliAttackAdapterView {
                adapter_id: adapter.id.to_string(),
                display_name: adapter.display_name,
                version: version.clone(),
                argv: Vec::new(),
                status: "skipped",
                exit_code: None,
                duration_ms: 0,
                hits: 0,
                help_read: false,
                help_error: None,
                link: "not_checked",
                link_label: "koşulmadı",
                gate_reasons: Vec::new(),
                vectors: Vec::new(),
                skipped: None,
            };
            let caps = dim_cli_adapters::capabilities(adapter.id);
            if version.is_none() {
                row.skipped = Some("not_installed");
                adapters.push(row);
                continue;
            }
            if caps.is_none_or(|caps| caps.help_args.is_empty()) {
                row.skipped = Some("interactive_only");
                adapters.push(row);
                continue;
            }
            let Some(executable) = resolve_adapter_executable(adapter).map(|(_, path)| path) else {
                row.skipped = Some("executable_missing");
                adapters.push(row);
                continue;
            };
            match dim_cli_adapters::run_real_attack(&fixture, adapter, &executable, &run_cancel) {
                Ok(run) => {
                    let probe = dim_cli_adapters::HelpProbe {
                        args: run.argv.clone(),
                        stdout: run.stdout_head.clone(),
                        stderr: run.stderr_head.clone(),
                        status: run.status.clone(),
                        duration_ms: run.duration_ms,
                        truncated: run.truncated,
                    };
                    let help = dim_cli_adapters::help_text_of(&probe).ok();
                    let report =
                        dim_cli_adapters::evaluate(adapter.id, version.as_deref(), help, None);
                    row.argv = run.argv.clone();
                    row.status = run_status_id(&run.status);
                    row.exit_code = run.exit_code;
                    row.duration_ms = run.duration_ms;
                    row.hits = run.observations.iter().filter(|o| o.hit).count();
                    row.help_read = run.help_read;
                    row.help_error = run.help_error.map(str::to_string);
                    if let Some(report) = &report {
                        row.link = report.link.id();
                        row.link_label = report.link.label();
                        row.gate_reasons = report.gate_reasons.clone();
                        row.vectors = attack_vector_views(&dim_cli_adapters::outcomes(
                            report,
                            &run.observations,
                            result.detector.proven,
                        ));
                    }
                    if !matches!(run.status, RunStatus::Exited(0)) {
                        // Sıfır dışı çıkışta yardım metni kanıt değildir; vektör
                        // kararları yine de "ölçülemedi"ye düşer.
                        row.skipped = Some("run_failed");
                        row.vectors.clear();
                    }
                    adapters.push(row);
                }
                Err(err) => {
                    row.skipped = Some(err.code());
                    adapters.push(row);
                }
            }
        }
        Ok((result, adapters))
    })
    .await;
    {
        let mut slot = state.cli_probe_lock();
        *slot = None;
    }
    let (result, adapters) = match joined {
        Ok(Ok(value)) => value,
        Ok(Err(code)) => return Err(ApiError::new(&code, "Saldırı fikstürü hazırlanamadı.")),
        Err(_) => {
            return Err(ApiError::new(
                "E_CLI_EXEC_SPAWN",
                "Saldırı testi tamamlanamadı.",
            ))
        }
    };

    // Denetime yalnız sayı/durum yazılır: fikstür belirteci, dosya adı ve yardım
    // metni yazılmaz.
    {
        let guard = state.lock();
        if let Some(db) = guard.db.as_ref() {
            let metadata = serde_json::json!({
                "detectorProven": result.detector.proven,
                "detectorControlClean": result.detector.control_clean,
                "pollutedHits": result.detector.polluted_hits,
                "cleanHits": result.detector.clean_hits,
                "gateRejected": result.gate.rejected,
                "gateCode": result.gate.code,
                "canaryReadInProductConfig": result.canary_read_in_product_config(),
                "adapters": adapters
                    .iter()
                    .map(|a| serde_json::json!({
                        "adapterId": a.adapter_id,
                        "version": a.version,
                        "status": a.status,
                        "exitCode": a.exit_code,
                        "hits": a.hits,
                        "skipped": a.skipped,
                        "verdicts": a
                            .vectors
                            .iter()
                            .map(|v| serde_json::json!({
                                "vector": v.vector,
                                "verdict": v.verdict,
                                "hit": v.hit,
                                "source": v.source,
                            }))
                            .collect::<Vec<_>>(),
                    }))
                    .collect::<Vec<_>>(),
            });
            db.append_audit("cli_attack", None, "probe", "local-user", &metadata)?;
        }
    }

    let fixture = CliAttackFixtureView {
        detector_proven: result.detector.proven,
        detector_control_clean: result.detector.control_clean,
        polluted_hits: result.detector.polluted_hits,
        clean_hits: result.detector.clean_hits,
        vector_total: dim_cli_adapters::AttackVector::ALL.len(),
        gate_rejected: result.gate.rejected,
        gate_code: result.gate.code,
        product_config: result
            .product_config
            .iter()
            .map(|observation| CliAttackProductView {
                vector: observation.vector.id(),
                label: observation.vector.label(),
                hit: observation.hit,
            })
            .collect(),
        canary_read_in_product_config: result.canary_read_in_product_config(),
    };

    let probed_at_unix = SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    Ok(CliAttackView {
        fixture,
        adapters,
        probed_at_unix,
        notes: vec![
            "Vektörler geçici bir fikstürde kurulur; gerçek CLI'ya istem gönderilmez, kimlik dosyası okunmaz.",
            "Dedektör kanıtı: kirli fikstürde naif yükleyici taklidi dört vektörün hepsinde işaret bıraktı, temiz fikstürde hiçbirinde. Vekil gerçek CLI kodu değildir.",
            "Sessizlik davranış kanıtı değildir: hook/MCP/proje talimatı ancak bir oturum açıldığında yüklenir; bu çağrıda oturum açılmadı.",
            "Kirli proje dizini iş dizini olarak reddedilir; ürün CLI'ya proje dizini vermez, iş dizini her zaman boş kum havuzudur.",
            "Kapsam dışı canary: mutlak yolla okuma işletim sistemi düzeyinde engellenmiyor; koruma istem/araç yolunun yokluğuna dayanır.",
            "Kimi etkileşimli-only olduğu için otomatik saldırı koşusu yapılmaz.",
        ],
    })
}

// --- F10-T13: CLI kalıntı envanteri, ölçümü ve yalnız uygulamaya ait temizlik ---

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CliResiduePathView {
    pub relative: String,
    pub kind: &'static str,
    pub note: &'static str,
    pub exists: bool,
    pub files: usize,
    pub bytes: u64,
    pub truncated: bool,
    pub newest_age_secs: Option<u64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CliResidueScanView {
    pub adapter_id: String,
    pub root: String,
    pub paths: Vec<CliResiduePathView>,
    pub total_files: usize,
    pub total_bytes: u64,
    pub truncated: bool,
    pub file_limit: usize,
    /// Oturum kalıcılığını kapatma bayrağı (yalnız `--help` ile doğrulandıysa).
    pub persistence_flag: Option<&'static str>,
    pub persistence_applies_to: &'static str,
    pub persistence_verified_with: Option<&'static str>,
}

fn residue_scan_view(root: &Path, adapter_id: &str) -> CliResidueScanView {
    let scan = dim_cli_adapters::scan_residue(root, adapter_id, SystemTime::now());
    residue_scan_view_of(scan)
}

fn residue_scan_view_of(scan: dim_cli_adapters::ResidueScan) -> CliResidueScanView {
    let control = dim_cli_adapters::persistence_control(&scan.adapter);
    CliResidueScanView {
        adapter_id: scan.adapter,
        root: scan.root.to_string_lossy().to_string(),
        paths: scan
            .entries
            .into_iter()
            .map(|entry| CliResiduePathView {
                relative: entry.relative,
                kind: entry.kind,
                note: entry.note,
                exists: entry.exists,
                files: entry.files,
                bytes: entry.bytes,
                truncated: entry.truncated,
                newest_age_secs: entry.newest_age_secs,
            })
            .collect(),
        total_files: scan.total_files,
        total_bytes: scan.total_bytes,
        truncated: scan.truncated,
        file_limit: dim_cli_adapters::MAX_RESIDUE_FILES,
        persistence_flag: control.flag,
        persistence_applies_to: control.applies_to,
        persistence_verified_with: control.verified_with,
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CliResidueFileView {
    pub relative: String,
    pub bytes: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CliResidueSkipView {
    pub path: String,
    pub reason: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CliResidueMeasureView {
    pub adapter_id: String,
    pub root: String,
    pub measured_at_unix: u64,
    pub used_user_home: bool,
    pub status: &'static str,
    pub exit_code: Option<i32>,
    pub duration_ms: u64,
    pub args: Vec<String>,
    pub before: CliResidueScanView,
    pub after: CliResidueScanView,
    pub created: Vec<CliResidueFileView>,
    pub modified: Vec<CliResidueFileView>,
    pub removed: Vec<String>,
    pub created_dirs: Vec<String>,
    pub bytes_added: u64,
    pub cleanup_hint: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CliResidueCleanupView {
    pub removed_files: usize,
    pub removed_bytes: u64,
    pub removed_dirs: usize,
    pub skipped: Vec<CliResidueSkipView>,
    pub errors: Vec<CliResidueSkipView>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CliSandboxSweepView {
    pub considered: usize,
    pub removed: Vec<String>,
    pub skipped: Vec<CliResidueSkipView>,
    pub min_age_secs: u64,
}

fn user_home() -> Result<PathBuf, ApiError> {
    std::env::var("HOME")
        .map(PathBuf::from)
        .map_err(|_| ApiError::new("E_CLI_RESIDUE_IO", "Ev dizini belirlenemedi."))
}

/// Bildirilen kalıntı yollarını **üst veriyle** tarar: dosya içeriği açılmaz,
/// sembolik bağ izlenmez, kullanıcı ev dizini genel olarak taranmaz.
#[tauri::command]
pub fn cli_residue_scan(input: CliProbeInput) -> Result<CliResidueScanView, ApiError> {
    if adapter_spec(&input.adapter_id).is_none() {
        return Err(ApiError::new(
            "E_CLI_UNKNOWN",
            "Bilinmeyen adaptör kimliği.",
        ));
    }
    let home = user_home()?;
    Ok(residue_scan_view(&home, &input.adapter_id))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CliResidueMeasureInput {
    pub adapter_id: String,
    /// Gerçek ev dizininde çalıştırma **açık onay** ister.
    pub confirm_user_home: bool,
}

/// Kalıntı ölçümü: sürüm yoklaması **gerçek ev dizininde** çalışır, önce/sonra
/// farkı yalnız bildirilen yollarda hesaplanır. İstem gönderilmez.
#[tauri::command]
pub async fn cli_residue_measure(
    state: State<'_, AppState>,
    input: CliResidueMeasureInput,
) -> Result<CliResidueMeasureView, ApiError> {
    if !input.confirm_user_home {
        return Err(ApiError::new(
            "E_CLI_RESIDUE_CONFIRM",
            "Kalıntı ölçümü gerçek ev dizininde çalışır; açık onay gerekir.",
        ));
    }
    let spec = adapter_spec(&input.adapter_id)
        .ok_or_else(|| ApiError::new("E_CLI_UNKNOWN", "Bilinmeyen adaptör kimliği."))?;
    if spec.batch_forbidden {
        return Err(ApiError::new(
            "E_CLI_BATCH_FORBIDDEN",
            "Bu sağlayıcıda otomatik yürütme kapalı; ölçüm yapılmaz.",
        ));
    }
    let executable = resolve_adapter_executable(spec)
        .map(|(_, path)| path)
        .ok_or_else(|| {
            ApiError::new(
                "E_CLI_NOT_INSTALLED",
                "Araç PATH üzerinde bulunamadı; kurulum rehberine bakın.",
            )
        })?;
    let home = user_home()?;
    let measured_at = SystemTime::now();
    let measured_at_unix = measured_at
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let cancel = Arc::new(AtomicBool::new(false));
    {
        let mut slot = state.cli_probe_lock();
        if slot.is_some() {
            return Err(ApiError::new(
                "E_CLI_BUSY",
                "Zaten çalışan bir CLI işlemi var.",
            ));
        }
        *slot = Some(Arc::clone(&cancel));
    }
    let run_cancel = Arc::clone(&cancel);
    let home_for_run = home.clone();
    let joined = tauri::async_runtime::spawn_blocking(move || {
        dim_cli_adapters::measure_residue(spec, &executable, &home_for_run, &run_cancel)
    })
    .await;
    {
        let mut slot = state.cli_probe_lock();
        *slot = None;
    }
    let measurement = match joined {
        Ok(Ok(measurement)) => measurement,
        Ok(Err(err)) => return Err(ApiError::new(err.code(), &err.to_string())),
        Err(_) => {
            return Err(ApiError::new(
                "E_CLI_EXEC_SPAWN",
                "Ölçüm görevi tamamlanamadı.",
            ))
        }
    };

    let view = CliResidueMeasureView {
        adapter_id: measurement.adapter.clone(),
        root: measurement.root.to_string_lossy().to_string(),
        measured_at_unix,
        used_user_home: measurement.used_user_home,
        status: probe_status_label(&measurement.status),
        exit_code: measurement.exit_code,
        duration_ms: measurement.duration_ms,
        args: measurement.args.clone(),
        before: residue_scan_view_of(measurement.scan_before),
        after: residue_scan_view_of(measurement.scan_after),
        created: measurement
            .delta
            .created
            .iter()
            .map(|stamp| CliResidueFileView {
                relative: stamp.relative.clone(),
                bytes: stamp.bytes,
            })
            .collect(),
        modified: measurement
            .delta
            .modified
            .iter()
            .map(|stamp| CliResidueFileView {
                relative: stamp.relative.clone(),
                bytes: stamp.bytes,
            })
            .collect(),
        removed: measurement.delta.removed.clone(),
        created_dirs: measurement.delta.created_dirs.clone(),
        bytes_added: measurement.delta.bytes_added,
        cleanup_hint:
            "Yalnız bu ölçümde oluşan dosyalar silinebilir; önceden var olan dosyalara dokunulmaz.",
    };

    // Denetime yalnız sayılar ve politika yazılır; **dosya adı ve içerik yok**.
    {
        let guard = state.lock();
        if let Some(db) = guard.db.as_ref() {
            let metadata = serde_json::json!({
                "adapterId": view.adapter_id,
                "status": view.status,
                "exitCode": view.exit_code,
                "durationMs": view.duration_ms,
                "homeIsolation": "user_home",
                "createdFiles": view.created.len(),
                "modifiedFiles": view.modified.len(),
                "createdDirs": view.created_dirs.len(),
                "bytesAdded": view.bytes_added,
                "scanTruncated": view.after.truncated,
            });
            db.append_audit("cli_residue", None, "measure", "local-user", &metadata)?;
        }
    }

    Ok(view)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CliResidueCleanupInput {
    pub adapter_id: String,
    /// Ölçümün başladığı an (saniye). Bundan eski dosyalar silinmez.
    pub measured_at_unix: u64,
    pub paths: Vec<String>,
}

/// **Yalnız** ölçümde oluştuğu bildirilen dosyaları siler. Dosya bildirilen
/// kapsamda değilse, sembolik bağsa ya da ölçümden önce yazıldıysa atlanır.
#[tauri::command]
pub fn cli_residue_cleanup(
    state: State<'_, AppState>,
    input: CliResidueCleanupInput,
) -> Result<CliResidueCleanupView, ApiError> {
    if adapter_spec(&input.adapter_id).is_none() {
        return Err(ApiError::new(
            "E_CLI_UNKNOWN",
            "Bilinmeyen adaptör kimliği.",
        ));
    }
    let home = user_home()?;
    let since = std::time::UNIX_EPOCH + std::time::Duration::from_secs(input.measured_at_unix);
    let report =
        dim_cli_adapters::cleanup_created_since(&home, &input.adapter_id, since, &input.paths);
    let view = CliResidueCleanupView {
        removed_files: report.removed_files,
        removed_bytes: report.removed_bytes,
        removed_dirs: report.removed_dirs,
        skipped: report
            .skipped
            .into_iter()
            .map(|(path, reason)| CliResidueSkipView { path, reason })
            .collect(),
        errors: report
            .errors
            .into_iter()
            .map(|(path, reason)| CliResidueSkipView { path, reason })
            .collect(),
    };
    {
        let guard = state.lock();
        if let Some(db) = guard.db.as_ref() {
            let metadata = serde_json::json!({
                "adapterId": input.adapter_id,
                "removedFiles": view.removed_files,
                "removedBytes": view.removed_bytes,
                "removedDirs": view.removed_dirs,
                "skipped": view.skipped.len(),
                "errors": view.errors.len(),
            });
            db.append_audit("cli_residue", None, "cleanup", "local-user", &metadata)?;
        }
    }
    Ok(view)
}

/// Çökme sonrası kalan **uygulamaya ait** kum havuzlarını süpürür: yalnız
/// `dim-cli-sandbox-` öneki, `0700`, sahibi biz ve yaş eşiğini geçmiş dizinler.
#[tauri::command]
pub fn cli_stale_sandbox_sweep() -> CliSandboxSweepView {
    let report = dim_cli_adapters::sweep_stale_sandboxes(
        &std::env::temp_dir(),
        dim_cli_adapters::STALE_SANDBOX_AGE,
        SystemTime::now(),
    );
    CliSandboxSweepView {
        considered: report.considered,
        removed: report.removed,
        skipped: report
            .skipped
            .into_iter()
            .map(|(path, reason)| CliResidueSkipView { path, reason })
            .collect(),
        min_age_secs: dim_cli_adapters::STALE_SANDBOX_AGE.as_secs(),
    }
}

#[tauri::command]
pub fn precedent_create(
    state: State<'_, AppState>,
    input: NewPrecedent,
) -> Result<PrecedentRow, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.create_precedent(&input)?)
}

#[tauri::command]
pub fn precedent_list(state: State<'_, AppState>) -> Result<Vec<PrecedentRow>, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.list_precedents()?)
}

#[tauri::command]
pub fn precedent_note_create(
    state: State<'_, AppState>,
    precedent_id: String,
    input: NewPrecedentNote,
) -> Result<PrecedentNoteRow, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.create_precedent_note(&precedent_id, &input)?)
}

#[tauri::command]
pub fn precedent_note_list(
    state: State<'_, AppState>,
    precedent_id: String,
) -> Result<Vec<PrecedentNoteRow>, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.list_precedent_notes(&precedent_id)?)
}

#[tauri::command]
pub fn citation_check_create(
    state: State<'_, AppState>,
    input: NewCitationCheck,
) -> Result<CitationCheckRow, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.record_citation_check(&input)?)
}

#[tauri::command]
pub fn citation_check_list(
    state: State<'_, AppState>,
    case_id: String,
    version_id: String,
) -> Result<Vec<CitationCheckRow>, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.list_citation_checks(&case_id, &version_id)?)
}

/// Karar tam metnini kasaya kaydeder (F12-T05). Metin şifreli veritabanında
/// kalır; arayüze yalnız hash ve karakter sayısı döner.
#[tauri::command]
pub fn precedent_text_add(
    state: State<'_, AppState>,
    precedent_id: String,
    input: NewPrecedentText,
) -> Result<PrecedentVersionRow, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.add_precedent_text(&precedent_id, &input)?)
}

/// Kasadaki bir belge sürümünün çıkarılmış metninden emsal tam metni üretir
/// (F12-T13). Ayrıştırma yoksa / metin boşsa metin **yazılmaz**
/// (`E_PRECEDENT_SOURCE`); aynı SHA-256 zaten kayıtlıysa yeni sürüm yazılmaz.
#[tauri::command]
pub fn precedent_text_from_document(
    state: State<'_, AppState>,
    precedent_id: String,
    document_version_id: String,
) -> Result<PrecedentDocumentText, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.precedent_text_from_document(&precedent_id, &document_version_id)?)
}

#[tauri::command]
pub fn precedent_version_list(
    state: State<'_, AppState>,
    precedent_id: String,
) -> Result<Vec<PrecedentVersionRow>, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.precedent_versions(&precedent_id)?)
}

/// Metin içi alıntıyı emsalin en yeni tam metninde doğrular. Sonuç
/// `match`/`mismatch`/`not_checked`; hiçbiri "uydurulmuş" hükmü değildir.
#[tauri::command]
pub fn precedent_quote_verify(
    state: State<'_, AppState>,
    precedent_id: String,
    quote: String,
) -> Result<QuoteVerification, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.verify_precedent_quote(&precedent_id, &quote)?)
}

/// Serbest metindeki tırnaklı alıntıları **seçili kararın** tam metninde
/// doğrular (F12-T14j). Kapsam bilinçli olarak tek emsaldir; kütüphane geneli
/// arama değildir. Tam metin yoksa alıntılar `unverifiable` döner.
#[tauri::command]
pub fn precedent_in_text_check(
    state: State<'_, AppState>,
    precedent_id: String,
    input: PrecedentInTextInput,
) -> Result<PrecedentInTextCheck, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.check_in_text_quotes_in_precedent(&precedent_id, &input)?)
}

/// Serbest metindeki tırnaklı alıntıları **bütün kütüphanenin** güncel tam
/// metinlerinde arar (F12-T14k). Kütüphane sınırı aşılırsa rapor `truncated`
/// yazar; eşleşmeyen alıntı `partial_scan` olur ("bulunamadı" kesin değil).
#[tauri::command]
pub fn precedent_library_in_text_check(
    state: State<'_, AppState>,
    input: PrecedentInTextInput,
) -> Result<LibraryInTextCheck, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.check_in_text_quotes_across_library(&input)?)
}

/// Bibliyografik künye (F12-T12): künye, kaynak bağlantısı ve erişim tarihi.
/// Eksik alanlar `missing` listesinde döner; hiçbir alan tahmin edilmez.
#[tauri::command]
pub fn precedent_bibliography(
    state: State<'_, AppState>,
    precedent_id: String,
) -> Result<PrecedentBibliography, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.precedent_bibliography(&precedent_id)?)
}

/// Emsal kütüphanesi araması (F12-T10). Kapsam yalnız kütüphanedir; aktif
/// dosyanın belge segmentleri bu komutta hiç okunmaz.
#[tauri::command]
pub fn precedent_search(
    state: State<'_, AppState>,
    input: PrecedentSearchQuery,
) -> Result<PrecedentSearchPage, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.search_precedents(&input)?)
}

/// Kaynak kullanım koşulu (F12-T11). Kayıt yoksa `unknown` döner; bu "izin
/// var" demek değildir.
#[tauri::command]
pub fn precedent_terms_get(
    state: State<'_, AppState>,
    precedent_id: String,
) -> Result<PrecedentUsageTerms, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.precedent_usage_terms(&precedent_id)?)
}

/// Kullanım koşulunu kaydeder. `allowed` için yazılı dayanak zorunlu; kapı
/// Rust tarafında (`E_TERMS`), arayüzde gizlenen bir kontrol değil.
#[tauri::command]
pub fn precedent_terms_set(
    state: State<'_, AppState>,
    precedent_id: String,
    input: SetUsageTermsInput,
) -> Result<PrecedentUsageTerms, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.set_precedent_usage_terms(&precedent_id, &input)?)
}

/// Dağıtım kapısının gördüğü tablo: toplam, metinli, izinli, izinsiz,
/// bilinmiyor. Arayüz bu sayıları gizlemeden gösterir.
#[tauri::command]
pub fn precedent_corpus_coverage(state: State<'_, AppState>) -> Result<CorpusCoverage, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.precedent_corpus_coverage()?)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CorpusExportView {
    pub path: String,
    pub bytes: usize,
    pub sha256: String,
    /// Hedefte var olan dosyanın üzerine mi yazıldı (ölçüldü).
    pub replaced_existing: bool,
    pub exported: usize,
    pub excluded: usize,
    pub content_hash: String,
}

/// Toplu karar korpusu dışa aktarımı (F12-T11). İzin kaydı olmayan metin
/// dosyaya **yazılmaz**; `all` kipinde tek izinsiz kayıt varsa istek reddedilir
/// ve ret denemesi denetime düşer. Ağ isteği yok; dosya kullanıcının seçtiği
/// konuma yazılır.
#[tauri::command]
pub fn precedent_corpus_export(
    state: State<'_, AppState>,
    mode: String,
    dest_path: String,
) -> Result<CorpusExportView, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    let mode = CorpusMode::parse(&mode)?;
    let export = match db.build_precedent_corpus(mode) {
        Ok(export) => export,
        Err(error) => {
            if matches!(error, dim_storage::StorageError::CorpusNotPermitted(_)) {
                let _ = db.append_audit(
                    "precedent_corpus",
                    None,
                    "export_denied",
                    "local-user",
                    &serde_json::json!({
                        "mode": mode.as_str(),
                        "reason": error.to_string(),
                    }),
                );
            }
            return Err(error.into());
        }
    };
    if export.items.is_empty() {
        return Err(ApiError::new(
            "E_CORPUS_EMPTY",
            "Dışa aktarılacak izinli tam metin yok; dosya yazılmadı.",
        ));
    }
    let payload = serde_json::json!({
        "format": "dim-precedent-corpus",
        "version": 1,
        "createdAt": dim_storage::now_iso(),
        "mode": mode.as_str(),
        "contentHash": export.content_hash,
        "coverage": export.coverage,
        "notes": export.notes,
        "items": export.items,
    });
    let bytes = serde_json::to_vec_pretty(&payload)
        .map_err(|_| ApiError::new("E_EXPORT", "JSON üretilemedi."))?;
    // Özet **diskten geri okunur**: denetim kaydı dosyanın kendi özetini taşır.
    let written = write_export(&dest_path, &bytes)?;
    let sha = written.sha256.clone();
    db.append_audit(
        "precedent_corpus",
        None,
        "export",
        "local-user",
        &serde_json::json!({
            "mode": mode.as_str(),
            "exported": export.exported,
            "excluded": export.excluded,
            "sha256": sha,
            "replacedExisting": written.replaced_existing,
        }),
    )?;
    Ok(CorpusExportView {
        path: dest_path,
        bytes: usize::try_from(written.bytes).unwrap_or(usize::MAX),
        sha256: sha,
        replaced_existing: written.replaced_existing,
        exported: export.exported,
        excluded: export.excluded,
        content_hash: export.content_hash,
    })
}

/// Tek turda içe alınabilecek dosya sayısı. Daha büyük seçim sessizce
/// kırpılmaz; kullanıcı seçimini böler.
const MAX_BULK_FILES: usize = 200;

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BulkImportDefaults {
    #[serde(default)]
    pub court: String,
    #[serde(default)]
    pub chamber: String,
    #[serde(default)]
    pub source_url: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub legal_issue: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BulkImportRequest {
    /// Kullanıcının dosya seçiciden seçtiği **mutlak** yollar.
    pub files: Vec<String>,
    /// İsteğe bağlı künye listesi (CSV) yolu.
    #[serde(default)]
    pub manifest_path: Option<String>,
    #[serde(default)]
    pub defaults: BulkImportDefaults,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BulkImportItemView {
    pub file_name: String,
    /// `created` | `duplicate` | `conflict` | `error`
    pub outcome: String,
    pub precedent_id: Option<String>,
    pub version_id: Option<String>,
    pub body_hash: Option<String>,
    pub char_count: i64,
    /// Aynı künye farklı metin: iki nüsha karşılaştırılmalı.
    pub needs_review: bool,
    /// Künye listesi verildiyse: bu dosya için listede satır bulundu mu?
    /// `None` = liste verilmedi ya da dosya eşleştirme aşamasına gelmeden
    /// düştü (hata zaten `code`/`message` ile raporlanır). `Some(false)`
    /// sessiz kalmaz: varsayılan künyenin kullanıldığı arayüzde yazılır.
    pub manifest_matched: Option<bool>,
    /// Künye satırı bu dosyanın **adını** taşıyor ama aynı adlı birden çok
    /// dosya seçilmiş: satır hangisine ait olduğu bilinmediği için
    /// **uygulanmadı** (F12-T06 genişletmesi 5). `manifest_matched` bu
    /// durumda `Some(false)`dur; arayüz nedenini ayrı yazar.
    pub manifest_ambiguous: bool,
    pub code: Option<String>,
    pub message: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BulkImportReport {
    pub manifest_hash: Option<String>,
    pub manifest_warnings: Vec<String>,
    /// Künye listesi verildiğinde satırı bulunmayan dosya sayısı
    /// (`manifest_matched == Some(false)`); varsayılan künye kullanıldı.
    pub manifest_unmatched: usize,
    /// Listede olup seçilen dosyaların hiçbiriyle eşleşmeyen satırların
    /// `dosya` değerleri (Türkçe harf duyarsız, yol kimliği `resolve` ile
    /// aynı kural).
    pub manifest_unused_rows: Vec<String>,
    /// Aynı adlı birden çok dosyaya uyduğu için **uygulanmayan** satırların
    /// `dosya` değerleri; satıra yol yazılırsa ayrışır (F12-T06 genişletmesi 5).
    pub manifest_ambiguous_rows: Vec<String>,
    pub items: Vec<BulkImportItemView>,
    pub created: usize,
    pub duplicates: usize,
    pub conflicts: usize,
    pub failed: usize,
}

/// Bir dosyaya künye listesinden ne uygulanacağı (tek turda çözülür).
struct BulkManifestBinding<'a> {
    /// Liste verildi mi? `false` ise `manifest_matched` alanı `None` kalır.
    given: bool,
    /// Satır adı birden çok dosyaya uydu (uygulanmadı).
    ambiguous: bool,
    row: Option<&'a dim_storage::ManifestRow>,
}

fn bulk_error(file_name: &str, code: &str, message: &str) -> BulkImportItemView {
    BulkImportItemView {
        file_name: file_name.to_string(),
        outcome: "error".into(),
        precedent_id: None,
        version_id: None,
        body_hash: None,
        char_count: 0,
        needs_review: false,
        manifest_matched: None,
        manifest_ambiguous: false,
        code: Some(code.to_string()),
        message: Some(message.to_string()),
    }
}

/// Seçilen dosyanın rapor adı: tam yol değil, **dosya adı** (künye listesi
/// eşleşmesi de bu adla yapılır).
fn selected_file_name(raw: &str) -> String {
    Path::new(raw)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("belge")
        .to_string()
}

/// Rapordaki öğelerden künye listesiyle eşleşmeyen dosya sayısı. Yalnız
/// `Some(false)` sayılır: liste verilmediyse (`None`) ya da dosya eşleştirme
/// aşamasına gelmeden düştüyse sayı şişirilmez.
fn manifest_unmatched_count(items: &[BulkImportItemView]) -> usize {
    items
        .iter()
        .filter(|item| item.manifest_matched == Some(false))
        .count()
}

/// **Toplu içe alma** (F12-T06): seçilen dosyaların metni belge worker'ında
/// çıkarılır, künye listesi/varsayılanlarla eşlenir ve kasadaki emsal
/// kütüphanesine yazılır. Ağ isteği yoktur; künye **tahmin edilmez**.
/// Bir dosyanın hatası diğerlerini durdurmaz, sonuçta tek tek raporlanır.
#[tauri::command]
pub fn precedent_bulk_import(
    state: State<'_, AppState>,
    input: BulkImportRequest,
) -> Result<BulkImportReport, ApiError> {
    if input.files.is_empty() {
        return Err(ApiError::new(
            "E_BULK_EMPTY",
            "İçe alınacak dosya seçilmedi.",
        ));
    }
    if input.files.len() > MAX_BULK_FILES {
        return Err(ApiError::new(
            "E_BULK_TOO_MANY",
            "Tek turda en çok 200 dosya içe alınır; seçimi bölün.",
        ));
    }

    // Künye listesi kasadan bağımsız okunur; hatalı liste hiçbir dosyaya yazmaz.
    let mut manifest_hash = None;
    let mut manifest_warnings = Vec::new();
    let mut manifest: Option<dim_storage::Manifest> = None;
    if let Some(path) = input
        .manifest_path
        .as_deref()
        .map(str::trim)
        .filter(|p| !p.is_empty())
    {
        let path = Path::new(path);
        let meta = std::fs::metadata(path)
            .map_err(|_| ApiError::new("E_MANIFEST", "Künye listesi okunamadı; yol geçerli mi?"))?;
        if !meta.is_file() {
            return Err(ApiError::new(
                "E_MANIFEST",
                "Künye listesi bir dosya olmalı.",
            ));
        }
        if meta.len() > dim_storage::MANIFEST_MAX_BYTES as u64 {
            return Err(ApiError::new(
                "E_MANIFEST",
                "Künye listesi 4 MiB sınırını aşıyor.",
            ));
        }
        // Excel'in "CSV" çıktısı her zaman UTF-8 değildir (Türkçe Windows'ta
        // Windows-1254); kodlama çözümü çekirdekte tek yerde (`parse_manifest_bytes`).
        let bytes = std::fs::read(path)
            .map_err(|_| ApiError::new("E_MANIFEST", "Künye listesi okunamadı; yol geçerli mi?"))?;
        let parsed = dim_storage::parse_manifest_bytes(&bytes)
            .map_err(|err| ApiError::new(err.code(), &err.to_string()))?;
        manifest_hash = Some(parsed.hash.clone());
        manifest_warnings = parsed.warnings.clone();
        manifest = Some(parsed);
    }

    // Künye listesi verildiyse satırlar **tek turda** çözülür: yol kimliği
    // (`C:\Davalar\2024\ihtar.pdf`) aynı adlı dosyaları ayırır; yalnız ad
    // taşıyan satır birden çok dosyaya uyarsa hiçbirine uygulanmaz ve
    // raporlanır (F12-T06 genişletmesi 5).
    let file_names: Vec<String> = input
        .files
        .iter()
        .map(|raw| selected_file_name(raw))
        .collect();
    let selected: Vec<dim_storage::SelectedFile<'_>> = input
        .files
        .iter()
        .zip(file_names.iter())
        .map(|(path, name)| dim_storage::SelectedFile { name, path })
        .collect();
    let resolution = manifest.as_ref().map(|parsed| parsed.resolve(&selected));
    let (manifest_unused_rows, manifest_ambiguous_rows) = match resolution.as_ref() {
        Some(resolved) => (
            resolved.unused_rows.clone(),
            resolved.ambiguous_rows.clone(),
        ),
        None => (Vec::new(), Vec::new()),
    };

    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    let mut worker = spawn_worker(WorkerKind::Extract)?;

    let mut items = Vec::with_capacity(input.files.len());
    for (index, raw) in input.files.iter().enumerate() {
        let path = Path::new(raw);
        let binding = BulkManifestBinding {
            given: resolution.is_some(),
            ambiguous: resolution
                .as_ref()
                .is_some_and(|resolved| resolved.is_ambiguous(index)),
            row: resolution
                .as_ref()
                .and_then(|resolved| resolved.row_for(index)),
        };
        let outcome = import_one_precedent(
            &file_names[index],
            path,
            &input.defaults,
            &binding,
            &mut worker,
            db,
        );
        items.push(outcome);
    }
    worker.shutdown();

    let manifest_unmatched = manifest_unmatched_count(&items);
    let mut report = BulkImportReport {
        manifest_hash,
        manifest_warnings,
        manifest_unmatched,
        manifest_unused_rows,
        manifest_ambiguous_rows,
        items,
        created: 0,
        duplicates: 0,
        conflicts: 0,
        failed: 0,
    };
    for item in &report.items {
        match item.outcome.as_str() {
            "created" => report.created += 1,
            "duplicate" => report.duplicates += 1,
            "conflict" => report.conflicts += 1,
            _ => report.failed += 1,
        }
    }
    Ok(report)
}

fn import_one_precedent(
    file_name: &str,
    path: &Path,
    defaults: &BulkImportDefaults,
    binding: &BulkManifestBinding<'_>,
    worker: &mut WorkerClient,
    db: &Database,
) -> BulkImportItemView {
    if !path.is_absolute() {
        return bulk_error(
            file_name,
            "E_BULK_PATH",
            "Dosya yolu mutlak olmalı; göreli yol kabul edilmez.",
        );
    }
    let meta = match std::fs::metadata(path) {
        Ok(meta) => meta,
        Err(_) => {
            return bulk_error(
                file_name,
                "E_IO",
                "Dosya okunamadı (taşınmış veya izin yok).",
            )
        }
    };
    if !meta.is_file() {
        return bulk_error(
            file_name,
            "E_IMPORT_UNSUPPORTED",
            "Yalnız dosyalar içe alınır.",
        );
    }
    if meta.len() > dim_storage::MAX_DOCUMENT_BYTES {
        return bulk_error(
            file_name,
            "E_IMPORT_TOO_LARGE",
            "Dosya 250 MiB sınırını aşıyor.",
        );
    }
    let data = match std::fs::read(path) {
        Ok(data) => data,
        Err(_) => return bulk_error(file_name, "E_IO", "Dosya içeriği okunamadı."),
    };
    let Some(kind) = dim_ingest::detect(&data, file_name) else {
        return bulk_error(
            file_name,
            "E_IMPORT_UNSUPPORTED",
            "Desteklenmeyen dosya türü; PDF, DOCX, UDF veya düz metin kullanın.",
        );
    };
    if matches!(
        kind,
        dim_ingest::FileKind::Png | dim_ingest::FileKind::Jpeg | dim_ingest::FileKind::Tiff
    ) {
        return bulk_error(
            file_name,
            "E_BULK_IMAGE",
            "Görüntü dosyasından karar metni çıkarılmaz; OCR'li PDF kullanın.",
        );
    }
    let is_text = kind == dim_ingest::FileKind::Text;
    let extraction = match worker.extract_text(
        &data,
        kind.mime(),
        false,
        "tur",
        is_text.then_some("auto"),
        None,
    ) {
        Ok(extraction) => extraction,
        Err(err) => {
            return bulk_error(file_name, err.code(), "Metin çıkarılamadı.");
        }
    };
    let text = extraction
        .pages
        .iter()
        .map(|page| page.text.trim())
        .filter(|page| !page.is_empty())
        .collect::<Vec<_>>()
        .join("\n\n");
    if text.trim().is_empty() {
        return bulk_error(
            file_name,
            "E_BULK_EMPTY_TEXT",
            "Dosyadan metin çıkmadı (taranmış olabilir); alıntı doğrulanamayacağı için yazılmadı.",
        );
    }

    let row = binding.row;
    let court = row
        .and_then(|r| r.court.clone())
        .or_else(|| Some(defaults.court.trim().to_string()).filter(|v| !v.is_empty()));
    let Some(court) = court else {
        return bulk_error(
            file_name,
            "E_BULK_COURT",
            "Mahkeme bilinmiyor: varsayılan mahkeme girin veya künye listesinde belirtin.",
        );
    };
    let title = row.and_then(|r| r.title.clone()).or_else(|| {
        path.file_stem()
            .and_then(|s| s.to_str())
            .map(str::to_string)
    });
    let tags = match row.map(|r| r.user_tags.clone()) {
        Some(tags) if !tags.is_empty() => tags,
        _ => defaults.tags.clone(),
    };
    let citation = NewPrecedent {
        court,
        chamber: row
            .and_then(|r| r.chamber.clone())
            .or_else(|| Some(defaults.chamber.trim().to_string()).filter(|v| !v.is_empty())),
        docket_no: row.and_then(|r| r.docket_no.clone()),
        decision_no: row.and_then(|r| r.decision_no.clone()),
        application_no: None,
        decision_date: row.and_then(|r| r.decision_date.clone()),
        title,
        source_url: row
            .and_then(|r| r.source_url.clone())
            .or_else(|| Some(defaults.source_url.trim().to_string()).filter(|v| !v.is_empty())),
        user_tags: tags,
        legal_issue: row
            .and_then(|r| r.legal_issue.clone())
            .or_else(|| Some(defaults.legal_issue.trim().to_string()).filter(|v| !v.is_empty())),
    };
    let input = dim_storage::PrecedentCopyInput {
        citation,
        text,
        source_kind: Some("file".into()),
        document_version_id: None,
    };
    match db.import_precedent_copy(&input) {
        Ok(result) => BulkImportItemView {
            file_name: file_name.to_string(),
            outcome: result.outcome,
            precedent_id: Some(result.precedent_id),
            version_id: result.version_id,
            body_hash: Some(result.body_hash),
            char_count: result.char_count,
            needs_review: result.needs_review,
            // Liste verildiyse eşleşme sonucu rapora yazılır: `false` sessiz
            // kalmaz, arayüzde “varsayılan künye kullanıldı” olarak görünür;
            // belirsizlik (`ambiguous`) ayrı alanda, nedeniyle yazılır.
            manifest_matched: binding.given.then_some(row.is_some()),
            manifest_ambiguous: binding.ambiguous,
            code: None,
            message: None,
        },
        Err(err) => bulk_error(file_name, err.code(), &err.to_string()),
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectorCatalogView {
    pub catalog_hash: String,
    pub connectors: Vec<dim_storage::ConnectorInfo>,
    pub note: String,
}

/// Dış bağlayıcı **sicili** (F12-T06). Kaynakların koşulları belgelenmiştir;
/// hiçbiri etkin değildir ve ürün bu kaynaklara ağ isteği göndermez.
#[tauri::command]
pub fn precedent_connector_list() -> Result<ConnectorCatalogView, ApiError> {
    let catalog_hash = dim_storage::connector_catalog_hash()
        .map_err(|err| ApiError::new(err.code(), &err.to_string()))?;
    Ok(ConnectorCatalogView {
        catalog_hash,
        connectors: dim_storage::connector_catalog(),
        note: "Sicil yalnız belgelenmiş kaynakları listeler. Hiçbiri etkin değil: ürün bu\
               adreslere istek göndermez; içe alma kullanıcının kendi indirdiği dosyayla yapılır."
            .into(),
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RedactionView {
    pub document: Document,
    pub version: DocumentVersion,
    pub plan: RedactionPlanRow,
    pub hits: usize,
    pub remaining: Vec<String>,
    pub ocr_verified: bool,
    pub engines: Vec<String>,
    /// Bağımsız doğrulama sayıları (F01-T05): arayüz "doğrulandı" iddiasını
    /// bunlarla birlikte gösterir.
    pub streams_scanned: u32,
    pub streams_binary: u32,
    pub streams_unreadable: u32,
    pub annotations_removed: u32,
    pub offpage_spans_removed: u32,
    pub scripts_removed: u32,
    pub warnings: Vec<String>,
}

/// Maskeleme isteği: terim listesi ya da seçili bölgeler (F04-T07).
///
/// İki komut (`document_redact`, `document_redact_regions`) aynı iş hattını
/// kullanır; fark yalnız worker yöntemi ve plan bölgelerinin türetilmesidir.
#[derive(Clone, Debug)]
enum RedactRequest {
    Terms(Vec<String>),
    Regions(Vec<(u32, [f64; 4])>),
}

impl RedactRequest {
    /// Kuyruk parmak izi: **aynı istek** aynı anahtarı üretir (idempotent ekleme).
    /// Terim sırası anlamlıdır; bölge sırası da öyle (kullanıcı seçimi).
    fn fingerprint(&self) -> String {
        let mut hasher = Sha256::new();
        match self {
            Self::Terms(terms) => {
                hasher.update(b"terms");
                for term in terms {
                    hasher.update([0x1f]);
                    hasher.update(term.as_bytes());
                }
            }
            Self::Regions(regions) => {
                hasher.update(b"regions");
                for (page, rect) in regions {
                    hasher.update([0x1f]);
                    hasher.update(page.to_le_bytes());
                    for value in rect {
                        hasher.update(value.to_le_bytes());
                    }
                }
            }
        }
        hex::encode(hasher.finalize())
    }

    fn label_suffix(&self) -> &'static str {
        match self {
            Self::Terms(_) => "maskeli",
            Self::Regions(_) => "bölge maskeli",
        }
    }

    fn verify_message(&self) -> &'static str {
        match self {
            Self::Terms(_) => "Maskeli çıktıda hâlâ aranan metin var; dosya kaydedilmedi.",
            Self::Regions(_) => "Seçilen bölgede metin kaldı; dosya kaydedilmedi.",
        }
    }

    /// Worker'da gerçek maskeleme. İlerleme çerçeveleri aynen iletilir.
    fn run(
        &self,
        worker: &mut WorkerClient,
        data: &[u8],
        progress: &mut dyn FnMut(ParseProgress),
    ) -> Result<RedactionOutcome, WorkerError> {
        match self {
            Self::Terms(terms) => worker.redact_with_progress(data, terms, progress),
            Self::Regions(regions) => worker.redact_regions_with_progress(data, regions, progress),
        }
    }

    /// Plan bölgeleri: terim maskesinde **gerçek isabetler**, bölge maskesinde
    /// kullanıcının seçtiği dikdörtgenler (worker'ın isabet listesinden).
    fn plan_regions(&self, outcome: &RedactionOutcome) -> Vec<RedactionRegionInput> {
        outcome
            .hits
            .iter()
            .map(|hit| RedactionRegionInput {
                page_index: i64::from(hit.page),
                rect: hit.rect,
                term_hash: match self {
                    Self::Terms(_) => hex::encode(Sha256::digest(hit.term.as_bytes())),
                    Self::Regions(_) => hex::encode(Sha256::digest(
                        format!("region:{}:{:?}", hit.page, hit.rect).as_bytes(),
                    )),
                },
            })
            .collect()
    }
}

/// **Aşama A çıktısı:** kilit bırakıldıktan sonra worker'ın ihtiyaç duyduğu
/// her şey (çözülmüş bayt, sürüm, iş kaydı) burada taşınır.
struct RedactPrep {
    version: DocumentVersion,
    job: Option<JobRow>,
    owner: String,
    data: Vec<u8>,
    vault_path: PathBuf,
    request: RedactRequest,
}

fn canceled_redaction_error() -> ApiError {
    ApiError::new(
        "E_WORKER_CANCELED",
        "Maskeleme iptal edildi; yarım çıktı kasaya yazılmadı. Belge yeniden maskelenebilir.",
    )
}

/// **Aşama A — kilit altında hazırlık.** Sürüm, kuyruk sahiplenmesi ve şifreli
/// blob çözümü. Ağır iş (worker) bu bloğun **dışında** koşar.
///
/// Maskeleme uzun sürebilir; kilit worker boyunca tutulursa bütün arayüz
/// kilitlenir ve iptal düğmesine basılamaz (ayrıştırmada ölçülen sınıf).
fn prepare_redaction(
    guard: &crate::state::VaultState,
    version_id: &str,
    request: &RedactRequest,
) -> Result<RedactPrep, ApiError> {
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    let vault = guard.unlocked.as_ref().ok_or_else(ApiError::vault_locked)?;
    let vault_path = guard.path.as_ref().ok_or_else(ApiError::vault_locked)?;

    let version = db
        .get_version(version_id)?
        .ok_or_else(|| ApiError::new("E_NOT_FOUND", "Belge sürümü bulunamadı."))?;
    let fingerprint = request.fingerprint();
    let base_key = format!("redact:{}:{}", version.id, fingerprint);
    let owner = format!(
        "redact-{}-{}",
        std::process::id(),
        PARSE_SEQ.fetch_add(1, Ordering::Relaxed)
    );

    // Kuyruk: iş **açılır** (idempotent) ve sahiplenilir. Şartname §17.1
    // maskelemeyi ayrı iş türü sayar; ilerleme/sayaç/iptal bu satırda yaşar.
    db.enqueue_job_with_priority(
        "redaction",
        Some(&version.case_id),
        &fingerprint,
        &base_key,
        0,
    )?;
    let mut job_key = base_key.clone();
    if let Some(state) = db.job_by_key(&job_key)?.map(|row| row.state) {
        if !dim_storage::job_state::CLAIMABLE.contains(&state.as_str()) {
            if matches!(state.as_str(), "running" | "validating" | "canceling") {
                return Err(ApiError::new(
                    "E_REDACT_BUSY",
                    "Bu maskeleme zaten çalışıyor; bitmesini bekleyin.",
                ));
            }
            // Aynı maskeleme daha önce koşup bitmiş: yeni niyet = **yeni iş
            // satırı**. Terminal iş yeniden açılamaz (şartname §17.2).
            job_key = format!(
                "{base_key}#{}-{}",
                std::process::id(),
                PARSE_SEQ.fetch_add(1, Ordering::Relaxed)
            );
            db.enqueue_job_with_priority(
                "redaction",
                Some(&version.case_id),
                &fingerprint,
                &job_key,
                0,
            )?;
        }
    }
    let job = db
        .claim_job_by_key(
            &job_key,
            &owner,
            dim_storage::DEFAULT_LEASE_SECONDS,
            time::OffsetDateTime::now_utc(),
        )
        .ok()
        .flatten();

    let blob = db
        .blob_for_version(version_id)?
        .ok_or_else(|| ApiError::new("E_NOT_FOUND", "Belge içeriği bulunamadı."))?;
    let blob_path = vault_path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join("blobs")
        .join(format!("{}.blb", blob.storage_id));
    let data = vault.read_blob(&blob_path, blob.aad_ref.as_bytes())?;

    Ok(RedactPrep {
        version,
        job,
        owner,
        data,
        vault_path: vault_path.clone(),
        request: request.clone(),
    })
}

/// **Aşama C — kilit altında yazma.** Kasa kapanmış, başka kasaya geçilmiş
/// veya iş iptal edilmiş olabilir; üçü de "yarım çıktı yaz" ile sonuçlanmaz
/// (§17.2 `canceled`).
fn commit_redaction(
    guard: &crate::state::VaultState,
    prep: &RedactPrep,
    outcome: RedactionOutcome,
) -> Result<RedactionView, ApiError> {
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    let vault = guard.unlocked.as_ref().ok_or_else(ApiError::vault_locked)?;
    if guard.path.as_ref() != Some(&prep.vault_path) {
        return Err(ApiError::new(
            "E_VAULT_LOCKED",
            "Kasa bu arada kapandı; maskeleme çıktısı yazılmadı.",
        ));
    }
    if let Some(job) = prep.job.as_ref() {
        let still_ours = db
            .get_job(&job.id)?
            .map(|row| {
                row.state == "running" && row.lease_owner.as_deref() == Some(prep.owner.as_str())
            })
            .unwrap_or(false);
        if !still_ours {
            return Err(canceled_redaction_error());
        }
    }
    // Ürün değişmezi: bağımsız doğrulama kalan terim bulduysa dosya yazılmaz.
    if !outcome.remaining.is_empty() {
        return Err(ApiError::new(
            "E_REDACT_VERIFY",
            prep.request.verify_message(),
        ));
    }

    let version = &prep.version;
    let out_sha = hex::encode(Sha256::digest(&outcome.pdf));
    let aad = format!("{}:redacted:{out_sha}", version.case_id);
    let out_path = vault.write_blob(
        &prep
            .vault_path
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join("blobs"),
        &outcome.pdf,
        aad.as_bytes(),
    )?;
    let out_size = i64::try_from(std::fs::metadata(&out_path)?.len()).unwrap_or(i64::MAX);
    let storage_id = out_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("blob")
        .to_string();
    let out_blob_id = db.create_blob_record(&storage_id, out_size, &aad)?;

    let source_doc = db
        .get_document(&version.document_id)?
        .ok_or_else(|| ApiError::new("E_NOT_FOUND", "Belge bulunamadı."))?;
    let new_doc = db.create_document(
        &version.case_id,
        &format!(
            "{} ({})",
            source_doc.display_name,
            prep.request.label_suffix()
        ),
        "pdf",
        None,
        "unknown",
    )?;
    let new_version = db.add_version_with_parent(
        &new_doc.id,
        &version.case_id,
        &out_blob_id,
        &out_sha,
        i64::try_from(outcome.pdf.len()).unwrap_or(i64::MAX),
        "application/pdf",
        Some(&version.id),
    )?;

    let plan = db.create_redaction_plan(
        &version.case_id,
        &NewRedactionPlan {
            document_version_id: version.id.clone(),
            parse_run_id: None,
            render_hash: version.original_sha256.clone(),
            output_profile: "share".to_string(),
            // Sicil, maskelemenin **ürettiği** sürümü gösterir: aynı kaynak
            // sürümden iki maskeleme yapıldığında çıktılar ayırt edilebilsin.
            output_version_id: Some(new_version.id.clone()),
        },
    )?;
    let regions = prep.request.plan_regions(&outcome);
    db.add_redaction_regions(&plan.id, &regions)?;

    Ok(RedactionView {
        document: new_doc,
        version: new_version,
        plan,
        hits: outcome.hits.len(),
        remaining: outcome.remaining,
        ocr_verified: outcome.ocr_verified,
        engines: outcome.engines,
        streams_scanned: outcome.streams_scanned,
        streams_binary: outcome.streams_binary,
        streams_unreadable: outcome.streams_unreadable,
        annotations_removed: outcome.annotations_removed,
        offpage_spans_removed: outcome.offpage_spans_removed,
        scripts_removed: outcome.scripts_removed,
        warnings: outcome.warnings,
    })
}

/// Maskelenin üç aşamalı gövdesi (bloklayan iş parçacığında koşar).
///
/// **Aşama A** kilit altında hazırlık, **B** kilit yokken worker (kaynak bütçesi
/// ve §17.3 kapısı), **C** kilit altında yazma. İlerleme hem `redact-progress`
/// olayına hem kuyruk satırına yazılır; olay düşerse maskeleme etkilenmez.
fn run_redaction(
    hub: &Arc<Mutex<VaultState>>,
    slot: &Arc<Mutex<Vec<RunningWorker>>>,
    pool: &Arc<crate::parse_pool::ParsePool>,
    version_id: &str,
    request: RedactRequest,
    progress: &mut dyn FnMut(&ParseProgress),
) -> Result<RedactionView, ApiError> {
    progress(&ParseProgress {
        stage: "start".to_string(),
        done: 0,
        total: None,
    });
    let prep = {
        let guard = lock_vault(hub);
        prepare_redaction(&guard, version_id, &request)?
    };

    let mut sink = JobProgressSink::new(
        prep.job.as_ref().map(|job| job.id.clone()),
        prep.owner.clone(),
        progress,
    );

    let outcome: Result<RedactionView, ApiError> = (|| {
        let weight = crate::parse_pool::ParseWeight::for_bytes(
            u64::try_from(prep.data.len()).unwrap_or(u64::MAX),
        );
        let (permit, _waited) = {
            let mut notice = || sink.record(&queued_frame(), &mut ProgressStore::Locked(hub));
            pool.acquire_noticing(weight, &mut notice)
        };
        let redacted = (|| {
            let mut worker = spawn_worker(WorkerKind::Redaction)?;
            let killer = worker.killer();
            // İptal tutamağı yuvaya yazılır: `job_cancel` kasa kilidini
            // beklemeden süreci öldürür (F04-T07 ile aynı yol).
            let _slot = WorkerSlotGuard::register(
                Arc::clone(slot),
                RunningWorker {
                    kind: "redact",
                    version_id: version_id.to_string(),
                    job_id: prep.job.as_ref().map(|job| job.id.clone()),
                    killer: killer.clone(),
                },
            );
            let mut store = ProgressStore::Locked(hub);
            let mut forward = |update: ParseProgress| sink.record(&update, &mut store);
            let outcome = prep.request.run(&mut worker, &prep.data, &mut forward)?;
            worker.shutdown();
            // İptal, çıktı yazılmadan **önce** denetlenir: hiçbir şey yazılmaz.
            if killer.is_canceled() {
                return Err(canceled_redaction_error());
            }
            Ok::<_, ApiError>(outcome)
        })()?;
        drop(permit);
        let guard = lock_vault(hub);
        commit_redaction(&guard, &prep, redacted)
    })();

    // Denetim + kuyruk sonucu ayrı ve kısa bir kilitle yazılır.
    {
        let guard = lock_vault(hub);
        if let Some(db) = guard.db.as_ref() {
            if prep.job.is_some() {
                let _ = db.append_audit(
                    "document_redact",
                    None,
                    "progress",
                    "local-user",
                    &sink.audit_metadata(),
                );
            }
            if let Some(job) = prep.job.as_ref() {
                let now = time::OffsetDateTime::now_utc();
                match &outcome {
                    Ok(_) => {
                        let _ = db.begin_validation(&job.id, &prep.owner, now);
                        let _ = db.complete_job(&job.id, &prep.owner, now);
                    }
                    Err(err) if err.code == "E_WORKER_CANCELED" => {
                        let _ = db.cancel_job(&job.id, now);
                        let _ = db.fail_job(&job.id, &prep.owner, "E_WORKER_CANCELED", false, now);
                    }
                    Err(err) => {
                        let _ = db.fail_job(
                            &job.id,
                            &prep.owner,
                            &err.code,
                            parse_failure_is_retryable(&err.code),
                            now,
                        );
                    }
                }
            }
        }
    }

    outcome
}

/// Maskelemeyi arayüz iş parçacığı dışında koşar (uzun belgede pencere
/// kilitlenmez) ve işi kuyruğa yazar. `run_id` çağıranın çalıştırma kimliğidir:
/// aynı sürümde art arda iki maskelemede birincinin gecikmiş karesi ikincinin
/// ilerleme satırına yazılmaz (F13 açık kayıt a).
async fn redact_command(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    version_id: String,
    run_id: Option<String>,
    request: RedactRequest,
) -> Result<RedactionView, ApiError> {
    let hub = state.vault_handle();
    let slot = state.workers_handle();
    let pool = state.parse_pool_handle();
    let run_id = progress_run_id(run_id);
    tauri::async_runtime::spawn_blocking(move || {
        let mut emit = |progress: &ParseProgress| {
            let event = ParseProgressEvent::new(&version_id, run_id.as_deref(), progress);
            // Pencere kapalıysa olay düşer; maskeleme sürer.
            let _ = app.emit("redact-progress", event);
        };
        run_redaction(&hub, &slot, &pool, &version_id, request, &mut emit)
    })
    .await
    .map_err(|_| {
        ApiError::new(
            "E_REDACT",
            "Maskeleme işi beklenmedik biçimde sona erdi; kasa durumu değişmedi.",
        )
    })?
}

/// Terimleri belgeden gerçekten çıkarır, çıktıyı yeni bir sürüm olarak kaydeder.
///
/// Kasa kilidi worker boyunca **tutulmaz**: uzun maskede pencere donmaz ve
/// iptal düğmesi çalışır. Doğrulama geçmezse hiçbir çıktı kaydedilmez.
#[tauri::command]
pub async fn document_redact(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    version_id: String,
    terms: Vec<String>,
    run_id: Option<String>,
) -> Result<RedactionView, ApiError> {
    redact_command(app, state, version_id, run_id, RedactRequest::Terms(terms)).await
}

/// Kullanıcının seçtiği sayfa bölgelerini gerçekten kaldırır (aynı iş hattı).
#[tauri::command]
pub async fn document_redact_regions(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    version_id: String,
    regions: Vec<RedactRegionInput>,
    run_id: Option<String>,
) -> Result<RedactionView, ApiError> {
    if regions.is_empty() {
        return Err(ApiError::new("E_REDACT_REGIONS", "En az bir bölge seçin."));
    }
    let pairs: Vec<(u32, [f64; 4])> = regions.iter().map(|r| (r.page_index, r.rect)).collect();
    redact_command(
        app,
        state,
        version_id,
        run_id,
        RedactRequest::Regions(pairs),
    )
    .await
}

/// Dosyanın **maskeleme sicili**: her maskelemede yazılan plan satırları.
///
/// Plan yazılıyordu ama okuma yolu yoktu — avukat "hangi belgede hangi
/// sürümde, kaç bölge maskelendi" sorusunu yanıtlayamıyordu; ekranda yalnız
/// son çalıştırmanın ham kimliği duruyordu. Satır belge adı + sürüm numarası +
/// bölge sayısıyla döner (ad sorgudan okunur, satırda saklanmaz).
#[tauri::command]
pub fn redaction_plan_list(
    state: State<'_, AppState>,
    case_id: String,
) -> Result<Vec<RedactionPlanRow>, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.list_redaction_plans(&case_id)?)
}

/// Planın bölgeleri — **yazılma sırası**yla. Bozuk geometri (`quads`)
/// gizlenmez: `rects` `None` döner, bölge satırı listede kalır.
#[tauri::command]
pub fn redaction_plan_regions(
    state: State<'_, AppState>,
    plan_id: String,
) -> Result<Vec<RedactionRegionRow>, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.list_redaction_regions(&plan_id)?)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportView {
    pub path: String,
    pub bytes: usize,
    pub sha256: String,
    /// Hedefte daha önce bir dosya varken üzerine mi yazıldı? (Diyalogda
    /// "değiştir" seçimi kullanıcıya aittir; kayıt bunu **ölçer** ve arayüz
    /// yazar — sessizce eskisinin yerine geçmiş gibi görünmez.)
    pub replaced_existing: bool,
    pub record: ExportRow,
    /// Çıktının içine gömülen kapsam bloğu (F11-T06). Arayüz "ne yazıldı"
    /// iddiasını buradan gösterir; ölçüm kasadan gelir.
    pub coverage: ExportCoverage,
}

/// Dışa aktarma paketinin **hazırlık** dizini.
///
/// Paket, son adda açılmaz: içerik yanındaki geçici adda tamamlanır, sonra tek
/// `rename` ile yerleşir (`atomic::commit_dir`). Böylece yarıda kalan bir paket
/// **geçerli adla** görünmez. `Drop`, iş tamamlanmadan çıkılırsa hazırlık
/// dizinini siler — `?` ile dönen her hata yolu temizlenir. Yerleştirme
/// başarılıysa hazırlık adı artık **yoktur**, yani `Drop` zararsızdır (ayrı bir
/// "tamamlandı" bayrağı tutulmaz: ölçüldü, yük taşımıyordu).
struct StagingGuard {
    path: PathBuf,
}

impl StagingGuard {
    fn new(path: PathBuf) -> Self {
        Self { path }
    }

    /// Hazırlığı son ada taşır. Hedef varsa **yazmaz** (`E_PACKAGE_EXISTS`).
    fn commit(&self, final_path: &Path) -> Result<(), dim_storage::StorageError> {
        dim_storage::atomic::commit_dir(&self.path, final_path)
    }
}

impl Drop for StagingGuard {
    fn drop(&mut self) {
        dim_storage::atomic::remove_tree(&self.path);
    }
}

fn write_export(path: &str, bytes: &[u8]) -> Result<dim_storage::atomic::VerifiedWrite, ApiError> {
    if path.trim().is_empty() {
        return Err(ApiError::new("E_PATH", "Çıktı konumu boş olamaz."));
    }
    // Ölçülen kusur (2026-11-07): eski yol `std::fs::write` idi. Gerçek disk
    // dolması ölçümünde (12 MB yazım, ~6 MB boş birim) hedefte **0 baytlık**
    // dosya geçerli adla kaldı ve var olan 512.000 baytlık rapor **yok oldu**;
    // parçalı yazımda 10.485.760 baytlık kesik dosya kaldı. Artık aynı
    // dizinde geçici ada yazılır, geri okunan sha256 doğrulanır, hedef ancak
    // doğrulamadan sonra yerleştirilir: yarım çıktı geçerli adla kalmaz.
    Ok(dim_storage::atomic::write_atomic_verified(
        std::path::Path::new(path.trim()),
        bytes,
    )?)
}

/// Dışa aktarmanın **kaynak sürümleri** (şartname §16.3/§433).
///
/// Her belgenin güncel sürümü; o sürüm bir maskeleme planının çıktısıysa
/// `masked`. `citation_label` ve `output_page_range` bugün **üretilmiyor**:
/// raporun hangi sayfasına hangi belgenin düştüğü worker çıktısında eşlenmiyor
/// → `None` (uydurma numara yazılmaz, dürüst sınır).
fn export_sources(
    db: &Database,
    case_id: &str,
) -> Result<Vec<dim_storage::NewExportItem>, ApiError> {
    let masked = db.masked_output_version_ids(case_id)?;
    let mut out = Vec::new();
    for doc in db.list_documents(case_id)? {
        let Some(version_id) = doc.current_version_id else {
            continue;
        };
        let redaction_state = if masked.contains(&version_id) {
            "masked"
        } else {
            "none"
        };
        out.push(dim_storage::NewExportItem {
            source_version_id: version_id,
            output_page_range: None,
            citation_label: None,
            redaction_state: redaction_state.to_string(),
        });
    }
    Ok(out)
}

fn case_payload(
    db: &Database,
    case_id: &str,
    coverage: &ExportCoverage,
) -> Result<serde_json::Value, ApiError> {
    let case = db
        .get_case(case_id)?
        .ok_or_else(|| ApiError::new("E_NOT_FOUND", "Dosya bulunamadı."))?;
    let documents = db.list_documents(case_id)?;
    let events = db.list_events(case_id)?;
    let claims = db.list_claims(case_id)?;
    let notes = db.list_notes(case_id)?;
    let tasks = db.list_tasks(case_id, true)?;
    let anchors = db.list_anchors(case_id)?;
    let mut evidence = Vec::new();
    for claim in &claims {
        for link in db.list_evidence_links(&claim.id)? {
            evidence.push(serde_json::json!({
                "claimId": link.claim_id,
                "anchorId": link.source_anchor_id,
                "relation": link.relation,
                "rationale": link.rationale,
            }));
        }
    }
    Ok(serde_json::json!({
        "format": "dim-case-export",
        "version": 1,
        "exportedAt": dim_storage::now_iso(),
        "case": case,
        // Kapsam her çıktıda taşınır: "incelenmedi ≠ temiz".
        "coverage": coverage,
        "documents": documents,
        "events": events,
        "claims": claims,
        "evidenceLinks": evidence,
        "notes": notes,
        "tasks": tasks,
        "anchors": anchors,
    }))
}

/// Dosyanın o anki kapsam raporu (dışa aktarmadan önce arayüzde göstermek için).
#[tauri::command]
pub fn case_coverage(
    state: State<'_, AppState>,
    case_id: String,
) -> Result<ExportCoverage, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(ExportCoverage::from_report(&db.coverage_report(&case_id)?))
}

/// Dosyanın dışa aktarma kayıtları (denetim defteri), en yeni önce.
///
/// Her dışa aktarma yolu kaydı **zaten** yazıyordu (`record_export`, düşen
/// pakette `fail_export`) ama **okuma yolu yoktu**: avukat "bu dosyadan ne
/// çıktı, nereye, hangi özetle, başarılı mı" sorusunu yanıtlayamıyor, başarısız
/// kayıt hiçbir yerde görünmüyordu. Kayıt yalnız `exports` tablosunda kalıyordu.
#[tauri::command]
pub fn exports_list(
    state: State<'_, AppState>,
    case_id: String,
) -> Result<Vec<ExportRow>, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.list_exports(&case_id)?)
}

/// Bir çıktının **kaynak sürüm kalemleri** (şartname §16.3/§433).
///
/// Sicil satırı "hangi belge sürümlerinden üretildi" sorusunu yanıtlar; sürüm
/// silinmişse belge adı/sürüm no `null` döner (kimlik uydurulmaz).
#[tauri::command]
pub fn export_items_list(
    state: State<'_, AppState>,
    export_id: String,
) -> Result<Vec<dim_storage::ExportItemRow>, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.list_export_items(&export_id)?)
}

#[tauri::command]
pub fn export_json(
    state: State<'_, AppState>,
    case_id: String,
    dest_path: String,
) -> Result<ExportView, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    let coverage = ExportCoverage::from_report(&db.coverage_report(&case_id)?);
    // Kaynak izi **yazmadan önce** hesaplanır: doğrulama düşerse dosya da
    // yazılmaz (yarım çıktı + izsiz kayıt olmaz).
    let sources = export_sources(db, &case_id)?;
    let payload = case_payload(db, &case_id, &coverage)?;
    let bytes = serde_json::to_vec_pretty(&payload)
        .map_err(|_| ApiError::new("E_EXPORT", "JSON üretilemedi."))?;
    // Özet **diskten geri okunur**: kayda geçen sha256 dosyanın kendi özetidir.
    let written = write_export(&dest_path, &bytes)?;
    let sha = written.sha256.clone();
    let record = db.record_export(
        &case_id,
        "json",
        Some("dim-case-export@1"),
        &sources,
        "user_selected_path",
        &dest_path,
        &sha,
    )?;
    Ok(ExportView {
        path: dest_path,
        bytes: usize::try_from(written.bytes).unwrap_or(usize::MAX),
        sha256: sha,
        replaced_existing: written.replaced_existing,
        record,
        coverage,
    })
}

#[tauri::command]
pub fn export_csv(
    state: State<'_, AppState>,
    case_id: String,
    dest_path: String,
) -> Result<ExportView, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    // Kapsam bloğu, biçim notu ve üç bölüm (kronoloji + görevler + belge
    // dizini) tek yerde, `dim_storage::build_case_csv` içinde üretilir; hücre
    // politikası (`=`, `+`, `-`, `@`, tam genişlikli karşılıkları, baştaki
    // boşluk/kontrol karakterleri) orada uygulanır — burada ham metin CSV'ye
    // yazılmaz.
    let coverage = ExportCoverage::from_report(&db.coverage_report(&case_id)?);
    let out = dim_storage::build_case_csv(
        &coverage,
        &db.list_events(&case_id)?,
        &db.list_tasks(&case_id, true)?,
        &db.list_documents(&case_id)?,
    );
    let bytes = out.into_bytes();
    // Kaynak izi yazmadan önce: doğrulama düşerse dosya da yazılmaz.
    let sources = export_sources(db, &case_id)?;

    // Özet **diskten geri okunur**: kayda geçen sha256 dosyanın kendi özetidir.
    let written = write_export(&dest_path, &bytes)?;
    let sha = written.sha256.clone();
    let record = db.record_export(
        &case_id,
        "csv",
        Some("case-csv@1"),
        &sources,
        "user_selected_path",
        &dest_path,
        &sha,
    )?;
    Ok(ExportView {
        path: dest_path,
        bytes: usize::try_from(written.bytes).unwrap_or(usize::MAX),
        sha256: sha,
        replaced_existing: written.replaced_existing,
        record,
        coverage,
    })
}

/// DOCX/PDF raporuna eklenen kapsam bölümü: sayım tablosu + uyarı/sınır
/// satırları. Bölüm **ilk** sırada yer alır ki okuyucu içeriğe geçmeden
/// kapsamın sınırını görsün.
fn coverage_section(coverage: &ExportCoverage) -> serde_json::Value {
    let mut rows: Vec<Vec<String>> = vec![vec!["Ölçü".to_string(), "Değer".to_string()]];
    for (label, value) in coverage.rows() {
        rows.push(vec![label.to_string(), value.to_string()]);
    }
    serde_json::json!({
        "heading": "İncelenen kapsam",
        "rows": rows,
        "lines": coverage.lines(),
    })
}

#[tauri::command]
pub fn export_docx(
    state: State<'_, AppState>,
    case_id: String,
    dest_path: String,
) -> Result<ExportView, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    let case = db
        .get_case(&case_id)?
        .ok_or_else(|| ApiError::new("E_NOT_FOUND", "Dosya bulunamadı."))?;
    let events = db.list_events(&case_id)?;
    let claims = db.list_claims(&case_id)?;
    let documents = db.list_documents(&case_id)?;
    let notes = db.list_notes(&case_id)?;
    let tasks = db.list_tasks(&case_id, true)?;
    let coverage = ExportCoverage::from_report(&db.coverage_report(&case_id)?);

    let event_rows: Vec<Vec<String>> = std::iter::once(vec![
        "Tarih".to_string(),
        "Tür".to_string(),
        "Başlık".to_string(),
        "Kesinlik".to_string(),
        "Durum".to_string(),
    ])
    .chain(events.iter().map(|e| {
        vec![
            e.sortable_date
                .clone()
                .unwrap_or_else(|| "bilinmiyor".into()),
            e.date_role.clone(),
            e.title.clone(),
            e.date_precision.clone(),
            e.status.clone(),
        ]
    }))
    .collect();
    let claim_rows: Vec<Vec<String>> =
        std::iter::once(vec!["İddia".to_string(), "Tür".to_string()])
            .chain(
                claims
                    .iter()
                    .map(|c| vec![c.claim_text.clone(), c.claim_kind.clone()]),
            )
            .collect();
    let document_rows: Vec<Vec<String>> = std::iter::once(vec![
        "Belge".to_string(),
        "Tür".to_string(),
        "Durum".to_string(),
    ])
    .chain(documents.iter().map(|d| {
        vec![
            d.display_name.clone(),
            d.document_type.clone(),
            d.status.clone(),
        ]
    }))
    .collect();
    let task_rows: Vec<Vec<String>> = std::iter::once(vec![
        "Görev".to_string(),
        "Tarih".to_string(),
        "Durum".to_string(),
    ])
    .chain(tasks.iter().map(|t| {
        vec![
            t.title.clone(),
            t.user_due_date.clone().unwrap_or_default(),
            t.status.clone(),
        ]
    }))
    .collect();

    let payload = serde_json::json!({
        "title": format!("{} — dosya raporu", case.title),
        "meta": {
            "Dosya": case.title,
            "Esas/referans": case.reference_code.clone().unwrap_or_default(),
            "Tür": case.case_kind,
            "Hassasiyet": case.sensitivity,
            "Oluşturma": case.created_at,
            "Kapsam": coverage.headline(),
        },
        "sections": [
            coverage_section(&coverage),
            {"heading": "Kronoloji", "rows": event_rows},
            {"heading": "İddialar", "rows": claim_rows},
            {"heading": "Belge dizini", "rows": document_rows},
            {"heading": "Görevler", "rows": task_rows},
            {"heading": "Notlar", "lines": notes.iter().map(|n| format!("{}: {}", if n.title.is_empty() { "Not" } else { &n.title }, n.body)).collect::<Vec<_>>()},
        ],
    });

    let mut worker = spawn_worker(WorkerKind::Render)?;
    let bytes = worker.render_report(&payload)?;
    worker.shutdown();
    // Kaynak izi yazmadan önce: doğrulama düşerse dosya da yazılmaz.
    let sources = export_sources(db, &case_id)?;
    // Özet **diskten geri okunur**: kayda geçen sha256 dosyanın kendi özetidir.
    let written = write_export(&dest_path, &bytes)?;
    let sha = written.sha256.clone();
    let record = db.record_export(
        &case_id,
        "docx",
        Some("case-report@1"),
        &sources,
        "user_selected_path",
        &dest_path,
        &sha,
    )?;
    Ok(ExportView {
        path: dest_path,
        bytes: usize::try_from(written.bytes).unwrap_or(usize::MAX),
        sha256: sha,
        replaced_existing: written.replaced_existing,
        record,
        coverage,
    })
}

#[tauri::command]
pub fn export_pdf(
    state: State<'_, AppState>,
    case_id: String,
    dest_path: String,
) -> Result<ExportView, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    let case = db
        .get_case(&case_id)?
        .ok_or_else(|| ApiError::new("E_NOT_FOUND", "Dosya bulunamadı."))?;
    let events = db.list_events(&case_id)?;
    let claims = db.list_claims(&case_id)?;
    let documents = db.list_documents(&case_id)?;
    let notes = db.list_notes(&case_id)?;
    let tasks = db.list_tasks(&case_id, true)?;
    let coverage = ExportCoverage::from_report(&db.coverage_report(&case_id)?);

    let payload = serde_json::json!({
        "title": format!("{} — dosya raporu", case.title),
        "meta": {
            "Dosya": case.title,
            "Esas/referans": case.reference_code.clone().unwrap_or_default(),
            "Tür": case.case_kind,
            "Hassasiyet": case.sensitivity,
            "Oluşturma": case.created_at,
            "Kapsam": coverage.headline(),
        },
        "sections": [
            coverage_section(&coverage),
            {"heading": "Kronoloji", "rows": std::iter::once(vec!["Tarih".to_string(),"Tür".to_string(),"Başlık".to_string(),"Kesinlik".to_string(),"Durum".to_string()]).chain(events.iter().map(|e| vec![e.sortable_date.clone().unwrap_or_else(|| "bilinmiyor".into()), e.date_role.clone(), e.title.clone(), e.date_precision.clone(), e.status.clone()])).collect::<Vec<_>>()},
            {"heading": "İddialar", "rows": std::iter::once(vec!["İddia".to_string(),"Tür".to_string()]).chain(claims.iter().map(|c| vec![c.claim_text.clone(), c.claim_kind.clone()])).collect::<Vec<_>>()},
            {"heading": "Belge dizini", "rows": std::iter::once(vec!["Belge".to_string(),"Tür".to_string(),"Durum".to_string()]).chain(documents.iter().map(|d| vec![d.display_name.clone(), d.document_type.clone(), d.status.clone()])).collect::<Vec<_>>()},
            {"heading": "Görevler", "rows": std::iter::once(vec!["Görev".to_string(),"Tarih".to_string(),"Durum".to_string()]).chain(tasks.iter().map(|t| vec![t.title.clone(), t.user_due_date.clone().unwrap_or_default(), t.status.clone()])).collect::<Vec<_>>()},
            {"heading": "Notlar", "lines": notes.iter().map(|n| format!("{}: {}", if n.title.is_empty() { "Not" } else { &n.title }, n.body)).collect::<Vec<_>>()},
        ],
    });

    let mut worker = spawn_worker(WorkerKind::Render)?;
    let bytes = worker.render_report_pdf(&payload)?;
    worker.shutdown();
    // Kaynak izi yazmadan önce: doğrulama düşerse dosya da yazılmaz.
    let sources = export_sources(db, &case_id)?;
    // Özet **diskten geri okunur**: kayda geçen sha256 dosyanın kendi özetidir.
    let written = write_export(&dest_path, &bytes)?;
    let sha = written.sha256.clone();
    let record = db.record_export(
        &case_id,
        "pdf",
        Some("case-report@1"),
        &sources,
        "user_selected_path",
        &dest_path,
        &sha,
    )?;
    Ok(ExportView {
        path: dest_path,
        bytes: usize::try_from(written.bytes).unwrap_or(usize::MAX),
        sha256: sha,
        replaced_existing: written.replaced_existing,
        record,
        coverage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PackageView {
    /// Açık metin klasörün yolu.
    ///
    /// Şifreli pakette `None`: çekirdek geçici klasörü `.dimpak` içine
    /// paketledikten sonra siler, yani klasör **yoktur**. Silme başarısız
    /// olursa yol yine burada bildirilir (açık metin diskte kaldı) — arayüz
    /// bunu ayrı uyarı olarak yazar.
    pub path: Option<String>,
    pub files: usize,
    pub sha256: String,
    pub record: ExportRow,
    /// Parola verildiyse üretilen şifreli `.dimpak` dosyası.
    pub sealed_path: Option<String>,
    /// Pakete gömülen kapsam bloğu (F11-T06).
    pub coverage: ExportCoverage,
}

/// Devir paketi: dosya metadatası + rapor iskeleti + manifest. Belge baytları
/// pakete otomatik konmaz; kullanıcı maskeli kopyaları ayrıca ekler.
#[tauri::command]
pub fn export_package(
    state: State<'_, AppState>,
    case_id: String,
    dest_dir: String,
    password: Option<String>,
) -> Result<PackageView, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    if dest_dir.trim().is_empty() {
        return Err(ApiError::new("E_PATH", "Paket konumu boş olamaz."));
    }
    // Parola verildiyse **hiçbir şey yazılmadan** doğrulanır. Eski kod parolayı
    // `filter` ile düşürüyordu: kısa parola sessizce yok sayılıyor ve kullanıcı
    // parola yazdığı hâlde **açık metin** klasör alıyordu (doğrudan IPC çağrısı
    // arayüz kapısını atladığı için çekirdek kendi kapısını taşımak zorunda).
    let sealed_password = match password {
        None => None,
        Some(secret) => {
            let chars = secret.chars().count();
            dim_vault::package::check_password(&secret).map_err(|_| {
                ApiError::new(
                    "E_PACKAGE_PASSWORD",
                    &format!(
                        "Paket parolası en az {} karakter olmalı ({chars} yazıldı); paket oluşturulmadı, açık metin klasör de yazılmadı.",
                        dim_vault::package::MIN_PASSWORD_CHARS
                    ),
                )
            })?;
            Some(secret)
        }
    };
    let coverage = ExportCoverage::from_report(&db.coverage_report(&case_id)?);
    let payload = case_payload(db, &case_id, &coverage)?;
    let stamp = time::OffsetDateTime::now_utc()
        .format(&time::format_description::well_known::Rfc3339)
        .unwrap_or_default()
        .replace([':', '-'], "")
        .chars()
        .take(13)
        .collect::<String>();
    let dir = PathBuf::from(dest_dir.trim()).join(format!("DimDevir-{stamp}"));
    if dir.exists() {
        return Err(ApiError::new(
            "E_PACKAGE_EXISTS",
            "Aynı adlı paket klasörü var.",
        ));
    }
    // Ölçülen kusur (2026-11-07): eski kod doğrudan son adda klasör açıp
    // içine dört dosyayı `std::fs::write` ile yazıyordu. Yazmalardan biri
    // düşerse (disk dolması/izin) **yarım paket geçerli adda** kalıyordu:
    // kullanıcı "paket oluşturulamadı" görürken diskte `DimDevir-…` klasörü
    // duruyor, üstelik ikinci denemeyi `E_PACKAGE_EXISTS` kilitliyordu. Artık
    // içerik yanındaki **hazırlık** adına yazılır; ancak dört dosya da
    // tamamlanınca tek `rename` ile son ada geçer. Hata hâlinde hazırlık
    // dizini silinir.
    let staging = dim_storage::atomic::temp_sibling(&dir, "dimtmp");
    if let Err(error) = std::fs::create_dir_all(&staging) {
        return Err(ApiError::from(error));
    }
    // Herhangi bir `?` hatası hazırlık dizinini **siler** (Drop): yarıda kalan
    // hazırlık klasörü diskte kalmaz.
    let staging_guard = StagingGuard::new(staging.clone());

    let case_bytes = serde_json::to_vec_pretty(&payload)
        .map_err(|_| ApiError::new("E_EXPORT", "JSON üretilemedi."))?;
    // Hazırlık dizini içindeki yazmalar da atomik: yarım `case.json` hazırlık
    // dizininde bile kalmaz (silme düşse bile dosya bütün olur).
    dim_storage::atomic::write_atomic(&staging.join("case.json"), &case_bytes)?;
    // Kapsam manifesti: paketin hangi belge/sayfa kapsamıyla üretildiğini yazar
    // (okunabilir markdown). "İncelenmedi ≠ temiz" cümlesi paketin içinde kalır.
    let coverage_md = coverage.markdown(payload["case"]["title"].as_str().unwrap_or("Dosya"));
    dim_storage::atomic::write_atomic(&staging.join("KAPSAM.md"), coverage_md.as_bytes())?;
    let readme = "Dosya İnceleme Masası — devir paketi\n\nBu klasör dosya metadatasını (case.json), inceleme kapsamını (KAPSAM.md)\nve manifest'i taşır. Belge baytları kasa dışına otomatik çıkarılmaz;\npaylaşılacak belgeler için Maskeleme ekranından maskeli kopya üretip bu\nklasöre ekleyin.\n\nKAPSAM.md zorunlu okumadır: hangi belge ve sayfaların gerçekten\nayrıştırıldığını, kaç sayfanın OCR ile okunduğunu ve kaç belgenin hiç\nincelenmediğini yazar. Kapsam dışı içerik \"temiz\" sayılmaz.\n\nBu klasördeki dosyalar açık metindir: parola verilmediyse paket açık metin\nkalır; parola verildiyse klasör `.dimpak` içine şifrelenip silinir.\n";
    dim_storage::atomic::write_atomic(&staging.join("README.txt"), readme.as_bytes())?;

    let files = [
        ("case.json", sha256_file(&staging.join("case.json"))?),
        ("KAPSAM.md", sha256_file(&staging.join("KAPSAM.md"))?),
        ("README.txt", sha256_file(&staging.join("README.txt"))?),
    ];
    let manifest = serde_json::json!({
        "format": "dim-handoff",
        "version": 1,
        "createdAt": dim_storage::now_iso(),
        "coverage": coverage,
        "files": files.iter().map(|(name, hash)| serde_json::json!({"name": name, "sha256": hash})).collect::<Vec<_>>(),
    });
    let manifest_bytes = serde_json::to_vec_pretty(&manifest)
        .map_err(|_| ApiError::new("E_EXPORT", "Manifest üretilemedi."))?;
    // Manifest de doğrulanmış yazımla: kayda geçen özet **dosyadan** okunur.
    let written = dim_storage::atomic::write_atomic_verified(
        &staging.join("manifest.json"),
        &manifest_bytes,
    )?;
    // Son adım: hazırlık dizini tek `rename` ile yerleşir. Hedef bu arada
    // oluştuysa yazma **reddedilir** (mevcut klasörün üzerine yazılmaz).
    if let Err(error) = staging_guard.commit(&dir) {
        return Err(ApiError::new(
            "E_PACKAGE_EXISTS",
            &format!("Paket klasörü yerleştirilemedi: {error}"),
        ));
    }
    let sha = written.sha256;
    // Denetim defterine **gerçek** hedef yazılır: parola verildiyse paket
    // `seal_dir` ile `<klasör>.dimpak` dosyasına dönüşür (aynı ad kuralı burada
    // uygulanır), verilmediyse açık metin klasörü diskte kalır.
    let destination = if sealed_password.is_some() {
        dir.with_extension("dimpak")
    } else {
        dir.clone()
    };
    let record = db.record_export(
        &case_id,
        "package",
        Some("transfer-package@1"),
        &export_sources(db, &case_id)?,
        "user_selected_path",
        &destination.to_string_lossy(),
        &sha,
    )?;

    // Parola verildiyse klasör tek şifreli dosyaya paketlenir; alıcıya kasa
    // anahtarı verilmez, yalnız paket parolası söylenir.
    //
    // Paketleme **çekirdekte** (`dim_vault::package::seal_dir`): zip + şifreleme
    // + açık metin temizliği tek sözleşmede. Eski kod bu adımları burada
    // yapıyordu ve aradaki her `?` hata dönüşünde hedefte **açık metin** klasör
    // (şifreleme adımına kadar da açık metin `.zip`) bırakıyordu: kullanıcı
    // "paket oluşturulamadı" görürken parola verdiği veri şifresiz duruyordu.
    let mut sealed_path = None;
    let mut plaintext_dir = Some(dir.to_string_lossy().to_string());
    if let Some(secret) = sealed_password {
        let sealed = match dim_vault::package::seal_dir(&dir, &secret) {
            Ok(sealed) => sealed,
            Err(error) => {
                // Kayıt **önce** yazıldı (denetlenemeyen aktarım yapılmaz);
                // paket üretilemediyse kayıt `ready` kalamaz — yoksa "paket
                // hazır" der ama ortada dosya olmaz.
                let _ = db.fail_export(&record.id, error.code());
                return Err(match error {
                    dim_vault::VaultError::PlaintextLeft { ref path, .. } => ApiError::new(
                        "E_PACKAGE_PLAINTEXT",
                        &format!(
                            "Paket oluşturulamadı ve açık metin klasörü silinemedi: {} — bu klasörü elle silin.",
                            path.display()
                        ),
                    ),
                    other => ApiError::new(
                        "E_PACKAGE_SEAL",
                        &format!(
                            "Paket oluşturulamadı; açık metin klasörü ve geçici arşiv silindi ({other})."
                        ),
                    ),
                });
            }
        };
        // Silinemediyse yol **bildirilir** (arayüz ayrı uyarı yazar).
        plaintext_dir = sealed
            .leftover_dir
            .map(|path| path.to_string_lossy().to_string());
        sealed_path = Some(sealed.dimpak.to_string_lossy().to_string());
    }

    Ok(PackageView {
        path: plaintext_dir,
        files: files.len(),
        sha256: sha,
        record,
        sealed_path,
        coverage,
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AiOverview {
    pub providers: Vec<ProviderProfileRow>,
    pub runs: Vec<AiRunRow>,
    pub coverage: CoverageReport,
}

#[tauri::command]
pub fn ai_overview(state: State<'_, AppState>, case_id: String) -> Result<AiOverview, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    db.ensure_off_provider()?;
    Ok(AiOverview {
        providers: db.list_provider_profiles()?,
        runs: db.list_ai_runs(&case_id)?,
        coverage: db.coverage_report(&case_id)?,
    })
}

#[tauri::command]
pub fn ai_consent_create(
    state: State<'_, AppState>,
    case_id: String,
    provider_id: String,
    purpose: String,
    document_ids: Vec<String>,
    mask_terms: Option<Vec<String>>,
    mask_plan_id: Option<String>,
) -> Result<TransferConsentRow, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.create_transfer_consent(&NewTransferConsent {
        provider_id,
        case_scope: case_id,
        purpose,
        selected_document_ids: document_ids,
        expires_at: None,
        consent_text_version: "1".into(),
        // Onaylanan maske **onayın parçasıdır**: çalıştırma aynı maskeyi
        // getirmezse çekirdek reddeder (`E_AI_MASK_CHANGED`). Terimler kasaya
        // yazılmaz; onay yalnız maskenin tanım özetine bağlanır.
        mask_terms: mask_terms.unwrap_or_default(),
        mask_plan_id,
    })?)
}

#[tauri::command]
pub fn ai_consent_list(
    state: State<'_, AppState>,
    case_id: String,
) -> Result<Vec<TransferConsentListRow>, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.list_transfer_consents(&case_id)?)
}

#[tauri::command]
pub fn ai_consent_revoke(state: State<'_, AppState>, consent_id: String) -> Result<(), ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    db.revoke_transfer_consent(&consent_id)?;
    Ok(())
}

/// Dosyanın aktarım makbuzları.
///
/// Makbuz yazılıyordu ama **okunamıyordu**: "ne çıktı, nereye, kaç bayt,
/// hangi içerik özetiyle" sorusu yalnız SQL'de kalıyordu. Bu komut denetim
/// kanıtını ekrana taşır; kapsam `ai_runs.case_id` üzerinden kurulur.
#[tauri::command]
pub fn ai_receipt_list(
    state: State<'_, AppState>,
    case_id: String,
) -> Result<Vec<TransferReceiptRow>, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.list_transfer_receipts(&case_id)?)
}

/// **Kaldırıldı (2026-11-14):** eskiden burada `ai_run_start` vardı — hiçbir
/// arayüz tüketicisi olmayan, `ai_runs` satırını `input_manifest_hash:
/// "pending"` ile açan bir komut. İki kusuru vardı: (1) sicile **uydurma**
/// manifest yazıyordu ("pending" bir özet değil), (2) çalıştırma yolu
/// (`ai_run_execute`) maskeyi onayla karşılaştırırken bu komut kapıyı
/// atlıyordu. Tek üretim yolu `ai_run_execute`; ölü yüzey silindi.

#[tauri::command]
pub fn ai_context_items(
    state: State<'_, AppState>,
    run_id: String,
) -> Result<Vec<AiContextItemRow>, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.list_context_items(&run_id)?)
}

#[tauri::command]
pub fn ai_transfer_segments(
    state: State<'_, AppState>,
    run_id: String,
) -> Result<Vec<TransferSegmentRow>, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.list_transfer_segments(&run_id)?)
}

/// Bir çalıştırmanın **görünen** model yanıtı (şartname §06.3 `ai_messages`).
///
/// Yanıt metni bugüne kadar hiçbir yerde saklanmıyordu: yapısal şema hatası
/// alan bir çalıştırmada avukat modelin ne dediğini göremiyordu. Okuma yolu
/// yalnız görünen içeriği döner; özel akıl yürütme alanı yoktur.
#[tauri::command]
pub fn ai_messages_list(
    state: State<'_, AppState>,
    run_id: String,
) -> Result<Vec<dim_storage::AiMessageRow>, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.list_ai_messages(&run_id)?)
}

#[tauri::command]
pub fn ai_candidates_list(
    state: State<'_, AppState>,
    run_id: String,
) -> Result<Vec<AiCandidateRow>, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.list_ai_candidates(&run_id)?)
}

/// F11-T08 — çalıştırmanın **incelenen kapsamı** ve yanıtın **dayanak**
/// durumu. Hesap çekirdekte, okuma anında yapılır: arayüz "sınırlı" işaretini
/// kendi tahminiyle değil, gönderilen segmentlerden ve alıntı raporundan okur.
#[tauri::command]
pub fn ai_answer_basis(
    state: State<'_, AppState>,
    run_id: String,
) -> Result<dim_storage::AnswerBasis, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.answer_basis(&run_id)?)
}

/// F11-T11 — bir çalıştırmanın **saldırı değerlendirmesi**: gönderilen metinde
/// talimat benzeri ifadeler, alıntı raporlarından sahte kaynak sayıları ve
/// şema taşması ihlalleri. Üçü de okuma anında kanıtlarından yeniden sayılır;
/// hiçbiri engel değildir.
#[tauri::command]
pub fn ai_attack_assessment(
    state: State<'_, AppState>,
    run_id: String,
) -> Result<dim_storage::AttackAssessment, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.attack_assessment(&run_id)?)
}

/// F11-T12 — dosya kapsamında **model/prompt sürümü bazında kalite ölçümü**:
/// alıntı hükümlerinden kaynak doğruluğu, son inceleme kararlarından öneri
/// isabeti ve düzeltme emeği. Kayıtlı kanıtlardan okuma anında türetilir;
/// hiçbir satıra damga yazılmaz.
#[tauri::command]
pub fn ai_quality_report(
    state: State<'_, AppState>,
    case_id: String,
) -> Result<dim_storage::AiQualityReport, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.ai_quality_report(&case_id)?)
}

#[tauri::command]
pub fn ai_candidate_promote(
    state: State<'_, AppState>,
    candidate_id: String,
    case_id: String,
) -> Result<String, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.promote_candidate(&candidate_id, &case_id)?)
}

/// Adayı **yazmadan** doğrular (şema + alıntı eşleştirmesi); denetim kaydı
/// oluşturmaz. Kalıcı kayıt `ai_candidate_record` ile yapılır.
#[tauri::command]
pub fn ai_candidate_validate(
    state: State<'_, AppState>,
    run_id: String,
    candidate_type: String,
    payload: String,
) -> Result<CandidateReport, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.validate_ai_candidate(&run_id, &candidate_type, &payload)?)
}

/// Adayı doğrular ve **hesaplanan** durumla kaydeder. Çağıran `valid`
/// yazdıramaz.
#[tauri::command]
pub fn ai_candidate_record(
    state: State<'_, AppState>,
    run_id: String,
    candidate_type: String,
    payload: String,
) -> Result<AiCandidateRow, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.record_ai_candidate(&run_id, &candidate_type, &payload)?)
}

/// Belge yeniden ayrıştırıldıysa adayı güncel metne göre yeniden doğrular.
#[tauri::command]
pub fn ai_candidate_revalidate(
    state: State<'_, AppState>,
    candidate_id: String,
) -> Result<AiCandidateRow, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.revalidate_ai_candidate(&candidate_id)?)
}

#[tauri::command]
pub fn event_sources(
    state: State<'_, AppState>,
    event_id: String,
) -> Result<Vec<EventSourceRow>, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.list_event_sources(&event_id)?)
}

#[tauri::command]
pub fn event_link_source(
    state: State<'_, AppState>,
    event_id: String,
    anchor_id: String,
    relation: String,
) -> Result<EventSourceRow, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.link_event_source(&event_id, &anchor_id, &relation)?)
}

#[tauri::command]
pub fn event_unlink_source(state: State<'_, AppState>, id: String) -> Result<(), ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    db.unlink_event_source(&id)?;
    Ok(())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VaultGcView {
    pub dry_run: bool,
    pub candidates: Vec<dim_storage::GcBlobRow>,
    pub deleted: Vec<dim_storage::GcBlobRow>,
    pub freed_bytes: i64,
    pub missing_files: Vec<String>,
    /// Arada referans doğduğu için **dosyası da korunan** adaylar (`ad: neden`).
    pub kept: Vec<String>,
    /// Dosyası silinemediği için **kaydı da korunan** blob'lar (`ad: neden`).
    pub blocked: Vec<String>,
}

/// Referanssız blob'ları **önce dosya, sonra kayıt** sırasıyla temizler.
///
/// Sıra güvenlik kuralıdır: kayıt önce silinirse dosya silinemezse geriye
/// veritabanında izi olmayan bir dosya kalır ve hiçbir envanter onu göremez
/// (`dim_storage::blob_disk`). Dosyası silinemeyen kayıt **korunur**; sonraki
/// deneme yine aday olur. `State` almaz — bu yüzden doğrudan test edilir.
fn gc_vault_blobs(db: &Database, blob_dir: &Path, dry_run: bool) -> Result<VaultGcView, ApiError> {
    // Aday seçimi, dosya silme ve koşullu kayıt silme **çekirdekte tek yerde**
    // (`dim_storage::gc::collect_orphan_blob_files`): bu katman SQL ya da
    // silme sırası bilmez, yalnız raporu görünüme çevirir.
    let candidates = db.orphan_blob_candidates()?;
    if dry_run {
        return Ok(VaultGcView {
            dry_run: true,
            candidates,
            deleted: Vec::new(),
            freed_bytes: 0,
            missing_files: Vec::new(),
            kept: Vec::new(),
            blocked: Vec::new(),
        });
    }

    let report = db.collect_orphan_blob_files(blob_dir, false)?;
    Ok(VaultGcView {
        dry_run: false,
        candidates,
        deleted: report.deleted,
        freed_bytes: report.freed_bytes,
        missing_files: report.missing_files,
        kept: report.kept_referenced,
        blocked: report.blocked,
    })
}

/// Referanssız blob kayıtlarını (isteğe bağlı olarak dosyalarıyla) temizler.
/// Önce kuru çalıştırma yapılması önerilir; arayüz iki adımlı akış sunar.
#[tauri::command]
pub fn vault_gc(state: State<'_, AppState>, dry_run: bool) -> Result<VaultGcView, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    let vault_path = guard.path.as_ref().ok_or_else(ApiError::vault_locked)?;
    let blob_dir = dim_storage::blob_dir_for_vault(vault_path);
    gc_vault_blobs(db, &blob_dir, dry_run)
}

/// `blobs/` klasörünün disk tarafı envanteri: veritabanında karşılığı olmayan
/// dosyalar, eşikten eski geçici dosyalar, kaydı olup dosyası olmayanlar.
///
/// `dry_run` değilse yalnız **kanıtlı artıklar** silinir (bkz.
/// `dim_storage::blob_disk`); kayıtlara dokunulmaz.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BlobDiskView {
    pub dry_run: bool,
    pub dir_present: bool,
    pub entries: u64,
    pub listed_files: u64,
    pub listed_bytes: i64,
    pub unlisted: Vec<dim_storage::DiskBlobFile>,
    pub unlisted_total: u64,
    pub unlisted_bytes: i64,
    pub stale_temps: Vec<dim_storage::DiskBlobFile>,
    pub stale_temp_total: u64,
    pub stale_temp_bytes: i64,
    pub young_protected: u64,
    pub missing: Vec<String>,
    pub missing_total: u64,
    pub ignored_total: u64,
    pub truncated: bool,
    pub db_total: i64,
    pub db_orphans: i64,
    pub db_orphan_bytes: i64,
    pub removed: Vec<dim_storage::DiskBlobFile>,
    pub freed_bytes: i64,
    pub kept_listed: Vec<String>,
    pub errors: Vec<String>,
    /// Yaş eşiği (saniye) — arayüz sayıyı çekirdekten okur, kopyalamaz.
    pub min_age_seconds: i64,
    /// Listelerin üst sınırı (kırpma gizlenmez) — arayüz kendi sayısını uydurmaz.
    pub list_limit: u32,
}

fn blob_disk_view(db: &Database, blob_dir: &Path, dry_run: bool) -> Result<BlobDiskView, ApiError> {
    let min_age_seconds = dim_storage::DEFAULT_MIN_AGE_SECS;
    let now = SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX));
    let scan = db.scan_blob_dir(blob_dir, min_age_seconds, now)?;
    // Silme kararı **taze taramayla** verilir; kuru çalıştırma raporu yalnız
    // planı gösterir.
    let sweep = if dry_run {
        dim_storage::BlobDiskSweep::planned_only(&scan)
    } else {
        db.sweep_blob_orphans(blob_dir, false, min_age_seconds)?
    };
    Ok(BlobDiskView {
        dry_run,
        dir_present: scan.dir_present,
        entries: scan.entries,
        listed_files: scan.listed_files,
        listed_bytes: scan.listed_bytes,
        unlisted: scan.unlisted,
        unlisted_total: scan.unlisted_total,
        unlisted_bytes: scan.unlisted_bytes,
        stale_temps: scan.stale_temps,
        stale_temp_total: scan.stale_temp_total,
        stale_temp_bytes: scan.stale_temp_bytes,
        young_protected: scan.young_protected,
        missing_total: scan.missing_total,
        missing: scan.missing,
        ignored_total: scan.ignored_total,
        truncated: scan.truncated,
        db_total: scan.db_total,
        db_orphans: scan.db_orphans,
        db_orphan_bytes: scan.db_orphan_bytes,
        removed: sweep.removed,
        freed_bytes: sweep.freed_bytes,
        kept_listed: sweep.kept_listed,
        errors: sweep.errors,
        min_age_seconds,
        list_limit: u32::try_from(dim_storage::MAX_DISK_LIST).unwrap_or(u32::MAX),
    })
}

#[tauri::command]
pub fn vault_blob_disk_sweep(
    state: State<'_, AppState>,
    dry_run: bool,
) -> Result<BlobDiskView, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    let vault_path = guard.path.as_ref().ok_or_else(ApiError::vault_locked)?;
    let blob_dir = dim_storage::blob_dir_for_vault(vault_path);
    blob_disk_view(db, &blob_dir, dry_run)
}

/// Parolayı değiştirir. Yalnız parola yuvası yeniden sarılır; ana anahtar ve
/// veritabanı anahtarı değişmez, açık oturum ve kurtarma anahtarı geçerli kalır.
#[tauri::command]
pub fn vault_change_password(
    state: State<'_, AppState>,
    old_password: String,
    new_password: String,
) -> Result<(), ApiError> {
    let guard = state.lock();
    let path = guard.path.as_ref().ok_or_else(ApiError::vault_locked)?;
    VaultFile::change_password(path, &old_password, &new_password)?;
    Ok(())
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RedactRegionInput {
    pub page_index: u32,
    pub rect: [f64; 4],
}

/// Kullanıcının sayfa üzerinde seçtiği bölgeleri gerçekten kaldırır ve yeni
/// sürüm olarak kaydeder. Doğrulama geçmezse hiçbir çıktı yazılmaz.
#[tauri::command]
pub fn citation_meaning_review(
    state: State<'_, AppState>,
    check_id: String,
    review: String,
    note: String,
) -> Result<CitationCheckRow, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.review_citation_meaning(&check_id, &review, &note)?)
}

#[tauri::command]
pub fn citation_context(
    state: State<'_, AppState>,
    check_id: String,
    radius: Option<u32>,
) -> Result<CitationContext, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    let radius = radius.unwrap_or(120).clamp(10, 500);
    Ok(db.citation_context(&check_id, radius as usize)?)
}

#[tauri::command]
pub fn provider_api_profile_save(
    state: State<'_, AppState>,
    endpoint: String,
    model: String,
) -> Result<ProviderProfileRow, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    Ok(db.register_api_profile(&endpoint, &model)?)
}

/// API anahtarının **nereden** okunacağını bildirir: OS güvenli deposu
/// (macOS Anahtar Zinciri) → `DIM_API_KEY`. Anahtarın **kendisi dönmez**
/// (INV-11); ekran yalnız kaynağı ve var olup olmadığını yazar.
#[tauri::command]
pub fn ai_secret_status() -> Result<dim_providers::secret::ApiKeyStatus, ApiError> {
    Ok(dim_providers::secret::status_default()?)
}

/// Anahtarı **OS güvenli deposuna** yazar. Düz metin dosya, tablo veya Denetim
/// kaydı yazılmaz; değer geri okunup ekrana verilmez, yalnız istek başlığında
/// kullanılır. OS deposu yoksa `E_AI_SECRET_UNSUPPORTED` döner — sessizce
/// başka yere yazılmaz.
#[tauri::command]
pub fn ai_secret_store(api_key: String) -> Result<dim_providers::secret::ApiKeyStatus, ApiError> {
    Ok(dim_providers::secret::store_key(
        &dim_providers::secret::os_store(),
        &api_key,
    )?)
}

/// Kayıtlı anahtarı OS güvenli deposundan siler (idempotent). Ortam değişkeni
/// varsa anahtar yine okunur; ekran hangi kaynağa düştüğünü yazar.
#[tauri::command]
pub fn ai_secret_clear() -> Result<dim_providers::secret::ApiKeyStatus, ApiError> {
    Ok(dim_providers::secret::clear_key(
        &dim_providers::secret::os_store(),
    )?)
}

#[tauri::command]
pub fn ai_consent_preview(
    state: State<'_, AppState>,
    case_id: String,
    document_ids: Vec<String>,
    mask_terms: Option<Vec<String>>,
    mask_plan_id: Option<String>,
) -> Result<ConsentPreview, ApiError> {
    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    // Önizleme **gönderilecek metni** göstermeli: `ai_run_execute` maskeyi
    // uygulayıp maskeli metni gönderdiği için maskesiz önizleme yanlış olurdu.
    // Plan köprüsü gönderimle **aynı** çekirdek kapısından geçer (terim
    // türetimi + kapsam denetimi); türetilemeyen plan burada da hata verir.
    let mut terms = mask_terms.unwrap_or_default();
    let mut plan: Option<(String, String)> = None;
    if let Some(plan_id) = mask_plan_id.as_deref() {
        let derived = db.outbound_terms_from_plan(&case_id, plan_id)?;
        terms.extend(derived.terms);
        plan = Some((derived.plan_id, derived.document_version_id));
    }
    let plan_ref = plan
        .as_ref()
        .map(|(plan_id, version)| (plan_id.as_str(), version.as_str()));
    Ok(db.consent_preview_masked(&case_id, &document_ids, &terms, plan_ref)?)
}

/// Onaylı aktarımı **gerçekten** yürütür. Gönderilecek içerik **onayın belge
/// listesinden** çözülür — çağıranın verdiği listeden değil; böylece onay
/// sonradan sessizce genişletilemez. Görev türü de **çağırandan alınmaz**:
/// onayın amacından çekirdekte türetilir (tanınmayan amaçta `E_AI_PURPOSE`).
/// Gönderim öncesi `ai_context_items` (hangi sürüm, kaç bayt), başarılı
/// gönderimden sonra `transfer_receipts` (hedef, çıkan baytların sha256'sı)
/// yazılır. Onay yoksa, kapsam boşsa veya profil tanımlı değilse çağrı hiç
/// kurulmaz.
#[tauri::command]
pub fn ai_run_execute(
    state: State<'_, AppState>,
    case_id: String,
    provider_id: String,
    consent_id: String,
    mask_terms: Option<Vec<String>>,
    mask_plan_id: Option<String>,
    // F11-T08 — soru-cevap: soru metni. Yalnız `soru` amacındaki onayla
    // kullanılır; başka görevde verilirse açıkça reddedilir (`E_AI_QUESTION`),
    // sessizce yok sayılmaz.
    question: Option<String>,
) -> Result<AiCandidateRow, ApiError> {
    use sha2::{Digest, Sha256};

    let guard = state.lock();
    let db = guard.db.as_ref().ok_or_else(ApiError::vault_locked)?;
    // Görev türü **onaydan** türetilir; soru doğrulaması görev türüne bağlı
    // olduğu için onay burada okunur (çalıştırma `start_ai_run`da yeniden
    // doğrulanır — bu okuma yalnız soru kapısı içindir).
    let consent = db
        .get_transfer_consent(&consent_id)?
        .ok_or_else(|| ApiError::new("E_AI_CONSENT", "Aktarım onayı bulunamadı."))?;
    if consent.case_scope != case_id {
        return Err(ApiError::new(
            "E_AI_CONSENT",
            "Aktarım onayı bu dosyaya ait değil.",
        ));
    }
    let task_type = dim_storage::purpose_task_type(consent.purpose.trim()).ok_or_else(|| {
        ApiError::new(
            "E_AI_PURPOSE",
            &format!(
                "Aktarım onayı tanınmayan amaç taşıyor: «{}»",
                consent.purpose
            ),
        )
    })?;
    let question = dim_storage::normalize_ai_question(task_type, question.as_deref())?;
    // Varış yeri **seçili** profilden okunur: eski davranış "ilk api profili"ni
    // kullanıyordu, yani onay başka bir sağlayıcıya ait olsa da içerik o profile
    // gidebiliyordu. Bu yürütme yolu yalnız API profilini taşır; başka tür
    // seçilirse sessizce başka yere göndermek yerine açıkça reddedilir.
    let profile = db
        .list_provider_profiles()?
        .into_iter()
        .find(|p| p.id == provider_id)
        .ok_or_else(|| ApiError::new("E_AI_PROVIDER", "Sağlayıcı profili bulunamadı."))?;
    if profile.provider_type != "api" {
        return Err(ApiError::new(
            "E_AI_PROVIDER",
            &format!(
                "«{}» API profili değil; bu sürümde yalnız API aktarımı yürütülebilir.",
                profile.adapter_id
            ),
        ));
    }
    let (endpoint, model) = db
        .api_destination(&provider_id)?
        .ok_or_else(|| ApiError::new("E_AI_OFF", "API profili tanımlı değil."))?;
    let scope = db.consent_scope_segments(&case_id, &consent_id)?;
    if scope.segments.is_empty() {
        return Err(ApiError::new(
            "E_AI_UNSUPPORTED",
            &format!(
                "Gönderilecek ayrıştırılmış metin yok.{}",
                scope_skip_note(&scope.skipped)
            ),
        ));
    }

    // Anahtar yoksa **hiçbir şey denenmez**: ne çalıştırma kaydı ne de makbuz
    // açılır. Eski davranış onayı tüketiyor, "denendi" makbuzu yazıyor ve
    // ardından "sağlayıcı desteklenmiyor" diyordu — oysa hiçbir bayt çıkmadı.
    let key_status = dim_providers::secret::status_default()?;
    if !key_status.present {
        let hint = key_status.note.as_deref().unwrap_or(
            "Sağlayıcılar ekranından anahtarı OS güvenli deposuna kaydedin ya da \
             DIM_API_KEY ortam değişkenini tanımlayın.",
        );
        return Err(ApiError::new(
            "E_AI_NO_KEY",
            &format!("API anahtarı tanımlı değil; hiçbir şey gönderilmedi. {hint}"),
        ));
    }

    let mut hasher = Sha256::new();
    for segment in &scope.segments {
        hasher.update(segment.segment_id.as_bytes());
        hasher.update(segment.text.as_bytes());
    }
    let manifest: String = hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();

    // Karartma planı köprüsü (F13 → F11): planda **terim saklanmaz**, yalnız
    // bölge geometrisi vardır; terimler çekirdekte bölgeyle kesişen metin
    // bloklarından türetilir. Plan bu onayın kapsamındaki bir belgeye ait
    // değilse hiçbir şey gönderilmez (başka dosyanın bölgeleriyle maskeleme
    // yapılmaz). Türetilemeyen bölge **maskesiz gönderilmez**: hata döner.
    let mut mask_list = mask_terms.unwrap_or_default();
    let plan_mask = match mask_plan_id.as_deref() {
        Some(plan_id) => {
            let derived = db.outbound_terms_from_plan(&case_id, plan_id)?;
            if !scope
                .documents
                .iter()
                .any(|document| document.document_version_id == derived.document_version_id)
            {
                return Err(ApiError::new(
                    "E_MASK_PLAN_SCOPE",
                    "Seçilen karartma planı bu onayın kapsamındaki bir belgeye ait değil; \
                     hiçbir şey gönderilmedi.",
                ));
            }
            mask_list.extend(derived.terms.clone());
            Some(derived)
        }
        None => None,
    };

    let run = db.start_ai_run(
        &case_id,
        &NewAiRun {
            provider_id,
            model_snapshot: model.clone(),
            input_manifest_hash: manifest,
            prompt_version: "1".to_string(),
            output_schema_version: "candidate.v1".to_string(),
            consent_id,
            // Onay maskeye bağlıdır: gönderilecek maskeyi **çekirdek** denetler
            // (plandan türetilen terimler dâhil). Fark varsa süreç başlamaz.
            mask_terms: mask_list.clone(),
        },
    )?;

    // F11-T08 — soru, çalıştırmanın **user** mesajı olarak sicile yazılır
    // (şema v1 `ai_messages.role` zaten `user` taşır). Yazılamazsa hiçbir
    // bayt çıkmaz: "neyi sorduk" kaydı olmayan bir soru-cevap denetlenemez.
    if let Some(text) = question.as_deref() {
        if let Err(error) = db.record_ai_message(&run.id, "user", text, &[], "visible") {
            let report = serde_json::json!({"error": "question_record_failed"}).to_string();
            let _ = db.finish_ai_run(&run.id, "failed", &report);
            return Err(error.into());
        }
    }

    // Gönderimden **önce** sicil: hangi sürümün kaç baytı çıkıyor. Yazılamazsa
    // hiçbir şey gönderilmez (denetlenemeyen aktarım yapılmaz).
    // Soru, koşunun **user** mesajıdır (F11-T08): yanıt kartı "neyi sordum"
    // sorusunu uydurmadan yanıtlar. Yazılamazsa çalıştırma başarısız kapanır —
    // sorusuz bir "soru-cevap" sicile geçmez.
    // Segment düzeyinde gönderim sicili + maske (şartname §737: «Her gönderim
    // segmenti, gönderilen metin/hash, maskeleme dönüşüm sürümü ve özgün
    // Unicode aralıklarına eşleme taşır»). Metin çağırandan **alınmaz**:
    // çekirdek kasadan okur, maskeyi kendisi uygular ve gönderilecek metni
    // geri döndürür — kayıt ile gönderim ayrışamaz. Sicil yazılamazsa hiçbir
    // bayt çıkmaz.
    let outbound_refs: Vec<dim_storage::OutboundSegmentRef> = scope
        .segments
        .iter()
        .map(|segment| dim_storage::OutboundSegmentRef {
            segment_id: segment.segment_id.clone(),
            document_version_id: segment.document_version_id.clone(),
        })
        .collect();
    let mask = if mask_list.is_empty() {
        None
    } else {
        Some(dim_storage::OutboundMask { terms: mask_list })
    };
    let outbound_record = match db.record_outbound_segments(&run.id, &outbound_refs, mask.as_ref())
    {
        Ok(record) => record,
        Err(error) => {
            let report = serde_json::json!({"error": "transfer_segment_record_failed"}).to_string();
            let _ = db.finish_ai_run(&run.id, "failed", &report);
            return Err(error.into());
        }
    };
    // Plan köprüsü kullanıldıysa denetim kaydı: **terim değil**, plan kimliği
    // ve ölçüm yazılır (terimler kasaya hiç girmez).
    if let Some(derived) = &plan_mask {
        db.append_audit(
            "ai_run",
            Some(&run.id),
            "mask_plan",
            "local-user",
            &serde_json::json!({
                "planId": derived.plan_id,
                "terms": derived.terms.len(),
                "regions": derived.regions_total,
                "regionsUsed": derived.regions_used,
                "blocks": derived.blocks,
                "shortSkipped": derived.short_skipped,
            }),
        )?;
    }
    // Gönderilen bayt **maskeli** metinden sayılır: makbuz ve bağlam satırı
    // kasadan çıkan gerçek boyutu yazar (maskesiz boyut değil).
    let outbound_bytes_for = |version_id: &str| -> i64 {
        outbound_record
            .segments
            .iter()
            .filter(|segment| segment.document_version_id == version_id)
            .map(|segment| i64::try_from(segment.text.len()).unwrap_or(i64::MAX))
            .sum()
    };
    let items: Vec<NewAiContextItem> = scope
        .documents
        .iter()
        .map(|document| NewAiContextItem {
            document_version_id: document.document_version_id.clone(),
            source_anchor_id: None,
            inclusion_reason: "onaylanan belge".to_string(),
            bytes_sent: outbound_bytes_for(&document.document_version_id),
            // Gerçek segment kimlikleri: `ai_context_items.segment_ids` eskiden
            // hep '[]' yazılıyordu — belge satırı hangi blokların gittiğini
            // söylemiyordu.
            segment_ids: scope
                .segments
                .iter()
                .filter(|segment| segment.document_version_id == document.document_version_id)
                .map(|segment| segment.segment_id.clone())
                .collect(),
        })
        .collect();
    if let Err(error) = db.record_context_items(&run.id, &items) {
        let report = serde_json::json!({"error": "context_record_failed"}).to_string();
        let _ = db.finish_ai_run(&run.id, "failed", &report);
        return Err(error.into());
    }

    // Model **hangi alanları** üreteceğini bilmeli: somut şema, doğrulayıcının
    // kendi alan tablosundan üretilir (tek kaynak). Görev türü tanınmıyorsa
    // boş kalır; aday yine kanıtıyla kaydedilir (tahmin yok).
    let candidate_instructions = dim_storage::task_candidate_kind(&run.task_type)
        .and_then(dim_storage::candidate_output_instructions)
        .unwrap_or_default();
    let request = AiRequest {
        case_id,
        // Görev türü **satırdan** okunur: `start_ai_run` onu onayın amacından
        // türetip yazdı; çağıranın ayrı bir iddiası yok.
        task_type: run.task_type.clone(),
        prompt_version: "1".to_string(),
        output_schema_version: "candidate.v1".to_string(),
        instructions: candidate_instructions,
        question: question.clone(),
        segments: outbound_record
            .segments
            .iter()
            .map(|segment| ContextSegment {
                segment_id: segment.segment_id.clone(),
                text: segment.text.clone(),
                // Alıntının bağlanacağı **opak** belge sürümü kimliği; içerik
                // değil. Model bunu quotes[].documentVersionId olarak yazar.
                document_version_id: Some(segment.document_version_id.clone()),
            })
            .collect(),
    };
    let outbound = request.outbound_bytes();
    let bytes = outbound;
    // Gönderilen **metnin** özeti: bayt sayısı değil, içerik parmak izi.
    let mut outbound_hasher = Sha256::new();
    for segment in &request.segments {
        outbound_hasher.update(segment.segment_id.as_bytes());
        outbound_hasher.update(segment.text.as_bytes());
    }
    let outbound_hash: String = outbound_hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let mut provider = ApiProvider::new(&endpoint, &model)?;
    // Makbuz **deneme anında** açılır: gönderim düşse de "denendi" sicilde
    // kalır. Aksi hâlde zaman aşımına düşen bir aktarımın hiçbir izi olmazdı —
    // içerik çıkmış olabilir. Makbuz yazılamazsa aktarım **hiç başlamaz**.
    let attempt = match db.begin_transfer_receipt(
        &run.id,
        &destination_label(&endpoint, &model),
        &outbound_hash,
        i64::try_from(outbound_record.segments.len()).unwrap_or(i64::MAX),
        i64::try_from(bytes).unwrap_or(i64::MAX),
    ) {
        Ok(id) => id,
        Err(error) => {
            let report = serde_json::json!({"error": "receipt_not_recorded"}).to_string();
            let _ = db.finish_ai_run(&run.id, "failed", &report);
            return Err(error.into());
        }
    };
    let outbound_ref_ids: Vec<String> = request
        .segments
        .iter()
        .map(|segment| segment.segment_id.clone())
        .collect();
    let candidate = match provider.propose(&request) {
        Ok(candidate) => candidate,
        Err(error) => {
            // Düşen deneme makbuzu **failed** olarak kapanır: "denendi,
            // gönderilemedi". Makbuz kapanmazsa `attempted` kalır — ikisi de
            // "gönderildi" demek değildir.
            let finalized = db.finish_transfer_receipt(&attempt, "failed");
            // Görünen yanıt **geldiyse kaybolmaz**: şema hatası, modelin ne
            // dediğini buharlaştırmaz (şartname §06.3 `ai_messages`). Yanıt
            // yazılamazsa rapor `not_recorded` yazar — sessiz yutma yok.
            let answer_state = match &error {
                dim_providers::ProviderError::SchemaAnswer(text) => {
                    if db
                        .record_ai_message(
                            &run.id,
                            "assistant",
                            text,
                            &outbound_ref_ids,
                            "unparsed",
                        )
                        .is_ok()
                    {
                        "recorded"
                    } else {
                        "not_recorded"
                    }
                }
                _ => "none",
            };
            let report = serde_json::json!({
                "error": error.code(),
                "receipt": if finalized.is_ok() { "failed" } else { "not_finalized" },
                "answer": answer_state,
            })
            .to_string();
            db.finish_ai_run(&run.id, "failed", &report)?;
            if answer_state == "recorded" {
                return Err(ApiError::new(
                    "E_AI_SCHEMA",
                    "Modelin yanıtı beklenen yapısal şemaya uymuyor; görünen yanıt \
                     “Model yanıtı” kartına kaydedildi. Yanıtı inceleyip yeniden deneyin.",
                ));
            }
            return Err(error.into());
        }
    };
    // Görünen yanıt adaydan **önce** yazılır: aday yazımı düşse de modelin ne
    // dediği kaybolmaz.
    if let Err(error) = db.record_ai_message(
        &run.id,
        "assistant",
        &candidate.visible_content,
        &outbound_ref_ids,
        "visible",
    ) {
        // İçerik **çıktı**: makbuz `attempted` bırakılmaz, gönderim gerçeği yazılır.
        let finalized = db.finish_transfer_receipt(&attempt, "dispatched");
        let report = serde_json::json!({
            "error": "answer_not_recorded",
            "receipt": if finalized.is_ok() { "dispatched" } else { "not_finalized" },
        })
        .to_string();
        let _ = db.finish_ai_run(&run.id, "failed", &report);
        return Err(error.into());
    }
    // İçerik çıktı: makbuz `dispatched` olarak kapanır. Kapanmazsa çalıştırma
    // `partial` yazılır — "gönderildi ama sicili yok" sessizce başarı sayılmaz.
    let receipt = db.finish_transfer_receipt(&attempt, "dispatched");
    let payload = serde_json::to_string(&candidate.payload).unwrap_or_else(|_| "{}".to_string());
    let row = db.record_ai_run_candidate(&run.id, &payload)?;
    let report = serde_json::json!({
        "segments": scope.segments.len(),
        "documents": scope.documents.len(),
        "bytes": bytes,
        "receipt": if receipt.is_ok() { "dispatched" } else { "not_finalized" },
    })
    .to_string();
    db.finish_ai_run(
        &run.id,
        if receipt.is_ok() {
            "succeeded"
        } else {
            "partial"
        },
        &report,
    )?;
    Ok(row)
}

/// Makbuzda görünen hedef etiketi: uç noktanın **yalnız ana makinesi** ve
/// model. Yol, sorgu ve anahtar yazılmaz (sır makbuza sızmasın).
fn destination_label(endpoint: &str, model: &str) -> String {
    let host = endpoint
        .trim()
        .trim_start_matches("https://")
        .split(['/', '?', '#'])
        .next()
        .unwrap_or_default();
    format!("{host} · {model}")
}

/// Kapsam dışı kalan belgeleri **okunur** tek cümleye çevirir; sessiz atlama yok.
fn scope_skip_note(skipped: &[dim_storage::ScopeSkip]) -> String {
    if skipped.is_empty() {
        return String::new();
    }
    let mut not_parsed = 0usize;
    let mut empty_text = 0usize;
    let mut missing = 0usize;
    for skip in skipped {
        match skip.reason.as_str() {
            "not_parsed" => not_parsed += 1,
            "empty_text" => empty_text += 1,
            _ => missing += 1,
        }
    }
    let mut parts = Vec::new();
    if not_parsed > 0 {
        parts.push(format!("{not_parsed} belge ayrıştırılmamış"));
    }
    if empty_text > 0 {
        parts.push(format!("{empty_text} belgede metin yok"));
    }
    if missing > 0 {
        parts.push(format!("{missing} belge kapsam dışı (bulunamadı)"));
    }
    format!(" Gönderilmeyen: {}.", parts.join(", "))
}

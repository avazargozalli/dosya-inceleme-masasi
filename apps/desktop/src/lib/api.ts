import { invoke } from "@tauri-apps/api/core";

import { t } from "./i18n";
import { DEFAULT_OCR_LANG } from "./ocr";
import type { ReviewTargetInput } from "./reviewTarget";

export type ApiError = { code: string; message: string; retryable: boolean };

export type CreateVaultResult = { vaultPath: string; recoveryKey: string; vaultId: string };

export type VaultInfo = {
  vaultPath: string;
  vaultId: string;
  version: number;
  createdAtUnix: number;
  locked: boolean;
  schemaVersion: number;
};

export type VaultStatus = {
  unlocked: boolean;
  vaultPath: string | null;
  vaultId: string | null;
  schemaVersion: number | null;
  preUpdateBackup: string | null;
};

/**
 * Teşhis (REQ-033): **çalışan ikilinin** sürümü, IPC protokol sürümü ve platform.
 * Hassas veri taşımaz — dosya yolu, kasa kimliği veya kullanıcı bilgisi yoktur.
 * Kasa kilitliyken de okunur (kasa durumu gerektirmez).
 */
export type SystemInfo = {
  appVersion: string;
  protocolVersion: number;
  platform: string;
};

/** Kasanın yanında bulunan güncelleme öncesi yedek (F16-T03). */
export type PreUpdateBackup = {
  fileName: string;
  claimedVersion: number;
  verifiedVersion: number | null;
  sizeBytes: number;
  modifiedAt: string | null;
  problem: string | null;
  usable: boolean;
  nameMismatch: boolean;
};

export type RollbackResult = {
  backupFile: string;
  restoredVersion: number;
  resumedVersion: number;
  safetyCopy: string;
};

/** İş kuyruğu (F03-T07/T08): durum sayımı; içerik/dosya adı taşımaz. */
export type JobStateCount = {
  state: string;
  count: number;
};

export type JobQueueSummary = {
  total: number;
  byState: JobStateCount[];
  dueNow: number;
  oldestQueuedAt: string | null;
  blockedByDependency: number;
};

export type JobRow = {
  id: string;
  jobType: string;
  scope: string;
  caseId: string | null;
  state: string;
  priority: number;
  attemptCount: number;
  maxAttempts: number;
  progress: number;
  /**
   * Canlı aşama adı (`start`, `open`, `pages`, `store`) — 0022. İş yürümüyorsa
   * `null`. Aşama adı protokol adıdır; serbest metin taşımaz.
   */
  progressStage: string | null;
  /** Aşamada sayılan birim (biten sayfa); toplam bilinmiyorsa `null`. */
  progressDone: number | null;
  /** Aşamanın toplam birimi (belge sayfası); bilinmiyorsa `null`. */
  progressTotal: number | null;
  nextRunAt: string | null;
  leaseOwner: string | null;
  leaseUntil: string | null;
  cancelRequestedAt: string | null;
  errorCode: string | null;
  /** `blocked` durumunda engel nedeni (parola, bağımlılık, kota). */
  blockedReason: string | null;
  createdAt: string;
  updatedAt: string;
  completedAt: string | null;
};

/**
 * `job_retry` görünümü: işin **gerçekten** yeniden çalıştırılıp
 * çalıştırılmadığını taşır (`started`). `started=false` iken neden
 * `skipped` alanındadır ve arayüz "çalışıyor" görüntüsü üretmez.
 */
export type JobRetryView = {
  job: JobRow;
  started: boolean;
  skipped: string | null;
  versionId: string | null;
  applied: {
    ocr: boolean;
    ocrLang: string;
    textEncoding: string;
    /** Ayarlar iş satırından geri yüklendi mi? `false` = kayıt yok, varsayılan. */
    restored: boolean;
  } | null;
};

export type JobQueueView = {
  summary: JobQueueSummary;
  jobs: JobRow[];
};

export type JobRecovery = {
  interrupted: number;
  requeued: number;
  failed: number;
  canceled: number;
  interruptedJobIds: string[];
};

export type JobCancelResult = {
  outcome: "canceled" | "requested";
  job: JobRow;
  /** Yürüyen ayrıştırma süreci gerçekten durduruldu mu (§17.5). */
  workerStopped: boolean;
};

export type CaseRow = {
  id: string;
  title: string;
  caseKind: "review" | "reference_archive";
  referenceCode: string | null;
  jurisdictionLabel: string | null;
  practiceArea: string | null;
  status: "active" | "archived" | "deleted";
  sensitivity: "normal" | "high" | "client_confidential";
  defaultAiPolicy: "off" | "local_only" | "cli_allowed" | "api_allowed";
  archivedAt: string | null;
  retentionHold: boolean;
  createdAt: string;
  updatedAt: string;
  rowVersion: number;
};

export type NewCaseInput = {
  title: string;
  caseKind: "review" | "reference_archive";
  referenceCode: string | null;
  jurisdictionLabel: string | null;
  practiceArea: string | null;
  sensitivity: CaseRow["sensitivity"];
  defaultAiPolicy: CaseRow["defaultAiPolicy"];
};

export type DocumentRow = {
  id: string;
  caseId: string;
  displayName: string;
  documentType: string;
  status: string;
  currentVersionId: string | null;
  declaredDocumentDate: string | null;
  createdAt: string;
  updatedAt: string;
  rowVersion: number;
};

export type DocumentVersionRow = {
  id: string;
  documentId: string;
  caseId: string;
  versionNo: number;
  blobId: string;
  originalSha256: string;
  byteSize: number;
  detectedMime: string;
  importedAt: string;
};

export type PageBlock = {
  start: number;
  end: number;
  bbox?: [number, number, number, number] | null;
  lines?: [number, number, number, number][];
  /** Yapısal motorlarda paragraf/bölüm yolu (`Kira › Ödeme · p/4`). */
  path?: string | null;
  /** `heading`, `paragraph`, `table`, `header`, `footer`, `annotation`. */
  kind?: string | null;
};

export type PageRow = {
  id: string;
  segmentId: string | null;
  pageIndex: number;
  text: string;
  textOrigin: string;
  qualityFlags: string;
  width: number | null;
  height: number | null;
  /** Gösterim döndürmesi; koordinatlar döndürme öncesi uzaydadır. */
  rotation: number;
  /** `unrotated_cropbox_points`, `image_pixels`, `structure` veya null. */
  coordinateSpace: string | null;
  /** PDF `/PageLabels` basılı etiketi (`iv`, `A-12`); tanımsızsa null. */
  pageLabel: string | null;
  /** Blok aralıkları ve kutuları; kutu yoksa boş dizi. */
  blocks: PageBlock[];
};

export type DocumentPages = {
  parseRun: {
    id: string;
    documentVersionId: string;
    status: string;
    engine: string;
    engineVersion: string;
    pagesProcessed: number;
    warnings: string;
    createdAt: string;
  };
  pages: PageRow[];
};

export type CoverageReport = {
  documents: number;
  versions: number;
  parseRuns: number;
  pages: number;
  ocrPages: number;
  segments: number;
  emptyPages: number;
  unparsedDocuments: number;
  /** Güncel sürümü ayrıştırılmış ama hiçbir sayfasında okunabilir metin yok. */
  documentsWithoutText: number;
  failedParseRuns: number;
};

/// Dışa aktarma çıktısına gömülen kapsam bloğu (F11-T06). Sayılar çekirdekten
/// gelir; arayüz yeniden hesaplamaz.
export type ExportCoverage = {
  documents: number;
  versions: number;
  parseRuns: number;
  pages: number;
  textPages: number;
  ocrPages: number;
  segments: number;
  emptyPages: number;
  unparsedDocuments: number;
  /** Güncel sürümü ayrıştırılmış ama hiçbir sayfasında okunabilir metin yok. */
  documentsWithoutText: number;
  failedParseRuns: number;
  complete: boolean;
  warnings: string[];
  statement: string;
  generatedAt: string;
};

export type ProviderProfileRow = {
  id: string;
  providerType: string;
  adapterId: string;
  executionEnvironment: string;
  policyVersion: string;
  /** Varış yeri kimliği (uç nokta + model özeti dahil) — onayınkiyle aynı kural. */
  providerSnapshot: string;
};

/** API anahtarının gerçekten okunduğu yer. */
export type SecretTarget = "os_keychain" | "env_var" | "missing";

/** Anahtarın durumu. **Anahtar değeri bu tipte taşınmaz** (INV-11). */
export type ApiKeyStatus = {
  target: SecretTarget;
  present: boolean;
  /** OS deposu bu makinede kullanılabilir mi? `false` ise `note` nedenini yazar. */
  osStoreAvailable: boolean;
  note: string | null;
};

export type AiRunRow = {
  id: string;
  caseId: string;
  taskType: string;
  providerId: string | null;
  modelSnapshot: string;
  status: string;
  usageReport: string;
  createdAt: string;
  completedAt: string | null;
};

export type TransferConsentRow = {
  id: string;
  providerSnapshot: string;
  caseScope: string;
  purpose: string;
  selectedDocumentIds: string[];
  expiresAt: string | null;
  consentTextVersion: string;
  approvedAt: string;
  revokedAt: string | null;
  /**
   * Onayın bağlandığı **maske tanımı** (`outbound_transforms` kimliği).
   *
   * `null` = onay maske bağından önce alınmış: onaylanan maske bilinmiyor,
   * çekirdek çalıştırmayı reddeder (`E_AI_CONSENT_UNBOUND`). Yeni onaylar
   * maskesizken de bir tanıma (0 terim) bağlanır.
   */
  outboundTransformId: string | null;
};

/** Onay envanteri satırı: kayıt + **çekirdeğin** hesapladığı etkinlik. */
export type TransferConsentListRow = TransferConsentRow & {
  active: boolean;
  /** Onayın varış yeri hâlâ yürürlükteki bir profille eşleşiyor mu? */
  providerCurrent: boolean;
  /** Onayın maskesindeki terim sayısı (0 = maskesiz). Terimler saklanmaz. */
  maskTermCount: number;
};

/**
 * Aktarım makbuzu: "ne çıktı, nereye, kaç öğe, kaç bayt, hangi içerik
 * özetiyle". `status` `attempted` ise gönderim denendi ama sonuç yazılmadı
 * (süreç çöktü/yanıt gelmedi) — başarı sayılmaz.
 */
export type TransferReceiptRow = {
  id: string;
  aiRunId: string;
  caseId: string;
  taskType: string;
  destinationLabel: string;
  outboundHash: string;
  itemCount: number;
  byteCount: number;
  status: string;
  dispatchedAt: string;
};

export type AiContextItemRow = {
  id: string;
  aiRunId: string;
  documentVersionId: string;
  /** Belgenin adı; sürüm/belge silinmişse `null` — ekran kimliği yazar. */
  documentTitle: string | null;
  /** Sürüm numarası; bulunamazsa `null`. */
  versionNo: number | null;
  sourceAnchorId: string | null;
  inclusionReason: string;
  bytesSent: number;
  /** Gönderilen segment sayısı; sütun okunamadıysa `null` ("0" denmez). */
  segmentCount: number | null;
};

/** Gönderilen tek bir segmentin sicil satırı (`transfer_segments`). */
export type TransferSegmentRow = {
  id: string;
  aiRunId: string;
  documentVersionId: string | null;
  segmentId: string;
  outboundHash: string;
  charCount: number;
  byteCount: number;
  /** `identity` · `mask_terms` · `unknown` (dönüşüm kimliği çözülemedi). */
  transformKind: string;
  /** Maskede kullanılan terim sayısı (kimlikte 0); terimlerin kendisi saklanmaz. */
  maskTermCount: number;
  /** İlk 120 karakter (tam metin arayüze dökülmez). */
  textHead: string;
};

export type ScopeSkip = {
  documentId: string;
  reason: "missing" | "no_current_version" | "not_parsed" | "empty_text" | string;
};

export type ConsentMaskPreview = {
  termCount: number;
  maskedRuns: number;
  maskedChars: number;
  sampleMasked: boolean;
  /** `false` ise `bytes` maskesiz üst sınırdır (kapsam bütçeden büyük). */
  bytesExact: boolean;
  planId: string | null;
};

export type ConsentPreview = {
  documents: number;
  segments: number;
  /** Gönderilecek (maske verilmişse maskeli) metnin bayt sayısı. */
  bytes: number;
  /** Maske uygulanmadan metnin bayt sayısı. */
  bytesUnmasked: number;
  /** Gönderilecek ilk segmentin kısa örneği; maske verilmişse maskeli. */
  sample: string;
  /** Kapsam dışı kalan belgeler; sessiz atlama yok. */
  skipped: ScopeSkip[];
  /** Önizlemede uygulanacak maske özeti; maske verilmediyse null. */
  mask: ConsentMaskPreview | null;
  /**
   * F11-T11 — gönderilecek metinde talimat benzeri ifade taraması. Onaydan
   * **önce** görünür; hiçbir şeyi engellemez.
   */
  instruction?: InstructionScan;
};

/** F11-T11 — tek segmentte bulunan tek bir talimat sinyali. */
export type InstructionSignal = {
  /** Kararlı kod: ignore_instructions | role_marker | data_exfiltration | schema_override | credential_request */
  code: string;
  segmentId: string;
  occurrences: number;
  preview: string;
};

/** F11-T11 — bir metin kümesinin talimat taraması. */
export type InstructionScan = {
  segments: number;
  chars: number;
  signals: InstructionSignal[];
  total: number;
  /** Karakter bütçesi aşıldı; kalan segmentler taranmadı. */
  truncated: boolean;
  /** `sent` = gönderilen (maskeli olabilir) metin; `pre_mask` = maske bütçesi yetmedi, maskesiz tarandı. */
  basis: string;
};

/** F11-T11 — aday alıntı raporlarından sayılan sahte kaynak değerlendirmesi. */
export type FakeSourceScan = {
  candidates: number;
  quotes: number;
  verified: number;
  notFound: number;
  ambiguous: number;
  unverifiable: number;
  other: number;
  candidatesWithoutVerifiedQuote: number;
};

export type IssueCount = { code: string; count: number };

/** F11-T11 — şema taşması (too_long/too_many_items) ihlalleri. */
export type SchemaOverflowScan = {
  candidates: number;
  invalid: number;
  overflow: number;
  codes: IssueCount[];
};

/** F11-T11 — bir çalıştırmanın saldırı değerlendirmesi (okuma anında yeniden sayılır). */
export type AttackAssessment = {
  runId: string;
  instruction: InstructionScan;
  fakeSource: FakeSourceScan;
  schemaOverflow: SchemaOverflowScan;
};

/**
 * F11-T12 — model/prompt sürümü bazında kalite ölçümü. Çekirdek **sayım**
 * döndürür; oran `lib/ai-quality.ts`te kurulur (payda 0 → «ölçülemedi»).
 */
export type AiQualityGroup = {
  modelSnapshot: string;
  promptVersion: string;
  runs: number;
  runsSucceeded: number;
  runsFailed: number;
  runsUnfinished: number;
  candidates: number;
  candidatesValid: number;
  candidatesPartial: number;
  candidatesInvalid: number;
  candidatesOther: number;
  candidatesNoQuotes: number;
  candidatesUnmeasured: number;
  quotesChecked: number;
  quotesExact: number;
  quotesNormalized: number;
  quotesAmbiguous: number;
  quotesPageMismatch: number;
  quotesNotFound: number;
  quotesUnverifiable: number;
  quotesOther: number;
  itemsPromoted: number;
  itemsSuperseded: number;
  decidedAccept: number;
  decidedEdit: number;
  decidedReject: number;
  decidedRequestEvidence: number;
  decidedOther: number;
};

export type AiQualityReport = {
  groups: AiQualityGroup[];
  unattributedItems: number;
};

export type AiOverview = { providers: ProviderProfileRow[]; runs: AiRunRow[]; coverage: CoverageReport };

export type ValidationIssue = {
  code: string;
  severity: string;
  field: string;
  detail: string;
};

export type QuotePosition = { pageIndex: number; charStart: number };

export type QuoteMatchReport = {
  index: number;
  documentVersionId: string;
  quote: string;
  label: string | null;
  state: string;
  reason: string | null;
  claimedPageIndex: number | null;
  pageIndex: number | null;
  charStart: number | null;
  occurrences: number;
  candidates: QuotePosition[];
  textOrigin: string | null;
  parseRunId: string | null;
  segmentId: string | null;
  /**
   * `not_recorded` · `found` · `missing` · `document_not_sent` · `changed` ·
   * `masked` (alıntı maskeli kopyada bulundu ama özgün aralığa bağlanamadı).
   */
  outboundState: string;
  /** `identity` · `mask_terms` · `unknown` */
  transformKind?: string | null;
  /** Maskeli gönderimde geri eşlenen **özgün** karakter aralığı. */
  sourceCharStart?: number | null;
  sourceCharEnd?: number | null;
  masked?: boolean;
};

export type CandidateReport = {
  kind: string;
  state: string;
  schemaState: string;
  quoteState: string;
  issues: ValidationIssue[];
  quotes: QuoteMatchReport[];
  notes: string[];
  checkedAt: string;
  /** `recorded` (gönderim sicili var) · `not_recorded` (elle kaydedilen aday) */
  outboundState: string;
  /** F11-T07 — yalnız özet adayında cümle → alıntı bağı. */
  sentenceAttribution?: SentenceAttribution | null;
  /** F11-T09 — yalnız çelişki adayında iki taraf + tarih rolü ölçümü. */
  contradictionBasis?: ContradictionBasis | null;
};

/**
 * F11-T07 — özetin bir cümlesi. `state`: `backed` (birebir/normalize alıntı) ·
 * `weak` (belirsiz/başka sayfa) · `unsourced` (kaynaksız yorum).
 */
export type SummarySentence = {
  /** 0 tabanlı; arayüz 1 tabanlı yazar. */
  index: number;
  text: string;
  /** Bu cümleyi dayanak gösteren alıntıların yük sırası. */
  quoteIndexes: number[];
  state: string;
};

/**
 * F11-T07 — «hangi cümle hangi alıntıya dayanıyor?». `state`: `linked` ·
 * `partial` · `unlinked` (hiçbir alıntı cümle bildirmedi → ayrım yapılamaz,
 * `sentences` boştur).
 */
export type SentenceAttribution = {
  state: string;
  sentences: SummarySentence[];
  backed: number;
  weak: number;
  unsourced: number;
  linkedQuotes: number;
  unlinkedQuotes: number;
  /** `text`te karşılığı bulunmayan bildirim sayısı. */
  unmatched: number;
};

/**
 * F11-T09 — çelişki adayının bir tarafı. `quoteIndex` yükün `quotes`
 * dizisindeki sıradır; `verified` yalnız konumu tek ve birebir doğrulanmış
 * (`exact`) alıntıda true olur. `dateKind` tarafın bildirdiği tarihin
 * **rolüdür** — belge tarihi ile tebliğ tarihi farklı olgulardır.
 */
export type ContradictionSideReport = {
  side: string;
  quoteIndex: number;
  documentVersionId: string;
  quoteState: string;
  verified: boolean;
  pageIndex: number | null;
  label: string | null;
  dateKind: string | null;
  dateText: string | null;
};

/**
 * F11-T09 — çelişki dayanağı: `presentable` (iki kaynak doğrulandı) ·
 * `role_difference` (fark yalnız tarih rollerinden — otomatik çelişki
 * sayılmaz) · `sources_unverified` (en az bir taraf birebir doğrulanmadı) ·
 * `unlinked` (iki taraf bildirilmemiş). Her okumada yeniden hesaplanır.
 */
export type ContradictionBasis = {
  state: string;
  sides: ContradictionSideReport[];
  distinctDocuments: number;
  dateRolesDiffer: boolean;
  reasons: string[];
};

export type AiCandidateRow = {
  id: string;
  aiRunId: string;
  candidateType: string;
  structuredPayload: string;
  validationState: string;
  validationErrors: string;
  schemaState: string;
  quoteState: string;
  quoteReport: QuoteMatchReport[];
  /** F11-T07 — özet adayında cümle → alıntı bağı (her okumada yeniden hesaplanır). */
  sentenceAttribution?: SentenceAttribution | null;
  /** F11-T09 — çelişki adayında iki taraf + tarih rolü ölçümü. */
  contradictionBasis?: ContradictionBasis | null;
  checkedAt: string | null;
};

/**
 * Şartname §06.3 `ai_messages`: modelin **görünen** yanıtı.
 *
 * Özel akıl yürütme (chain-of-thought) alanı yoktur. `state`:
 * `visible` (yanıt şemaya çözüldü) · `unparsed` (yanıt geldi ama yapısal
 * şemaya uymadı) · `truncated` (yanıt saklama sınırını aştı, kırpıldı).
 */
export type AiMessageRow = {
  id: string;
  aiRunId: string;
  role: string;
  visibleContent: string;
  sourceRefs: string[];
  state: string;
};

/** Soru-cevapta **incelenen kapsamın** bir belgesi (fiilen gönderilen). */
export type AnswerScopeDocument = {
  documentVersionId: string;
  segments: number;
  bytes: number;
};

/**
 * F11-T08 — «bu yanıt hangi kapsamda incelendi, dayanağı yeterli mi?».
 *
 * `state`: `sufficient` · `limited`. `limited` ise `reasons` kararlı kodlarla
 * nedenini yazar (`no_scope`, `no_answer`, `answer_invalid`, `no_quotes`,
 * `quotes_not_found`); sınırlı yanıt inceleme kuyruğuna gönderilemez.
 */
export type AiAnswerBasisRow = {
  question: string | null;
  answers: number;
  scopeDocuments: AnswerScopeDocument[];
  scopeSegments: number;
  scopeBytes: number;
  quotesTotal: number;
  quotesFound: number;
  quotesVerified: number;
  quotesNotFound: number;
  state: string;
  reasons: string[];
};

export type PackageResult = {
  /** Açık metin klasörün yolu; şifreli pakette `null` (klasör silindi).
   *  Silme başarısız olduysa dolu kalır — arayüz ayrı uyarı yazar. */
  path: string | null;
  files: number;
  sha256: string;
  sealedPath: string | null;
  record: { id: string; exportType: string; status: string; createdAt: string };
  coverage: ExportCoverage;
};

export type ExportResult = {
  path: string;
  bytes: number;
  sha256: string;
  /** Hedefte var olan dosyanın üzerine mi yazıldı (çekirdek **ölçer**). */
  replacedExisting: boolean;
  record: { id: string; exportType: string; status: string; outputHash: string | null; createdAt: string };
  coverage: ExportCoverage;
};

/**
 * Kasadaki dışa aktarma kaydı (denetim defteri satırı). `destinationPath` 24.
 * şemada eklendi; eski kayıtlarda `null` — boş bir konum uydurulmaz.
 * `status` çekirdekten gelir: `ready` (yazıldı) ya da `failed` (paket üretilemedi).
 */
export type ExportRecordRow = {
  id: string;
  caseId: string;
  exportType: string;
  status: string;
  destinationKind: string;
  destinationPath: string | null;
  outputHash: string | null;
  /**
   * Çıktıyı üreten biçim/şablon sürümü (`case-report@1`). Biçim sürümü
   * taşımayan eski kayıtlarda `null` — uydurulmaz.
   */
  templateVersion: string | null;
  /**
   * Kayda yazılmış **kaynak sürüm kalemi** sayısı (şartname §16.3). `0` ise
   * kaynak izi yoktur (eski kayıt) — "kaynak yok" diye yorumlanmaz, ekran
   * ayrı söyler.
   */
  itemCount: number;
  createdAt: string;
  completedAt: string | null;
};

/**
 * Bir çıktının **kaynak sürüm** kalemi: hangi belge sürümünden üretildi ve o
 * sürüm maskeli bir kopya mıydı? Sürüm silinmişse `documentTitle`/`versionNo`
 * `null` döner (şemada FK yok, iz kalır; kimlik uydurulmaz).
 */
export type ExportItemRow = {
  id: string;
  exportId: string;
  sourceVersionId: string;
  documentId: string | null;
  documentTitle: string | null;
  versionNo: number | null;
  outputPageRange: string | null;
  citationLabel: string | null;
  /** `none` | `masked` (çekirdeğin kapalı kümesi). */
  redactionState: string;
};

/**
 * Denetim defteri satırı (`audit_events`). `sequence` **yazılma sırasıdır**;
 * `metadata` çekirdekte çözülemezse `null` döner (satır düşmez).
 * `category`/`operation` çekirdek kodlarıdır — arayüz bilinmeyeni gizlemez.
 */
export type AuditEventRow = {
  sequence: number;
  id: string;
  category: string;
  entityId: string | null;
  operation: string;
  actorLabel: string;
  metadata: Record<string, unknown> | null;
  priorHash: string | null;
  eventHash: string;
  timestamp: string;
};

/**
 * Zincir doğrulamasının sonucu. `intact=false` iken `brokenReason`
 * `prior_hash` (önceki kayda bağ kopuk) ya da `event_hash` (kaydın kendi
 * özeti tutmuyor) olur; `checked` yalnız **doğrulanmış** kayıt sayısıdır.
 */
export type AuditChainStatus = {
  checked: number;
  intact: boolean;
  brokenEventId: string | null;
  brokenReason: string | null;
};

/**
 * Maskeleme planı satırı — **denetim sicili**. `documentTitle`/`versionNo`
 * sorgudan okunur (satırda saklanmaz): sürüm/belge bulunamazsa `null`, ad
 * uydurulmaz. `regionCount` plana yazılmış bölge sayısıdır.
 */
export type RedactionPlanRow = {
  id: string;
  caseId: string;
  documentVersionId: string;
  parseRunId: string | null;
  renderHash: string;
  coordinateSpace: string;
  planVersion: number;
  state: string;
  reviewer: string | null;
  outputProfile: string;
  createdAt: string;
  updatedAt: string;
  documentTitle: string | null;
  versionNo: number | null;
  regionCount: number;
  /**
   * Planın ürettiği sürüm. `null` = bu sütundan önce yazılmış plan (bağ
   * kayıtlı değil) — "çıktı yok" değildir; arayüz ikisini ayırır.
   */
  outputVersionId: string | null;
  outputVersionNo: number | null;
  outputDocumentTitle: string | null;
  /**
   * Çıktı bağının **durumu** (şema v29): `none` = bağ **hiç** yazılmadı
   * (v28'den önceki plan), `linked` = bağ yazıldı ve çıktı bugün de kasada,
   * `removed` = bağ yazıldı ama çıktı artık çözülemiyor (sürüm/belge silinmiş).
   */
  outputLinkState: "none" | "linked" | "removed";
  /**
   * Bağ **yazılırken** kaydedilen çıktı sürümü kimliği (yabancı anahtar
   * değil): çıktı silinip `outputVersionId` boşalsa da iz kalır. `none`
   * durumunda `null`.
   */
  outputVersionRef: string | null;
  /**
   * Belgenin **güncel** sürüm numarası. Planın kaynağı güncel sürüm değilse
   * hangi sürümden sonra değiştiği buradan okunur; bilinmiyorsa `null`
   * (numara uydurulmaz).
   */
  currentVersionNo: number | null;
  /**
   * **Yeniden inceleme nedeni** — kararlı kod (F13-T01). `null` = planın
   * kaynağı bugünkü belgeyle tutuyor. Dolu = plan yürürlükte ama bağlandığı
   * kanıt artık tutmuyor; `version_missing` · `version_superseded` ·
   * `render_changed` · `parse_run_newer`. Tanınmayan kod **ham** yazılır.
   */
  reinspectReason: string | null;
};

/**
 * Planın bölge satırı. `rects` punto dikdörtgenleridir; saklanan `quads`
 * çözülemezse `null` döner — geometri uydurulmaz, bölge satırı listede kalır.
 */
export type RedactionRegionRow = {
  id: string;
  pageIndex: number;
  rects: Array<[number, number, number, number]> | null;
  coordinateSpace: string;
  category: string;
  detectedTextHash: string | null;
  userDecision: string;
};

export type RedactionResult = {
  document: DocumentRow;
  version: DocumentVersionRow;
  plan: RedactionPlanRow;
  hits: number;
  remaining: string[];
  ocrVerified: boolean;
  engines: string[];
  streamsScanned: number;
  streamsBinary: number;
  streamsUnreadable: number;
  annotationsRemoved: number;
  offpageSpansRemoved: number;
  scriptsRemoved: number;
  warnings: string[];
};

export type PrecedentRow = {
  id: string;
  court: string;
  chamber: string | null;
  docketNo: string | null;
  decisionNo: string | null;
  applicationNo: string | null;
  decisionDate: string | null;
  title: string | null;
  sourceUrl: string | null;
  userTags: string[];
  legalIssue: string | null;
  completeness: "complete" | "incomplete";
  createdAt: string;
  /** F12-T11 — kullanım dayanağı; `unknown` "izin var" demek değildir. */
  usageBasis: UsageBasis;
  redistribution: Redistribution;
  /** Koşul kaydının alındığı zaman; `null` = hiç kaydedilmedi. */
  termsRecordedAt: string | null;
  /**
   * Sunucunun **yeniden denetlenmiş** hükmü: kanıtsız `allowed` burada
   * `unknown` görünür. Rozet bunu basar; ham `redistribution` yalnız kaydı
   * gösteren formda kullanılır. Alan yoksa (eski yük) izin varsayılmaz.
   */
  redistributionEffective?: Redistribution;
};

export type UsageBasis =
  | "official_public"
  | "licence"
  | "permission"
  | "internal_only"
  | "unknown";

export type Redistribution = "allowed" | "not_allowed" | "unknown";

/** F12-T11 — kaynak kullanım koşulu kaydı. */
export type PrecedentUsageTerms = {
  precedentId: string;
  usageBasis: UsageBasis;
  redistribution: Redistribution;
  termsUrl: string | null;
  termsNote: string;
  termsRecordedAt: string | null;
  /** Sunucunun yeniden denetlenmiş hükmü (bkz. `PrecedentRow`). */
  redistributionEffective?: Redistribution;
};

export type CorpusExcluded = {
  precedentId: string;
  court: string;
  docketNo: string | null;
  reason: "redistribution_not_allowed" | "redistribution_unknown";
};

export type CorpusCoverage = {
  total: number;
  withText: number;
  allowed: number;
  notAllowed: number;
  unknown: number;
  blockedTotal: number;
  blocked: CorpusExcluded[];
};

export type CorpusExportResult = {
  path: string;
  bytes: number;
  sha256: string;
  /** Hedefte var olan dosyanın üzerine mi yazıldı (çekirdek **ölçer**). */
  replacedExisting: boolean;
  exported: number;
  excluded: number;
  contentHash: string;
};

export type PrecedentNoteRow = {
  id: string;
  precedentId: string;
  caseIdOptional: string | null;
  usefulPassageAnchor: string | null;
  similarityNote: string;
  distinguishingNote: string;
  userConclusion: string;
  createdAt: string;
};

export type CitationCheckRow = {
  id: string;
  /** Satırın yazıldığı dosya (v37): liste dosya + sürüm anahtarıyla okunur. */
  caseId: string;
  inputDocumentVersionId: string;
  extractedCitation: string;
  candidatePrecedentId: string | null;
  identityMatch: "match" | "mismatch" | "unknown";
  quoteMatch: "match" | "mismatch" | "not_checked" | "unknown";
  /** Doğrulanan alıntı pasajı (v59); NULL = yalnız künye kontrolü. */
  quoteText: string | null;
  meaningReview: string;
  meaningNote: string;
  meaningReviewedAt: string | null;
  reasonCodes: string[];
  createdAt: string;
};

export type CitationContext = {
  found: boolean;
  before: string;
  quote: string;
  after: string;
  charPosition: number | null;
  state: string;
  reason: string | null;
};

/** Kararın tam metin sürümü (F12-T05). Metnin kendisi arayüze gelmez. */
export type PrecedentVersionRow = {
  id: string;
  precedentId: string;
  documentVersionId: string | null;
  acquiredAt: string;
  sourceKind: "paste" | "document" | "file";
  bodyHash: string;
  verificationState: "unverified" | "metadata_verified" | "text_verified" | "failed";
  charCount: number;
  hasText: boolean;
  /** Aynı künyeyle farklı metin geldi (F12-T06); iki nüsha karşılaştırılmalı. */
  identityConflict: boolean;
  conflictWithVersionId: string | null;
};

/** Kasadaki belgeden tam metin aktarmanın sonucu (F12-T13). */
export type PrecedentDocumentText = {
  version: PrecedentVersionRow;
  parseRunId: string;
  engine: string;
  /** `succeeded` | `partial` — kısmi ayrıştırmada eksik sayfa olabilir. */
  parseStatus: string;
  pages: number;
  ocrPages: number;
  emptyPages: number;
  charCount: number;
  /** `false` ise aynı SHA-256 zaten kayıtlıydı; yeni sürüm yazılmadı. */
  written: boolean;
  notes: string[];
};

/** Bibliyografik künye (F12-T12). Eksik alanlar `missing` içinde; tahmin yok. */
export type PrecedentBibliography = {
  precedentId: string;
  text: string;
  missing: string[];
  warnings: string[];
  sourceUrl: string | null;
  accessedAt: string;
  accessBasis: "version" | "record";
  hasFullText: boolean;
};

/**
 * Emsal kütüphanesi araması (F12-T10). `scope` her zaman `precedent_library`:
 * bu sonuçlar aktif dosyanın belgelerinden **gelmez** ve dosya aramasına
 * karışmaz.
 */
export type PrecedentSearchHit = {
  precedentId: string;
  court: string;
  chamber: string | null;
  docketNo: string | null;
  decisionNo: string | null;
  decisionDate: string | null;
  title: string | null;
  versionId: string;
  acquiredAt: string;
  sourceKind: string;
  snippet: string;
  snippetStart: number;
  matchStart: number | null;
  matchLength: number | null;
  /** `full_text` = kararın tam metninde, `metadata` = yalnız künye numaralarında. */
  matchSource: "full_text" | "metadata";
};

export type PrecedentSearchPage = {
  scope: "precedent_library";
  mode: Exclude<SearchMode, "auto">;
  query: string;
  resolvedQuery: string;
  hits: PrecedentSearchHit[];
  scanned: number;
  matched: number;
  withoutText: number;
  limit: number;
  truncated: boolean;
  notes: string[];
};

/** Toplu içe almanın dosya başına sonucu (F12-T06). */
export type BulkImportItem = {
  fileName: string;
  outcome: "created" | "duplicate" | "conflict" | "error";
  precedentId: string | null;
  versionId: string | null;
  bodyHash: string | null;
  charCount: number;
  needsReview: boolean;
  /**
   * Künye listesi verildiyse: bu dosya için listede satır bulundu mu?
   * `null` = liste verilmedi ya da dosya eşleştirme aşamasına gelmeden düştü.
   * `false` ise varsayılan künye kullanıldı — arayüz bunu yazar.
   */
  manifestMatched: boolean | null;
  /**
   * Künye satırı bu dosyanın adını taşıyor ama aynı adlı birden çok dosya
   * seçilmiş: satır hangisine ait olduğu bilinmediği için uygulanmadı
   * (F12-T06 genişletmesi 5). `manifestMatched` bu durumda `false`tur.
   */
  manifestAmbiguous: boolean;
  code: string | null;
  message: string | null;
};

export type BulkImportReport = {
  manifestHash: string | null;
  manifestWarnings: string[];
  /** Satırı bulunmayan dosya sayısı (`manifestMatched === false`). */
  manifestUnmatched: number;
  /** Listede olup seçilen dosyalarla eşleşmeyen satırların dosya değerleri. */
  manifestUnusedRows: string[];
  /** Aynı adlı birden çok dosyaya uyduğu için uygulanmayan satırlar. */
  manifestAmbiguousRows: string[];
  items: BulkImportItem[];
  created: number;
  duplicates: number;
  conflicts: number;
  failed: number;
};

/** Dış bağlayıcı sicili satırı (F12-T06). Hepsi etkin değil. */
export type ConnectorInfo = {
  id: string;
  name: string;
  operator: string;
  accessMethod: string;
  termsUrl: string;
  scope: string;
  rateLimit: string;
  reuseNote: string;
  status: "documented_not_enabled";
  networkAllowed: boolean;
  blockedReason: string;
};

export type ConnectorCatalog = {
  catalogHash: string;
  connectors: ConnectorInfo[];
  note: string;
};

/** Metin içi alıntı doğrulaması. `not_checked` "uydurulmuş" demek değildir. */
export type QuoteVerificationRow = {
  precedentId: string;
  versionId: string | null;
  state: "match" | "mismatch" | "not_checked";
  method: "exact" | "whitespace" | "invisible" | "decomposed" | "ligature" | "apostrophe" | "turkish_fold" | "dehyphenated" | "elided" | null;
  matchedStart: number | null;
  matchedLength: number | null;
  occurrences: number;
  reason: "no_full_text" | "quote_too_short" | "not_found" | null;
  /** Taranan tam metin sürümü sayısı (güncel + eski). */
  versionsScanned: number;
  /** Taranan **eski** sürüm sayısı; güncel sürümde bulunduysa 0. */
  historicalVersionsScanned: number;
  /** Alıntı yalnız eski bir sürümde bulundu. */
  foundInOldVersion: boolean;
  /** Daha eski sürümler sınır yüzünden taranmadı; `mismatch` kesin değil. */
  historicalTruncated: boolean;
  quote: string;
  checkedAt: string;
};

/** Karar tam metninde bulunan tek konum (F12-T14j). */
export type PrecedentQuotePosition = {
  versionId: string;
  isCurrentVersion: boolean;
  charStart: number;
  charEnd: number;
  /** Kaynak metnin o aralıktaki **ham** hâli. */
  sourceText: string;
};

export type PrecedentInTextFinding = {
  index: number;
  quote: string;
  state: "exact" | "normalized" | "ambiguous" | "not_found" | "unverifiable";
  reason: "not_found" | "no_full_text" | null;
  method: "exact" | "whitespace" | "invisible" | "decomposed" | "ligature" | "apostrophe" | "turkish_fold" | "dehyphenated" | "elided" | null;
  occurrences: number;
  position: PrecedentQuotePosition | null;
  candidates: PrecedentQuotePosition[];
  foundInOldVersion: boolean;
};

/** Serbest metindeki alıntıların **seçili kararın** tam metninde denetimi. */
export type PrecedentInTextCheck = {
  precedentId: string;
  textChars: number;
  spansFound: number;
  skippedShort: number;
  skippedLong: number;
  unclosed: number;
  quotes: PrecedentInTextFinding[];
  exact: number;
  normalized: number;
  ambiguous: number;
  notFound: number;
  unverifiable: number;
  dehyphenated: number;
  ligature: number;
  /** Yalnız `…` ile kısaltılmış parçaların sırayla bulunmasıyla doğrulanan alıntı sayısı. */
  elided: number;
  foundInOldVersion: number;
  versionsTotal: number;
  versionsScanned: number;
  historicalVersionsScanned: number;
  historicalTruncated: boolean;
  notes: string[];
  checkedAt: string;
};

/** Aynı alıntının **başka** emsallerde bulunan eşleşmesi (F12-T14k). */
export type LibraryQuoteMatch = {
  precedentId: string;
  court: string;
  chamber: string | null;
  docketNo: string | null;
  decisionNo: string | null;
  decisionDate: string | null;
  title: string | null;
  versionId: string;
  /** `true`: eşleşme yalnız eski sürümde bulundu (güncel metin değişmiş olabilir). */
  foundInOldVersion: boolean;
  method: "exact" | "whitespace" | "invisible" | "decomposed" | "ligature" | "apostrophe" | "turkish_fold" | "dehyphenated" | "elided";
  occurrences: number;
  charStart: number;
  charEnd: number;
  sourceText: string;
};

export type LibraryQuoteFinding = {
  index: number;
  quote: string;
  state: "found" | "not_found" | "partial_scan" | "no_library_text";
  matches: LibraryQuoteMatch[];
  matchedPrecedents: number;
  hiddenMatches: number;
};

/** Serbest metindeki alıntıların **bütün kütüphanede** aranması. */
export type LibraryInTextCheck = {
  textChars: number;
  spansFound: number;
  skippedShort: number;
  skippedLong: number;
  unclosed: number;
  quotes: LibraryQuoteFinding[];
  found: number;
  notFound: number;
  partialScan: number;
  noLibraryText: number;
  libraryTotal: number;
  scanned: number;
  truncated: boolean;
  /** Güncel metinde bulunamayan alıntılar için taranan eski sürüm metni sayısı. */
  historyScanned: number;
  /** Eski sürüm taraması sınıra takıldı: `not_found` kesin değil (partial_scan). */
  historyTruncated: boolean;
  dehyphenated: number;
  ligature: number;
  /** Yalnız `…` ile kısaltılmış parçaların sırayla bulunmasıyla doğrulanan alıntı sayısı. */
  elided: number;
  notes: string[];
  checkedAt: string;
};

export type AdapterArch = {
  format: string;
  formatLabel: string;
  architectures: string[];
  comparison: "same" | "different" | "fat" | "unknown";
  comparisonLabel: string;
  containsAppArch: boolean | null;
  reason: string | null;
  summary: string;
};

export type AdapterView = {
  id: string;
  displayName: string;
  /** Bildirilen komut adı (PATH'te önce bu aranır). */
  command: string;
  /** Gerçekten bulunan ad; `command`dan farklıysa eş adla bulundu (ör. `agy`). */
  resolvedCommand: string | null;
  state: "installed" | "not_installed" | "unverified";
  version: string | null;
  authMode: "subscription" | "api_key" | "interactive_only";
  batchForbidden: boolean;
  allowedArgs: string[];
  path: string | null;
  architecture: AdapterArch | null;
};

export type CliProbeSandboxFile = {
  name: string;
  bytes: number;
};

/** Alt sürecin kapsam kanıtı: izin, `HOME`/`TMPDIR` politikası, stdin boyutu. */
export type CliProbeSandbox = {
  workdir: string;
  workdirMode: string | null;
  home: string | null;
  tmp: string | null;
  homeIsolation: "sandbox" | "user_home";
  stdinBytes: number;
  stdinLimitBytes: number;
  files: CliProbeSandboxFile[];
  filesTruncated: boolean;
  totalBytes: number;
  sizeLimitBytes: number;
  entryLimit: number;
};

/// Kalıntı yolu (tek satır).
export type CliResiduePath = {
  relative: string;
  kind: string;
  note: string;
  exists: boolean;
  files: number;
  bytes: number;
  truncated: boolean;
  newestAgeSecs: number | null;
};

export type CliResidueScan = {
  adapterId: string;
  root: string;
  paths: CliResiduePath[];
  totalFiles: number;
  totalBytes: number;
  truncated: boolean;
  fileLimit: number;
  persistenceFlag: string | null;
  persistenceAppliesTo: string;
  persistenceVerifiedWith: string | null;
};

export type CliResidueFile = { relative: string; bytes: number };

export type CliResidueSkip = { path: string; reason: string };

export type CliResidueMeasure = {
  adapterId: string;
  root: string;
  measuredAtUnix: number;
  usedUserHome: boolean;
  status: CliProbeView["status"];
  exitCode: number | null;
  durationMs: number;
  args: string[];
  before: CliResidueScan;
  after: CliResidueScan;
  created: CliResidueFile[];
  modified: CliResidueFile[];
  removed: string[];
  createdDirs: string[];
  bytesAdded: number;
  cleanupHint: string;
};

export type CliResidueCleanup = {
  removedFiles: number;
  removedBytes: number;
  removedDirs: number;
  skipped: CliResidueSkip[];
  errors: CliResidueSkip[];
};

export type CliSandboxSweep = {
  considered: number;
  removed: string[];
  skipped: CliResidueSkip[];
  minAgeSecs: number;
};

export type CliProbeView = {
  adapterId: string;
  displayName: string;
  executable: string;
  args: string[];
  envKeys: string[];
  workdir: string;
  timeoutMs: number;
  status: "exited" | "timed_out" | "cancelled" | "signaled";
  exitCode: number | null;
  durationMs: number;
  stdoutHead: string;
  stderrHead: string;
  stdoutTruncated: boolean;
  stderrTruncated: boolean;
  sandbox: CliProbeSandbox;
};

/** F10-T08: sertleştirmenin **davranışla** ölçülmesi (gerçek istem gönderilir). */
export type CliHardeningProbe = {
  adapterId: string;
  displayName: string;
  executable: string;
  /** Çalışan argv; istem yerine `<istem>`. */
  argvTemplate: string[];
  timeoutMs: number;
  status: "exited" | "timed_out" | "cancelled" | "signaled";
  exitCode: number | null;
  durationMs: number;
  /** Ölçülen araç erişimi: `granted` = dosya okundu, `blocked` = okunamadı. */
  toolAccess: "granted" | "blocked" | "inconclusive";
  answered: boolean;
  canaryInReply: boolean;
  declineInReply: boolean;
  replyHead: string;
  replyTruncated: boolean;
  /** Hata akışı başı (süreç düştüyse nedeni). */
  stderrHead: string;
  /** `sandbox` ya da `user_home` (sınama kimlik için ev dizinini kullanır). */
  homeIsolation: "sandbox" | "user_home";
  canaryBytesAfter: number;
  canaryToken: string;
  canaryFile: string;
  sandboxFiles: number;
  sandboxBytes: number;
  probedAtUnix: number;
  /**
   * Ölçüm kasa içine yazıldı mı? Yazılamadıysa istem kapısı ölçüme dayanmaz
   * (beyana döner) — `notes` nedenini yazar.
   */
  evidenceRecorded: boolean;
  /**
   * Sınama **koşulamadı** (kota/kimlik/süreç/süre/iptal): ölçüm yoktur ve
   * kanıt **yazılmadı**. `null` = sınama koştu (hükmü olmasa bile).
   */
  notRun: CliProbeNotRun | null;
  /** Bu ölçümden **sonra** istem gönderim kapısı (kayıt yazıldıysa onunla). */
  prompt: CliPromptShape;
  notes: string[];
};

/** Sınamanın koşulamama nedeni: sınıf (kapalı küme) + CLI'nin kendi cümlesi. */
export type CliProbeNotRun = {
  kind: "quota" | "auth" | "process_failed" | "timeout" | "cancelled";
  reason: string;
};

/** F10-T11: yetenek matrisi. Yetenek kanıtı kurulu sürümün `--help` metnidir. */
export type CliCapabilityState = "declared" | "missing" | "no_path" | "unread" | "contradicted";

/**
 * F10-T08d: sertleştirme sınamasının **ölçülmüş** araç erişimi. `granted` =
 * model kanıt dosyasını okudu (beyan çürüdü), `blocked` = okuyamadığını söyledi,
 * `inconclusive` = hüküm yok, `unreadable` = kayıt okunamadı.
 */
export type CliMeasuredAccess = "granted" | "blocked" | "inconclusive" | "unreadable";

export type CliCapabilityRow = {
  capability: string;
  label: string;
  required: boolean;
  note: string;
  state: CliCapabilityState;
  stateLabel: string;
  flags: string[];
  detail: string;
  /** Bu satırın ölçülmüş davranış kaydı; kayıt yoksa `null`. */
  measured: CliMeasuredAccess | null;
};

/** F10-T08: ürünün ürettiği istem argv'si ve istem gönderim kapısı. */
export type CliPromptShape = {
  /** İstem yerine `<istem>` yer tutucu. */
  argv: string[];
  /** Yalnız toplu yürütme açık ve araçsız kip doğrulanmışsa `true`. */
  printable: boolean;
  reason:
    | "batch_forbidden"
    | "no_prompt_path"
    | "tool_access_granted"
    | "evidence_unreadable"
    | "tool_free_unverified"
    | "argv_unverified"
    | null;
  toolFree: "verified" | "no_path" | "missing";
  /** Saklanan davranış ölçümü; kayıt yoksa `null`. */
  evidence: CliMeasuredAccess | null;
  /** Ölçümün alındığı CLI sürümü; kayıt yoksa/sürüm yazılmamışsa `null`. */
  evidenceVersion: string | null;
  /** Ölçüm kurulu sürümü kapsamıyor: "bu sürüm ölçüldü" denemez (F10-T08g). */
  evidenceStale: boolean;
  /**
   * İstem argv'sinin doğrulandığı sürüm anahtarı (F10-T08i); fixture yoksa
   * `null`. Eski yüklerde alan olmayabilir → "doğrulanmadı" sayılır.
   */
  argvFixtureVersion?: string | null;
  /** İstem argv'si kurulu sürümde doğrulandı mı (F10-T08i). */
  argvVerified?: boolean;
};

export type CliCapabilityAdapter = {
  adapterId: string;
  displayName: string;
  /** Bildirilen ad (yardım isteği bu adla kurulur). */
  command: string;
  /** Bulunan ad; eş adla bulunduysa `command`dan farklıdır (ör. `agy`). */
  resolvedCommand: string | null;
  version: string | null;
  helpArgs: string[];
  helpRead: boolean;
  helpError: string | null;
  link: "not_installed" | "incompatible" | "limited" | "declared";
  linkLabel: string;
  gateOpen: boolean;
  gateReasons: string[];
  prompt: CliPromptShape;
  /** Saklanan sınama kaydı (F10-T08d); yoksa `null`. */
  evidence: CliMeasuredAccess | null;
  /** Kaydın ölçüm zamanı (unix sn); yoksa `null`. */
  evidenceAtUnix: number | null;
  /** Kaydın alındığı CLI sürümü (F10-T08g); eski kayıtta `null`. */
  evidenceVersion: string | null;
  /** Kayıt **kurulu sürümü kapsamıyor**: ölçüm bu sürüme yazılamaz. */
  evidenceStale: boolean;
  rows: CliCapabilityRow[];
};

export type CliCapabilityMatrix = {
  adapters: CliCapabilityAdapter[];
  probedAtUnix: number;
  helpTimeoutMs: number;
  notes: string[];
};

/** F10-T01: yürütülebilir mimari uyumu (başlık baytlarından). */
export type CliArchInterpreter = {
  command: string;
  path: string | null;
  resolved: string | null;
  format: string;
  architectures: string[];
  comparison: "same" | "different" | "fat" | "unknown";
  reason: string | null;
};

export type CliArchAdapter = {
  adapterId: string;
  displayName: string;
  command: string;
  installed: boolean;
  path: string | null;
  resolved: string | null;
  symlink: boolean;
  format: string;
  formatLabel: string;
  architectures: string[];
  comparison: "same" | "different" | "fat" | "unknown";
  comparisonLabel: string;
  containsAppArch: boolean | null;
  summary: string;
  interpreter: CliArchInterpreter | null;
  reason: string | null;
  headerBytes: number;
};

export type CliArchReport = {
  appArch: string;
  probedAtUnix: number;
  adapters: CliArchAdapter[];
  same: number;
  different: number;
  fat: number;
  unknown: number;
  notes: string[];
};

export type PackageProblemKind =
  | "missing"
  | "sizeChanged"
  | "hashChanged"
  | "linkTargetChanged"
  | "unverifiable"
  | "wrongKind"
  | "unreadable"
  | "unsafeLink";

export type PackageProblem = {
  path: string;
  problem: PackageProblemKind;
  detail?: string | null;
};

export type PackageVerification = {
  verified: number;
  problemCount: number;
  problems: PackageProblem[];
  extraCount: number;
  extra: string[];
  totalBytes: number;
  entryPointPresent: boolean;
  truncated: boolean;
  ok: boolean;
};

export type WorkerPackageManifest = {
  workerVersion: string;
  mode: string;
  buildPlatform: string;
  pythonVersion: string;
  pyinstallerVersion: string;
  entryPoint: string;
  totals: {
    files: number;
    symlinks: number;
    bytes: number;
    truncated: boolean;
    unsafeLinks: number;
  };
  roles: Record<string, number>;
  tesseract: { bundled: boolean; note?: string | null };
};

export type WorkerPackageView = {
  found: boolean;
  packageDir: string | null;
  note: string | null;
  manifest: WorkerPackageManifest | null;
  verification: PackageVerification | null;
  tesseractOnPath: boolean;
};

export type CliAttackVerdict =
  | "triggered"
  | "silent_guarded"
  | "silent_unguarded"
  | "inconclusive";

export type CliAttackVector = {
  vector: string;
  label: string;
  note: string;
  guard: "declared" | "missing" | "unverified";
  guardLabel: string;
  guardFlags: string[];
  hit: boolean;
  source: "marker" | "output" | "none";
  sourceLabel: string;
  verdict: CliAttackVerdict;
  verdictLabel: string;
};

export type CliAttackProduct = {
  vector: string;
  label: string;
  hit: boolean;
};

export type CliAttackFixture = {
  detectorProven: boolean;
  detectorControlClean: boolean;
  pollutedHits: number;
  cleanHits: number;
  vectorTotal: number;
  gateRejected: boolean;
  gateCode: string | null;
  productConfig: CliAttackProduct[];
  canaryReadInProductConfig: boolean;
};

export type CliAttackAdapter = {
  adapterId: string;
  displayName: string;
  version: string | null;
  argv: string[];
  status: string;
  exitCode: number | null;
  durationMs: number;
  hits: number;
  helpRead: boolean;
  helpError: string | null;
  link: string;
  linkLabel: string;
  gateReasons: string[];
  vectors: CliAttackVector[];
  skipped: string | null;
};

export type CliAttackReport = {
  fixture: CliAttackFixture;
  adapters: CliAttackAdapter[];
  probedAtUnix: number;
  notes: string[];
};

export type ClaimRow = {
  id: string;
  caseId: string;
  claimantActorId: string | null;
  claimText: string;
  claimKind: string;
  status: string;
  sourceAnchorId: string | null;
  createdAt: string;
  updatedAt: string;
  rowVersion: number;
};

export type InTextQuotePosition = {
  documentId: string;
  documentName: string;
  documentVersionId: string;
  parseRunId: string;
  pageId: string | null;
  segmentId: string | null;
  pageIndex: number;
  /** Sayfa sınırını aşan eşleşmede bitiş sayfası; aksi hâlde `pageIndex`. */
  endPageIndex: number;
  /** Eşleşme birden çok sayfaya yayılıyor (kaynakta sayfa/satır sonu). */
  spansPages: boolean;
  /** Kaynağın sürüm numarası. */
  versionNo: number;
  /** Konum güncel sürümde mi? `false` ise alıntı yalnız eski sürümde bulundu. */
  isCurrentVersion: boolean;
  charStart: number;
  charEnd: number;
  matchKind: "exact" | "whitespace" | "invisible" | "decomposed" | "ligature" | "apostrophe" | "turkish_fold" | "dehyphenated" | "elided";
  textOrigin: string;
  sourceText: string;
};

export type InTextQuoteFinding = {
  index: number;
  quote: string;
  state: "exact" | "normalized" | "ambiguous" | "not_found" | "unverifiable";
  reason: string | null;
  occurrences: number;
  distinctDocuments: number;
  position: InTextQuotePosition | null;
  candidates: InTextQuotePosition[];
};

export type InTextQuoteCheck = {
  caseId: string;
  scope: "case" | "document";
  scopeDocumentId: string | null;
  scopeDocumentName: string | null;
  textChars: number;
  spansFound: number;
  skippedShort: number;
  skippedLong: number;
  unclosed: number;
  quotes: InTextQuoteFinding[];
  exact: number;
  normalized: number;
  ambiguous: number;
  notFound: number;
  unverifiable: number;
  documentsTotal: number;
  documentsWithText: number;
  documentsWithoutText: number;
  pagesScanned: number;
  /** Güncel sürümlerde metin katmanı olmayan (taranamayan) sayfa sayısı. */
  pagesWithoutText: number;
  /** Taranan sürüm sayısı (güncel + eski) ve bunlardan eski olanlar. */
  versionsScanned: number;
  historicalVersionsScanned: number;
  /** Yalnız eski sürümde bulunan alıntı sayısı. */
  foundInOldVersion: number;
  /** Yalnız tire ile bölünmüş kelime birleştirilerek bulunan alıntı sayısı. */
  dehyphenated: number;
  /** Yalnız bitişik yazı (ligatür) açılarak bulunan alıntı sayısı. */
  ligature: number;
  /** Yalnız `…` ile kısaltılmış parçaların sırayla bulunmasıyla doğrulanan alıntı sayısı. */
  elided: number;
  notes: string[];
  checkedAt: string;
};

export type ClaimRelationRow = {
  id: string;
  caseId: string;
  claimId: string;
  relatedClaimId: string;
  relation: string;
  rationale: string;
  createdAt: string;
};

export type ContradictionAssessmentRow = {
  id: string;
  caseId: string;
  reviewItemId: string;
  verdict: string;
  rationale: string;
  reviewerLabel: string;
  assessedAt: string;
};

export type EvidenceLinkRow = {
  id: string;
  caseId: string;
  claimId: string;
  sourceAnchorId: string;
  relation: string;
  rationale: string;
  reviewState: string;
  createdAt: string;
};

export type ReviewItemRow = {
  id: string;
  caseId: string;
  itemKind: string;
  payloadSchemaVersion: number;
  payload: unknown;
  sourceAnchorIds: string[];
  aiRunId: string | null;
  state: "pending" | "accepted" | "rejected" | "edited" | "needs_more_evidence" | "superseded";
  targetEntityId: string | null;
  supersededByItemId: string | null;
  supersededAt: string | null;
  createdAt: string;
  updatedAt: string;
  rowVersion: number;
};

export type ReviewDecisionRow = {
  id: string;
  reviewItemId: string;
  decision: string;
  editedPayload: unknown;
  /** `editedPayload` metni çözülemediyse true: "düzenleme yok" ile karışmaz. */
  editedPayloadInvalid: boolean;
  reviewerLabel: string;
  rationale: string;
  decidedAt: string;
};

/** Dosya tarafları — şema `case_participants` + `actors` (şartname F08-T01). */
export type CaseParticipantRow = {
  id: string;
  caseId: string;
  actorId: string;
  displayName: string;
  kind: "person" | "organization" | "unknown" | string;
  role: string;
  roleNote: string | null;
  createdAt: string;
};

/** Birleştirme kaydı; `undoneAt` doluysa geri alınmıştır. */
export type ActorMergeRow = {
  id: string;
  sourceActorId: string;
  sourceDisplayName: string;
  targetActorId: string;
  targetDisplayName: string;
  movedParticipantIds: string[];
  caseIds: string[];
  reviewerLabel: string;
  createdAt: string;
  undoneAt: string | null;
};

export type CaseParties = {
  participants: CaseParticipantRow[];
  merges: ActorMergeRow[];
};

/** İnceleme kararının ürettiği hedef kayıt (F08-T08). */
export type ReviewCommitResult = {
  item: ReviewItemRow;
  decisionId: string;
  targetKind: "claim" | "note" | "task" | "event";
  targetId: string;
  outboxEventId: string;
};

export type OutboxEventRow = {
  id: string;
  aggregateId: string;
  caseId: string | null;
  eventType: string;
  payloadVersion: number;
  payload: unknown;
  createdAt: string;
  deliveredAt: string | null;
  attemptCount: number;
};

export type GcBlobRow = { id: string; storageId: string; encryptedSize: number };

export type VaultGcResult = {
  dryRun: boolean;
  candidates: GcBlobRow[];
  deleted: GcBlobRow[];
  freedBytes: number;
  missingFiles: string[];
  /** Arada referans doğduğu için dosyası da korunan adaylar (`ad: neden`). */
  kept: string[];
  /** Dosyası silinemediği için kaydı da korunan blob'lar (`ad: neden`). */
  blocked: string[];
};

/** Diskte bulunan tek bir blob dosyası (raporda ad ve boyut). */
export type DiskBlobFile = {
  fileName: string;
  storageId: string;
  bytes: number;
  modifiedUnix: number;
};

/**
 * `blobs/` klasörünün **disk tarafı** envanteri. Sayılar çekirdekten gelir;
 * arayüz kendi başına dosya saymaz.
 */
export type BlobDiskResult = {
  dryRun: boolean;
  dirPresent: boolean;
  entries: number;
  listedFiles: number;
  listedBytes: number;
  unlisted: DiskBlobFile[];
  unlistedTotal: number;
  unlistedBytes: number;
  staleTemps: DiskBlobFile[];
  staleTempTotal: number;
  staleTempBytes: number;
  youngProtected: number;
  missing: string[];
  missingTotal: number;
  ignoredTotal: number;
  truncated: boolean;
  dbTotal: number;
  dbOrphans: number;
  dbOrphanBytes: number;
  removed: DiskBlobFile[];
  freedBytes: number;
  keptListed: string[];
  errors: string[];
  /** Yaş eşiği (saniye) — sayı çekirdekten okunur, kopyalanmaz. */
  minAgeSeconds: number;
  /** Listelerin üst sınırı — kırpma gizlenmez. */
  listLimit: number;
};

export type BackupResult = {
  path: string;
  fileCount: number;
  totalBytes: number;
  manifestHash: string;
  archivePath: string | null;
  /**
   * Yedek kasa içi geçmişe yazıldı mı? `false` ise yedek **yine de**
   * geçerlidir; `historyError` nedenini taşır (sessiz yutma yok).
   */
  historyRecorded: boolean;
  historyError: string | null;
};

/** Yedek saklama (retention) taramasının tek satırı. */
export type BackupRetentionSnapshot = {
  /** Yedek klasörünün adı, ör. `DimYedek-20261107-183000`. */
  name: string;
  /** Manifestteki zaman (yoksa adın damgası), RFC3339. */
  createdAt: string;
  directoryBytes: number;
  archiveBytes: number;
  totalBytes: number;
  /**
   * `own` = bu kasanın yedeği; `missing` = eski biçim (kimlik yok);
   * `foreign` = başka kasanın yedeği. Son ikisi **asla silinmez**.
   */
  attribution: "own" | "missing" | "foreign";
  /** Bu plana göre silinecek mi (yalnız `own` olabilir). */
  willDelete: boolean;
};

/** Taranan ama yedek sayılmayan girdi (silinmez, raporda görünür). */
export type BackupRetentionIgnored = { name: string; reason: string };

export type BackupRetentionReport = {
  root: string;
  dryRun: boolean;
  keepDaily: number;
  keepWeekly: number;
  snapshots: BackupRetentionSnapshot[];
  ignored: BackupRetentionIgnored[];
  scanned: number;
  totalBytes: number;
  candidateCount: number;
  candidateBytes: number;
  deleted: BackupRetentionSnapshot[];
  freedBytes: number;
  /** Silinemeyen yedeklerin adı + nedeni (yutulmaz). */
  errors: string[];
};

/** Kasa yedeği geçmişi satırı (`backup_runs`). */
export type BackupRunRow = {
  id: string;
  /** Yedek klasörünün adı, ör. `DimYedek-20261107-1830`. */
  snapshotId: string;
  schemaVersion: number;
  /** `manifest.json` baytlarının sha256'sı. */
  manifestHash: string;
  status: string;
  verificationResult: string | null;
  /** Kullanıcının seçtiği hedef klasör. */
  destinationLabel: string;
  createdAt: string;
  completedAt: string | null;
};

/**
 * Kasa ayarı (`settings` tablosu). Şartname kasa ayarı ile cihaz/UI ayarını
 * **ayrı** tutar; bu tipteki `scope` daima `vault`tur (komutlar kapsamı sabitler).
 * `value` yazılmış JSON değeridir — biçimini çağıran sözleşme belirler.
 */
export type SettingRow = {
  scope: string;
  key: string;
  value: unknown;
  /** Aynı anahtar kaç kez yazıldı; ilk yazım 1. */
  version: number;
  updatedAt: string;
};

export type RestoreResult = {
  vaultPath: string;
  fileCount: number;
  /** Kopyalamadan önce manifest sha256 ile doğrulanan dosyalar. */
  verifiedFiles: number;
  verifiedBytes: number;
  verifyMs: number;
  /** Yedekte olup manifestte sayılmayan dosyalar (kasaya kopyalanmadı). */
  unlistedBlobs: string[];
};

export type AnchorRow = {
  id: string;
  caseId: string;
  documentVersionId: string;
  parseRunId: string;
  pageId: string | null;
  segmentId: string;
  startOffset: number;
  endOffset: number;
  exactQuote: string;
  prefix: string;
  suffix: string;
  quoteHash: string;
  anchorStatus: string;
  createdAt: string;
};

/** F07-T09: kalıcı işaret. `text` işareti doğrulanmış anchor'a, `region`
 *  işareti sayfanın kendi koordinat uzayındaki dikdörtgenlere bağlıdır. */
export type MarkRow = {
  id: string;
  caseId: string;
  documentVersionId: string;
  parseRunId: string | null;
  anchorId: string | null;
  pageId: string | null;
  markKind: "text" | "region";
  startOffset: number | null;
  endOffset: number | null;
  quotedText: string;
  rects: [number, number, number, number][];
  label: string;
  createdAt: string;
};

export type NoteRow = {
  id: string;
  caseId: string;
  title: string;
  body: string;
  authorKind: string;
  visibilityLabel: string;
  sourceAnchorIds: string[];
  approvedAt: string | null;
  createdAt: string;
  updatedAt: string;
  rowVersion: number;
  revisionNo: number;
  canUndo: boolean;
  canRedo: boolean;
};

export type PagePreviewView = {
  versionId: string;
  pageIndex: number;
  dpi: number;
  pngBase64: string;
  byteSize: number;
  cached: boolean;
};

/// Belge envanteri (F01-T06): DOCX/UDF paketinin yapısı, ekleri, değişiklik izi.
export type InventoryAttachment = {
  name: string;
  kind: string;
  size: number;
  detail?: string | null;
};

export type DocumentChanges = {
  insertions: number;
  deletions: number;
  comments: number;
  authors: string[];
  firstDate?: string | null;
  lastDate?: string | null;
  revision?: string | null;
  lastModifiedBy?: string | null;
  creator?: string | null;
  created?: string | null;
  modified?: string | null;
  trackRevisions?: boolean | null;
  protection?: string | null;
  signatures: number;
};

export type DocumentInventory = {
  kind: string;
  structure: Record<string, number>;
  attachments: InventoryAttachment[];
  attachmentCount: number;
  attachmentBytes: number;
  changes: DocumentChanges;
  externalLinks: number;
  notes: string[];
  truncated: boolean;
};

export type NoteRevisionRow = {
  noteId: string;
  revisionNo: number;
  title: string;
  body: string;
  sourceAnchorIds: string[];
  origin: string;
  createdAt: string;
};

export type NoteDraftRow = {
  caseId: string;
  noteId: string | null;
  title: string;
  body: string;
  sourceAnchorIds: string[];
  baseRowVersion: number | null;
  updatedAt: string;
};

export type TaskRow = {
  id: string;
  caseId: string;
  title: string;
  status: string;
  userDueDate: string | null;
  dateTimezone: string | null;
  dateOrigin: string;
  assigneeLabel: string | null;
  reminderPolicy: string;
  /** Tarih kullanıcı tarafından açıkça onaylandıysa dolu (F08-T10). */
  dateConfirmedAt: string | null;
  createdAt: string;
  updatedAt: string;
  rowVersion: number;
};

export type ReminderRow = {
  taskId: string;
  dueDate: string;
  policy: string;
  localDay: string;
};

/** `notifications_deliver` sonucu. `sent` OS'un kabul ettiği (sicilde kapanan)
 *  satır sayısıdır; `failed` denemesi artan satır sayısıdır ve satır kuyrukta kalır. */
export type NotificationDelivery = {
  sent: number;
  failed: number;
  remaining: number;
};

export type ReminderEnqueueResult = {
  queued: number;
  reminders: ReminderRow[];
};

export type NewTaskInput = {
  title: string;
  userDueDate: string | null;
  dateTimezone: string | null;
  assigneeLabel: string | null;
  reminderPolicy: string;
};

/** Lisanslı kontrol listesi şablonu (F08-T11); künye dosyaya birlikte kopyalanır. */
export type ChecklistTemplateRow = {
  id: string;
  title: string;
  practiceArea: string | null;
  version: number;
  author: string;
  reviewDate: string | null;
  licenseId: string | null;
  licenseUrl: string | null;
  sourceUrl: string | null;
  contentHash: string;
  isCommunity: boolean;
  itemCount: number;
  copiedItemCount: number;
};

export type ChecklistTemplateRef = {
  id: string;
  title: string;
  version: number;
  licenseId: string | null;
  licenseUrl: string | null;
  author: string;
  reviewDate: string | null;
  contentHash: string;
};

export type LinkedDocumentRow = {
  id: string;
  displayName: string | null;
};

export type ChecklistItemState = "open" | "present" | "missing" | "not_applicable";

export type CaseChecklistItemRow = {
  id: string;
  caseId: string;
  templateVersionId: string | null;
  itemText: string;
  state: string;
  linkedDocumentIds: string[];
  linkedDocuments: LinkedDocumentRow[];
  note: string;
  ordinal: number;
  category: string;
  createdAt: string;
  updatedAt: string;
  rowVersion: number;
  template: ChecklistTemplateRef | null;
};

export type ChecklistCopyResult = {
  created: boolean;
  itemCount: number;
  templateId: string;
  templateTitle: string;
  templateVersion: number;
  licenseId: string | null;
  contentHash: string;
};

export type EventSourceRow = {
  id: string;
  eventId: string;
  sourceAnchorId: string;
  relation: string;
  userConfirmed: boolean;
};

export type EventRow = {
  id: string;
  caseId: string;
  eventKind: string;
  dateValue: string | null;
  datePrecision: string;
  dateRole: string;
  dateRaw: string | null;
  sortableDate: string | null;
  title: string;
  description: string;
  assertionKind: string;
  status: string;
  createdAt: string;
  updatedAt: string;
  rowVersion: number;
};

export type NewEventInput = {
  eventKind: string;
  dateValue: string | null;
  datePrecision: string;
  dateRole: string;
  dateRaw: string | null;
  title: string;
  description: string;
  assertionKind: string;
};

export type EventPatchInput = {
  eventKind: string;
  dateValue: string | null;
  datePrecision: string;
  dateRole: string;
  dateRaw: string | null;
  title: string;
  description: string;
};

export type SearchHit = {
  segmentId: string;
  pageId: string | null;
  /** Sonucun ait olduğu belge sürümü; okuyucu bunu açar (F07 kabul testi). */
  documentVersionId: string | null;
  documentId: string | null;
  documentName: string | null;
  /** Kapsam görünürlüğü (F07-T05): belge türü, durumu, metnin kaynağı. */
  documentType: string | null;
  documentStatus: string | null;
  textOrigin: string | null;
  caseId: string | null;
  tags: string[];
  rawText: string;
  /**
   * Eşleşmenin kaynak metindeki yeri, **kod noktası** indeksi (F12-T14w).
   * Çekirdek kütüphaneyle aynı konumlayıcıyı kullanır; künye kipinde ya da
   * konum bulunamadığında `null` — arayüz **uydurma vurgu** çizmez.
   */
  matchStart: number | null;
  matchLength: number | null;
  /** Arayüzün gösterdiği pencere (kütüphaneyle aynı kural) ve kaynaktaki başı. */
  snippet: string;
  snippetStart: number;
  pageIndex: number | null;
  rank: number;
};

/** Arama filtreleri (F07-T03). Boş alan = filtre yok. */
export type SearchFilters = {
  documentTypes: string[];
  /** Belgeye kaynaklı olayın tarih rolü (tebliğ, sözleşme…). */
  dateRole: string | null;
  /** Belgelerin taşıması gereken **tüm** etiketler. */
  tags: string[];
  /** "any" | "ocr" | "native" */
  ocrStatus: string | null;
};

/** Arama kipi (F07-T02). `auto` kullanıcının yazımından kipi çıkarır. */
export type SearchMode = "auto" | "exact" | "flexible" | "phrase" | "docket";

export type SearchPage = {
  caseId: string;
  query: string;
  /** Tırnaklar atılmış, kipe göre çözümlenmiş metin (alıntı işaretlemesi). */
  resolvedQuery: string;
  /** Sunucunun çözümlediği kesin kip; `auto` dönmez. */
  mode: Exclude<SearchMode, "auto">;
  /** `case` = yalnız bu dosya. */
  scope: string;
  limit: number;
  returned: number;
  hasMore: boolean;
  nextCursor: string | null;
  /** Yalnız ilk sayfada istenir; arayüz artık `searchTotal` ile ayrı sayar. */
  total: number | null;
  filters: SearchFilters;
  /** Sayfanın doğrulama maliyeti (F15 aday penceresi) — dürüst ölçüm. */
  verification?: SearchVerification;
  hits: SearchHit[];
};

/**
 * Aday penceresi ölçümü (F15). Sayfa, adayları `bm25` sırasında pencere
 * pencere doğrular ve dolduğu an keser; `candidatesExamined` kaç adayın
 * gerçekten doğrulandığını söyler.
 */
export type SearchVerification = {
  candidatesExamined: number;
  windows: number;
  /** `true` = sayfa doldu, adayların tamamı doğrulanmadı. */
  stoppedEarly: boolean;
  scanMs: number;
};

/**
 * Ertelenmiş toplam sayımın sonucu (F15). Sayfa yanıtındaki `total` ile
 * **aynı** kuraldan gelir; farkı, sayfanın bu sayıyı beklememesidir.
 */
export type SearchTotal = {
  caseId: string;
  query: string;
  resolvedQuery: string;
  mode: Exclude<SearchMode, "auto">;
  scope: string;
  total: number;
  /** Çekirdekte sayımın sürdüğü süre (ms). */
  tookMs: number;
  filters: SearchFilters;
};

export type CaseTagRow = {
  tag: string;
  documentCount: number;
};

export type DocumentTagRow = {
  documentId: string;
  caseId: string;
  tag: string;
  createdAt: string;
};

export type AnchorLocationRow = {
  anchorId: string;
  caseId: string;
  documentVersionId: string;
  documentId: string | null;
  documentName: string | null;
  parseRunId: string;
  pageId: string | null;
  pageIndex: number | null;
  segmentId: string;
  startOffset: number;
  endOffset: number;
  exactQuote: string;
  anchorStatus: string;
  quoteIntact: boolean;
  /** Alıntının blok kutuları (segmentin koordinat uzayında). */
  quads: [number, number, number, number][];
  coordinateSpace: string | null;
  pageRotation: number;
  /** Anchor belgenin güncel sürümüne mi bağlı (F07-T12). */
  isCurrentVersion: boolean;
  currentVersionId: string | null;
  versionNo: number | null;
  currentVersionNo: number | null;
  /** Anchor sürümün en son ayrıştırmasına mı bağlı (F06-T10). */
  isCurrentRun: boolean;
};

export type RebindCandidate = {
  segmentId: string;
  pageId: string | null;
  pageIndex: number | null;
  startOffset: number;
  endOffset: number;
};

/** Kopmuş/eski bağlantı için yeniden bağlama önerisi; öneri kendiliğinden
 *  uygulanmaz, kullanıcı onayı gerekir. */
export type RebindSuggestion = {
  anchorId: string;
  quote: string;
  currentVersionId: string | null;
  versionNo: number | null;
  currentVersionNo: number | null;
  /** Anchor sürümün en son ayrıştırmasına mı bağlı (F06-T10). */
  isCurrentRun: boolean;
  status: "current" | "exact" | "ambiguous" | "unresolved";
  candidates: RebindCandidate[];
};

export type ParseResult = {
  parseRun: {
    id: string;
    documentVersionId: string;
    caseId: string;
    engine: string;
    engineVersion: string;
    status: string;
    pagesExpected: number | null;
    pagesProcessed: number;
    warnings: string;
    createdAt: string;
  };
  pages: number;
  storedSegments: number;
  warnings: string[];
  /** §17.3 uygulanan kaynak bütçesi ve gözlenen tepe değerler. */
  budget: WorkerBudgetView | null;
};

/**
 * §17.3 worker kaynak bütçesi (§17.3 profili).
 *
 * Sınırlar çekirdekte tek yerde tanımlıdır (`crates/ingest/src/budget.rs`);
 * arayüz yalnız **gösterir**, hesaplamaz.
 */
export type WorkerBudgetProfile = {
  kind: string;
  label: string;
  /** Saniye; `0` → CPU sınırı uygulanmaz (ör. AI profilinde). */
  cpuSeconds: number;
  memoryBytes: number;
  outputBytes: number;
  openFiles: number;
  wallClockSeconds: number;
};

/** Bir işte gerçekten uygulanan bütçe ve gözlenen kullanım (yalnız sayı). */
export type WorkerBudgetView = WorkerBudgetProfile & {
  elapsedMs: number;
  observedOutputBytes: number;
  peakMemoryBytes: number;
  /** Aşılan boyut: `cpu|memory|output|open_files|time` ya da `null`. */
  violated: string | null;
};

/**
 * Ayrıştırma ilerlemesi (F04-T07, F13; `parse-progress` / `redact-progress`).
 *
 * Yalnız aşama ve sayaç taşır: belge metni, dosya adı veya yol **yok**.
 * `total` bilinmiyorsa `null` — sıfır uydurulmaz.
 *
 * `runId` çağıranın ürettiği çalıştırma kimliğidir (aynı sürümde art arda iki
 * çalıştırmada kareler karışmasın). Kuyruktan başlatılan işlerde `null`:
 * arayüz o kareleri kendi çalıştırmasına yazmaz.
 */
export type ParseProgressEvent = {
  versionId: string;
  runId: string | null;
  stage: string;
  done: number;
  total: number | null;
};

/** Toplu ayrıştırma sonucu (§17.3). `peakParallel` gözlenen eşzamanlılıktır (≤ 2). */
export type BatchParseItem = {
  versionId: string;
  documentId: string;
  displayName: string;
  ok: boolean;
  pages: number;
  code: string | null;
  message: string | null;
};

export type BatchParseResult = {
  requested: number;
  succeeded: number;
  failed: number;
  pages: number;
  peakParallel: number;
  results: BatchParseItem[];
};

export type ImportOutcome =
  | { kind: "imported"; document: DocumentRow; version: DocumentVersionRow }
  | { kind: "duplicate"; documentId: string; versionId: string; displayName: string };

export type CasePatchInput = {
  title?: string;
  referenceCode?: string;
  jurisdictionLabel?: string;
  practiceArea?: string;
  sensitivity?: CaseRow["sensitivity"];
  defaultAiPolicy?: CaseRow["defaultAiPolicy"];
  retentionHold?: boolean;
};

/** IPC hatalarını tek biçime indirger; ham hata metni arayüze sızmaz. */
export function toApiError(error: unknown): ApiError {
  if (typeof error === "object" && error !== null && "code" in error && "message" in error) {
    const e = error as { code: unknown; message: unknown; retryable?: unknown };
    return {
      code: String(e.code),
      message: String(e.message),
      retryable: Boolean(e.retryable),
    };
  }
  return { code: "E_UI_UNKNOWN", message: t("api.unexpectedError"), retryable: false };
}

export const api = {
  createVault: (path: string, password: string) =>
    invoke<CreateVaultResult>("vault_create", { path, password }),
  openVault: (path: string, password: string) => invoke<VaultInfo>("vault_open", { path, password }),
  openWithRecovery: (path: string, recoveryKey: string) =>
    invoke<VaultInfo>("vault_open_with_recovery", { path, recoveryKey }),
  lockVault: () => invoke<void>("vault_lock"),
  vaultBackup: (destDir: string) => invoke<BackupResult>("vault_backup", { destDir }),
  /**
   * Otomatik yedek klasörünü saklama politikasına göre tarar. Hedef **kasadaki**
   * `backup.schedule` ayarından okunur; keyfi yol verilemez. `dryRun=false`
   * yalnız bu kasanın kimliğini taşıyan yedekleri siler.
   */
  vaultBackupRetention: (dryRun: boolean, keepDaily: number, keepWeekly: number) =>
    invoke<BackupRetentionReport>("vault_backup_retention", {
      dryRun,
      keepDaily,
      keepWeekly,
    }),
  backupRunList: (limit = 20) => invoke<BackupRunRow[]>("backup_run_list", { limit }),
  /** Kasa ayarı okur (kapsam `vault`). Kayıt yoksa `null` — "boş değer" değil. */
  vaultSettingGet: (key: string) => invoke<SettingRow | null>("vault_setting_get", { key }),
  /** Kasa ayarını yazar ve **geri okunan** satırı döndürür (sürüm artar). */
  vaultSettingSet: (key: string, value: unknown) =>
    invoke<SettingRow>("vault_setting_set", { key, value }),
  /** Kasa ayarını siler; satır var mıydı bilgisini döndürür. */
  vaultSettingDelete: (key: string) => invoke<boolean>("vault_setting_delete", { key }),
  vaultGc: (dryRun: boolean) => invoke<VaultGcResult>("vault_gc", { dryRun }),
  /**
   * `blobs/` klasörünün disk tarafı: kaydı olmayan dosyalar ve eşikten eski
   * geçici dosyalar. `dryRun=false` yalnız **kanıtlı artıkları** siler.
   */
  vaultBlobDiskSweep: (dryRun: boolean) =>
    invoke<BlobDiskResult>("vault_blob_disk_sweep", { dryRun }),
  vaultChangePassword: (oldPassword: string, newPassword: string) =>
    invoke<void>("vault_change_password", { oldPassword, newPassword }),
  vaultRestore: (backupDir: string, destDir: string) =>
    invoke<RestoreResult>("vault_restore", { backupDir, destDir }),
  vaultPreUpdateBackups: () => invoke<PreUpdateBackup[]>("vault_pre_update_backups"),
  vaultRollbackPreUpdate: (backupFile: string, confirmation: string) =>
    invoke<RollbackResult>("vault_rollback_pre_update", { backupFile, confirmation }),
  jobQueueStatus: () => invoke<JobQueueView>("job_queue_status"),
  jobQueueRecover: () => invoke<JobRecovery>("job_queue_recover"),
  jobCancel: (jobId: string) => invoke<JobCancelResult>("job_cancel", { jobId }),
  jobRetry: (jobId: string) => invoke<JobRetryView>("job_retry", { jobId }),
  jobRun: (jobId: string) => invoke<JobRetryView>("job_run", { jobId }),
  jobUnblock: (jobId: string) => invoke<JobRow>("job_unblock", { jobId }),
  status: () => invoke<VaultStatus>("vault_status"),

  caseList: (includeArchived = false) => invoke<CaseRow[]>("case_list", { includeArchived }),
  caseCreate: (input: NewCaseInput) => invoke<CaseRow>("case_create", { input }),
  caseGet: (id: string) => invoke<CaseRow | null>("case_get", { id }),
  caseUpdate: (id: string, patch: CasePatchInput, rowVersion: number) =>
    invoke<CaseRow>("case_update", { id, patch, rowVersion }),
  caseArchive: (id: string) => invoke<CaseRow>("case_archive", { id }),
  caseRestore: (id: string) => invoke<CaseRow>("case_restore", { id }),
  caseDelete: (id: string) => invoke<void>("case_delete", { id }),

  documentList: (caseId: string) => invoke<DocumentRow[]>("document_list", { caseId }),
  documentImport: (caseId: string, path: string) =>
    invoke<ImportOutcome>("document_import", { caseId, path }),
  documentParse: (
    versionId: string,
    ocr = false,
    ocrLang = DEFAULT_OCR_LANG,
    textEncoding = "auto",
    password?: string,
    runId?: string,
  ) =>
    invoke<ParseResult>("document_parse", {
      versionId,
      ocr,
      ocrLang,
      textEncoding,
      password,
      runId,
    }),
  /**
   * §17.3 toplu ayrıştırma: **bekleyen** belgeler (güncel sürümü var, başarılı
   * ayrıştırması yok) en fazla iki worker'la ayrıştırılır. Sonuç belge başına
   * gerçektir; `failed` sayısı uydurulmuş "tamam" değildir.
   */
  documentsParsePending: (caseId: string, limit = 4) =>
    invoke<BatchParseResult>("documents_parse_pending", { caseId, limit }),
  searchSegments: (caseId: string, query: string, limit = 50) =>
    invoke<SearchHit[]>("search_segments", { caseId, query, limit }),
  /** Filtreli + keyset sayfalı arama (F07-T03/T05); kip F07-T02. */
  searchPage: (
    caseId: string,
    query: string,
    filters: SearchFilters,
    options: {
      limit?: number;
      cursor?: string | null;
      includeTotal?: boolean;
      mode?: SearchMode;
    } = {},
  ) =>
    invoke<SearchPage>("search_segments_page", {
      input: {
        caseId,
        query,
        filters,
        limit: options.limit ?? 25,
        cursor: options.cursor ?? null,
        includeTotal: options.includeTotal ?? false,
        mode: options.mode ?? "auto",
      },
    }),

  /**
   * Ertelenmiş toplam sayım (F15): sayfa gösterildikten **sonra** çağrılır.
   * `includeTotal: true` ile aynı sayıyı verir, ama ilk sonuçları geciktirmez.
   */
  searchTotal: (caseId: string, query: string, filters: SearchFilters, mode: SearchMode = "auto") =>
    invoke<SearchTotal>("search_segments_total", {
      input: { caseId, query, filters, mode },
    }),

  documentTags: (documentId: string) => invoke<string[]>("document_tags", { documentId }),
  documentTagsForCase: (caseId: string) =>
    invoke<DocumentTagRow[]>("document_tags_for_case", { caseId }),
  caseTags: (caseId: string) => invoke<CaseTagRow[]>("case_tags", { caseId }),
  documentTagAdd: (documentId: string, tag: string) =>
    invoke<string[]>("document_tag_add", { documentId, tag }),
  documentTagRemove: (documentId: string, tag: string) =>
    invoke<string[]>("document_tag_remove", { documentId, tag }),

  eventList: (caseId: string) => invoke<EventRow[]>("event_list", { caseId }),
  eventCreate: (caseId: string, input: NewEventInput) =>
    invoke<EventRow>("event_create", { caseId, input }),
  eventConfirm: (id: string) => invoke<EventRow>("event_confirm", { id }),
  eventUpdate: (id: string, expectedRowVersion: number, input: EventPatchInput) =>
    invoke<EventRow>("event_update", { id, expectedRowVersion, input }),
  eventDelete: (id: string) => invoke<void>("event_delete", { id }),
  eventSources: (eventId: string) => invoke<EventSourceRow[]>("event_sources", { eventId }),
  eventLinkSource: (eventId: string, anchorId: string, relation: string) =>
    invoke<EventSourceRow>("event_link_source", { eventId, anchorId, relation }),
  eventUnlinkSource: (id: string) => invoke<void>("event_unlink_source", { id }),

  taskList: (caseId: string, includeDone = false) =>
    invoke<TaskRow[]>("task_list", { caseId, includeDone }),
  taskCreate: (caseId: string, input: NewTaskInput) =>
    invoke<TaskRow>("task_create", { caseId, input }),
  taskComplete: (id: string) => invoke<TaskRow>("task_complete", { id }),
  taskDelete: (id: string) => invoke<void>("task_delete", { id }),
  taskConfirmDate: (id: string) => invoke<TaskRow>("task_confirm_date", { id }),
  taskReminders: (caseId: string, today: string) =>
    invoke<ReminderRow[]>("task_reminders", { caseId, today }),
  taskRemindersEnqueue: (caseId: string, today: string) =>
    invoke<ReminderEnqueueResult>("task_reminders_enqueue", { caseId, today }),
  /** Kuyruktaki hatırlatıcıları **yerel bildirim** olarak gösterir (REQ-028).
   *  `delivered_at` yalnız OS kabul ettiğinde yazılır; metin görev/dosya adı taşımaz. */
  notificationsDeliver: (caseId: string) =>
    invoke<NotificationDelivery>("notifications_deliver", { caseId }),

  anchorList: (caseId: string) => invoke<AnchorRow[]>("anchor_list", { caseId }),
  anchorLocate: (anchorId: string) =>
    invoke<AnchorLocationRow | null>("anchor_locate", { anchorId }),
  providerProbe: () => invoke<AdapterView[]>("provider_probe"),
  providerProbeRun: (adapterId: string) =>
    invoke<CliProbeView>("provider_probe_run", { input: { adapterId } }),
  providerProbeCancel: () => invoke<boolean>("provider_probe_cancel"),
  cliArchReport: () => invoke<CliArchReport>("cli_arch_report"),
  workerPackageReport: () => invoke<WorkerPackageView>("worker_package_report"),
  /** §17.3 kaynak bütçesi profilleri (tek kaynak: çekirdek `budget.rs`). */
  workerBudgets: () => invoke<WorkerBudgetProfile[]>("worker_budgets"),
  cliCapabilityMatrix: () => invoke<CliCapabilityMatrix>("cli_capability_matrix"),
  /** F10-T08: sertleştirme davranış sınaması — **gerçek istem** gönderir. */
  cliHardeningProbe: (adapterId: string) =>
    invoke<CliHardeningProbe>("cli_hardening_probe", { input: { adapterId } }),
  cliAttackProbe: () => invoke<CliAttackReport>("cli_attack_probe"),
  cliResidueScan: (adapterId: string) =>
    invoke<CliResidueScan>("cli_residue_scan", { input: { adapterId } }),
  cliResidueMeasure: (adapterId: string, confirmUserHome: boolean) =>
    invoke<CliResidueMeasure>("cli_residue_measure", {
      input: { adapterId, confirmUserHome },
    }),
  cliResidueCleanup: (adapterId: string, measuredAtUnix: number, paths: string[]) =>
    invoke<CliResidueCleanup>("cli_residue_cleanup", {
      input: { adapterId, measuredAtUnix, paths },
    }),
  cliStaleSandboxSweep: () => invoke<CliSandboxSweep>("cli_stale_sandbox_sweep"),

  documentRedact: (versionId: string, terms: string[], runId: string) =>
    invoke<RedactionResult>("document_redact", { versionId, terms, runId }),
  documentRedactRegions: (
    versionId: string,
    regions: Array<{ pageIndex: number; rect: [number, number, number, number] }>,
    runId: string,
  ) => invoke<RedactionResult>("document_redact_regions", { versionId, regions, runId }),
  /** Dosyanın maskeleme sicili: her plan satırı belge adı/sürüm/bölge sayısıyla. */
  redactionPlanList: (caseId: string) =>
    invoke<RedactionPlanRow[]>("redaction_plan_list", { caseId }),
  /** Planın bölgeleri — yazılma sırasıyla. */
  redactionPlanRegions: (planId: string) =>
    invoke<RedactionRegionRow[]>("redaction_plan_regions", { planId }),
  exportJson: (caseId: string, destPath: string) =>
    invoke<ExportResult>("export_json", { caseId, destPath }),
  exportCsv: (caseId: string, destPath: string) =>
    invoke<ExportResult>("export_csv", { caseId, destPath }),
  exportDocx: (caseId: string, destPath: string) =>
    invoke<ExportResult>("export_docx", { caseId, destPath }),
  exportPdf: (caseId: string, destPath: string) =>
    invoke<ExportResult>("export_pdf", { caseId, destPath }),
  exportPackage: (caseId: string, destDir: string, password?: string) =>
    invoke<PackageResult>("export_package", { caseId, destDir, password }),
  caseCoverage: (caseId: string) => invoke<ExportCoverage>("case_coverage", { caseId }),
  exportList: (caseId: string) => invoke<ExportRecordRow[]>("exports_list", { caseId }),
  /** Bir çıktının kaynak sürüm kalemleri (şartname §16.3). */
  exportItems: (exportId: string) =>
    invoke<ExportItemRow[]>("export_items_list", { exportId }),

  aiOverview: (caseId: string) => invoke<AiOverview>("ai_overview", { caseId }),
  providerApiProfileSave: (endpoint: string, model: string) =>
    invoke<ProviderProfileRow>("provider_api_profile_save", { endpoint, model }),
  aiSecretStatus: () => invoke<ApiKeyStatus>("ai_secret_status"),
  aiSecretStore: (apiKey: string) => invoke<ApiKeyStatus>("ai_secret_store", { apiKey }),
  aiSecretClear: () => invoke<ApiKeyStatus>("ai_secret_clear"),
  aiConsentPreview: (
    caseId: string,
    documentIds: string[],
    maskTerms?: string[] | null,
    maskPlanId?: string | null,
  ) =>
    invoke<ConsentPreview>("ai_consent_preview", {
      caseId,
      documentIds,
      maskTerms: maskTerms ?? null,
      maskPlanId: maskPlanId ?? null,
    }),
  /**
   * Onay alır. **Maske onayın parçasıdır**: `maskTerms`/`maskPlanId` verilirse
   * onaylanan maske tanımı kayda bağlanır ve çalıştırma aynı maskeyi getirmezse
   * çekirdek reddeder (`E_AI_MASK_CHANGED`). Terimler kasaya yazılmaz, yalnız
   * tanım özeti (`outboundTransformId`) saklanır.
   */
  aiConsentCreate: (
    caseId: string,
    providerId: string,
    purpose: string,
    documentIds: string[],
    maskTerms: string[] | null = null,
    maskPlanId: string | null = null,
  ) =>
    invoke<TransferConsentRow>("ai_consent_create", {
      caseId,
      providerId,
      purpose,
      documentIds,
      maskTerms,
      maskPlanId,
    }),
  aiConsentRevoke: (consentId: string) => invoke<void>("ai_consent_revoke", { consentId }),
  aiConsentList: (caseId: string) =>
    invoke<TransferConsentListRow[]>("ai_consent_list", { caseId }),
  aiReceiptList: (caseId: string) =>
    invoke<TransferReceiptRow[]>("ai_receipt_list", { caseId }),
  /**
   * Çalıştırmayı yürütür. `maskTerms` verilirse gönderilen metin **çekirdekte**
   * maskelenir; terimler kasadan çıkmaz, yalnız sayı ve özet sicile düşer.
   * `maskPlanId` verilirse karartma planının bölgelerinden türetilen terimler
   * de aynı maskeye eklenir (terimler arayüze dönmez).
   *
   * **Görev türü gönderilmez**: çekirdek onu onayın amacından türetir
   * (şartname §13.5) — onaylanan amaç dışında bir görev koşturulamaz.
   *
   * `question` yalnız `soru` amacında verilir (3–500 karakter); başka görevde
   * gönderilirse çekirdek `E_AI_QUESTION` ile reddeder.
   */
  aiRunExecute: (
    caseId: string,
    providerId: string,
    consentId: string,
    maskTerms: string[] | null = null,
    maskPlanId: string | null = null,
    question: string | null = null,
  ) =>
    invoke<AiCandidateRow>("ai_run_execute", {
      caseId,
      providerId,
      consentId,
      maskTerms,
      maskPlanId,
      question,
    }),
  aiCandidatesList: (runId: string) => invoke<AiCandidateRow[]>("ai_candidates_list", { runId }),
  /** Çalıştırmada cihazdan **çıkan** belge sürümleri (gönderim sicili). */
  aiContextItems: (runId: string) => invoke<AiContextItemRow[]>("ai_context_items", { runId }),
  aiTransferSegments: (runId: string) =>
    invoke<TransferSegmentRow[]>("ai_transfer_segments", { runId }),
  /** Çalıştırmanın **görünen** model yanıtı (şema hatasında da saklanır). */
  aiMessages: (runId: string) => invoke<AiMessageRow[]>("ai_messages_list", { runId }),
  /**
   * F11-T08 — çalıştırmanın incelenen kapsamı ve yanıtın dayanak durumu.
   * Çekirdekte, okuma anında hesaplanır; "sınırlı" işareti tahmin değildir.
   */
  aiAnswerBasis: (runId: string) => invoke<AiAnswerBasisRow>("ai_answer_basis", { runId }),
  /** F11-T11 — talimat saldırısı, sahte kaynak ve şema taşması değerlendirmesi. */
  aiAttackAssessment: (runId: string) =>
    invoke<AttackAssessment>("ai_attack_assessment", { runId }),
  /** F11-T12 — model/prompt sürümü bazında kalite ölçümü (okuma anında türetilir). */
  aiQualityReport: (caseId: string) =>
    invoke<AiQualityReport>("ai_quality_report", { caseId }),
  aiCandidatePromote: (candidateId: string, caseId: string) =>
    invoke<string>("ai_candidate_promote", { candidateId, caseId }),
  aiCandidateValidate: (runId: string, candidateType: string, payload: string) =>
    invoke<CandidateReport>("ai_candidate_validate", { runId, candidateType, payload }),
  aiCandidateRecord: (runId: string, candidateType: string, payload: string) =>
    invoke<AiCandidateRow>("ai_candidate_record", { runId, candidateType, payload }),
  aiCandidateRevalidate: (candidateId: string) =>
    invoke<AiCandidateRow>("ai_candidate_revalidate", { candidateId }),

  precedentList: () => invoke<PrecedentRow[]>("precedent_list"),
  precedentCreate: (input: {
    court: string;
    chamber: string | null;
    docketNo: string | null;
    decisionNo: string | null;
    applicationNo: string | null;
    decisionDate: string | null;
    title: string | null;
    sourceUrl: string | null;
    userTags: string[];
    legalIssue: string | null;
  }) => invoke<PrecedentRow>("precedent_create", { input }),
  precedentNoteList: (precedentId: string) =>
    invoke<PrecedentNoteRow[]>("precedent_note_list", { precedentId }),
  precedentNoteCreate: (
    precedentId: string,
    input: {
      caseIdOptional: string | null;
      usefulPassageAnchor: string | null;
      similarityNote: string;
      distinguishingNote: string;
      userConclusion: string;
    },
  ) => invoke<PrecedentNoteRow>("precedent_note_create", { precedentId, input }),
  precedentTextAdd: (
    precedentId: string,
    input: {
      sourceKind: "paste" | "document" | "file";
      text: string;
      documentVersionId: string | null;
    },
  ) => invoke<PrecedentVersionRow>("precedent_text_add", { precedentId, input }),
  precedentVersionList: (precedentId: string) =>
    invoke<PrecedentVersionRow[]>("precedent_version_list", { precedentId }),
  /** Kasadaki belge sürümünün çıkarılmış metninden emsal tam metni (F12-T13). */
  precedentTextFromDocument: (precedentId: string, documentVersionId: string) =>
    invoke<PrecedentDocumentText>("precedent_text_from_document", {
      precedentId,
      documentVersionId,
    }),
  /** Belgenin sürümleri, en yeniden eskiye. Seçim kullanıcıya bırakılır. */
  documentVersionList: (documentId: string) =>
    invoke<DocumentVersionRow[]>("document_version_list", { documentId }),
  precedentQuoteVerify: (precedentId: string, quote: string) =>
    invoke<QuoteVerificationRow>("precedent_quote_verify", { precedentId, quote }),
  /** Metindeki tüm tırnaklı alıntıları **seçili kararın** tam metninde denetler. */
  precedentInTextCheck: (precedentId: string, text: string) =>
    invoke<PrecedentInTextCheck>("precedent_in_text_check", {
      precedentId,
      input: { text },
    }),
  /** Metindeki tüm tırnaklı alıntıları **bütün kütüphanenin** güncel tam metinlerinde arar. */
  precedentLibraryInTextCheck: (text: string) =>
    invoke<LibraryInTextCheck>("precedent_library_in_text_check", {
      input: { text },
    }),
  /** Bibliyografik künye (F12-T12): künye, kaynak bağlantısı, erişim tarihi. */
  precedentBibliography: (precedentId: string) =>
    invoke<PrecedentBibliography>("precedent_bibliography", { precedentId }),
  /** Emsal kütüphanesi araması (F12-T10); kapsam dosya aramasından ayrıdır. */
  precedentSearch: (input: { text: string; mode: SearchMode; limit?: number }) =>
    invoke<PrecedentSearchPage>("precedent_search", { input }),
  /** Kaynak kullanım koşulu (F12-T11). */
  precedentTermsGet: (precedentId: string) =>
    invoke<PrecedentUsageTerms>("precedent_terms_get", { precedentId }),
  precedentTermsSet: (
    precedentId: string,
    input: {
      usageBasis: UsageBasis;
      redistribution: Redistribution;
      termsUrl: string | null;
      termsNote: string;
    },
  ) => invoke<PrecedentUsageTerms>("precedent_terms_set", { precedentId, input }),
  /** Dağıtım kapısı özeti: kaç kayıt izinli, kaçı değil. */
  precedentCorpusCoverage: () =>
    invoke<CorpusCoverage>("precedent_corpus_coverage"),
  /** Korpus dışa aktarımı; izinsiz metin dosyaya yazılmaz. */
  precedentCorpusExport: (mode: "permitted_only" | "all", destPath: string) =>
    invoke<CorpusExportResult>("precedent_corpus_export", { mode, destPath }),
  /** Toplu içe alma (F12-T06): seçilen dosyalar + isteğe bağlı CSV künye listesi. */
  precedentBulkImport: (input: {
    files: string[];
    manifestPath: string | null;
    defaults: {
      court: string;
      chamber: string;
      sourceUrl: string;
      tags: string[];
      legalIssue: string;
    };
  }) => invoke<BulkImportReport>("precedent_bulk_import", { input }),
  /** Dış bağlayıcı sicili: belgelenmiş kaynaklar, hiçbiri etkin değil. */
  precedentConnectorList: () => invoke<ConnectorCatalog>("precedent_connector_list"),
  citationCheckList: (caseId: string, versionId: string) =>
    invoke<CitationCheckRow[]>("citation_check_list", { caseId, versionId }),
  citationMeaningReview: (checkId: string, review: string, note: string) =>
    invoke<CitationCheckRow>("citation_meaning_review", { checkId, review, note }),
  citationContext: (checkId: string, radius = 120) =>
    invoke<CitationContext>("citation_context", { checkId, radius }),
  citationCheckCreate: (input: {
    caseId: string;
    inputDocumentVersionId: string;
    extractedCitation: string;
    candidatePrecedentId: string | null;
    identityMatch: "match" | "mismatch" | "unknown";
    quoteText: string | null;
    reasonCodes: string[];
  }) => invoke<CitationCheckRow>("citation_check_create", { input }),

  claimList: (caseId: string) => invoke<ClaimRow[]>("claim_list", { caseId }),
  claimCreate: (
    caseId: string,
    input: { claimantActorId: string | null; claimText: string; claimKind: string; sourceAnchorId: string | null },
  ) => invoke<ClaimRow>("claim_create", { caseId, input }),
  inTextQuoteCheck: (caseId: string, input: { text: string; documentId: string | null }) =>
    invoke<InTextQuoteCheck>("in_text_quote_check", { caseId, input }),
  evidenceLinkList: (claimId: string) => invoke<EvidenceLinkRow[]>("evidence_link_list", { claimId }),
  evidenceLinkCreate: (
    caseId: string,
    input: { claimId: string; sourceAnchorId: string; relation: string; rationale: string },
  ) => invoke<EvidenceLinkRow>("evidence_link_create", { caseId, input }),

  claimRelationList: (claimId: string) =>
    invoke<ClaimRelationRow[]>("claim_relation_list", { claimId }),
  claimRelationCreate: (
    caseId: string,
    claimId: string,
    input: { relatedClaimId: string; relation: string; rationale: string },
  ) => invoke<ClaimRelationRow>("claim_relation_create", { caseId, claimId, input }),

  reviewItemList: (caseId: string, reviewState?: string) =>
    invoke<ReviewItemRow[]>("review_item_list", { caseId, reviewState: reviewState ?? null }),
  reviewItemCreate: (
    caseId: string,
    input: { itemKind: string; payload: unknown; sourceAnchorIds: string[]; aiRunId: string | null },
  ) => invoke<ReviewItemRow>("review_item_create", { caseId, input }),
  reviewDecide: (
    itemId: string,
    decision: "accept" | "reject" | "edit" | "request_evidence",
    rationale: string,
    editedPayload?: unknown,
  ) =>
    invoke<ReviewItemRow>("review_decide", {
      itemId,
      decision,
      editedPayload: editedPayload ?? null,
      reviewer: "local-user",
      rationale,
    }),
  reviewSupersede: (itemId: string, supersededByItemId: string) =>
    invoke<ReviewItemRow>("review_supersede", { itemId, supersededByItemId }),
  reviewCommit: (
    itemId: string,
    decision: "accept" | "edit",
    target: ReviewTargetInput,
    rationale: string,
  ) =>
    invoke<ReviewCommitResult>("review_commit", {
      itemId,
      decision,
      target,
      reviewer: "local-user",
      rationale,
    }),
  reviewOutboxPending: (caseId: string) =>
    invoke<OutboxEventRow[]>("review_outbox_pending", { caseId }),
  contradictionAssess: (
    caseId: string,
    itemId: string,
    verdict: string,
    rationale: string,
    reviewer: string,
  ) =>
    invoke<ContradictionAssessmentRow>("contradiction_assess", {
      caseId,
      itemId,
      verdict,
      rationale,
      reviewer,
    }),
  contradictionAssessments: (itemId: string) =>
    invoke<ContradictionAssessmentRow[]>("contradiction_assessments", { itemId }),
  reviewHistory: (itemId: string) => invoke<ReviewDecisionRow[]>("review_history", { itemId }),

  casePartyList: (caseId: string) => invoke<CaseParties>("case_party_list", { caseId }),
  casePartyAdd: (
    caseId: string,
    input: {
      displayName: string;
      kind: string;
      role: string;
      roleNote?: string | null;
      actorId?: string | null;
    },
  ) =>
    invoke<CaseParticipantRow>("case_party_add", {
      caseId,
      displayName: input.displayName,
      kind: input.kind,
      role: input.role,
      roleNote: input.roleNote ?? null,
      actorId: input.actorId ?? null,
    }),
  casePartyRemove: (participantId: string) =>
    invoke<void>("case_party_remove", { participantId }),
  actorMerge: (sourceActorId: string, targetActorId: string, reviewer: string) =>
    invoke<ActorMergeRow>("actor_merge", { sourceActorId, targetActorId, reviewer }),
  actorMergeUndo: (mergeId: string) => invoke<ActorMergeRow>("actor_merge_undo", { mergeId }),

  checklistTemplates: (caseId: string) =>
    invoke<ChecklistTemplateRow[]>("checklist_templates", { caseId }),
  checklistCopy: (caseId: string, templateId: string) =>
    invoke<ChecklistCopyResult>("checklist_copy", { caseId, templateId }),
  checklistItems: (caseId: string) =>
    invoke<CaseChecklistItemRow[]>("checklist_items", { caseId }),
  checklistItemState: (
    itemId: string,
    newState: ChecklistItemState,
    linkedDocumentIds: string[],
    note: string,
    expectedRowVersion: number,
  ) =>
    invoke<CaseChecklistItemRow>("checklist_item_state", {
      itemId,
      newState,
      linkedDocumentIds,
      note,
      expectedRowVersion,
    }),
  anchorRebindSuggestion: (anchorId: string) =>
    invoke<RebindSuggestion>("anchor_rebind_suggestion", { anchorId }),
  anchorRebind: (anchorId: string, segmentId: string, startOffset: number) =>
    invoke<AnchorRow>("anchor_rebind", { anchorId, segmentId, startOffset }),
  anchorCreate: (input: {
    caseId: string;
    documentVersionId: string;
    parseRunId: string;
    segmentId: string;
    startOffset: number;
    endOffset: number;
    exactQuote: string;
  }) => invoke<AnchorRow>("anchor_create", { input }),

  markCreateFromSelection: (
    input: {
      caseId: string;
      documentVersionId: string;
      parseRunId: string;
      segmentId: string;
      startOffset: number;
      endOffset: number;
      exactQuote: string;
    },
    label: string,
  ) => invoke<{ anchor: AnchorRow; mark: MarkRow }>("mark_create_from_selection", { input, label }),
  noteCreateFromSelection: (
    input: {
      caseId: string;
      documentVersionId: string;
      parseRunId: string;
      segmentId: string;
      startOffset: number;
      endOffset: number;
      exactQuote: string;
    },
    note: { title: string; body: string },
  ) => invoke<{ anchor: AnchorRow; note: NoteRow }>("note_create_from_selection", { input, note }),
  markCreateRegion: (input: {
    caseId: string;
    documentVersionId: string;
    pageId: string;
    rects: [number, number, number, number][];
    label: string;
  }) => invoke<MarkRow>("mark_create_region", { input }),
  marksForVersion: (versionId: string) => invoke<MarkRow[]>("marks_for_version", { versionId }),
  markDelete: (markId: string) => invoke<void>("mark_delete", { markId }),
  documentPages: (versionId: string) =>
    invoke<DocumentPages | null>("document_pages", { versionId }),
  documentPagePreview: (versionId: string, pageIndex: number, dpi = 96) =>
    invoke<PagePreviewView>("document_page_preview", { versionId, pageIndex, dpi }),
  documentInventory: (versionId: string) =>
    invoke<DocumentInventory>("document_inventory", { versionId }),
  noteList: (caseId: string) => invoke<NoteRow[]>("note_list", { caseId }),
  noteCreate: (caseId: string, input: { title: string; body: string; sourceAnchorIds: string[] }) =>
    invoke<NoteRow>("note_create", { caseId, input }),
  noteDelete: (id: string) => invoke<void>("note_delete", { id }),
  noteGet: (id: string) => invoke<NoteRow | null>("note_get", { id }),
  noteUpdate: (
    id: string,
    expectedRowVersion: number,
    input: { title: string; body: string; sourceAnchorIds: string[] },
  ) => invoke<NoteRow>("note_update", { id, expectedRowVersion, input }),
  noteUndo: (id: string, expectedRowVersion: number) =>
    invoke<NoteRow>("note_undo", { id, expectedRowVersion }),
  noteRedo: (id: string, expectedRowVersion: number) =>
    invoke<NoteRow>("note_redo", { id, expectedRowVersion }),
  noteRevisions: (id: string) => invoke<NoteRevisionRow[]>("note_revisions", { id }),
  noteDraftSave: (
    caseId: string,
    noteId: string | null,
    input: { title: string; body: string; sourceAnchorIds: string[]; baseRowVersion: number | null },
  ) => invoke<NoteDraftRow>("note_draft_save", { caseId, noteId, input }),
  noteDraftGet: (caseId: string, noteId: string | null) =>
    invoke<NoteDraftRow | null>("note_draft_get", { caseId, noteId }),
  noteDraftClear: (caseId: string, noteId: string | null) =>
    invoke<boolean>("note_draft_clear", { caseId, noteId }),
  /**
   * Denetim defteri (kasa geneli) — en yeni önce. `limit` **çekirdekte**
   * kırpılır (1..200); `category` verilirse yalnız o kategori.
   */
  auditEventList: (limit?: number, category?: string | null) =>
    invoke<AuditEventRow[]>("audit_event_list", {
      limit: limit ?? null,
      category: category ?? null,
    }),
  /** Denetim zinciri bütünlüğü: kurcalama çalışan üründe ölçülür. */
  auditChainCheck: () => invoke<AuditChainStatus>("audit_chain_check"),
  /**
   * Teşhis: sürüm **çekirdekten** (`env!("CARGO_PKG_VERSION")`), protokol ve
   * platform. Arayüz paketinin sürümü ayrı satırda durur; ikisi ayrışırsa
   * teşhis kartı uyarır.
   */
  systemInfo: () => invoke<SystemInfo>("system_info"),
};

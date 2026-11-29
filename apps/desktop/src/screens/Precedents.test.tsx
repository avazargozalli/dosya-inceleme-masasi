// @vitest-environment jsdom
//
// Emsal (Precedents) ekranı davranış testi. Lib testleri (`precedents`,
// `precedent-terms`, `precedent-document`) metin parçalarını doğrular; burada
// 1453 satırlık ekran gerçekten render edilip ürün kararlarının arayüzde
// uygulandığı ölçülür. Ölçülen kararlar:
//
// 1. Kütüphane: satır sayısı sunucudan; her satırda yeniden dağıtım izni rozeti
//    (izinli / izinsiz / izin bilinmiyor) ve künye tamlığı; eksik başlık/tarih
//    uydurulmaz ("başlıksız", "tarih yok").
// 2. Karar ekleme: boş mahkeme **gönderilmez** (E_COURT); künye kırpılır, boş
//    isteğe bağlı alan `null` olur, etiketler virgülden ayrılıp boşlar atılır.
// 3. Kullanım koşulu: kayıt sunucudan forma yazılır; kaydetme tam sözleşmeyle
//    gider (bağlantı kırpılır, boşsa `null`), liste ve dağıtım kapsamı tazelenir.
//    "İzinli" işaretlemek yazılı dayanak ister (E_TERMS uyarısı).
// 4. Korpus kapısı: kapsam sunucudan; izinli < metinli ise kapı kapalı ve
//    dışlanma nedenleri yazılır; "tümü" kipi kapalıyken not düşülür; hedef
//    seçilmeden çekirdeğe gidilmez.
// 5. Bibliyografya: eksik alanlar, erişim tarihi ve dayanağı, tam metin durumu;
//    kopyalama panoya **gerçek metni** yazar, hata sessiz yutulmaz.
// 6. Tam metin: yapıştırılan metin **olduğu gibi** gider; sürümler/künye ve
//    dağıtım kapsamı tazelenir; metin değişince eski alıntı hükmü silinir.
// 7. Alıntı doğrulama: metin yoksa düğme kapalı; sonuç lib'in dürüst cümlesiyle
//    ve tarama notuyla yazılır; hüküm atıf kontrolü alanına taşınır.
// 8. Kasadan aktarım: belge/sürüm yoksa neden yazılır ve düğme kapalı; aktarım
//    seçilen sürümle gider; kısmi/OCR/metinsiz/aynı-metin uyarıları gizlenmez.
// 9. Toplu içe alma: seçilen dosyalar ve varsayılanlar tam sözleşmeyle gider;
//    rapor sayıları, liste hash'i ve çakışma notu sunucudan gelir.
// 10. Atıf kontrolü: künye ve alıntı boyutları ayrı yazılır; kontrol tam
//     sözleşmeyle kaydedilir (kontrol edilmedi → `text_not_checked`).
// 11. Anlam incelemesi: bağlam gerçek metinden gelir ve alıntı işaretlenir;
//     hüküm gerekçesiyle kaydedilir.
// 12. **Ölçülen kusur:** emsal değişince önceki emsalin notları, sürümleri,
//     künyesi ve koşul formu ekranda kalmamalı (INV-05). Kalmadığı ölçülür,
//     çünkü "Koşulu kaydet" o pencere içinde **önceki emsalin izin kaydını yeni
//     emsale yazıyordu**.
// 13. **Ölçülen kusur:** dosya değişince önceki dosyanın belge sürümü seçimi ve
//     atıf kontrolleri temizlenmeli; aksi hâlde kontrol **başka dosyanın
//     belgesine** yazılıyordu.
// 14. **Ölçülen kusur:** başarısız alıntı doğrulaması eski sonucu/hata
//     bildirimini bırakmaz (çelişkili ekran).
// 15. **Ölçülen kusur:** alıntı metni değişince önceki doğrulama hükmü ve
//     "atıf alanına taşı" düğmesi ekranda kalıyordu — doğrulanmamış yeni
//     metnin hükmü atıf kontrolüne taşınabiliyordu.
// 16. **Ölçülen kusur:** uçuştaki doğrulama yanıtı, kullanıcı metni
//     değiştirdikten sonra yeni alıntının hükmü gibi yazılıyordu (geç yanıt
//     istek anındaki metne bağlı değildi).
// 17. **Ölçülen kusur:** doğrulama uçuştayken başka emsal seçilirse eski
//     emsalin hükmü yeni emsalin (boş) alıntı alanının altında görünüyordu
//     (INV-05).

import { act, cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { formatSize } from "../lib/format";
import { t } from "../lib/i18n";
import {
  accessBasisLabel,
  bibliographyMissingText,
  bulkOutcomeLabel,
  bulkReportSummary,
  libraryCheckSummary,
  libraryMatchCitation,
  libraryQuoteFindingText,
  precedentInTextSummary,
  precedentPositionText,
  precedentQuoteFindingText,
  quoteScanNote,
  quoteStateText,
  versionSourceLabel,
  versionStateText,
} from "../lib/precedents";
import {
  corpusGateText,
  corpusResultText,
  coverageText,
  exclusionReasonLabel,
  redistributionLabel,
  termsRecordedText,
  usageBasisLabel,
} from "../lib/precedent-terms";
import {
  documentTextSummary,
  documentTextWarnings,
  transferBlockedReason,
  versionOptionLabel,
} from "../lib/precedent-document";
import type {
  BulkImportReport,
  CaseRow,
  CitationCheckRow,
  CitationContext,
  ConnectorCatalog,
  CorpusCoverage,
  DocumentRow,
  DocumentVersionRow,
  LibraryInTextCheck,
  PrecedentBibliography,
  PrecedentDocumentText,
  PrecedentInTextCheck,
  PrecedentNoteRow,
  PrecedentRow,
  PrecedentUsageTerms,
  PrecedentVersionRow,
  QuoteVerificationRow,
} from "../lib/api";

const mocks = vi.hoisted(() => ({
  precedentList: vi.fn(),
  precedentCreate: vi.fn(),
  precedentNoteList: vi.fn(),
  precedentNoteCreate: vi.fn(),
  precedentTextAdd: vi.fn(),
  precedentVersionList: vi.fn(),
  precedentTextFromDocument: vi.fn(),
  precedentQuoteVerify: vi.fn(),
  precedentInTextCheck: vi.fn(),
  precedentLibraryInTextCheck: vi.fn(),
  precedentBibliography: vi.fn(),
  precedentTermsGet: vi.fn(),
  precedentTermsSet: vi.fn(),
  precedentCorpusCoverage: vi.fn(),
  precedentCorpusExport: vi.fn(),
  precedentBulkImport: vi.fn(),
  precedentConnectorList: vi.fn(),
  citationCheckList: vi.fn(),
  citationMeaningReview: vi.fn(),
  citationContext: vi.fn(),
  citationCheckCreate: vi.fn(),
  caseList: vi.fn(),
  documentList: vi.fn(),
  documentVersionList: vi.fn(),
  openDialog: vi.fn(),
  saveDialog: vi.fn(),
}));

vi.mock("../lib/api", async (importOriginal) => {
  const actual = await importOriginal<typeof import("../lib/api")>();
  return {
    ...actual,
    api: {
      ...actual.api,
      precedentList: mocks.precedentList,
      precedentCreate: mocks.precedentCreate,
      precedentNoteList: mocks.precedentNoteList,
      precedentNoteCreate: mocks.precedentNoteCreate,
      precedentTextAdd: mocks.precedentTextAdd,
      precedentVersionList: mocks.precedentVersionList,
      precedentTextFromDocument: mocks.precedentTextFromDocument,
      precedentQuoteVerify: mocks.precedentQuoteVerify,
      precedentInTextCheck: mocks.precedentInTextCheck,
      precedentLibraryInTextCheck: mocks.precedentLibraryInTextCheck,
      precedentBibliography: mocks.precedentBibliography,
      precedentTermsGet: mocks.precedentTermsGet,
      precedentTermsSet: mocks.precedentTermsSet,
      precedentCorpusCoverage: mocks.precedentCorpusCoverage,
      precedentCorpusExport: mocks.precedentCorpusExport,
      precedentBulkImport: mocks.precedentBulkImport,
      precedentConnectorList: mocks.precedentConnectorList,
      citationCheckList: mocks.citationCheckList,
      citationMeaningReview: mocks.citationMeaningReview,
      citationContext: mocks.citationContext,
      citationCheckCreate: mocks.citationCheckCreate,
      caseList: mocks.caseList,
      documentList: mocks.documentList,
      documentVersionList: mocks.documentVersionList,
    },
  };
});

// Tauri sınırı: jsdom'da dosya seçme/kaydetme penceresi yok.
vi.mock("@tauri-apps/plugin-dialog", () => ({
  open: mocks.openDialog,
  save: mocks.saveDialog,
}));

const { Precedents } = await import("./Precedents");

const ISO = "2026-05-01T10:00:00Z";

const PREC: PrecedentRow = {
  id: "p1",
  court: "Yargıtay",
  chamber: "1. Hukuk Dairesi",
  docketNo: "2024/123",
  decisionNo: "2025/456",
  applicationNo: null,
  decisionDate: "2025-03-12",
  title: "Kira bedelinin uyarlanması",
  sourceUrl: "https://karar.test/1",
  userTags: ["kira"],
  legalIssue: "Uyarlama",
  completeness: "complete",
  createdAt: ISO,
  usageBasis: "licence",
  redistribution: "allowed",
  termsRecordedAt: ISO,
  redistributionEffective: "allowed",
};

/** İzinsiz kayıt: listede kırmızı rozet, dağıtıma giremez. */
const PREC2: PrecedentRow = {
  ...PREC,
  id: "p2",
  court: "Danıştay",
  chamber: null,
  docketNo: null,
  decisionNo: null,
  decisionDate: null,
  title: "İhtarın geçersizliği",
  sourceUrl: null,
  userTags: [],
  completeness: "incomplete",
  usageBasis: "unknown",
  redistribution: "not_allowed",
  termsRecordedAt: null,
  redistributionEffective: "not_allowed",
};

/** İzni bilinmeyen, başlıksız kayıt: hiçbir alan uydurulmaz. */
const PREC3: PrecedentRow = {
  ...PREC,
  id: "p3",
  chamber: null,
  docketNo: null,
  decisionNo: null,
  decisionDate: null,
  title: null,
  sourceUrl: null,
  userTags: [],
  completeness: "incomplete",
  usageBasis: "unknown",
  redistribution: "unknown",
  termsRecordedAt: null,
  redistributionEffective: "unknown",
};

const CASE: CaseRow = {
  id: "c1",
  title: "Kira uyuşmazlığı",
  caseKind: "review",
  referenceCode: "2026/12",
  jurisdictionLabel: "İstanbul",
  practiceArea: "Kira",
  status: "active",
  sensitivity: "normal",
  defaultAiPolicy: "local_only",
  archivedAt: null,
  retentionHold: false,
  createdAt: ISO,
  updatedAt: ISO,
  rowVersion: 2,
};

const CASE2: CaseRow = { ...CASE, id: "c2", title: "İhtar dosyası", referenceCode: null };

const DOC: DocumentRow = {
  id: "d1",
  caseId: "c1",
  displayName: "Kira sözleşmesi.pdf",
  documentType: "pdf",
  status: "parsed",
  currentVersionId: "v1",
  declaredDocumentDate: null,
  createdAt: ISO,
  updatedAt: ISO,
  rowVersion: 1,
};

const DOC2: DocumentRow = {
  ...DOC,
  id: "d2",
  caseId: "c2",
  displayName: "İhtar mektubu.pdf",
  currentVersionId: "v2",
};

const VERSION: DocumentVersionRow = {
  id: "v1",
  documentId: "d1",
  caseId: "c1",
  versionNo: 1,
  blobId: "b1",
  originalSha256: "a".repeat(64),
  byteSize: 12345,
  detectedMime: "application/pdf",
  importedAt: ISO,
};

const NOTE: PrecedentNoteRow = {
  id: "n1",
  precedentId: "p1",
  caseIdOptional: null,
  usefulPassageAnchor: null,
  similarityNote: "A notu: benzer gerekçe",
  distinguishingNote: "Ayrışan: bedel farkı",
  userConclusion: "Uygulanabilir",
  createdAt: ISO,
};

const PV_TEXT: PrecedentVersionRow = {
  id: "pv1",
  precedentId: "p1",
  documentVersionId: null,
  acquiredAt: ISO,
  sourceKind: "paste",
  bodyHash: "abcdef0123456789",
  verificationState: "text_verified",
  charCount: 4321,
  hasText: true,
  identityConflict: false,
  conflictWithVersionId: null,
};

const PV_CONFLICT: PrecedentVersionRow = {
  ...PV_TEXT,
  id: "pv2",
  bodyHash: "fedcba9876543210",
  sourceKind: "document",
  identityConflict: true,
  conflictWithVersionId: "pv1",
  hasText: false,
  charCount: 0,
};

const TERMS_A: PrecedentUsageTerms = {
  precedentId: "p1",
  usageBasis: "licence",
  redistribution: "allowed",
  termsUrl: "https://a.test/kosul",
  termsNote: "A dayanağı",
  termsRecordedAt: ISO,
};

const BIB: PrecedentBibliography = {
  precedentId: "p1",
  text: "Yargıtay 1. HD, E. 2024/123, K. 2025/456, 12.03.2025",
  missing: ["docketNo"],
  warnings: ["künye kaynaktan doğrulandı"],
  sourceUrl: "https://karar.test/1",
  accessedAt: ISO,
  accessBasis: "record",
  hasFullText: false,
};

function coverage(overrides: Partial<CorpusCoverage> = {}): CorpusCoverage {
  return {
    total: 5,
    withText: 3,
    allowed: 1,
    notAllowed: 2,
    unknown: 2,
    blockedTotal: 2,
    blocked: [
      {
        precedentId: "p2",
        court: "Danıştay",
        docketNo: null,
        reason: "redistribution_not_allowed",
      },
      {
        precedentId: "p3",
        court: "Yargıtay",
        docketNo: "2024/9",
        reason: "redistribution_unknown",
      },
    ],
    ...overrides,
  };
}

const CATALOG: ConnectorCatalog = {
  catalogHash: "0123456789abcdef",
  connectors: [
    {
      id: "k1",
      name: "Ulusal Yargı Ağı",
      operator: "Adalet Bakanlığı",
      accessMethod: "Kurumsal erişim",
      termsUrl: "https://ornek.test/kosullar",
      scope: "Karar metinleri",
      rateLimit: "belirsiz",
      reuseNote: "Yeniden dağıtım yazılı izin ister",
      status: "documented_not_enabled",
      networkAllowed: false,
      blockedReason: "ağ erişimi kapalı",
    },
  ],
  note: "Sicil yalnız belge amaçlıdır.",
};

const CHECK: CitationCheckRow = {
  id: "ch1",
  caseId: "c1",
  inputDocumentVersionId: "v1",
  extractedCitation: "Yargıtay 1. HD 2024/123",
  candidatePrecedentId: null,
  identityMatch: "mismatch",
  quoteMatch: "not_checked",
  quoteText: null,
  meaningReview: "not_reviewed",
  meaningNote: "",
  meaningReviewedAt: null,
  reasonCodes: ["text_not_checked"],
  createdAt: ISO,
};

const CONTEXT: CitationContext = {
  found: true,
  before: "… kararın önceki kısmı ",
  quote: "kira bedeli ödenmedi",
  after: " sonraki kısmı …",
  charPosition: 120,
  state: "exact",
  reason: null,
};

const VERIFY_MATCH: QuoteVerificationRow = {
  precedentId: "p1",
  versionId: "pv1",
  state: "match",
  method: "exact",
  matchedStart: 119,
  matchedLength: 18,
  occurrences: 1,
  reason: null,
  versionsScanned: 1,
  historicalVersionsScanned: 0,
  foundInOldVersion: false,
  historicalTruncated: false,
  quote: "kira bedeli ödenmedi",
  checkedAt: ISO,
};

const VERIFY_OLD: QuoteVerificationRow = {
  ...VERIFY_MATCH,
  matchedStart: null,
  matchedLength: null,
  occurrences: 0,
  method: "whitespace",
  versionsScanned: 3,
  historicalVersionsScanned: 2,
  foundInOldVersion: true,
};

const IN_TEXT_REPORT: PrecedentInTextCheck = {
  precedentId: "p1",
  textChars: 96,
  spansFound: 2,
  skippedShort: 0,
  skippedLong: 0,
  unclosed: 0,
  quotes: [
    {
      index: 0,
      quote: "kira bedeli ödenmedi",
      state: "exact",
      reason: null,
      method: "exact",
      occurrences: 1,
      position: {
        versionId: "pv1",
        isCurrentVersion: true,
        charStart: 119,
        charEnd: 137,
        sourceText: "kira bedeli ödenmedi",
      },
      candidates: [],
      foundInOldVersion: false,
    },
    {
      index: 1,
      quote: "tamamen uydurma pasaj",
      state: "not_found",
      reason: "not_found",
      method: null,
      occurrences: 0,
      position: null,
      candidates: [],
      foundInOldVersion: false,
    },
  ],
  exact: 1,
  normalized: 0,
  ambiguous: 0,
  notFound: 1,
  unverifiable: 0,
  dehyphenated: 0,
  ligature: 0,
  elided: 0,
  foundInOldVersion: 0,
  versionsTotal: 1,
  versionsScanned: 1,
  historicalVersionsScanned: 0,
  historicalTruncated: false,
  notes: ["Bulunamadı sonucu “uydurma” hükmü değildir."],
  checkedAt: ISO,
};

const LIBRARY_REPORT: LibraryInTextCheck = {
  textChars: 96,
  spansFound: 2,
  skippedShort: 0,
  skippedLong: 0,
  unclosed: 0,
  quotes: [
    {
      index: 0,
      quote: "kira bedeli ödenmedi",
      state: "found",
      matches: [
        {
          precedentId: "p1",
          court: "Yargıtay",
          chamber: "1. Hukuk Dairesi",
          docketNo: "2024/100",
          decisionNo: "2025/77",
          decisionDate: "2025-06-01",
          title: "Kira alacağı",
          versionId: "pv1",
          foundInOldVersion: false,
          method: "exact",
          occurrences: 2,
          charStart: 119,
          charEnd: 137,
          sourceText: "kira bedeli ödenmedi",
        },
      ],
      matchedPrecedents: 1,
      hiddenMatches: 0,
    },
    {
      index: 1,
      quote: "tamamen uydurma pasaj",
      state: "not_found",
      matches: [],
      matchedPrecedents: 0,
      hiddenMatches: 0,
    },
  ],
  found: 1,
  notFound: 1,
  partialScan: 0,
  noLibraryText: 0,
  libraryTotal: 3,
  scanned: 3,
  truncated: false,
  historyScanned: 0,
  historyTruncated: false,
  dehyphenated: 0,
  ligature: 0,
  elided: 0,
  notes: ["Kütüphane araması güncel tam metin sürümlerini tarar."],
  checkedAt: ISO,
};

const EXPORT_RESULT = {
  path: "/tmp/korpus.json",
  bytes: 2048,
  sha256: "0123456789abcdef",
  replacedExisting: false,
  exported: 1,
  excluded: 2,
  contentHash: "c".repeat(64),
};

function transferred(overrides: Partial<PrecedentDocumentText> = {}): PrecedentDocumentText {
  return {
    version: PV_TEXT,
    parseRunId: "run-abcdef12",
    engine: "pymupdf",
    parseStatus: "partial",
    pages: 4,
    ocrPages: 2,
    emptyPages: 1,
    charCount: 4321,
    written: true,
    notes: ["kaynak: kasadaki belge"],
    ...overrides,
  };
}

const REPORT: BulkImportReport = {
  manifestHash: "0123456789abcdef",
  manifestWarnings: ["2 satır okundu"],
  manifestUnmatched: 0,
  manifestUnusedRows: [],
  manifestAmbiguousRows: [],
  items: [
    {
      fileName: "a.pdf",
      outcome: "created",
      precedentId: "p9",
      versionId: "pv9",
      bodyHash: "h1",
      charCount: 4200,
      needsReview: false,
      manifestMatched: true,
      manifestAmbiguous: false,
      code: null,
      message: null,
    },
    {
      fileName: "b.pdf",
      outcome: "conflict",
      precedentId: null,
      versionId: null,
      bodyHash: null,
      charCount: 0,
      needsReview: true,
      manifestMatched: true,
      manifestAmbiguous: false,
      code: null,
      message: null,
    },
    {
      fileName: "c.pdf",
      outcome: "error",
      precedentId: null,
      versionId: null,
      bodyHash: null,
      charCount: 0,
      needsReview: false,
      manifestMatched: null,
      manifestAmbiguous: false,
      code: "E_IMPORT",
      message: "metin yok",
    },
  ],
  created: 1,
  duplicates: 0,
  conflicts: 1,
  failed: 1,
};

type SetupOptions = {
  precedents?: PrecedentRow[];
  cases?: CaseRow[];
  documents?: (caseId: string) => Promise<DocumentRow[]>;
  versions?: (documentId: string) => Promise<DocumentVersionRow[]>;
  notes?: (precedentId: string) => Promise<PrecedentNoteRow[]>;
  precedentVersions?: (precedentId: string) => Promise<PrecedentVersionRow[]>;
  bibliography?: (precedentId: string) => Promise<PrecedentBibliography>;
  terms?: (precedentId: string) => Promise<PrecedentUsageTerms>;
  coverage?: CorpusCoverage;
  checks?: (caseId: string, versionId: string) => Promise<CitationCheckRow[]>;
  openDialogResult?: string | string[] | null;
  saveDialogResult?: string | null;
};

function setup(options: SetupOptions = {}) {
  mocks.precedentList.mockResolvedValue(options.precedents ?? [PREC]);
  mocks.precedentNoteList.mockImplementation(options.notes ?? (async () => []));
  mocks.precedentVersionList.mockImplementation(options.precedentVersions ?? (async () => []));
  mocks.precedentBibliography.mockImplementation(options.bibliography ?? (async () => BIB));
  mocks.precedentTermsGet.mockImplementation(
    options.terms ??
      (async () => ({
        precedentId: "p1",
        usageBasis: "unknown" as const,
        redistribution: "unknown" as const,
        termsUrl: null,
        termsNote: "",
        termsRecordedAt: null,
      })),
  );
  mocks.precedentCorpusCoverage.mockResolvedValue(options.coverage ?? coverage());
  mocks.precedentConnectorList.mockResolvedValue(CATALOG);
  mocks.caseList.mockResolvedValue(options.cases ?? [CASE]);
  mocks.documentList.mockImplementation(options.documents ?? (async () => [DOC]));
  mocks.documentVersionList.mockImplementation(options.versions ?? (async () => [VERSION]));
  mocks.citationCheckList.mockImplementation(options.checks ?? (async () => []));
  mocks.citationContext.mockResolvedValue(CONTEXT);
  mocks.openDialog.mockResolvedValue(options.openDialogResult ?? null);
  mocks.saveDialog.mockResolvedValue(options.saveDialogResult ?? null);
  render(<Precedents />);
}

/** Kütüphaneden emsal seçer ve künye kartlarının açıldığını doğrular. */
async function selectPrecedent(title: string) {
  fireEvent.click(await screen.findByRole("button", { name: new RegExp(title) }));
  expect(await screen.findByText(t("precedents.termsTitle"))).toBeTruthy();
}

/** Ekrandaki tüm `role=status` kutularının metni (doğrulama, korpus, toplu). */
function statusTexts(): string[] {
  return Array.from(document.querySelectorAll("[role='status']")).map(
    (el) => el.textContent ?? "",
  );
}

function byId<T extends HTMLElement>(id: string): T {
  const element = document.getElementById(id);
  if (!element) throw new Error(`#${id} yok`);
  return element as T;
}

describe("emsal ekranı davranışı", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  afterEach(() => {
    cleanup();
  });

  it("kütüphane sayısını ve izin rozetlerini sunucudan yazar; boş kütüphane açıkça söylenir", async () => {
    setup({ precedents: [PREC, PREC2, PREC3] });

    expect(await screen.findByText(t("precedents.libraryCount", { count: 3 }))).toBeTruthy();
    expect(screen.getByText(t("terms.badgeAllowed"))).toBeTruthy();
    expect(screen.getByText(t("terms.badgeNotAllowed"))).toBeTruthy();
    expect(screen.getByText(t("terms.badgeUnknown"))).toBeTruthy();
    // Künye tamlığı sunucudan gelir; eksik künye "complete" görünmez.
    expect(screen.getAllByText("complete")).toHaveLength(1);
    expect(screen.getAllByText("incomplete")).toHaveLength(2);

    const row = screen.getByRole("button", { name: /Kira bedelinin uyarlanması/ });
    expect(row.textContent).toContain(t("precedents.decisionShort", { no: "2025/456" }));
    // Başlığı/tarihi olmayan satırda uydurma yok.
    expect(
      screen.getByText(new RegExp(`${t("precedents.untitled")} · ${t("precedents.noDate")}`)),
    ).toBeTruthy();

    cleanup();
    setup({ precedents: [] });
    expect(await screen.findByText(t("precedents.libraryCount", { count: 0 }))).toBeTruthy();
    expect(screen.getByText(t("precedents.emptyLibrary"))).toBeTruthy();
  });

  it("kanıtsız 'izinli' iddiasını listede izinli göstermez", async () => {
    // Sunucu kanıtsız iddiayı `unknown`a düşürür; ekran ham sütundan rozet basmaz.
    const unbacked: PrecedentRow = {
      ...PREC,
      id: "p4",
      redistribution: "allowed",
      redistributionEffective: "unknown",
    };
    setup({ precedents: [unbacked] });
    await screen.findByRole("button", { name: new RegExp(PREC.title!) });
    expect(screen.getByText(t("terms.badgeUnknown"))).toBeTruthy();
    expect(screen.queryByText(t("terms.badgeAllowed"))).toBeNull();
  });

  it("boş mahkeme gönderilmez; künye kırpılır, boş alanlar null, etiketler ayrılır", async () => {
    mocks.precedentCreate.mockResolvedValue({ ...PREC, id: "p9" });
    setup({ precedents: [PREC] });
    await screen.findByRole("button", { name: new RegExp(PREC.title!) });

    // Varsayılan mahkeme dolu gelir; boşaltıp gönderilmediğini ölçüyoruz.
    fireEvent.change(byId<HTMLInputElement>("p-court"), { target: { value: "   " } });
    fireEvent.click(screen.getByRole("button", { name: t("precedents.add") }));
    expect(await screen.findByText("E_COURT")).toBeTruthy();
    expect(screen.getByText(t("precedents.errorCourt"), { exact: false })).toBeTruthy();
    expect(mocks.precedentCreate).not.toHaveBeenCalled();

    fireEvent.change(byId<HTMLInputElement>("p-court"), { target: { value: "  Danıştay  " } });
    fireEvent.change(byId<HTMLInputElement>("p-chamber"), { target: { value: " 10. Daire " } });
    fireEvent.change(byId<HTMLInputElement>("p-docket"), { target: { value: "  " } });
    fireEvent.change(byId<HTMLInputElement>("p-decision"), { target: { value: " 2025/9 " } });
    fireEvent.change(byId<HTMLInputElement>("p-date"), { target: { value: "2025-02-03" } });
    fireEvent.change(byId<HTMLInputElement>("p-title"), { target: { value: "  Yeni karar  " } });
    fireEvent.change(byId<HTMLInputElement>("p-url"), { target: { value: "  " } });
    fireEvent.change(byId<HTMLInputElement>("p-tags"), {
      target: { value: " kira, ,temerrüt " },
    });
    fireEvent.click(screen.getByRole("button", { name: t("precedents.add") }));

    await waitFor(() => expect(mocks.precedentCreate).toHaveBeenCalledTimes(1));
    expect(mocks.precedentCreate).toHaveBeenCalledWith({
      court: "Danıştay",
      chamber: "10. Daire",
      docketNo: null,
      decisionNo: "2025/9",
      applicationNo: null,
      decisionDate: "2025-02-03",
      title: "Yeni karar",
      sourceUrl: null,
      userTags: ["kira", "temerrüt"],
      legalIssue: null,
    });
    // Liste tazelendi ve form varsayılana döndü; eski hata bildirimi kalmaz.
    await waitFor(() => expect(mocks.precedentList).toHaveBeenCalledTimes(2));
    expect(byId<HTMLInputElement>("p-court").value).toBe(t("precedents.defaultCourt"));
    expect(byId<HTMLInputElement>("p-title").value).toBe("");
    await waitFor(() => expect(screen.queryByText("E_COURT")).toBeNull());
  });

  it("koşul kaydı forma sunucudan yazılır; kaydetme kırpılmış tam sözleşmeyle gider ve izin dayanak ister", async () => {
    mocks.precedentTermsSet.mockImplementation(
      async (
        precedentId: string,
        input: { usageBasis: string; redistribution: string; termsUrl: string | null; termsNote: string },
      ) => ({
        precedentId,
        ...input,
        termsRecordedAt: "2026-06-01T09:00:00Z",
      }),
    );
    setup({ terms: async () => TERMS_A });

    await selectPrecedent(PREC.title!);
    await waitFor(() => expect(byId<HTMLSelectElement>("t-basis").value).toBe("licence"));
    expect(byId<HTMLSelectElement>("t-redistribution").value).toBe("allowed");
    expect(byId<HTMLInputElement>("t-url").value).toBe("https://a.test/kosul");
    expect(byId<HTMLTextAreaElement>("t-note").value).toBe("A dayanağı");
    expect(screen.getByText(new RegExp(termsRecordedText(TERMS_A)))).toBeTruthy();
    // "İzinli" + yazılı dayanak var → E_TERMS uyarısı yok.
    expect(screen.queryByText("E_TERMS")).toBeNull();

    fireEvent.change(byId<HTMLInputElement>("t-url"), {
      target: { value: "  https://ornek.test/kosul  " },
    });
    fireEvent.change(byId<HTMLTextAreaElement>("t-note"), {
      target: { value: "  yazılı izin  " },
    });
    fireEvent.click(screen.getByRole("button", { name: t("precedents.termsSave") }));

    await waitFor(() => expect(mocks.precedentTermsSet).toHaveBeenCalledTimes(1));
    expect(mocks.precedentTermsSet).toHaveBeenCalledWith("p1", {
      usageBasis: "licence",
      redistribution: "allowed",
      termsUrl: "https://ornek.test/kosul",
      termsNote: "yazılı izin",
    });
    // Liste ve dağıtım kapsamı tazelenir (rozet sayıları bayat kalmasın).
    await waitFor(() => expect(mocks.precedentList).toHaveBeenCalledTimes(2));
    expect(mocks.precedentCorpusCoverage).toHaveBeenCalledTimes(2);
    expect(byId<HTMLInputElement>("t-url").value).toBe("https://ornek.test/kosul");

    // Dayanak boşaltılınca "izinli" işaretlemenin E_TERMS ile reddedileceği yazılır.
    fireEvent.change(byId<HTMLInputElement>("t-url"), { target: { value: "  " } });
    fireEvent.change(byId<HTMLTextAreaElement>("t-note"), { target: { value: "   " } });
    expect(await screen.findByText("E_TERMS")).toBeTruthy();
    expect(
      screen.getByText(
        new RegExp(`${usageBasisLabel("licence")} · ${redistributionLabel("allowed")}`),
      ),
    ).toBeTruthy();
  });

  it("korpus kapısı kapsam sunucudan kapalıyken dışlanma nedenlerini yazar; hedef seçilmeden çekirdeğe gitmez", async () => {
    const cov = coverage();
    setup({ coverage: cov });

    expect(await screen.findByText(coverageText(cov))).toBeTruthy();
    expect(screen.getByText(corpusGateText(cov))).toBeTruthy();
    expect(screen.getByText(t("precedents.corpusGateClosed"))).toBeTruthy();
    expect(screen.getByText(exclusionReasonLabel("redistribution_not_allowed"))).toBeTruthy();
    expect(screen.getByText(exclusionReasonLabel("redistribution_unknown"))).toBeTruthy();

    fireEvent.change(byId<HTMLSelectElement>("corpus-mode"), { target: { value: "all" } });
    expect(
      await screen.findByText(t("precedents.corpusClosedNote", { blocked: cov.blockedTotal })),
    ).toBeTruthy();

    // Kullanıcı kaydetme penceresini iptal ederse çekirdeğe istek gitmez.
    fireEvent.click(screen.getByRole("button", { name: t("precedents.corpusExport") }));
    await waitFor(() => expect(mocks.saveDialog).toHaveBeenCalledTimes(1));
    expect(mocks.precedentCorpusExport).not.toHaveBeenCalled();
  });

  it("korpus dışa aktarımı seçilen kiple çalışır; izinli metin yoksa düğme kapalıdır", async () => {
    mocks.precedentCorpusExport.mockResolvedValue(EXPORT_RESULT);
    setup({ coverage: coverage(), saveDialogResult: "/tmp/korpus.json" });

    await screen.findByText(coverageText(coverage()));
    fireEvent.change(byId<HTMLSelectElement>("corpus-mode"), { target: { value: "all" } });
    fireEvent.click(screen.getByRole("button", { name: t("precedents.corpusExport") }));

    await waitFor(() =>
      expect(mocks.precedentCorpusExport).toHaveBeenCalledWith("all", "/tmp/korpus.json"),
    );
    expect(await screen.findByText(corpusResultText(EXPORT_RESULT))).toBeTruthy();
    expect(
      screen.getByText(`${EXPORT_RESULT.path} · ${formatSize(EXPORT_RESULT.bytes)}`),
    ).toBeTruthy();
    // Kapsam yeniden okunur.
    expect(mocks.precedentCorpusCoverage).toHaveBeenCalledTimes(2);

    // Hiç izinli metin yoksa "tümü" kipi de kapalıdır: düğme sunucuya gitmez.
    cleanup();
    const emptyCoverage = coverage({ allowed: 0 });
    setup({ coverage: emptyCoverage });
    await screen.findByText(coverageText(emptyCoverage));
    const button = screen.getByRole("button", {
      name: t("precedents.corpusExport"),
    }) as HTMLButtonElement;
    expect(button.disabled).toBe(true);
  });

  it("bibliyografya eksik alanları, erişim dayanağını ve tam metin durumunu yazar; kopyalama panoya gider", async () => {
    const writeText = vi.fn().mockResolvedValue(undefined);
    Object.defineProperty(navigator, "clipboard", { value: { writeText }, configurable: true });
    setup();

    await selectPrecedent(PREC.title!);
    expect(await screen.findByText(BIB.text)).toBeTruthy();
    expect(screen.getByText(bibliographyMissingText(BIB.missing))).toBeTruthy();
    expect(screen.getByText(t("precedents.bibAccessed", { at: BIB.accessedAt }))).toBeTruthy();
    expect(screen.getByText(t("precedents.bibNoText"))).toBeTruthy();
    expect(screen.getByText(accessBasisLabel(BIB.accessBasis))).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: t("precedents.bibCopy") }));
    await waitFor(() => expect(writeText).toHaveBeenCalledWith(BIB.text));
    expect(await screen.findByRole("button", { name: t("precedents.bibCopied") })).toBeTruthy();

    // Pano reddederse sessiz kalınmaz: gerçek hata kodu yazılır.
    cleanup();
    Object.defineProperty(navigator, "clipboard", {
      value: { writeText: vi.fn().mockRejectedValue(new Error("izin yok")) },
      configurable: true,
    });
    setup();
    await selectPrecedent(PREC.title!);
    fireEvent.click(await screen.findByRole("button", { name: t("precedents.bibCopy") }));
    expect(await screen.findByText("E_CLIPBOARD")).toBeTruthy();
    expect(screen.getByText(t("precedents.errorClipboard"), { exact: false })).toBeTruthy();
  });

  it("tam metin olduğu gibi kaydedilir; sürümler, künye ve kapsam tazelenir, eski alıntı hükmü silinir", async () => {
    mocks.precedentQuoteVerify.mockResolvedValue(VERIFY_MATCH);
    mocks.precedentTextAdd.mockResolvedValue({ ...PV_TEXT, id: "pv2" });
    setup({ precedentVersions: async () => [PV_TEXT] });

    await selectPrecedent(PREC.title!);
    await waitFor(() =>
      expect(screen.getByText(t("precedents.textSub", { versions: 1, withText: 1 }))).toBeTruthy(),
    );

    fireEvent.change(byId<HTMLInputElement>("p-quote"), {
      target: { value: "kira bedeli ödenmedi" },
    });
    fireEvent.click(screen.getByRole("button", { name: t("precedents.quoteVerify") }));
    await waitFor(() =>
      expect(statusTexts().some((text) => text.includes(quoteStateText(VERIFY_MATCH)))).toBe(true),
    );

    fireEvent.change(byId<HTMLTextAreaElement>("p-fulltext"), {
      target: { value: "  Yeni tam metin  " },
    });
    fireEvent.click(screen.getByRole("button", { name: t("precedents.fullTextSave") }));

    await waitFor(() => expect(mocks.precedentTextAdd).toHaveBeenCalledTimes(1));
    // Metin kırpılmaz: yapıştırılan hâli kaydedilir.
    expect(mocks.precedentTextAdd).toHaveBeenCalledWith("p1", {
      sourceKind: "paste",
      text: "  Yeni tam metin  ",
      documentVersionId: null,
    });
    expect(byId<HTMLTextAreaElement>("p-fulltext").value).toBe("");
    // Metin değişti: önceki alıntı doğrulaması artık bu sürüme ait değil.
    await waitFor(() =>
      expect(statusTexts().some((text) => text.includes(quoteStateText(VERIFY_MATCH)))).toBe(false),
    );
    expect(mocks.precedentVersionList).toHaveBeenCalledTimes(2);
    expect(mocks.precedentBibliography).toHaveBeenCalledTimes(2);
    expect(mocks.precedentCorpusCoverage).toHaveBeenCalledTimes(2);
  });

  it("alıntı doğrulama metin yokken kapalıdır; sonucu dürüst cümleyle yazar ve atıf alanına taşır", async () => {
    setup({ precedentVersions: async () => [PV_CONFLICT] });
    await selectPrecedent(PREC.title!);
    await waitFor(() =>
      expect(screen.getAllByText(versionStateText(PV_CONFLICT)).length).toBeGreaterThan(0),
    );
    expect(
      (screen.getByRole("button", { name: t("precedents.quoteVerify") }) as HTMLButtonElement)
        .disabled,
    ).toBe(true);

    cleanup();
    mocks.precedentQuoteVerify.mockResolvedValue(VERIFY_OLD);
    setup({ precedentVersions: async () => [PV_TEXT] });
    await selectPrecedent(PREC.title!);
    await waitFor(() =>
      expect(screen.getByText(versionSourceLabel(PV_TEXT), { exact: false })).toBeTruthy(),
    );

    const verify = screen.getByRole("button", {
      name: t("precedents.quoteVerify"),
    }) as HTMLButtonElement;
    // Girdi boşken de kapalı: boş alıntı sunucuya gitmez.
    expect(verify.disabled).toBe(true);

    fireEvent.change(byId<HTMLInputElement>("p-quote"), {
      target: { value: "kira bedeli ödenmedi" },
    });
    fireEvent.click(verify);
    await waitFor(() =>
      expect(mocks.precedentQuoteVerify).toHaveBeenCalledWith("p1", "kira bedeli ödenmedi"),
    );
    await waitFor(() =>
      expect(statusTexts().some((text) => text.includes(quoteStateText(VERIFY_OLD)))).toBe(true),
    );
    // Tarama kapsamı (eski sürümler dahil) gizlenmez.
    expect(statusTexts().some((text) => text.includes(quoteScanNote(VERIFY_OLD)!))).toBe(true);
    // "Bulunamadı" hükmü tek başına "uydurulmuş" değildir; ekran da bunu yazar.
    expect(screen.getByText(t("precedents.quoteHint"))).toBeTruthy();

    // v59: doğrulama hükmü **kayda taşınmaz** — hüküm kayıt anında ölçülür.
    // «Atıf alanına taşı» düğmesi ve serbest seçim kaldırıldı.
    expect(document.querySelector("#c-quote")).toBeNull();
  });

  it("kasadan aktarım: engel nedeni yazılır, seçilen sürümle gider, kısmi/OCR uyarıları gizlenmez", async () => {
    // (a) Kasadaki dosyada belge yok → düğme kapalı, nedeni yazılı.
    setup({ documents: async () => [] });
    await selectPrecedent(PREC.title!);
    const blocked = transferBlockedReason({
      hasPrecedent: true,
      documentCount: 0,
      versionCount: 0,
      selectedVersionId: "",
    });
    expect(blocked).not.toBeNull();
    expect(screen.getByText(blocked!)).toBeTruthy();
    expect(
      (screen.getByRole("button", { name: t("precedents.transferRun") }) as HTMLButtonElement)
        .disabled,
    ).toBe(true);

    // (b) Belge + sürüm var → seçilen sürümle aktarılır.
    cleanup();
    mocks.precedentTextFromDocument.mockResolvedValue(transferred());
    let resolveSourceDocs: (rows: DocumentRow[]) => void = () => undefined;
    const pendingSourceDocs = new Promise<DocumentRow[]>((resolve) => {
      resolveSourceDocs = resolve;
    });
    setup({
      precedentVersions: async () => [PV_TEXT],
      cases: [CASE, CASE2],
      documents: (caseId) => (caseId === "c1" ? Promise.resolve([DOC]) : pendingSourceDocs),
    });
    await selectPrecedent(PREC.title!);
    await waitFor(() => expect(mocks.documentVersionList).toHaveBeenCalledWith("d1"));
    const run = screen.getByRole("button", {
      name: t("precedents.transferRun"),
    }) as HTMLButtonElement;
    expect(run.disabled).toBe(false);
    const option = versionOptionLabel(VERSION);
    expect(await screen.findByText(option)).toBeTruthy();

    fireEvent.click(run);
    await waitFor(() => expect(mocks.precedentTextFromDocument).toHaveBeenCalledWith("p1", "v1"));
    const result = transferred();
    expect(await screen.findByText(documentTextSummary(result))).toBeTruthy();
    for (const warning of documentTextWarnings(result)) {
      expect(screen.getByText(warning)).toBeTruthy();
    }
    expect(screen.getByText(t("precedents.transferWritten"))).toBeTruthy();
    expect(screen.getByText(/run-abcd/)).toBeTruthy();

    // Kaynak dosya değişince belge/sürüm seçimi eskisinden devralınmaz:
    // aktarım yanlış dosyanın sürümüyle başlamaz (düğme kapalı).
    fireEvent.change(byId<HTMLSelectElement>("src-case"), { target: { value: "c2" } });
    await waitFor(() => expect(byId<HTMLSelectElement>("src-doc").value).toBe(""));
    expect(
      (screen.getByRole("button", { name: t("precedents.transferRun") }) as HTMLButtonElement)
        .disabled,
    ).toBe(true);
    resolveSourceDocs([DOC2]);
    await waitFor(() => expect(byId<HTMLSelectElement>("src-doc").value).toBe("d2"));
  });

  it("toplu içe alma seçilen dosyaları ve varsayılanları gönderir; raporu sayılarıyla yazar", async () => {
    mocks.precedentBulkImport.mockResolvedValue(REPORT);
    setup({ openDialogResult: ["/tmp/a.pdf", "/tmp/b.pdf"] });
    await screen.findByText(t("precedents.libraryCount", { count: 1 }));

    fireEvent.click(screen.getByRole("button", { name: t("precedents.bulkPick") }));
    expect(
      await screen.findByRole("button", { name: t("precedents.bulkPicked", { count: 2 }) }),
    ).toBeTruthy();

    fireEvent.change(byId<HTMLInputElement>("b-chamber"), { target: { value: " 9. Daire " } });
    fireEvent.change(byId<HTMLInputElement>("b-tags"), { target: { value: " kira, " } });
    fireEvent.click(screen.getByRole("button", { name: t("precedents.bulkRun") }));

    await waitFor(() => expect(mocks.precedentBulkImport).toHaveBeenCalledTimes(1));
    expect(mocks.precedentBulkImport).toHaveBeenCalledWith({
      files: ["/tmp/a.pdf", "/tmp/b.pdf"],
      manifestPath: null,
      defaults: {
        court: t("precedents.defaultCourt"),
        chamber: "9. Daire",
        sourceUrl: "",
        tags: ["kira"],
        legalIssue: "",
      },
    });

    const summary = bulkReportSummary(REPORT);
    expect(
      await screen.findByText(summary, { exact: false }),
    ).toBeTruthy();
    expect(
      screen.getByText(
        t("precedents.bulkManifestHash", { hash: REPORT.manifestHash!.slice(0, 12) }),
        { exact: false },
      ),
    ).toBeTruthy();
    for (const item of REPORT.items) {
      expect(screen.getByText(item.fileName)).toBeTruthy();
      expect(screen.getAllByText(bulkOutcomeLabel(item)).length).toBeGreaterThan(0);
    }
    // Çakışan nüsha sessizce birleştirilmedi: not yazılır.
    expect(screen.getByText(t("precedents.bulkConflictNote"))).toBeTruthy();
    expect(screen.getByText(REPORT.manifestWarnings[0]!)).toBeTruthy();
    // Yeni kayıtlar için liste tazelenir.
    await waitFor(() => expect(mocks.precedentList).toHaveBeenCalledTimes(2));
  });

  it("künye listesinde satırı olmayan dosyayı ve kullanılmayan satırı uyarı olarak yazar", async () => {
    const unmatched: BulkImportReport = {
      ...REPORT,
      manifestUnmatched: 1,
      manifestUnusedRows: ["listede-fazla.pdf"],
      items: [
        { ...REPORT.items[0]!, fileName: "eslesen.pdf", manifestMatched: true },
        { ...REPORT.items[0]!, fileName: "yeni.pdf", manifestMatched: false },
      ],
      created: 2,
      conflicts: 0,
      failed: 0,
    };
    mocks.precedentBulkImport.mockResolvedValue(unmatched);
    setup({ openDialogResult: null });
    await screen.findByText(t("precedents.libraryCount", { count: 1 }));

    mocks.openDialog
      .mockResolvedValueOnce(["/tmp/eslesen.pdf", "/tmp/yeni.pdf"])
      .mockResolvedValueOnce("/tmp/kunye.csv");

    fireEvent.click(screen.getByRole("button", { name: t("precedents.bulkPick") }));
    expect(
      await screen.findByRole("button", {
        name: t("precedents.bulkPicked", { count: 2 }),
      }),
    ).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: t("precedents.bulkPickManifest") }));
    expect(
      await screen.findByRole("button", {
        name: t("precedents.bulkManifestChosen", { name: "kunye.csv" }),
      }),
    ).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: t("precedents.bulkRun") }));

    await waitFor(() => expect(mocks.precedentBulkImport).toHaveBeenCalledTimes(1));
    expect(mocks.precedentBulkImport).toHaveBeenCalledWith(
      expect.objectContaining({ manifestPath: "/tmp/kunye.csv" }),
    );
    // Eşleşmeyen dosya sayısı ve uygulanmayan satır **adıyla** görünür.
    expect(
      await screen.findByText(t("precedents.bulkManifestUnmatched", { count: 1 })),
    ).toBeTruthy();
    expect(
      screen.getByText(
        t("precedents.bulkManifestUnused", { files: "listede-fazla.pdf" }),
      ),
    ).toBeTruthy();
    // Yalnız eşleşmeyen dosyanın yanında “varsayılan künye” yazar.
    expect(screen.getAllByText(t("precedents.bulkManifestDefault"))).toHaveLength(1);
    expect(screen.getByText("yeni.pdf")).toBeTruthy();
    expect(screen.getByText("eslesen.pdf")).toBeTruthy();
  });

  it("aynı adlı dosyalarda belirsiz künye satırını nedenle yazar, genel uyarıyı kullanmaz", async () => {
    const ambiguous: BulkImportReport = {
      ...REPORT,
      manifestUnmatched: 1,
      manifestUnusedRows: [],
      manifestAmbiguousRows: ["ihtar.pdf"],
      items: [
        {
          ...REPORT.items[0]!,
          fileName: "2024-ihtar.pdf",
          manifestMatched: false,
          manifestAmbiguous: true,
        },
      ],
      created: 1,
      duplicates: 0,
      conflicts: 0,
      failed: 0,
    };
    mocks.precedentBulkImport.mockResolvedValue(ambiguous);
    setup({ openDialogResult: null });
    await screen.findByText(t("precedents.libraryCount", { count: 1 }));

    mocks.openDialog
      .mockResolvedValueOnce(["/tmp/2024/ihtar.pdf"])
      .mockResolvedValueOnce("/tmp/kunye.csv");

    fireEvent.click(screen.getByRole("button", { name: t("precedents.bulkPick") }));
    expect(
      await screen.findByRole("button", {
        name: t("precedents.bulkPicked", { count: 1 }),
      }),
    ).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: t("precedents.bulkPickManifest") }));
    expect(
      await screen.findByRole("button", {
        name: t("precedents.bulkManifestChosen", { name: "kunye.csv" }),
      }),
    ).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: t("precedents.bulkRun") }));

    await waitFor(() => expect(mocks.precedentBulkImport).toHaveBeenCalledTimes(1));
    // Uygulanmayan satır adıyla görünür ve nedeni söylenir.
    expect(
      await screen.findByText(
        t("precedents.bulkManifestAmbiguous", { files: "ihtar.pdf" }),
      ),
    ).toBeTruthy();
    expect(screen.getByText(t("precedents.bulkManifestSameName"))).toBeTruthy();
    // Belirsiz dosyada genel “satır yok” metni yazılmaz (yanlış neden olurdu).
    expect(screen.queryByText(t("precedents.bulkManifestDefault"))).toBeNull();
  });

  it("atıf kontrolü boyutları ayrı yazar; boş atıf gönderilmez, kontrol tam sözleşmeyle kaydedilir", async () => {
    mocks.citationCheckCreate.mockResolvedValue(CHECK);
    setup({ checks: async () => [CHECK] });

    await waitFor(() => expect(mocks.citationCheckList).toHaveBeenCalledWith("c1", "v1"));
    expect(await screen.findByText(t("precedents.checkSub", { count: 1 }))).toBeTruthy();
    expect(screen.getByText(CHECK.extractedCitation)).toBeTruthy();
    expect(screen.getByText(t("precedents.badgeIdentity", { value: "mismatch" }))).toBeTruthy();
    expect(screen.getByText(t("precedents.badgeQuote", { value: "not_checked" }))).toBeTruthy();
    expect(
      screen.getByText(t("precedents.badgeMeaning", { value: t("precedents.meaningNotReviewed") })),
    ).toBeTruthy();

    // Boş atıf sunucuya gitmez.
    fireEvent.click(screen.getByRole("button", { name: t("precedents.checkSave") }));
    expect(await screen.findByText("E_CITATION")).toBeTruthy();
    expect(mocks.citationCheckCreate).not.toHaveBeenCalled();

    fireEvent.change(byId<HTMLInputElement>("c-text"), {
      target: { value: "  Yargıtay 1. HD 2024/123  " },
    });
    fireEvent.change(byId<HTMLSelectElement>("c-id"), { target: { value: "mismatch" } });
    fireEvent.change(byId<HTMLSelectElement>("c-cand"), { target: { value: "p1" } });
    fireEvent.click(screen.getByRole("button", { name: t("precedents.checkSave") }));

    await waitFor(() => expect(mocks.citationCheckCreate).toHaveBeenCalledTimes(1));
    expect(mocks.citationCheckCreate).toHaveBeenCalledWith({
      caseId: "c1",
      inputDocumentVersionId: "v1",
      extractedCitation: "Yargıtay 1. HD 2024/123",
      candidatePrecedentId: "p1",
      identityMatch: "mismatch",
      // v59: alıntı hükmü **gönderilmez** — çekirdek ölçüp kendisi yazar.
      quoteText: null,
      reasonCodes: [],
    });
    expect(byId<HTMLInputElement>("c-text").value).toBe("");
    expect(mocks.citationCheckList).toHaveBeenCalledTimes(2);
    await waitFor(() => expect(screen.queryByText("E_CITATION")).toBeNull());

    // Alıntı pasajı yazılırsa **kayda geçer**; hükmü çekirdek ölçer.
    fireEvent.change(byId<HTMLInputElement>("c-text"), {
      target: { value: "Yargıtay 1. HD 2024/124" },
    });
    fireEvent.change(byId<HTMLInputElement>("c-quote-text"), {
      target: { value: "  Gerekçede ödeme yapılmadığı belirtildi  " },
    });
    fireEvent.click(screen.getByRole("button", { name: t("precedents.checkSave") }));
    await waitFor(() => expect(mocks.citationCheckCreate).toHaveBeenCalledTimes(2));
    expect(mocks.citationCheckCreate.mock.calls[1]![0]).toMatchObject({
      quoteText: "Gerekçede ödeme yapılmadığı belirtildi",
      reasonCodes: [],
    });
    expect(byId<HTMLInputElement>("c-quote-text").value).toBe("");
  });

  it("anlam incelemesi bağlamı gerçek metinden gösterir ve hükmü gerekçesiyle kaydeder", async () => {
    mocks.citationMeaningReview.mockResolvedValue({ ...CHECK, meaningReview: "misleading" });
    setup({ checks: async () => [CHECK] });

    await waitFor(() => expect(mocks.citationCheckList).toHaveBeenCalledWith("c1", "v1"));
    fireEvent.click(await screen.findByRole("button", { name: t("precedents.meaning") }));

    await waitFor(() => expect(mocks.citationContext).toHaveBeenCalledWith("ch1"));
    expect(await screen.findByText(CONTEXT.quote, { selector: "mark" })).toBeTruthy();
    expect(screen.getByText(new RegExp(CONTEXT.after))).toBeTruthy();

    fireEvent.change(byId<HTMLInputElement>("mn-ch1"), {
      target: { value: "karar tersine çevrilmiş" },
    });
    fireEvent.click(screen.getByRole("button", { name: t("precedents.meaningMisleading") }));

    await waitFor(() =>
      expect(mocks.citationMeaningReview).toHaveBeenCalledWith(
        "ch1",
        "misleading",
        "karar tersine çevrilmiş",
      ),
    );
    // Panel kapanır ve liste tazelenir.
    await waitFor(() =>
      expect(screen.getByRole("button", { name: t("precedents.meaning") })).toBeTruthy(),
    );
    expect(mocks.citationCheckList).toHaveBeenCalledTimes(2);
    expect(screen.queryByText(t("precedents.contextLoading"))).toBeNull();

    // Bağlam bulunamazsa uydurulmaz: neden yazılır.
    cleanup();
    setup({ checks: async () => [CHECK] });
    mocks.citationContext.mockResolvedValue({
      ...CONTEXT,
      found: false,
      before: "",
      quote: "",
      after: "",
      charPosition: null,
      state: "missing",
      reason: "text_not_found",
    });
    await waitFor(() => expect(mocks.citationCheckList).toHaveBeenCalled());
    fireEvent.click(await screen.findByRole("button", { name: t("precedents.meaning") }));
    expect(
      await screen.findByText(t("precedents.contextMissing", { reason: "text_not_found" }), {
        exact: false,
      }),
    ).toBeTruthy();
  });

  it("emsal değişince önceki emsalin notu, sürümü, künyesi ve koşul formu ekranda kalmaz", async () => {
    // B'nin dört isteği askıda: temizlik penceresi yarışa bırakılmadan ölçülür.
    let resolveTerms: (value: PrecedentUsageTerms) => void = () => undefined;
    const pendingTerms = new Promise<PrecedentUsageTerms>((resolve) => {
      resolveTerms = resolve;
    });
    mocks.precedentTermsSet.mockImplementation(async (precedentId: string) => ({
      precedentId,
      usageBasis: "unknown" as const,
      redistribution: "unknown" as const,
      termsUrl: null,
      termsNote: "",
      termsRecordedAt: null,
    }));
    setup({
      precedents: [PREC, PREC2],
      notes: async (id) => (id === "p1" ? [NOTE] : new Promise<PrecedentNoteRow[]>(() => undefined)),
      precedentVersions: async (id) =>
        id === "p1" ? [PV_TEXT] : new Promise<PrecedentVersionRow[]>(() => undefined),
      bibliography: async (id) =>
        id === "p1" ? BIB : new Promise<PrecedentBibliography>(() => undefined),
      terms: async (id) => (id === "p1" ? TERMS_A : pendingTerms),
    });

    await selectPrecedent(PREC.title!);
    expect(await screen.findByText(NOTE.similarityNote)).toBeTruthy();
    expect(await screen.findByText(versionStateText(PV_TEXT))).toBeTruthy();
    expect(await screen.findByText(BIB.text)).toBeTruthy();
    await waitFor(() => expect(byId<HTMLTextAreaElement>("t-note").value).toBe("A dayanağı"));

    fireEvent.click(screen.getByRole("button", { name: /İhtarın geçersizliği/ }));

    // Yeni emsalin verisi gelmeden önceki emsalin verisi ekranda olmamalı.
    expect(await screen.findByText(t("precedents.notesSub", { count: 0 }))).toBeTruthy();
    expect(screen.queryAllByText(NOTE.similarityNote)).toHaveLength(0);
    expect(screen.queryAllByText(versionStateText(PV_TEXT))).toHaveLength(0);
    expect(screen.queryAllByText(BIB.text)).toHaveLength(0);
    expect(screen.getByText(t("precedents.textEmpty"))).toBeTruthy();
    expect(screen.getByText(t("precedents.bibLoading"))).toBeTruthy();

    // Koşul formu da önceki emsalin kaydını taşımaz: "Kaydet" yanlış emsale
    // başka bir kararın izin kaydını yazmamalı.
    expect(byId<HTMLSelectElement>("t-basis").value).toBe("unknown");
    expect(byId<HTMLSelectElement>("t-redistribution").value).toBe("unknown");
    expect(byId<HTMLInputElement>("t-url").value).toBe("");
    expect(byId<HTMLTextAreaElement>("t-note").value).toBe("");
    fireEvent.click(screen.getByRole("button", { name: t("precedents.termsSave") }));
    await waitFor(() =>
      expect(mocks.precedentTermsSet).toHaveBeenCalledWith("p2", {
        usageBasis: "unknown",
        redistribution: "unknown",
        termsUrl: null,
        termsNote: "",
      }),
    );

    // Yeni emsalin verisi gelince kartlar gerçekten dolar (temizlik yüklemeyi kesmez).
    resolveTerms({
      precedentId: "p2",
      usageBasis: "unknown",
      redistribution: "not_allowed",
      termsUrl: null,
      termsNote: "B dayanağı",
      termsRecordedAt: null,
    });
    await waitFor(() => expect(byId<HTMLTextAreaElement>("t-note").value).toBe("B dayanağı"));
    expect(byId<HTMLSelectElement>("t-redistribution").value).toBe("not_allowed");
  });

  it("dosya değişince belge sürümü seçimi ve atıf kontrolleri temizlenir; kontrol eski belgeye yazılmaz", async () => {
    let resolveDocs: (rows: DocumentRow[]) => void = () => undefined;
    const pendingDocs = new Promise<DocumentRow[]>((resolve) => {
      resolveDocs = resolve;
    });
    setup({
      cases: [CASE, CASE2],
      documents: (caseId) => (caseId === "c1" ? Promise.resolve([DOC]) : pendingDocs),
      checks: async (_caseId, versionId) => (versionId === "v1" ? [CHECK] : []),
    });

    await waitFor(() => expect(mocks.citationCheckList).toHaveBeenCalledWith("c1", "v1"));
    expect(await screen.findByText(CHECK.extractedCitation)).toBeTruthy();
    expect(byId<HTMLSelectElement>("c-doc").value).toBe("v1");

    fireEvent.change(byId<HTMLSelectElement>("c-case"), { target: { value: "c2" } });

    // Yeni dosyanın belgeleri henüz gelmedi: eski sürüm seçili kalmamalı.
    await waitFor(() => expect(byId<HTMLSelectElement>("c-doc").value).toBe(""));
    expect(screen.queryAllByText(CHECK.extractedCitation)).toHaveLength(0);

    // Bu pencerede "Kontrolü kaydet" eski dosyanın belgesine yazmaz.
    fireEvent.change(byId<HTMLInputElement>("c-text"), {
      target: { value: "Yargıtay 1. HD 2024/123" },
    });
    fireEvent.click(screen.getByRole("button", { name: t("precedents.checkSave") }));
    expect(await screen.findByText("E_CITATION")).toBeTruthy();
    expect(mocks.citationCheckCreate).not.toHaveBeenCalled();

    // Yeni dosyanın belgesi gelince seçim gerçek sürüme geçer.
    resolveDocs([DOC2]);
    await waitFor(() => expect(byId<HTMLSelectElement>("c-doc").value).toBe("v2"));
  });

  it("başarısız alıntı doğrulaması eski sonucu bırakmaz; başarılı doğrulama eski hatayı siler", async () => {
    mocks.precedentQuoteVerify
      .mockResolvedValueOnce(VERIFY_MATCH)
      .mockRejectedValueOnce({
        code: "E_QUOTE_VERIFY",
        message: "doğrulama hatası",
        retryable: true,
      })
      .mockResolvedValue(VERIFY_OLD);
    setup({ precedentVersions: async () => [PV_TEXT] });

    await selectPrecedent(PREC.title!);
    await waitFor(() => expect(screen.getByText(versionStateText(PV_TEXT))).toBeTruthy());

    fireEvent.change(byId<HTMLInputElement>("p-quote"), {
      target: { value: "kira bedeli ödenmedi" },
    });
    fireEvent.click(screen.getByRole("button", { name: t("precedents.quoteVerify") }));
    await waitFor(() =>
      expect(statusTexts().some((text) => text.includes(quoteStateText(VERIFY_MATCH)))).toBe(true),
    );

    // Yeni alıntı doğrulanamadı: eski hüküm ekranda kalmamalı (başka metne ait).
    fireEvent.change(byId<HTMLInputElement>("p-quote"), {
      target: { value: "başka bir cümle" },
    });
    fireEvent.click(screen.getByRole("button", { name: t("precedents.quoteVerify") }));
    expect(await screen.findByText("E_QUOTE_VERIFY")).toBeTruthy();
    expect(statusTexts().some((text) => text.includes(quoteStateText(VERIFY_MATCH)))).toBe(false);

    // Başarılı doğrulama eski hata bildirimini bırakmaz (çelişkili ekran olmaz).
    fireEvent.click(screen.getByRole("button", { name: t("precedents.quoteVerify") }));
    await waitFor(() =>
      expect(statusTexts().some((text) => text.includes(quoteStateText(VERIFY_OLD)))).toBe(true),
    );
    expect(screen.queryByText("E_QUOTE_VERIFY")).toBeNull();
  });

  it("alıntı metni değişince önceki doğrulama hükmü ve atıf aktarma düğmesi ekranda kalmaz", async () => {
    mocks.precedentQuoteVerify.mockResolvedValue(VERIFY_MATCH);
    setup({ precedentVersions: async () => [PV_TEXT] });

    await selectPrecedent(PREC.title!);
    await waitFor(() => expect(screen.getByText(versionStateText(PV_TEXT))).toBeTruthy());

    fireEvent.change(byId<HTMLInputElement>("p-quote"), {
      target: { value: "kira bedeli ödenmedi" },
    });
    fireEvent.click(screen.getByRole("button", { name: t("precedents.quoteVerify") }));
    await waitFor(() =>
      expect(statusTexts().some((text) => text.includes(quoteStateText(VERIFY_MATCH)))).toBe(true),
    );
    // v59: doğrulama hükmü **kayda taşınmaz** — «Atıf alanına taşı» düğmesi ve
    // serbest seçim kaldırıldı; hüküm kayıt anında çekirdekte ölçülür.
    expect(document.querySelector("#c-quote")).toBeNull();

    // Kullanıcı metni değiştirdi: hüküm artık bu alıntıya ait değil.
    fireEvent.change(byId<HTMLInputElement>("p-quote"), {
      target: { value: "kira bedeli ödenmedi mi" },
    });
    expect(statusTexts().some((text) => text.includes(quoteStateText(VERIFY_MATCH)))).toBe(false);
    // Düzenleme kendiliğinden yeni istek üretmez: kullanıcı açıkça "Doğrula" demeli.
    expect(mocks.precedentQuoteVerify).toHaveBeenCalledTimes(1);

    // Alan boşaltılınca da eski hüküm geri gelmez; boş alıntı doğrulanamaz.
    fireEvent.change(byId<HTMLInputElement>("p-quote"), { target: { value: "   " } });
    expect(statusTexts().some((text) => text.includes(quoteStateText(VERIFY_MATCH)))).toBe(false);
    expect(
      (screen.getByRole("button", { name: t("precedents.quoteVerify") }) as HTMLButtonElement)
        .disabled,
    ).toBe(true);
  });

  it("uçuştaki doğrulama yanıtı metin değiştikten sonra yeni alıntının hükmü gibi yazılmaz", async () => {
    let resolveVerify: (row: QuoteVerificationRow) => void = () => undefined;
    const pendingVerify = new Promise<QuoteVerificationRow>((resolve) => {
      resolveVerify = resolve;
    });
    mocks.precedentQuoteVerify.mockReturnValue(pendingVerify);
    setup({ precedentVersions: async () => [PV_TEXT] });

    await selectPrecedent(PREC.title!);
    await waitFor(() => expect(screen.getByText(versionStateText(PV_TEXT))).toBeTruthy());

    fireEvent.change(byId<HTMLInputElement>("p-quote"), {
      target: { value: "kira bedeli ödenmedi" },
    });
    fireEvent.click(screen.getByRole("button", { name: t("precedents.quoteVerify") }));
    expect(mocks.precedentQuoteVerify).toHaveBeenCalledWith("p1", "kira bedeli ödenmedi");

    // İstek askıdayken kullanıcı metni değiştirdi; kilit sürerken ikinci istek açılmaz.
    fireEvent.change(byId<HTMLInputElement>("p-quote"), {
      target: { value: "kira bedeli ödendi" },
    });
    expect(
      (screen.getByRole("button", { name: t("precedents.quoteVerify") }) as HTMLButtonElement)
        .disabled,
    ).toBe(true);

    resolveVerify(VERIFY_MATCH);
    // Geç yanıt **eski** metnin hükmüdür; yeni metnin altında görünmez. Kilit açılır,
    // böylece kullanıcı yeni metni doğrulayabilir.
    await waitFor(() =>
      expect(
        (screen.getByRole("button", { name: t("precedents.quoteVerify") }) as HTMLButtonElement)
          .disabled,
      ).toBe(false),
    );
    expect(statusTexts().some((text) => text.includes(quoteStateText(VERIFY_MATCH)))).toBe(false);

    mocks.precedentQuoteVerify.mockResolvedValue(VERIFY_OLD);
    fireEvent.click(screen.getByRole("button", { name: t("precedents.quoteVerify") }));
    await waitFor(() =>
      expect(statusTexts().some((text) => text.includes(quoteStateText(VERIFY_OLD)))).toBe(true),
    );
    expect(mocks.precedentQuoteVerify).toHaveBeenLastCalledWith("p1", "kira bedeli ödendi");
  });

  it("doğrulama uçuştayken başka emsal seçilirse geç yanıt yeni emsalin alıntısına yazılmaz", async () => {
    let resolveVerify: (row: QuoteVerificationRow) => void = () => undefined;
    const pendingVerify = new Promise<QuoteVerificationRow>((resolve) => {
      resolveVerify = resolve;
    });
    mocks.precedentQuoteVerify.mockReturnValue(pendingVerify);
    setup({ precedents: [PREC, PREC2], precedentVersions: async () => [PV_TEXT] });

    await selectPrecedent(PREC.title!);
    await waitFor(() => expect(mocks.precedentVersionList).toHaveBeenCalledWith("p1"));

    fireEvent.change(byId<HTMLInputElement>("p-quote"), {
      target: { value: "kira bedeli ödenmedi" },
    });
    fireEvent.click(screen.getByRole("button", { name: t("precedents.quoteVerify") }));
    expect(mocks.precedentQuoteVerify).toHaveBeenCalledWith("p1", "kira bedeli ödenmedi");

    fireEvent.click(screen.getByRole("button", { name: new RegExp(PREC2.title!) }));
    await waitFor(() => expect(mocks.precedentVersionList).toHaveBeenCalledWith("p2"));

    resolveVerify(VERIFY_MATCH);
    // Yanıt işlensin (durum güncellemesi act içinde akıtılır).
    await act(async () => {
      await pendingVerify;
    });
    // Eski emsalin hükmü yeni emsalin (henüz boş) alıntı alanının altında
    // "güncel" gibi durmaz.
    expect(statusTexts().some((text) => text.includes(quoteStateText(VERIFY_MATCH)))).toBe(false);
  });
});

describe("emsal ekranı: metindeki alıntılar karar metninde denetlenir (F12-T14j)", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  afterEach(() => {
    cleanup();
  });

  it("alıntı başına hüküm, konum ve kaynak metin yazılır", async () => {
    mocks.precedentInTextCheck.mockResolvedValue(IN_TEXT_REPORT);
    setup({ precedentVersions: async () => [PV_TEXT] });
    await selectPrecedent(PREC.title!);

    const text = "“kira bedeli ödenmedi” ve “tamamen uydurma pasaj”";
    fireEvent.change(byId<HTMLTextAreaElement>("p-intext"), { target: { value: text } });
    fireEvent.click(screen.getByRole("button", { name: t("precedentLib.intextRun") }));
    await waitFor(() => expect(mocks.precedentInTextCheck).toHaveBeenCalledWith("p1", text));
    await waitFor(() =>
      expect(
        statusTexts().some((value) => value.includes(precedentInTextSummary(IN_TEXT_REPORT))),
      ).toBe(true),
    );
    const status = statusTexts().join(" ");
    expect(status).toContain(precedentQuoteFindingText(IN_TEXT_REPORT.quotes[0]!));
    expect(status).toContain(precedentPositionText(IN_TEXT_REPORT.quotes[0]!.position!));
    expect(status).toContain("kira bedeli ödenmedi");
    expect(status).toContain("tamamen uydurma pasaj");
  });

  it("uçuşta metin değişirse geç yanıt yeni metnin altına yazılmaz", async () => {
    const pending = deferred<PrecedentInTextCheck>();
    mocks.precedentInTextCheck.mockReturnValue(pending.promise);
    setup({ precedentVersions: async () => [PV_TEXT] });
    await selectPrecedent(PREC.title!);

    const box = byId<HTMLTextAreaElement>("p-intext");
    fireEvent.change(box, { target: { value: "“kira bedeli ödenmedi”" } });
    fireEvent.click(screen.getByRole("button", { name: t("precedentLib.intextRun") }));
    // İstek askıdayken metin değişti: dönen rapor artık bu metne ait değil.
    fireEvent.change(box, { target: { value: "“başka bir alıntı metni”" } });
    pending.resolve(IN_TEXT_REPORT);
    await act(async () => {
      await pending.promise;
    });
    expect(
      statusTexts().some((value) => value.includes(precedentInTextSummary(IN_TEXT_REPORT))),
    ).toBe(false);
    // Kilit açılır: yeni metin kendi isteğiyle denetlenir.
    fireEvent.click(screen.getByRole("button", { name: t("precedentLib.intextRun") }));
    await waitFor(() =>
      expect(mocks.precedentInTextCheck).toHaveBeenLastCalledWith(
        "p1",
        "“başka bir alıntı metni”",
      ),
    );
  });

  it("emsal değişirse rapor ve uçuştaki yanıt yeni emsale taşınmaz", async () => {
    const pending = deferred<PrecedentInTextCheck>();
    mocks.precedentInTextCheck.mockReturnValue(pending.promise);
    setup({ precedents: [PREC, PREC2], precedentVersions: async () => [PV_TEXT] });
    await selectPrecedent(PREC.title!);

    fireEvent.change(byId<HTMLTextAreaElement>("p-intext"), {
      target: { value: "“kira bedeli ödenmedi”" },
    });
    fireEvent.click(screen.getByRole("button", { name: t("precedentLib.intextRun") }));
    fireEvent.click(screen.getByRole("button", { name: new RegExp(PREC2.title!) }));
    await waitFor(() => expect(mocks.precedentVersionList).toHaveBeenCalledWith("p2"));

    pending.resolve(IN_TEXT_REPORT);
    await act(async () => {
      await pending.promise;
    });
    expect(
      statusTexts().some((value) => value.includes(precedentInTextSummary(IN_TEXT_REPORT))),
    ).toBe(false);
    // Metin alanı da yeni emsalde boş başlar.
    expect(byId<HTMLTextAreaElement>("p-intext").value).toBe("");
  });

  it("metin değişince önceki rapor ekrandan kalkar", async () => {
    mocks.precedentInTextCheck.mockResolvedValue(IN_TEXT_REPORT);
    setup({ precedentVersions: async () => [PV_TEXT] });
    await selectPrecedent(PREC.title!);
    const box = byId<HTMLTextAreaElement>("p-intext");
    fireEvent.change(box, { target: { value: "“kira bedeli ödenmedi”" } });
    fireEvent.click(screen.getByRole("button", { name: t("precedentLib.intextRun") }));
    await waitFor(() =>
      expect(
        statusTexts().some((value) => value.includes(precedentInTextSummary(IN_TEXT_REPORT))),
      ).toBe(true),
    );
    // Metin değişti: önceki rapor artık bu metne ait değil.
    fireEvent.change(box, { target: { value: "“yeni bir alıntı metni”" } });
    expect(
      statusTexts().some((value) => value.includes(precedentInTextSummary(IN_TEXT_REPORT))),
    ).toBe(false);
  });

  it("tam metni olmayan kararda denetim kapalıdır ve nedeni yazılır", async () => {
    setup({ precedentVersions: async () => [PV_CONFLICT] });
    await selectPrecedent(PREC.title!);
    await waitFor(() =>
      expect(screen.getAllByText(versionStateText(PV_CONFLICT)).length).toBeGreaterThan(0),
    );
    const box = byId<HTMLTextAreaElement>("p-intext");
    // Girdi dolu olsa da düğme kapalı: kilit tam metnin yokluğundan gelir.
    fireEvent.change(box, { target: { value: "“kira bedeli ödenmedi”" } });
    const button = screen.getByRole("button", {
      name: t("precedentLib.intextRun"),
    }) as HTMLButtonElement;
    expect(button.disabled).toBe(true);
    expect(screen.getByText(t("precedentLib.intextNoText"))).toBeTruthy();
  });
});

/** Askıda tutulabilen söz: geç yanıtı yarışa bırakmadan ölçmek için. */
function deferred<T>() {
  let resolve: (value: T) => void = () => undefined;
  const promise = new Promise<T>((res) => {
    resolve = res;
  });
  return { promise, resolve };
}

const NOTE_B: PrecedentNoteRow = {
  ...NOTE,
  id: "n2",
  precedentId: "p2",
  similarityNote: "B notu: güncel emsal",
};

const NOTE_A_LATE: PrecedentNoteRow = {
  ...NOTE,
  id: "n9",
  similarityNote: "A notu: geç gelen yanıt",
};

/** Metinsiz sürüm: etiketi PV_TEXT'ten farklı olsun ki karışmasın. */
const PV_NO_TEXT: PrecedentVersionRow = {
  ...PV_TEXT,
  id: "pv9",
  bodyHash: "b".repeat(16),
  sourceKind: "document",
  verificationState: "unverified",
  charCount: 0,
  hasText: false,
};

const BIB_B: PrecedentBibliography = {
  ...BIB,
  text: "Danıştay 2. Daire, E. 2025/9, K. 2025/10, 04.04.2025",
};

const CHECK_B: CitationCheckRow = {
  ...CHECK,
  id: "ch2",
  inputDocumentVersionId: "v2",
  extractedCitation: "Danıştay 2. Daire 2025/9",
};

const DOC_EK: DocumentRow = {
  ...DOC,
  id: "d2",
  displayName: "İhtar mektubu.pdf",
  currentVersionId: "v2",
};

const VERSION2: DocumentVersionRow = { ...VERSION, id: "v2", documentId: "d2" };

const TERMS_B: PrecedentUsageTerms = {
  precedentId: "p2",
  usageBasis: "permission",
  redistribution: "not_allowed",
  termsUrl: null,
  termsNote: "B dayanağı",
  termsRecordedAt: null,
};

// Emsal ekranının **türetilmiş okumaları** hangi emsale/dosyaya/sürüme aitse ona
// bağlıdır. Seçim değişince eski isteğin geç yanıtı yeni seçimin verisini
// ezmemeli: aksi hâlde A'nın izin kaydı B'nin formuna yazılıp B'ye kaydedilebiliyor,
// kasadan aktarım **başka dosyanın** belge sürümünden metin alabiliyordu.
describe("emsal ekranı: geç yanıtlar seçim nesline bağlanır", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  afterEach(() => {
    cleanup();
  });

  it("geç gelen not yanıtı yeni emsalin altında çizilmez", async () => {
    const a = deferred<PrecedentNoteRow[]>();
    const b = deferred<PrecedentNoteRow[]>();
    setup({ precedents: [PREC, PREC2], notes: (id) => (id === "p1" ? a.promise : b.promise) });

    await selectPrecedent(PREC.title!);
    await waitFor(() => expect(mocks.precedentNoteList).toHaveBeenCalledWith("p1"));
    fireEvent.click(screen.getByRole("button", { name: new RegExp(PREC2.title!) }));
    await waitFor(() => expect(mocks.precedentNoteList).toHaveBeenCalledWith("p2"));

    b.resolve([NOTE_B]);
    expect(await screen.findByText(NOTE_B.similarityNote)).toBeTruthy();
    expect(screen.getByText(t("precedents.notesSub", { count: 1 }))).toBeTruthy();

    a.resolve([NOTE_A_LATE]);
    await act(async () => {
      await a.promise;
    });
    expect(screen.queryAllByText(NOTE_A_LATE.similarityNote)).toHaveLength(0);
    expect(screen.getByText(NOTE_B.similarityNote)).toBeTruthy();
    expect(screen.getByText(t("precedents.notesSub", { count: 1 }))).toBeTruthy();
  });

  it("geç gelen sürüm listesi yeni emsalin metin kartını ezmez", async () => {
    const a = deferred<PrecedentVersionRow[]>();
    const b = deferred<PrecedentVersionRow[]>();
    setup({
      precedents: [PREC, PREC2],
      precedentVersions: (id) => (id === "p1" ? a.promise : b.promise),
    });

    await selectPrecedent(PREC.title!);
    await waitFor(() => expect(mocks.precedentVersionList).toHaveBeenCalledWith("p1"));
    fireEvent.click(screen.getByRole("button", { name: new RegExp(PREC2.title!) }));
    await waitFor(() => expect(mocks.precedentVersionList).toHaveBeenCalledWith("p2"));

    b.resolve([PV_NO_TEXT]);
    await waitFor(() =>
      expect(
        screen.getAllByText(PV_NO_TEXT.bodyHash.slice(0, 12), { exact: false }).length,
      ).toBeGreaterThan(0),
    );

    a.resolve([PV_TEXT]);
    await act(async () => {
      await a.promise;
    });
    // Geç yanıt yazılsaydı A'nın sürüm satırı (hash'iyle) B'nin kartında görünürdü.
    expect(
      screen.queryAllByText(PV_TEXT.bodyHash.slice(0, 12), { exact: false }),
    ).toHaveLength(0);
    expect(screen.queryAllByText(versionStateText(PV_TEXT))).toHaveLength(0);
  });

  it("geç gelen künye yanıtı yeni emsalin künyesini ezmez", async () => {
    const a = deferred<PrecedentBibliography>();
    const b = deferred<PrecedentBibliography>();
    setup({
      precedents: [PREC, PREC2],
      bibliography: (id) => (id === "p1" ? a.promise : b.promise),
    });

    await selectPrecedent(PREC.title!);
    await waitFor(() => expect(mocks.precedentBibliography).toHaveBeenCalledWith("p1"));
    fireEvent.click(screen.getByRole("button", { name: new RegExp(PREC2.title!) }));
    await waitFor(() => expect(mocks.precedentBibliography).toHaveBeenCalledWith("p2"));

    b.resolve(BIB_B);
    expect(await screen.findByText(BIB_B.text)).toBeTruthy();

    a.resolve(BIB);
    await act(async () => {
      await a.promise;
    });
    expect(screen.queryAllByText(BIB.text)).toHaveLength(0);
    expect(screen.getByText(BIB_B.text)).toBeTruthy();
  });

  it("geç gelen koşul kaydı yeni emsalin formuna yazılmaz; kaydetme yeni emsale gider", async () => {
    const a = deferred<PrecedentUsageTerms>();
    const b = deferred<PrecedentUsageTerms>();
    mocks.precedentTermsSet.mockResolvedValue(TERMS_B);
    setup({
      precedents: [PREC, PREC2],
      terms: (id) => (id === "p1" ? a.promise : b.promise),
    });

    await selectPrecedent(PREC.title!);
    await waitFor(() => expect(mocks.precedentTermsGet).toHaveBeenCalledWith("p1"));
    fireEvent.click(screen.getByRole("button", { name: new RegExp(PREC2.title!) }));
    await waitFor(() => expect(mocks.precedentTermsGet).toHaveBeenCalledWith("p2"));

    b.resolve(TERMS_B);
    await waitFor(() => expect(byId<HTMLTextAreaElement>("t-note").value).toBe("B dayanağı"));

    a.resolve(TERMS_A);
    await act(async () => {
      await a.promise;
    });
    expect(byId<HTMLTextAreaElement>("t-note").value).toBe("B dayanağı");
    expect(byId<HTMLSelectElement>("t-basis").value).toBe("permission");
    expect(byId<HTMLSelectElement>("t-redistribution").value).toBe("not_allowed");
    expect(byId<HTMLInputElement>("t-url").value).toBe("");

    fireEvent.click(screen.getByRole("button", { name: t("precedents.termsSave") }));
    await waitFor(() =>
      expect(mocks.precedentTermsSet).toHaveBeenCalledWith("p2", {
        usageBasis: "permission",
        redistribution: "not_allowed",
        termsUrl: null,
        termsNote: "B dayanağı",
      }),
    );
  });

  it("geç gelen belge listesi yeni dosyanın sürüm seçimini ezmez", async () => {
    const a = deferred<DocumentRow[]>();
    const b = deferred<DocumentRow[]>();
    setup({
      cases: [CASE, CASE2],
      documents: (id) => (id === "c1" ? a.promise : b.promise),
    });

    await waitFor(() => expect(mocks.documentList).toHaveBeenCalledWith("c1"));
    fireEvent.change(byId<HTMLSelectElement>("c-case"), { target: { value: "c2" } });
    await waitFor(() => expect(mocks.documentList).toHaveBeenCalledWith("c2"));

    b.resolve([DOC2]);
    await waitFor(() => expect(byId<HTMLSelectElement>("c-doc").value).toBe("v2"));

    a.resolve([DOC]);
    await act(async () => {
      await a.promise;
    });
    expect(byId<HTMLSelectElement>("c-doc").value).toBe("v2");

    // Bu pencerede "Kontrolü kaydet" eski dosyanın sürümüne yazmaz.
    fireEvent.change(byId<HTMLInputElement>("c-text"), {
      target: { value: "Yargıtay 1. HD 2024/123" },
    });
    fireEvent.click(screen.getByRole("button", { name: t("precedents.checkSave") }));
    await waitFor(() =>
      expect(mocks.citationCheckCreate).toHaveBeenCalledWith(
        expect.objectContaining({ inputDocumentVersionId: "v2" }),
      ),
    );
  });

  it("geç gelen kaynak dosya listesi aktarımı eski dosyanın belgesine bağlamaz", async () => {
    const a = deferred<DocumentRow[]>();
    const b = deferred<DocumentRow[]>();
    mocks.precedentTextFromDocument.mockResolvedValue(transferred());
    setup({
      precedents: [PREC],
      cases: [CASE, CASE2],
      documents: (id) => (id === "c1" ? a.promise : b.promise),
      versions: async (documentId) => (documentId === "d2" ? [VERSION2] : [VERSION]),
    });

    await selectPrecedent(PREC.title!);
    await waitFor(() => expect(mocks.documentList).toHaveBeenCalledWith("c1"));
    fireEvent.change(byId<HTMLSelectElement>("src-case"), { target: { value: "c2" } });
    await waitFor(() => expect(mocks.documentList).toHaveBeenCalledWith("c2"));

    b.resolve([DOC2]);
    await waitFor(() => expect(byId<HTMLSelectElement>("src-doc").value).toBe("d2"));
    await waitFor(() => expect(byId<HTMLSelectElement>("src-version").value).toBe("v2"));

    a.resolve([DOC]);
    await act(async () => {
      await a.promise;
    });
    expect(byId<HTMLSelectElement>("src-doc").value).toBe("d2");
    expect(byId<HTMLSelectElement>("src-version").value).toBe("v2");

    fireEvent.click(screen.getByRole("button", { name: t("precedents.transferRun") }));
    await waitFor(() => expect(mocks.precedentTextFromDocument).toHaveBeenCalledWith("p1", "v2"));
  });

  it("geç gelen kaynak sürüm listesi seçili sürümü ezmez", async () => {
    const a = deferred<DocumentVersionRow[]>();
    const b = deferred<DocumentVersionRow[]>();
    mocks.precedentTextFromDocument.mockResolvedValue(transferred());
    setup({
      precedents: [PREC],
      documents: async () => [DOC, DOC_EK],
      versions: (documentId) => (documentId === "d1" ? a.promise : b.promise),
    });

    await selectPrecedent(PREC.title!);
    await waitFor(() => expect(mocks.documentVersionList).toHaveBeenCalledWith("d1"));
    await waitFor(() => expect(byId<HTMLSelectElement>("src-doc").value).toBe("d1"));

    fireEvent.change(byId<HTMLSelectElement>("src-doc"), { target: { value: "d2" } });
    await waitFor(() => expect(mocks.documentVersionList).toHaveBeenCalledWith("d2"));
    b.resolve([VERSION2]);
    await waitFor(() => expect(byId<HTMLSelectElement>("src-version").value).toBe("v2"));

    a.resolve([VERSION]);
    await act(async () => {
      await a.promise;
    });
    expect(byId<HTMLSelectElement>("src-version").value).toBe("v2");

    fireEvent.click(screen.getByRole("button", { name: t("precedents.transferRun") }));
    await waitFor(() => expect(mocks.precedentTextFromDocument).toHaveBeenCalledWith("p1", "v2"));
  });

  it("geç gelen atıf kontrol listesi yeni sürümün altında görünmez", async () => {
    const a = deferred<CitationCheckRow[]>();
    const b = deferred<CitationCheckRow[]>();
    setup({
      cases: [CASE, CASE2],
      documents: async (id) => (id === "c1" ? [DOC] : [DOC2]),
      checks: (_caseId, versionId) => (versionId === "v1" ? a.promise : b.promise),
    });

    await waitFor(() => expect(mocks.citationCheckList).toHaveBeenCalledWith("c1", "v1"));
    fireEvent.change(byId<HTMLSelectElement>("c-case"), { target: { value: "c2" } });
    await waitFor(() => expect(mocks.citationCheckList).toHaveBeenCalledWith("c2", "v2"));

    b.resolve([CHECK_B]);
    expect(await screen.findByText(CHECK_B.extractedCitation)).toBeTruthy();

    a.resolve([CHECK]);
    await act(async () => {
      await a.promise;
    });
    expect(screen.queryAllByText(CHECK.extractedCitation)).toHaveLength(0);
    expect(screen.getByText(t("precedents.checkSub", { count: 1 }))).toBeTruthy();
  });

  it("geç gelen anlam bağlamı başka kontrolün panelinde görünmez", async () => {
    const a = deferred<CitationContext>();
    const b = deferred<CitationContext>();
    setup({ checks: async () => [CHECK, CHECK_B] });
    mocks.citationContext.mockImplementation((id: string) =>
      id === "ch1" ? a.promise : b.promise,
    );

    await waitFor(() => expect(screen.getByText(CHECK.extractedCitation)).toBeTruthy());
    fireEvent.click(screen.getAllByRole("button", { name: t("precedents.meaning") })[0]!);
    await waitFor(() => expect(mocks.citationContext).toHaveBeenCalledWith("ch1"));
    // İkinci kontrolün paneli açılır: bağlam isteği ona gider.
    fireEvent.click(screen.getByRole("button", { name: t("precedents.meaning") }));
    await waitFor(() => expect(mocks.citationContext).toHaveBeenCalledWith("ch2"));

    b.resolve({ ...CONTEXT, quote: "ikinci kontrolün alıntısı" });
    expect(await screen.findByText("ikinci kontrolün alıntısı")).toBeTruthy();

    a.resolve({ ...CONTEXT, quote: "birinci kontrolün alıntısı" });
    await act(async () => {
      await a.promise;
    });
    expect(screen.queryAllByText("birinci kontrolün alıntısı")).toHaveLength(0);
    expect(screen.getByText("ikinci kontrolün alıntısı")).toBeTruthy();
  });

  it("not ekleme yanıtı uçuşta emsal değişirse eski notları yeni emsale yazmaz", async () => {
    const created = deferred<PrecedentNoteRow>();
    const lateList = deferred<PrecedentNoteRow[]>();
    let listCalls = 0;
    mocks.precedentNoteCreate.mockReturnValue(created.promise);
    setup({
      precedents: [PREC, PREC2],
      notes: (id) => {
        if (id === "p2") return Promise.resolve([NOTE_B]);
        listCalls += 1;
        // İlk yükleme boş; yazma sonrası tazeleme askıda kalır.
        return listCalls === 1 ? Promise.resolve([]) : lateList.promise;
      },
    });

    await selectPrecedent(PREC.title!);
    fireEvent.change(byId<HTMLInputElement>("n-sim"), { target: { value: "yeni not" } });
    fireEvent.click(screen.getByRole("button", { name: t("precedents.noteAdd") }));
    await waitFor(() => expect(mocks.precedentNoteCreate).toHaveBeenCalled());

    fireEvent.click(screen.getByRole("button", { name: new RegExp(PREC2.title!) }));
    expect(await screen.findByText(NOTE_B.similarityNote)).toBeTruthy();
    // Kullanıcı yeni emsalde yeni not yazmaya başlar: eski yazma bitince silinmez.
    fireEvent.change(byId<HTMLInputElement>("n-sim"), { target: { value: "B için yazdım" } });

    created.resolve({ ...NOTE, similarityNote: "yeni not" });
    await act(async () => {
      await created.promise;
    });
    expect(byId<HTMLInputElement>("n-sim").value).toBe("B için yazdım");
    // Yazma sonrası tazeleme eski emsalin notlarını döndürür: yeni emsale yazılmaz.
    lateList.resolve([NOTE_A_LATE]);
    await act(async () => {
      await lateList.promise;
    });
    expect(screen.queryAllByText(NOTE_A_LATE.similarityNote)).toHaveLength(0);
    expect(screen.getByText(NOTE_B.similarityNote)).toBeTruthy();
  });

  it("kontrol kaydı uçuşta yazılan yeni atıf metnini silmez", async () => {
    const created = deferred<CitationCheckRow>();
    mocks.citationCheckCreate.mockReturnValue(created.promise);
    setup({ checks: async () => [] });

    await waitFor(() => expect(mocks.citationCheckList).toHaveBeenCalledWith("c1", "v1"));
    fireEvent.change(byId<HTMLInputElement>("c-text"), {
      target: { value: "Yargıtay 1. HD 2024/123" },
    });
    fireEvent.click(screen.getByRole("button", { name: t("precedents.checkSave") }));
    await waitFor(() => expect(mocks.citationCheckCreate).toHaveBeenCalled());

    fireEvent.change(byId<HTMLInputElement>("c-text"), {
      target: { value: "Danıştay 5. Daire 2025/7" },
    });
    created.resolve(CHECK);
    await act(async () => {
      await created.promise;
    });
    expect(byId<HTMLInputElement>("c-text").value).toBe("Danıştay 5. Daire 2025/7");
  });

  it("tam metin yazma yanıtı uçuşta emsal değişirse yeni emsalin metin kartını ezmez", async () => {
    const saved = deferred<PrecedentVersionRow>();
    const lateVersions = deferred<PrecedentVersionRow[]>();
    let p1Calls = 0;
    mocks.precedentTextAdd.mockReturnValue(saved.promise);
    setup({
      precedents: [PREC, PREC2],
      precedentVersions: (id) => {
        if (id === "p2") return Promise.resolve([PV_NO_TEXT]);
        p1Calls += 1;
        return p1Calls === 1 ? Promise.resolve([]) : lateVersions.promise;
      },
      bibliography: async (id) => (id === "p2" ? BIB_B : BIB),
    });

    await selectPrecedent(PREC.title!);
    fireEvent.change(byId<HTMLTextAreaElement>("p-fulltext"), {
      target: { value: "karar metni" },
    });
    fireEvent.click(screen.getByRole("button", { name: t("precedents.fullTextSave") }));
    await waitFor(() => expect(mocks.precedentTextAdd).toHaveBeenCalled());

    fireEvent.click(screen.getByRole("button", { name: new RegExp(PREC2.title!) }));
    await waitFor(() => expect(mocks.precedentVersionList).toHaveBeenCalledWith("p2"));

    saved.resolve(PV_TEXT);
    await act(async () => {
      await saved.promise;
    });
    lateVersions.resolve([PV_TEXT]);
    await act(async () => {
      await lateVersions.promise;
    });
    // Eski emsalin yazması yeni emsalin kartlarına yazılmaz; kullanıcı girdisi korunur.
    expect(
      screen.queryAllByText(PV_TEXT.bodyHash.slice(0, 12), { exact: false }),
    ).toHaveLength(0);
    expect(screen.queryAllByText(BIB.text)).toHaveLength(0);
    expect(byId<HTMLTextAreaElement>("p-fulltext").value).toBe("karar metni");
  });

  it("aktarım yanıtı uçuşta emsal değişirse yeni emsalin altında görünmez", async () => {
    const run = deferred<PrecedentDocumentText>();
    mocks.precedentTextFromDocument.mockReturnValue(run.promise);
    setup({
      precedents: [PREC, PREC2],
      documents: async () => [DOC],
      versions: async () => [VERSION],
      bibliography: async (id) => (id === "p2" ? BIB_B : BIB),
    });

    await selectPrecedent(PREC.title!);
    await waitFor(() => expect(byId<HTMLSelectElement>("src-version").value).toBe("v1"));
    fireEvent.click(screen.getByRole("button", { name: t("precedents.transferRun") }));
    await waitFor(() => expect(mocks.precedentTextFromDocument).toHaveBeenCalled());

    fireEvent.click(screen.getByRole("button", { name: new RegExp(PREC2.title!) }));
    await waitFor(() => expect(mocks.precedentVersionList).toHaveBeenCalledWith("p2"));

    run.resolve(transferred());
    await act(async () => {
      await run.promise;
    });
    // "Aktarıldı" paneli yeni emsalin altında "az önce oldu" gibi görünmez.
    expect(
      screen.queryAllByText(documentTextSummary(transferred()), { exact: false }),
    ).toHaveLength(0);
  });

  it("koşul kaydetme yanıtı uçuşta emsal değişirse yeni emsalin formunu yazmaz", async () => {
    const saved = deferred<PrecedentUsageTerms>();
    mocks.precedentTermsSet.mockReturnValue(saved.promise);
    setup({
      precedents: [PREC, PREC2],
      terms: async (id) => (id === "p2" ? TERMS_B : TERMS_A),
    });

    await selectPrecedent(PREC.title!);
    await waitFor(() => expect(byId<HTMLTextAreaElement>("t-note").value).toBe("A dayanağı"));
    fireEvent.click(screen.getByRole("button", { name: t("precedents.termsSave") }));
    await waitFor(() =>
      expect(mocks.precedentTermsSet).toHaveBeenCalledWith("p1", expect.anything()),
    );

    fireEvent.click(screen.getByRole("button", { name: new RegExp(PREC2.title!) }));
    await waitFor(() => expect(byId<HTMLTextAreaElement>("t-note").value).toBe("B dayanağı"));

    saved.resolve({
      precedentId: "p1",
      usageBasis: "internal_only",
      redistribution: "allowed",
      termsUrl: "https://a.test/kosul",
      termsNote: "A kaydı",
      termsRecordedAt: ISO,
    });
    await act(async () => {
      await saved.promise;
    });
    expect(byId<HTMLTextAreaElement>("t-note").value).toBe("B dayanağı");
    expect(byId<HTMLSelectElement>("t-basis").value).toBe("permission");
  });

  it("anlam hükmü uçuşta dosya değişirse eski sürümün kontrol listesi yeni sürüme yazılmaz", async () => {
    const reviewed = deferred<CitationCheckRow>();
    const lateChecks = deferred<CitationCheckRow[]>();
    let v1Calls = 0;
    mocks.citationMeaningReview.mockReturnValue(reviewed.promise);
    setup({
      cases: [CASE, CASE2],
      documents: async (id) => (id === "c1" ? [DOC] : [DOC2]),
      checks: (_caseId, versionId) => {
        if (versionId !== "v1") return Promise.resolve([CHECK_B]);
        v1Calls += 1;
        return v1Calls === 1 ? Promise.resolve([CHECK]) : lateChecks.promise;
      },
    });

    await waitFor(() => expect(screen.getByText(CHECK.extractedCitation)).toBeTruthy());
    fireEvent.click(screen.getByRole("button", { name: t("precedents.meaning") }));
    await waitFor(() => expect(mocks.citationContext).toHaveBeenCalledWith("ch1"));
    fireEvent.click(screen.getByRole("button", { name: t("precedents.meaningAccurate") }));
    await waitFor(() => expect(mocks.citationMeaningReview).toHaveBeenCalled());

    fireEvent.change(byId<HTMLSelectElement>("c-case"), { target: { value: "c2" } });
    expect(await screen.findByText(CHECK_B.extractedCitation)).toBeTruthy();

    reviewed.resolve({ ...CHECK, meaningReview: "accurate" });
    await act(async () => {
      await reviewed.promise;
    });
    lateChecks.resolve([{ ...CHECK, id: "ch9", extractedCitation: "geç gelen kontrol" }]);
    await act(async () => {
      await lateChecks.promise;
    });
    expect(screen.queryAllByText("geç gelen kontrol")).toHaveLength(0);
    expect(screen.getByText(CHECK_B.extractedCitation)).toBeTruthy();
  });
});

// Kalan ölçülmemiş yollar: korpus dışa aktarma ve anlam hükmü.
//
// 1. Korpus dışa aktarımı **izin kapsamına** bağlıdır. Çekirdeğin sonucu hangi
//    kiple yazıldığını taşımaz (`CorpusExportResult`ta kip alanı yok), bu yüzden
//    kip değişince yeşil satır ekranda kalmamalı: "Tüm korpus" seçiliyken önceki
//    "izinli" aktarımının sayısı tüm korpusun sayısı sanılır.
// 2. Dışa aktarma sürerken kip kaydırılabilirse kullanıcı, sonucu olmayan bir
//    kapsamı seçili görür; seçici uçuşta kilitlidir ve istek tıklama anındaki
//    kiple gider.
// 3. Anlam hükmü kasaya yazılan **hukuki bir karardır**: uçuş kilidi olmadan
//    çift tık iki kez yazar (iki denetim kaydı, yarışta son söz).
// 4. Toplu içe alma seçicisi kendi uçuşunda kilitli değil: çift tık iki yerel
//    pencere açar, ikinci seçim birincinin seçimini ezer.
describe("emsal ekranı: korpus aktarımı ve anlam hükmü", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  afterEach(() => {
    cleanup();
  });

  it("korpus kipi değişince önceki dışa aktarmanın yeşil sonucu ekranda kalmaz", async () => {
    mocks.precedentCorpusExport.mockResolvedValue(EXPORT_RESULT);
    setup({ coverage: coverage(), saveDialogResult: "/tmp/korpus.json" });

    await screen.findByText(coverageText(coverage()));
    fireEvent.click(screen.getByRole("button", { name: t("precedents.corpusExport") }));
    await waitFor(() =>
      expect(mocks.precedentCorpusExport).toHaveBeenCalledWith(
        "permitted_only",
        "/tmp/korpus.json",
      ),
    );
    expect(await screen.findByText(corpusResultText(EXPORT_RESULT))).toBeTruthy();

    // Sonuç hangi kiple yazıldığını taşımıyor: kip değişince satır kalkmalı.
    fireEvent.change(byId<HTMLSelectElement>("corpus-mode"), { target: { value: "all" } });
    expect(screen.queryByText(corpusResultText(EXPORT_RESULT))).toBeNull();
    expect(
      screen.queryByText(`${EXPORT_RESULT.path} · ${formatSize(EXPORT_RESULT.bytes)}`),
    ).toBeNull();
  });

  it("dışa aktarma sürerken kip seçici ve düğme kilitlidir; istek ilk kiple gider", async () => {
    const exporting = deferred<typeof EXPORT_RESULT>();
    setup({ coverage: coverage(), saveDialogResult: "/tmp/korpus.json" });
    mocks.precedentCorpusExport.mockReturnValue(exporting.promise);

    await screen.findByText(coverageText(coverage()));
    fireEvent.click(screen.getByRole("button", { name: t("precedents.corpusExport") }));
    await waitFor(() => expect(mocks.precedentCorpusExport).toHaveBeenCalledTimes(1));

    // Uçuşta kapsam kaydırılamaz: seçici ve düğme kapalı.
    expect(byId<HTMLSelectElement>("corpus-mode").disabled).toBe(true);
    expect(
      (screen.getByRole("button", { name: t("precedents.corpusBusy") }) as HTMLButtonElement)
        .disabled,
    ).toBe(true);

    await act(async () => {
      exporting.resolve(EXPORT_RESULT);
      await exporting.promise;
    });
    expect(byId<HTMLSelectElement>("corpus-mode").disabled).toBe(false);
    expect(await screen.findByText(corpusResultText(EXPORT_RESULT))).toBeTruthy();
    expect(mocks.precedentCorpusExport).toHaveBeenCalledTimes(1);
    expect(mocks.precedentCorpusExport.mock.calls[0]![0]).toBe("permitted_only");
  });

  it("dışa aktarma penceresi açıkken kip değişirse istek tıklama anındaki kiple gider", async () => {
    const picking = deferred<string | null>();
    setup({ coverage: coverage() });
    mocks.saveDialog.mockReturnValue(picking.promise);
    mocks.precedentCorpusExport.mockResolvedValue(EXPORT_RESULT);

    await screen.findByText(coverageText(coverage()));
    fireEvent.click(screen.getByRole("button", { name: t("precedents.corpusExport") }));
    await waitFor(() => expect(mocks.saveDialog).toHaveBeenCalledTimes(1));

    // Pencere açıkken kip "tümü"ne alınır: dosya yine tıklama anındaki kiple yazılır.
    fireEvent.change(byId<HTMLSelectElement>("corpus-mode"), { target: { value: "all" } });
    await act(async () => {
      picking.resolve("/tmp/korpus.json");
      await picking.promise;
    });
    await waitFor(() =>
      expect(mocks.precedentCorpusExport).toHaveBeenCalledWith(
        "permitted_only",
        "/tmp/korpus.json",
      ),
    );
    expect(mocks.precedentCorpusExport).toHaveBeenCalledTimes(1);
  });

  it("dışa aktarma düşerse önceki yeşil sonuç kalmaz, gerçek hata yazılır", async () => {
    mocks.precedentCorpusExport
      .mockResolvedValueOnce(EXPORT_RESULT)
      .mockRejectedValueOnce({ code: "E_IO", message: "dosya yazılamadı", retryable: true });
    setup({ coverage: coverage(), saveDialogResult: "/tmp/korpus.json" });

    await screen.findByText(coverageText(coverage()));
    fireEvent.click(screen.getByRole("button", { name: t("precedents.corpusExport") }));
    expect(await screen.findByText(corpusResultText(EXPORT_RESULT))).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: t("precedents.corpusExport") }));
    expect(await screen.findByText("E_IO")).toBeTruthy();
    expect(screen.queryByText(corpusResultText(EXPORT_RESULT))).toBeNull();
  });

  it("anlam hükmünde çift tık tek yazma üretir; üç karar düğmesi uçuşta kapalıdır", async () => {
    const reviewed = deferred<CitationCheckRow>();
    setup({ checks: async () => [CHECK] });
    mocks.citationMeaningReview.mockReturnValue(reviewed.promise);

    await waitFor(() => expect(mocks.citationCheckList).toHaveBeenCalledWith("c1", "v1"));
    fireEvent.click(await screen.findByRole("button", { name: t("precedents.meaning") }));
    await waitFor(() => expect(mocks.citationContext).toHaveBeenCalledWith("ch1"));
    expect(await screen.findByText(CONTEXT.quote, { selector: "mark" })).toBeTruthy();

    const misleading = screen.getByRole("button", {
      name: t("precedents.meaningMisleading"),
    }) as HTMLButtonElement;
    fireEvent.click(misleading);
    fireEvent.click(misleading);
    expect(mocks.citationMeaningReview).toHaveBeenCalledTimes(1);

    for (const key of ["meaningAccurate", "meaningMisleading", "meaningOffContext"] as const) {
      expect(
        (screen.getByRole("button", { name: t(`precedents.${key}`) }) as HTMLButtonElement).disabled,
      ).toBe(true);
    }

    await act(async () => {
      reviewed.resolve({ ...CHECK, meaningReview: "misleading" });
      await reviewed.promise;
    });
    await waitFor(() =>
      expect(screen.getByRole("button", { name: t("precedents.meaning") })).toBeTruthy(),
    );
    expect(mocks.citationMeaningReview).toHaveBeenCalledTimes(1);
  });

  it("anlam hükmü düşerse panel ve gerekçe korunur, düğmeler yeniden açılır", async () => {
    setup({ checks: async () => [CHECK] });
    mocks.citationMeaningReview.mockRejectedValue({
      code: "E_CITE",
      message: "hüküm yazılamadı",
      retryable: true,
    });

    await waitFor(() => expect(mocks.citationCheckList).toHaveBeenCalledWith("c1", "v1"));
    fireEvent.click(await screen.findByRole("button", { name: t("precedents.meaning") }));
    await waitFor(() => expect(mocks.citationContext).toHaveBeenCalledWith("ch1"));
    fireEvent.change(byId<HTMLInputElement>("mn-ch1"), { target: { value: "gerekçe metni" } });
    fireEvent.click(screen.getByRole("button", { name: t("precedents.meaningMisleading") }));

    expect(await screen.findByText("E_CITE")).toBeTruthy();
    // Düşen hüküm kullanıcının gerekçesini silmez: panel açık, metin yerinde.
    expect(byId<HTMLInputElement>("mn-ch1").value).toBe("gerekçe metni");
    await waitFor(() =>
      expect(
        (screen.getByRole("button", { name: t("precedents.meaningMisleading") }) as HTMLButtonElement)
          .disabled,
      ).toBe(false),
    );
    // Başarısız yazma listeyi tazelemez: panel kapanmaz.
    expect(screen.getByText(CONTEXT.quote, { selector: "mark" })).toBeTruthy();
  });

  it("toplu içe alma dosya seçicisinde çift tık tek pencere açar", async () => {
    const picking = deferred<string[] | null>();
    setup();
    mocks.openDialog.mockReturnValue(picking.promise);

    const pick = (await screen.findByRole("button", {
      name: t("precedents.bulkPick"),
    })) as HTMLButtonElement;
    fireEvent.click(pick);
    fireEvent.click(pick);
    expect(mocks.openDialog).toHaveBeenCalledTimes(1);
    // Kullanıcı ekranda da görür: seçici uçuşta kapalı.
    expect(pick.disabled).toBe(true);

    await act(async () => {
      picking.resolve(["/tmp/a.pdf"]);
      await picking.promise;
    });
    expect(await screen.findByText(t("precedents.bulkPicked", { count: 1 }))).toBeTruthy();
    expect(pick.disabled).toBe(false);
    expect(mocks.openDialog).toHaveBeenCalledTimes(1);
  });
});

/** Askıda tutulabilen söz; reddetme yolu da ölçülebilsin diye `reject` taşır. */
function deferredWithReject<T>() {
  let resolve: (value: T) => void = () => undefined;
  let reject: (reason?: unknown) => void = () => undefined;
  const promise = new Promise<T>((res, rej) => {
    resolve = res;
    reject = rej;
  });
  return { promise, resolve, reject };
}

const BIB2: PrecedentBibliography = {
  ...BIB,
  precedentId: "p2",
  text: "Danıştay 1. Daire, E. 2025/7, K. 2025/9, 01.02.2025",
  missing: [],
};

// Emsal ekranının **uçuştaki yazmaları** ve **geç etiketleri**: kullanıcı yanıt
// beklerken formu dolduruyorsa metin korunur; eski isteğin hatası/yeşili yeni
// seçimin altında görünmez.
describe("emsal ekranı: uçuştaki yazmalar ve geç etiketler", () => {
  beforeEach(() => {
    vi.resetAllMocks();
  });

  afterEach(() => {
    cleanup();
  });

  it("emsal oluşturma yanıtı uçuşta yazılan yeni künyeyi silmez", async () => {
    const pending = deferredWithReject<PrecedentRow>();
    mocks.precedentCreate.mockReturnValue(pending.promise);
    setup();
    await screen.findByRole("button", { name: new RegExp(PREC.title!) });

    fireEvent.change(byId<HTMLInputElement>("p-court"), {
      target: { value: "Yargıtay Hukuk Genel Kurulu" },
    });
    fireEvent.change(byId<HTMLInputElement>("p-docket"), { target: { value: "2024/123" } });
    fireEvent.click(screen.getByRole("button", { name: t("precedents.add") }));

    // Uçuşta kullanıcı **yeni** bir emsal künyesi yazmaya başlar.
    fireEvent.change(byId<HTMLInputElement>("p-court"), { target: { value: "Danıştay" } });
    fireEvent.change(byId<HTMLInputElement>("p-docket"), { target: { value: "2026/77" } });

    await act(async () => {
      pending.resolve({ ...PREC, id: "p9" });
      await pending.promise;
    });

    await waitFor(() =>
      expect(byId<HTMLInputElement>("p-court").value).toBe("Danıştay"),
    );
    expect(byId<HTMLInputElement>("p-docket").value).toBe("2026/77");
  });

  it("not yanıtı uçuşta yazılan yeni notu silmez; değişmeyen alanlar temizlenir", async () => {
    const pending = deferredWithReject<PrecedentNoteRow>();
    mocks.precedentNoteCreate.mockReturnValue(pending.promise);
    setup();
    await selectPrecedent(PREC.title!);

    fireEvent.change(byId<HTMLInputElement>("n-sim"), { target: { value: "benzer gerekçe" } });
    fireEvent.change(byId<HTMLInputElement>("n-dist"), { target: { value: "ayrışan yön" } });
    fireEvent.change(byId<HTMLInputElement>("n-conc"), { target: { value: "uygulanabilir" } });
    fireEvent.click(screen.getByRole("button", { name: t("precedents.noteAdd") }));

    // Uçuşta kullanıcı benzerlik alanına **yeni** bir not yazar.
    fireEvent.change(byId<HTMLInputElement>("n-sim"), { target: { value: "ikinci not" } });

    await act(async () => {
      pending.resolve(NOTE);
      await pending.promise;
    });

    await waitFor(() => expect(byId<HTMLInputElement>("n-sim").value).toBe("ikinci not"));
    expect(byId<HTMLInputElement>("n-dist").value).toBe("");
    expect(byId<HTMLInputElement>("n-conc").value).toBe("");
  });

  it("tam metin yanıtı uçuşta yazılan yeni metni silmez", async () => {
    const pending = deferredWithReject<PrecedentVersionRow>();
    mocks.precedentTextAdd.mockReturnValue(pending.promise);
    setup();
    await selectPrecedent(PREC.title!);

    fireEvent.change(byId<HTMLTextAreaElement>("p-fulltext"), {
      target: { value: "ilk metin" },
    });
    fireEvent.click(screen.getByRole("button", { name: t("precedents.fullTextSave") }));

    // Uçuşta kullanıcı yeni tam metni yazar.
    fireEvent.change(byId<HTMLTextAreaElement>("p-fulltext"), {
      target: { value: "ikinci metin" },
    });

    await act(async () => {
      pending.resolve(PV_TEXT);
      await pending.promise;
    });

    await waitFor(() =>
      expect(byId<HTMLTextAreaElement>("p-fulltext").value).toBe("ikinci metin"),
    );
  });

  it("koşul kaydı yanıtı uçuşta düzenlenen koşul alanlarını ezmez", async () => {
    const pending = deferredWithReject<PrecedentUsageTerms>();
    mocks.precedentTermsSet.mockReturnValue(pending.promise);
    setup();
    await selectPrecedent(PREC.title!);
    await waitFor(() => expect(mocks.precedentTermsGet).toHaveBeenCalledWith("p1"));

    fireEvent.change(byId<HTMLInputElement>("t-url"), {
      target: { value: "https://a.test/kosul" },
    });
    fireEvent.change(byId<HTMLTextAreaElement>("t-note"), { target: { value: "A dayanağı" } });
    fireEvent.click(screen.getByRole("button", { name: t("precedents.termsSave") }));

    // Uçuşta kullanıcı bağlantıyı ve dağıtım seçimini değiştirir.
    fireEvent.change(byId<HTMLInputElement>("t-url"), {
      target: { value: "https://b.test/yeni" },
    });
    fireEvent.change(byId<HTMLSelectElement>("t-redistribution"), {
      target: { value: "not_allowed" },
    });

    await act(async () => {
      pending.resolve(TERMS_A);
      await pending.promise;
    });

    await waitFor(() =>
      expect(byId<HTMLInputElement>("t-url").value).toBe("https://b.test/yeni"),
    );
    expect(byId<HTMLSelectElement>("t-redistribution").value).toBe("not_allowed");
    expect(byId<HTMLTextAreaElement>("t-note").value).toBe("A dayanağı");
  });

  it("atıf kontrolü hatası sürüm değiştikten sonra yeni sürüme yazılmaz", async () => {
    const pending = deferredWithReject<CitationCheckRow>();
    mocks.citationCheckCreate.mockReturnValue(pending.promise);
    setup({
      cases: [CASE, CASE2],
      documents: async (caseId) => (caseId === "c2" ? [DOC2] : [DOC]),
    });
    await waitFor(() => expect(byId<HTMLSelectElement>("c-doc").value).toBe("v1"));

    fireEvent.change(byId<HTMLInputElement>("c-text"), {
      target: { value: "Yargıtay 1. HD 2024/123" },
    });
    fireEvent.click(screen.getByRole("button", { name: t("precedents.checkSave") }));

    // Uçuşta dosya değişir: yeni dosyanın sürümü seçilir.
    fireEvent.change(byId<HTMLSelectElement>("c-case"), { target: { value: "c2" } });
    await waitFor(() => expect(byId<HTMLSelectElement>("c-doc").value).toBe("v2"));

    await act(async () => {
      pending.reject({ code: "E_DB", message: "eski sürümün hatası", retryable: false });
      await pending.promise.catch(() => undefined);
    });

    expect(screen.queryByText("E_DB")).toBeNull();
    expect(screen.queryByText("eski sürümün hatası")).toBeNull();
  });

  it("anlam hükmü hatası dosya değiştikten sonra yeni dosyaya yazılmaz", async () => {
    const pending = deferredWithReject<CitationCheckRow>();
    mocks.citationMeaningReview.mockReturnValue(pending.promise);
    setup({
      cases: [CASE, CASE2],
      checks: async (_caseId, versionId) => (versionId === "v1" ? [CHECK] : []),
      documents: async (caseId) => (caseId === "c2" ? [DOC2] : [DOC]),
    });
    expect(await screen.findByText(CHECK.extractedCitation)).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: t("precedents.meaning") }));
    expect(await screen.findByText(CONTEXT.quote)).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: t("precedents.meaningAccurate") }));

    // Uçuşta dosya değişir; eski sürümün kontrol listesi ekrandan kalkar.
    fireEvent.change(byId<HTMLSelectElement>("c-case"), { target: { value: "c2" } });
    await waitFor(() => expect(byId<HTMLSelectElement>("c-doc").value).toBe("v2"));

    await act(async () => {
      pending.reject({ code: "E_DB", message: "eski hükmün hatası", retryable: false });
      await pending.promise.catch(() => undefined);
    });

    expect(screen.queryByText("E_DB")).toBeNull();
    expect(screen.queryByText("eski hükmün hatası")).toBeNull();
  });

  it("uçuştaki künye kopyasının başarısı yeni emsalin etiketine yazılmaz", async () => {
    const pending = deferredWithReject<void>();
    const writeText = vi.fn().mockReturnValue(pending.promise);
    Object.defineProperty(navigator, "clipboard", {
      value: { writeText },
      configurable: true,
    });
    setup({
      precedents: [PREC, PREC2],
      bibliography: async (precedentId) => (precedentId === "p2" ? BIB2 : BIB),
    });

    await selectPrecedent(PREC.title!);
    expect(await screen.findByText(BIB.text)).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: t("precedents.bibCopy") }));

    // Kopya uçuşta iken başka emsal seçilir.
    fireEvent.click(screen.getByRole("button", { name: new RegExp(PREC2.title!) }));
    expect(await screen.findByText(BIB2.text)).toBeTruthy();

    await act(async () => {
      pending.resolve();
      await pending.promise;
    });

    expect(screen.queryByRole("button", { name: t("precedents.bibCopied") })).toBeNull();
    expect(screen.getByRole("button", { name: t("precedents.bibCopy") })).toBeTruthy();
  });

  it("uçuştaki künye kopyasının hatası yeni emsale yazılmaz", async () => {
    const pending = deferredWithReject<void>();
    const writeText = vi.fn().mockReturnValue(pending.promise);
    Object.defineProperty(navigator, "clipboard", {
      value: { writeText },
      configurable: true,
    });
    setup({
      precedents: [PREC, PREC2],
      bibliography: async (precedentId) => (precedentId === "p2" ? BIB2 : BIB),
    });

    await selectPrecedent(PREC.title!);
    expect(await screen.findByText(BIB.text)).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: t("precedents.bibCopy") }));

    // Kopya uçuşta iken başka emsal seçilir.
    fireEvent.click(screen.getByRole("button", { name: new RegExp(PREC2.title!) }));
    expect(await screen.findByText(BIB2.text)).toBeTruthy();

    await act(async () => {
      pending.reject(new Error("pano kapalı"));
      await pending.promise.catch(() => undefined);
    });

    // Eski künyenin panosu düştü: yeni künyede hata bildirimi görünmez.
    expect(screen.queryByText("E_CLIPBOARD")).toBeNull();
    expect(screen.getByRole("button", { name: t("precedents.bibCopy") })).toBeTruthy();
  });

  it("düşen künye kopyası önceki yeşil etiketi ekranda bırakmaz", async () => {
    const writeText = vi
      .fn()
      .mockResolvedValueOnce(undefined)
      .mockRejectedValueOnce(new Error("pano kapalı"));
    Object.defineProperty(navigator, "clipboard", {
      value: { writeText },
      configurable: true,
    });
    setup();
    await selectPrecedent(PREC.title!);
    expect(await screen.findByText(BIB.text)).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: t("precedents.bibCopy") }));
    const copied = await screen.findByRole("button", { name: t("precedents.bibCopied") });

    fireEvent.click(copied);
    expect(await screen.findByText("E_CLIPBOARD")).toBeTruthy();
    expect(screen.queryByRole("button", { name: t("precedents.bibCopied") })).toBeNull();
  });

  it("künye tazelenince önceki kopyanın etiketi kalkar", async () => {
    const writeText = vi.fn().mockResolvedValue(undefined);
    Object.defineProperty(navigator, "clipboard", {
      value: { writeText },
      configurable: true,
    });
    setup({
      precedentVersions: async () => [PV_TEXT],
      bibliography: async () => ({ ...BIB }),
    });
    await selectPrecedent(PREC.title!);
    expect(await screen.findByText(BIB.text)).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: t("precedents.bibCopy") }));
    expect(await screen.findByRole("button", { name: t("precedents.bibCopied") })).toBeTruthy();

    fireEvent.change(byId<HTMLTextAreaElement>("p-fulltext"), {
      target: { value: "yeni tam metin" },
    });
    mocks.precedentTextAdd.mockResolvedValue(PV_TEXT);
    fireEvent.click(screen.getByRole("button", { name: t("precedents.fullTextSave") }));

    await waitFor(() => expect(mocks.precedentBibliography.mock.calls.length).toBeGreaterThan(1));
    await waitFor(() =>
      expect(screen.queryByRole("button", { name: t("precedents.bibCopied") })).toBeNull(),
    );
  });
});

// 2026-11-11 turu: atıf kontrolü kartı ve anlam paneli **okuma durumunu**
// dürüst yazar. Ölçülen kusurlar: (1) sürüm değişince önceki sürümün kontrol
// listesi yeni sürümün altında kalıyordu; (2) düşen liste okuması "0 kayıt"
// gibi görünüyordu; (3) düşen bağlam okuması panelde sonsuza kadar
// "Bağlam yükleniyor…" yazıyordu (hata sayfanın tepesindeydi, panelde değil).
describe("emsal ekranı: okuma durumu dürüst yazılır", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  afterEach(() => {
    cleanup();
  });

  it("sürüm değişince önceki sürümün kontrol listesi anında kalkar; sayı uydurulmaz", async () => {
    const pending = deferred<CitationCheckRow[]>();
    setup({
      documents: async () => [DOC, DOC_EK],
      checks: (_caseId, versionId) => (versionId === "v1" ? Promise.resolve([CHECK]) : pending.promise),
    });

    expect(await screen.findByText(CHECK.extractedCitation)).toBeTruthy();
    fireEvent.change(byId<HTMLSelectElement>("c-doc"), { target: { value: "v2" } });

    // Yanıt gelmeden: eski sürümün satırı ekranda yok, "0 kayıt" da denmez.
    expect(screen.queryByText(CHECK.extractedCitation)).toBeNull();
    expect(screen.getByText(t("precedents.checkSubLoading"))).toBeTruthy();
    expect(screen.getByText(t("precedents.checksLoading"))).toBeTruthy();
    expect(screen.queryByText(t("precedents.checkSub", { count: 0 }))).toBeNull();

    pending.resolve([CHECK_B]);
    expect(await screen.findByText(CHECK_B.extractedCitation)).toBeTruthy();
    expect(screen.getByText(t("precedents.checkSub", { count: 1 }))).toBeTruthy();
    expect(screen.queryByText(t("precedents.checkSubLoading"))).toBeNull();
  });

  it("düşen kontrol listesi okuması '0 kontrol' demez; koduyla yazar ve yeniden denenebilir", async () => {
    let call = 0;
    setup({
      checks: async () => {
        call += 1;
        if (call === 1) {
          throw { code: "E_DB_IO", message: "kasa okunamadı", retryable: true };
        }
        return [CHECK];
      },
    });

    const alert = await screen.findByRole("alert");
    expect(alert.textContent).toContain("E_DB_IO");
    expect(alert.textContent).toContain("kasa okunamadı");
    expect(screen.getByText(t("precedents.checkSubUnreadable"))).toBeTruthy();
    expect(screen.queryByText(t("precedents.checkSub", { count: 0 }))).toBeNull();
    expect(screen.queryByText(CHECK.extractedCitation)).toBeNull();

    fireEvent.click(screen.getByRole("button", { name: t("precedents.checksRetry") }));
    expect(await screen.findByText(CHECK.extractedCitation)).toBeTruthy();
    expect(screen.queryByRole("alert")).toBeNull();
    expect(screen.getByText(t("precedents.checkSub", { count: 1 }))).toBeTruthy();
  });

  it("düşen bağlam okuması paneli 'yükleniyor'da bırakmaz; yeniden deneme bağlamı yazar", async () => {
    setup({ checks: async () => [CHECK] });
    mocks.citationContext.mockRejectedValueOnce({
      code: "E_DB_IO",
      message: "bağlam okunamadı",
      retryable: true,
    });

    await waitFor(() => expect(mocks.citationCheckList).toHaveBeenCalledWith("c1", "v1"));
    fireEvent.click(await screen.findByRole("button", { name: t("precedents.meaning") }));

    const alert = await screen.findByRole("alert");
    expect(alert.textContent).toContain("E_DB_IO");
    // Panel artık "yükleniyor" demez: düşen okuma yükleme gibi görünmez.
    expect(screen.queryByText(t("precedents.contextLoading"))).toBeNull();

    mocks.citationContext.mockResolvedValue(CONTEXT);
    fireEvent.click(screen.getByRole("button", { name: t("precedents.contextRetry") }));
    expect(await screen.findByText(CONTEXT.quote, { selector: "mark" })).toBeTruthy();
    expect(screen.queryByRole("alert")).toBeNull();
  });

  it("panel kapanınca bağlam hatası ekranda kalmaz; yeniden açılış temiz başlar", async () => {
    setup({ checks: async () => [CHECK] });
    mocks.citationContext.mockRejectedValueOnce({
      code: "E_DB_IO",
      message: "bağlam okunamadı",
    });

    await waitFor(() => expect(mocks.citationCheckList).toHaveBeenCalledWith("c1", "v1"));
    fireEvent.click(await screen.findByRole("button", { name: t("precedents.meaning") }));
    expect((await screen.findByRole("alert")).textContent).toContain("E_DB_IO");

    fireEvent.click(screen.getByRole("button", { name: t("precedents.close") }));
    expect(screen.queryByRole("alert")).toBeNull();

    mocks.citationContext.mockResolvedValue(CONTEXT);
    fireEvent.click(screen.getByRole("button", { name: t("precedents.meaning") }));
    expect(await screen.findByText(CONTEXT.quote, { selector: "mark" })).toBeTruthy();
    expect(screen.queryByRole("alert")).toBeNull();
  });

  it("geç gelen bağlam hatası başka kontrolün panelinde yazılmaz", async () => {
    const failing = deferredWithReject<CitationContext>();
    setup({ checks: async () => [CHECK, CHECK_B] });
    mocks.citationContext.mockImplementation((id: string) =>
      id === "ch1" ? failing.promise : Promise.resolve(CONTEXT),
    );

    await waitFor(() => expect(mocks.citationCheckList).toHaveBeenCalledWith("c1", "v1"));
    const [first] = await screen.findAllByRole("button", { name: t("precedents.meaning") });
    fireEvent.click(first!);
    await waitFor(() => expect(mocks.citationContext).toHaveBeenCalledWith("ch1"));

    // Başka kontrolün paneli açılır; geç gelen hata **onun** altına yazılmamalı.
    fireEvent.click(screen.getByRole("button", { name: t("precedents.meaning") }));
    expect(await screen.findByText(CONTEXT.quote, { selector: "mark" })).toBeTruthy();

    failing.reject({ code: "E_DB_IO", message: "geç gelen hata" });
    await act(async () => {
      await failing.promise.catch(() => undefined);
    });
    expect(screen.queryByRole("alert")).toBeNull();
    expect(screen.getByText(CONTEXT.quote, { selector: "mark" })).toBeTruthy();
  });
});

// 2026-11-15 turu (v37): atıf kontrolü **kendi dosyasına** yazılır. Çekirdek
// başka dosyanın sürümünü reddeder; yazma dosya kimliğini taşımazsa kapı hiç
// çalışmaz.
describe("emsal ekranı: atıf kontrolü dosya kimliğiyle yazılır", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  afterEach(() => {
    cleanup();
  });

  it("yazma dosya + sürüm gönderir; çekirdek reddederse hata görünür ve liste bozulmaz", async () => {
    setup({ checks: async () => [CHECK] });
    await waitFor(() => expect(mocks.citationCheckList).toHaveBeenCalledWith("c1", "v1"));
    expect(await screen.findByText(CHECK.extractedCitation)).toBeTruthy();

    mocks.citationCheckCreate.mockRejectedValue({
      code: "E_NOT_FOUND",
      message: "kaynak sürüm bulunamadı",
      retryable: false,
    });
    fireEvent.change(byId<HTMLInputElement>("c-text"), {
      target: { value: "Yargıtay 1. HD 2024/123" },
    });
    fireEvent.click(screen.getByRole("button", { name: t("precedents.checkSave") }));

    await waitFor(() => expect(screen.getByText("E_NOT_FOUND")).toBeTruthy());
    expect(mocks.citationCheckCreate).toHaveBeenCalledWith(
      expect.objectContaining({ caseId: "c1", inputDocumentVersionId: "v1" }),
    );
    // Çekirdeğin reddettiği yazma mevcut listeyi silmez.
    expect(screen.getByText(CHECK.extractedCitation)).toBeTruthy();
  });
});

describe("emsal ekranı: alıntılar kütüphane genelinde aranır (F12-T14k)", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  afterEach(() => {
    cleanup();
  });

  it("boş metinde düğme kapalı; sonuç eşleşen emsaller ve dürüst hükümlerle yazılır", async () => {
    mocks.precedentLibraryInTextCheck.mockResolvedValue(LIBRARY_REPORT);
    setup();

    const run = screen.getByRole("button", { name: t("precedentLib.libraryRun") }) as HTMLButtonElement;
    expect(run.disabled).toBe(true);
    const box = byId<HTMLTextAreaElement>("p-library-text");
    const text = "“kira bedeli ödenmedi” ve “tamamen uydurma pasaj”";
    fireEvent.change(box, { target: { value: text } });
    expect(run.disabled).toBe(false);
    fireEvent.click(run);

    await waitFor(() => expect(mocks.precedentLibraryInTextCheck).toHaveBeenCalledWith(text));
    await waitFor(() =>
      expect(
        statusTexts().some((value) => value.includes(libraryCheckSummary(LIBRARY_REPORT))),
      ).toBe(true),
    );
    const status = statusTexts().join(" ");
    expect(status).toContain(libraryQuoteFindingText(LIBRARY_REPORT.quotes[0]!));
    expect(status).toContain(
      libraryMatchCitation(LIBRARY_REPORT.quotes[0]!.matches[0]!),
    );
    expect(status).toContain("kira bedeli ödenmedi");
    // Aynı kararda birden çok geçiş gizlenmez.
    expect(status).toContain("2 konum");
    // İkinci alıntı hiçbir kararda yok: «bulunamadı», «uydurma» değil.
    expect(status).toContain(libraryQuoteFindingText(LIBRARY_REPORT.quotes[1]!));
    expect(status).toContain(LIBRARY_REPORT.notes[0]!);
  });

  it("eski sürümde bulunan eşleşme «eski sürüm» etiketiyle yazılır (F12-T14l)", async () => {
    const oldMatch = { ...LIBRARY_REPORT.quotes[0]!.matches[0]!, foundInOldVersion: true };
    const report: LibraryInTextCheck = {
      ...LIBRARY_REPORT,
      historyScanned: 2,
      historyTruncated: false,
      quotes: [
        { ...LIBRARY_REPORT.quotes[0]!, matches: [oldMatch] },
        LIBRARY_REPORT.quotes[1]!,
      ],
      notes: ["Sonuç metin eşleşmesidir."],
    };
    mocks.precedentLibraryInTextCheck.mockResolvedValue(report);
    setup();
    fireEvent.change(byId<HTMLTextAreaElement>("p-library-text"), {
      target: { value: "“kira bedeli ödenmedi”" },
    });
    fireEvent.click(screen.getByRole("button", { name: t("precedentLib.libraryRun") }));

    await waitFor(() =>
      expect(
        statusTexts().some((value) => value.includes(libraryCheckSummary(report))),
      ).toBe(true),
    );
    const status = statusTexts().join(" ");
    expect(status).toContain(t("precedentLib.intextOldVersion"));
    expect(status).toContain(libraryMatchCitation(oldMatch));
    // Sınırsız taramada kesinlik uyarısı yoktur.
    expect(status).not.toContain(t("precedentLib.intextTruncated"));
  });

  it("sınırlı eski sürüm taraması kesinlik uyarısıyla yazılır (F12-T14l)", async () => {
    const report: LibraryInTextCheck = {
      ...LIBRARY_REPORT,
      historyScanned: 5,
      historyTruncated: true,
      notes: ["Eski sürüm taraması sınıra takıldı."],
    };
    mocks.precedentLibraryInTextCheck.mockResolvedValue(report);
    setup();
    fireEvent.change(byId<HTMLTextAreaElement>("p-library-text"), {
      target: { value: "“kira bedeli ödenmedi”" },
    });
    fireEvent.click(screen.getByRole("button", { name: t("precedentLib.libraryRun") }));

    await waitFor(() =>
      expect(
        statusTexts().some((value) => value.includes(libraryCheckSummary(report))),
      ).toBe(true),
    );
    const status = statusTexts().join(" ");
    expect(status).toContain(t("precedentLib.intextTruncated"));
  });

  it("uçuşta metin değişirse geç yanıt yeni metnin altına yazılmaz", async () => {
    const pending = deferred<LibraryInTextCheck>();
    mocks.precedentLibraryInTextCheck.mockReturnValue(pending.promise);
    setup();

    const box = byId<HTMLTextAreaElement>("p-library-text");
    fireEvent.change(box, { target: { value: "“kira bedeli ödenmedi”" } });
    fireEvent.click(screen.getByRole("button", { name: t("precedentLib.libraryRun") }));
    // İstek askıdayken metin değişti: dönen rapor artık bu metne ait değil.
    fireEvent.change(box, { target: { value: "“başka bir alıntı metni”" } });
    pending.resolve(LIBRARY_REPORT);
    await act(async () => {
      await pending.promise;
    });
    expect(
      statusTexts().some((value) => value.includes(libraryCheckSummary(LIBRARY_REPORT))),
    ).toBe(false);
    // Kilit açılır: yeni metin kendi isteğiyle aranır.
    fireEvent.click(screen.getByRole("button", { name: t("precedentLib.libraryRun") }));
    await waitFor(() =>
      expect(mocks.precedentLibraryInTextCheck).toHaveBeenLastCalledWith(
        "“başka bir alıntı metni”",
      ),
    );
  });
});

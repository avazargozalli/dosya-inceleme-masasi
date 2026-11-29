import { useCallback, useEffect, useRef, useState } from "react";
import { open as openFiles, save as saveFile } from "@tauri-apps/plugin-dialog";
import {
  api,
  toApiError,
  type ApiError,
  type BulkImportReport,
  type CaseRow,
  type CitationCheckRow,
  type CitationContext,
  type ConnectorCatalog,
  type CorpusCoverage,
  type CorpusExportResult,
  type DocumentRow,
  type DocumentVersionRow,
  type LibraryInTextCheck,
  type PrecedentBibliography,
  type PrecedentDocumentText,
  type PrecedentInTextCheck,
  type PrecedentNoteRow,
  type PrecedentRow,
  type PrecedentUsageTerms,
  type PrecedentVersionRow,
  type QuoteVerificationRow,
  type Redistribution,
  type UsageBasis,
} from "../lib/api";
import { formatSize, formatTimestamp } from "../lib/format";
import { t } from "../lib/i18n";
import {
  accessBasisLabel,
  bibliographyMissingText,
  bulkOutcomeLabel,
  bulkOutcomeTone,
  bulkReportSummary,
  libraryCheckSkipped,
  libraryCheckSummary,
  libraryMatchCitation,
  libraryMatchVersionNote,
  libraryQuoteFindingText,
  libraryQuoteFindingTone,
  precedentInTextSkipped,
  precedentInTextSummary,
  precedentPositionText,
  precedentQuoteFindingText,
  precedentQuoteFindingTone,
  quoteScanNote,
  quoteStateText,
  quoteStateTone,
  summarizeVersions,
  versionConflictText,
  versionSourceLabel,
  versionStateText,
} from "../lib/precedents";
import {
  corpusGateOpen,
  corpusGateText,
  corpusResultText,
  coverageText,
  exclusionReasonLabel,
  needsWrittenBasis,
  redistributionLabel,
  termsBadge,
  termsRecordedText,
  usageBasisLabel,
} from "../lib/precedent-terms";
import {
  documentTextSummary,
  documentTextWarnings,
  transferBlockedReason,
  versionOptionLabel,
} from "../lib/precedent-document";

type Draft = {
  court: string;
  chamber: string;
  docketNo: string;
  decisionNo: string;
  decisionDate: string;
  title: string;
  sourceUrl: string;
  tags: string;
  legalIssue: string;
};

function emptyDraft(): Draft {
  return {
    court: t("precedents.defaultCourt"),
    chamber: "",
    docketNo: "",
    decisionNo: "",
    decisionDate: "",
    title: "",
    sourceUrl: "",
    tags: "",
    legalIssue: "",
  };
}

/**
 * Formdaki taslak, gönderilen taslakla **birebir** aynı mı? Yanıt geldiğinde
 * kullanıcı yeni bir künye yazmaya başladıysa form kapatılmaz; aksi hâlde
 * uçuşta yazılan metin sessizce silinirdi.
 */
function sameDraft(a: Draft, b: Draft): boolean {
  return (
    a.court === b.court &&
    a.chamber === b.chamber &&
    a.docketNo === b.docketNo &&
    a.decisionNo === b.decisionNo &&
    a.decisionDate === b.decisionDate &&
    a.title === b.title &&
    a.sourceUrl === b.sourceUrl &&
    a.tags === b.tags &&
    a.legalIssue === b.legalIssue
  );
}

/** Anlam incelemesi rozeti; bilinmeyen değer olduğu gibi görünür (uydurulmaz). */
function meaningLabel(value: string): string {
  switch (value) {
    case "not_reviewed":
      return t("precedents.meaningNotReviewed");
    case "accurate":
      return t("precedents.meaningAccurateBadge");
    case "misleading":
      return t("precedents.meaningMisleadingBadge");
    case "off_context":
      return t("precedents.meaningOffContextBadge");
    default:
      return value;
  }
}

export function Precedents() {
  const [rows, setRows] = useState<PrecedentRow[]>([]);
  const [selected, setSelected] = useState<PrecedentRow | null>(null);
  const [notes, setNotes] = useState<PrecedentNoteRow[]>([]);
  const [draft, setDraft] = useState<Draft>(emptyDraft);
  const [similarity, setSimilarity] = useState("");
  const [distinguishing, setDistinguishing] = useState("");
  const [conclusion, setConclusion] = useState("");
  const [error, setError] = useState<ApiError | null>(null);
  const [busy, setBusy] = useState(false);

  const [cases, setCases] = useState<CaseRow[]>([]);
  const [caseId, setCaseId] = useState("");
  const [docs, setDocs] = useState<DocumentRow[]>([]);
  const [versionId, setVersionId] = useState("");
  const [citation, setCitation] = useState("");
  const [candidate, setCandidate] = useState("");
  const [identity, setIdentity] = useState<"match" | "mismatch" | "unknown">("unknown");
  // v59: alıntı hükmü artık seçilmez; doğrulanacak **pasaj** yazılır ve hüküm
  // kayıt anında çekirdekte `verify_precedent_quote` ile ölçülür.
  const [quoteText, setQuoteText] = useState("");
  const [checks, setChecks] = useState<CitationCheckRow[]>([]);
  // Kontrol listesinin **okuma durumu**: düşen okuma "0 kontrol" gibi
  // gösterilmez; sürüm değişiminde önceki sürümün satırları anında kalkar.
  const [checksStatus, setChecksStatus] = useState<"idle" | "loading" | "ready" | "error">("idle");
  const [checksError, setChecksError] = useState<ApiError | null>(null);
  const [meaningFor, setMeaningFor] = useState<string | null>(null);
  const [meaningContext, setMeaningContext] = useState<CitationContext | null>(null);
  const [meaningError, setMeaningError] = useState<ApiError | null>(null);
  const [meaningNote, setMeaningNote] = useState("");

  const [versions, setVersions] = useState<PrecedentVersionRow[]>([]);
  const [fullText, setFullText] = useState("");
  const [quoteInput, setQuoteInput] = useState("");
  const [verification, setVerification] = useState<QuoteVerificationRow | null>(null);
  // Alıntı hükmü **girdiğin metne** bağlıdır: metin her değiştiğinde (ve emsal
  // değiştiğinde) eski hüküm düşer; uçuştaki yanıt yalnız hâlâ aynı metne
  // aitse yazılır. `quoteReq` eşzamanlı iki doğrulamanın kilidini ayırır.
  const quoteEdit = useRef(0);
  const quoteReq = useRef(0);
  // F12-T14j: metindeki alıntılar **seçili kararın** tam metninde denetlenir.
  // Girdi her değiştiğinde eski rapor düşer; uçuştaki yanıt yalnız hâlâ aynı
  // metne/emsale aitse yazılır (bayat hüküm yeni metnin altında görünmez).
  const [inTextText, setInTextText] = useState("");
  const [inTextCheck, setInTextCheck] = useState<PrecedentInTextCheck | null>(null);
  const [inTextBusy, setInTextBusy] = useState(false);
  const inTextEdit = useRef(0);
  const inTextReq = useRef(0);
  // F12-T14k: aynı metin **bütün kütüphanede** aranır (güncel tam metinler).
  // Kapsam seçili emsale bağlı değildir; metin değişince eski sonuç düşer.
  const [libraryText, setLibraryText] = useState("");
  const [libraryCheck, setLibraryCheck] = useState<LibraryInTextCheck | null>(null);
  const [libraryBusy, setLibraryBusy] = useState(false);
  const libraryEdit = useRef(0);
  const libraryReq = useRef(0);
  /** Künye kopyasının nesli: geç yanıt yeni künyeye etiket yazmaz. */
  const copySeq = useRef(0);
  // Türetilmiş okumalar **hangi emsale/dosyaya/sürüme** aitse ona bağlıdır:
  // seçim değiştikten sonra gelen geç yanıt yeni seçimin verisini yazmaz.
  const selectedRef = useRef<string | null>(null);
  const caseRef = useRef("");
  const srcCaseRef = useRef("");
  const srcDocRef = useRef("");
  const versionRef = useRef("");
  /** Kontrol listesi okumalarının sırası: geç yanıt yeni isteği ezmez. */
  const checksSeq = useRef(0);
  const meaningForRef = useRef<string | null>(null);
  const meaningSeq = useRef(0);
  const citationRef = useRef("");
  const versionSummary = summarizeVersions(versions);

  // Kasadaki belgeden tam metin (F12-T13)
  const [srcCaseId, setSrcCaseId] = useState("");
  const [srcDocs, setSrcDocs] = useState<DocumentRow[]>([]);
  const [srcDocId, setSrcDocId] = useState("");
  const [srcVersions, setSrcVersions] = useState<DocumentVersionRow[]>([]);
  const [srcVersionId, setSrcVersionId] = useState("");
  const [srcResult, setSrcResult] = useState<PrecedentDocumentText | null>(null);
  const [srcBusy, setSrcBusy] = useState(false);

  // Bibliyografik künye (F12-T12)
  const [bibliography, setBibliography] = useState<PrecedentBibliography | null>(null);
  const [copied, setCopied] = useState(false);

  // Toplu içe alma (F12-T06)
  const [bulkFiles, setBulkFiles] = useState<string[]>([]);
  const [manifestPath, setManifestPath] = useState<string | null>(null);
  const [bulkCourt, setBulkCourt] = useState(t("precedents.defaultCourt"));
  const [bulkChamber, setBulkChamber] = useState("");
  const [bulkSourceUrl, setBulkSourceUrl] = useState("");
  const [bulkTags, setBulkTags] = useState("");
  const [bulkReport, setBulkReport] = useState<BulkImportReport | null>(null);
  const [bulkBusy, setBulkBusy] = useState(false);
  /** Yerel dosya penceresi uçuşu: çift tık iki pencere açmaz (seçim yarışmaz). */
  const [pickBusy, setPickBusy] = useState(false);
  const [connectors, setConnectors] = useState<ConnectorCatalog | null>(null);
  const [terms, setTerms] = useState<PrecedentUsageTerms | null>(null);
  const [termsBasis, setTermsBasis] = useState<UsageBasis>("unknown");
  const [termsRedistribution, setTermsRedistribution] = useState<Redistribution>("unknown");
  const [termsUrl, setTermsUrl] = useState("");
  const [termsNote, setTermsNote] = useState("");
  const [coverage, setCoverage] = useState<CorpusCoverage | null>(null);
  const [corpusMode, setCorpusMode] = useState<"permitted_only" | "all">("permitted_only");
  const [corpusResult, setCorpusResult] = useState<CorpusExportResult | null>(null);
  const [corpusBusy, setCorpusBusy] = useState(false);
  /** Anlam hükmü yazma uçuşu: hukuki karar çift tıkla iki kez yazılmaz. */
  const [reviewBusy, setReviewBusy] = useState(false);

  const load = useCallback(async () => {
    try {
      setRows(await api.precedentList());
    } catch (e) {
      setError(toApiError(e));
    }
  }, []);

  const loadCoverage = useCallback(async () => {
    try {
      setCoverage(await api.precedentCorpusCoverage());
    } catch (e) {
      setError(toApiError(e));
    }
  }, []);

  useEffect(() => {
    void load();
    void loadCoverage();
    void api
      .precedentConnectorList()
      .then(setConnectors)
      .catch((e) => setError(toApiError(e)));
    void api.caseList(false).then((r) => {
      setCases(r);
      if (r.length > 0) setCaseId((prev) => prev || r[0]!.id);
    }).catch((e) => setError(toApiError(e)));
  }, [load, loadCoverage]);

  useEffect(() => {
    // INV-05: seçim değişince önceki kararın türetilmiş verisi ekranda kalmaz.
    // Aksi hâlde yeni kararın künyesi açıkken önceki kararın notları, sürümleri
    // ve **izin kaydı** görünüyor; "Koşulu kaydet" o kaydı yeni karara yazıyordu.
    // Yanıtlar da seçime bağlıdır: uçuştaki istek geç dönerse yeni emsale yazılmaz.
    const pid = selected?.id ?? null;
    selectedRef.current = pid;
    setNotes([]);
    setVersions([]);
    setBibliography(null);
    setTerms(null);
    setTermsBasis("unknown");
    setTermsRedistribution("unknown");
    setTermsUrl("");
    setTermsNote("");
    if (pid) {
      const stillMine = () => selectedRef.current === pid;
      void api
        .precedentNoteList(pid)
        .then((rows) => {
          if (stillMine()) setNotes(rows);
        })
        .catch((e) => {
          if (stillMine()) setError(toApiError(e));
        });
      void api
        .precedentVersionList(pid)
        .then((rows) => {
          if (stillMine()) setVersions(rows);
        })
        .catch((e) => {
          if (stillMine()) setError(toApiError(e));
        });
      void api
        .precedentBibliography(pid)
        .then((row) => {
          if (stillMine()) setBibliography(row);
        })
        .catch((e) => {
          if (stillMine()) setError(toApiError(e));
        });
      void api
        .precedentTermsGet(pid)
        .then((loaded) => {
          if (!stillMine()) return;
          setTerms(loaded);
          setTermsBasis(loaded.usageBasis);
          setTermsRedistribution(loaded.redistribution);
          setTermsUrl(loaded.termsUrl ?? "");
          setTermsNote(loaded.termsNote);
        })
        .catch((e) => {
          if (stillMine()) setError(toApiError(e));
        });
    }
    setCopied(false);
    setVerification(null);
    setQuoteInput("");
    // Emsal değişti: uçuştaki doğrulama yanıtı yeni emsalin alıntısına yazılmaz.
    quoteEdit.current += 1;
    setInTextText("");
    setInTextCheck(null);
    inTextEdit.current += 1;
    setSrcResult(null);
  }, [selected]);

  // Künye her tazelendiğinde kopya etiketi düşer: "Kopyalandı" ekrandaki
  // metnin değil, panoya yazılan **önceki** metnin işaretidir.
  useEffect(() => {
    copySeq.current += 1;
    setCopied(false);
  }, [bibliography]);

  useEffect(() => {
    // INV-05: dosya değişince belge listesi, sürüm seçimi ve atıf kontrolleri
    // temizlenir. Aksi hâlde yeni liste gelene kadar "Kontrolü kaydet" **eski
    // dosyanın** belge sürümüne yazıyordu. Yanıt da dosyaya bağlıdır: geç gelen
    // liste yeni dosyanın sürüm seçimini ezmez.
    caseRef.current = caseId;
    setDocs([]);
    setVersionId("");
    setChecks([]);
    if (!caseId) return;
    void api
      .documentList(caseId)
      .then((list) => {
        if (caseRef.current !== caseId) return;
        setDocs(list);
        setVersionId(list.find((d) => d.currentVersionId)?.currentVersionId ?? "");
      })
      .catch((e) => {
        if (caseRef.current === caseId) setError(toApiError(e));
      });
  }, [caseId]);

  // F12-T13: kaynak belge seçimi — dosyalar `cases`, sürümler gerçek
  // `document_versions` kayıtlarından gelir. Liste boşsa arayüz nedenini yazar.
  useEffect(() => {
    setSrcCaseId((prev) =>
      prev && cases.some((c) => c.id === prev) ? prev : (cases[0]?.id ?? ""),
    );
  }, [cases]);

  useEffect(() => {
    // Aynı sınıf: kaynak dosya değişince belge seçimi ve sürüm listesi eskisinden
    // devralınmaz; aktarım yanlış dosyanın sürümüyle başlamaz. Geç gelen liste
    // yeni dosyanın belge seçimini de ezmez.
    srcCaseRef.current = srcCaseId;
    setSrcDocs([]);
    setSrcDocId("");
    if (!srcCaseId) {
      return;
    }
    void api
      .documentList(srcCaseId)
      .then((list) => {
        if (srcCaseRef.current !== srcCaseId) return;
        setSrcDocs(list);
        setSrcDocId((prev) => (list.some((d) => d.id === prev) ? prev : (list[0]?.id ?? "")));
      })
      .catch((e) => {
        if (srcCaseRef.current === srcCaseId) setError(toApiError(e));
      });
  }, [srcCaseId]);

  useEffect(() => {
    srcDocRef.current = srcDocId;
    setSrcVersions([]);
    setSrcVersionId("");
    if (!srcDocId) {
      return;
    }
    void api
      .documentVersionList(srcDocId)
      .then((list) => {
        if (srcDocRef.current !== srcDocId) return;
        setSrcVersions(list);
        setSrcVersionId((prev) => (list.some((v) => v.id === prev) ? prev : (list[0]?.id ?? "")));
      })
      .catch((e) => {
        if (srcDocRef.current === srcDocId) setError(toApiError(e));
      });
  }, [srcDocId]);

  /**
   * Atıf kontrollerini okur. Kapı: yanıt yalnız **en son** istek ve hâlâ
   * seçili dosya + sürüm için yazılır; düşen okuma "0 kontrol" gibi gösterilmez.
   * Kapsam **iki anahtarlıdır** (v37): dosya + sürüm; başka dosyanın sürüm
   * kimliği bu dosyanın listesine karışmaz.
   */
  const fetchChecks = useCallback(async (cid: string, vid: string) => {
    const seq = ++checksSeq.current;
    setChecksStatus("loading");
    setChecksError(null);
    try {
      const rows = await api.citationCheckList(cid, vid);
      if (
        checksSeq.current !== seq ||
        versionRef.current !== vid ||
        caseRef.current !== cid
      )
        return;
      setChecks(rows);
      setChecksStatus("ready");
    } catch (e) {
      if (
        checksSeq.current !== seq ||
        versionRef.current !== vid ||
        caseRef.current !== cid
      )
        return;
      // Önceki satırlar bu sürümün gerçeği değil: liste boşaltılır ve durum
      // hatası yazılır — bayat liste "bu sürümün kontrolleri" gibi kalmaz.
      setChecks([]);
      setChecksError(toApiError(e));
      setChecksStatus("error");
    }
  }, []);

  useEffect(() => {
    versionRef.current = versionId;
    // Sürüm değişimi: önceki sürümün kontrol listesi **anında** kalkar (INV-05).
    checksSeq.current += 1;
    setChecks([]);
    setChecksError(null);
    setChecksStatus(caseId && versionId ? "loading" : "idle");
    if (!caseId || !versionId) return;
    void fetchChecks(caseId, versionId);
  }, [caseId, versionId, fetchChecks]);

  async function add() {
    setError(null);
    if (draft.court.trim().length === 0) {
      setError({ code: "E_COURT", message: t("precedents.errorCourt"), retryable: false });
      return;
    }
    // Yanıt, gönderilen taslağa bağlanır: uçuşta yeni künye yazıldıysa form
    // kapatılıp taslak silinmez.
    const sent = draft;
    setBusy(true);
    try {
      await api.precedentCreate({
        court: draft.court.trim(),
        chamber: draft.chamber.trim() || null,
        docketNo: draft.docketNo.trim() || null,
        decisionNo: draft.decisionNo.trim() || null,
        applicationNo: null,
        decisionDate: draft.decisionDate || null,
        title: draft.title.trim() || null,
        sourceUrl: draft.sourceUrl.trim() || null,
        userTags: draft.tags.split(",").map((t) => t.trim()).filter(Boolean),
        legalIssue: draft.legalIssue.trim() || null,
      });
      setDraft((current) => (sameDraft(current, sent) ? emptyDraft() : current));
      await load();
    } catch (e) {
      setError(toApiError(e));
    } finally {
      setBusy(false);
    }
  }

  async function addNote() {
    if (!selected) return;
    // Yanıt ve tazeleme, istek anındaki emsale bağlıdır: kullanıcı beklerken
    // başka emsal seçerse eski notlar yeni emsalin altında yazılmaz.
    const pid = selected.id;
    const stillMine = () => selectedRef.current === pid;
    // Yanıt, gönderilen not metinlerine bağlanır: uçuşta yazılan **yeni** not
    // korunur, yalnız değişmeyen alanlar temizlenir.
    const sent = {
      similarity: similarity.trim(),
      distinguishing: distinguishing.trim(),
      conclusion: conclusion.trim(),
    };
    setError(null);
    setBusy(true);
    try {
      await api.precedentNoteCreate(pid, {
        caseIdOptional: caseId || null,
        usefulPassageAnchor: null,
        similarityNote: similarity.trim(),
        distinguishingNote: distinguishing.trim(),
        userConclusion: conclusion.trim(),
      });
      if (stillMine()) {
        setSimilarity((current) => (current.trim() === sent.similarity ? "" : current));
        setDistinguishing((current) =>
          current.trim() === sent.distinguishing ? "" : current,
        );
        setConclusion((current) => (current.trim() === sent.conclusion ? "" : current));
      }
      const rows = await api.precedentNoteList(pid);
      if (stillMine()) setNotes(rows);
    } catch (e) {
      if (stillMine()) setError(toApiError(e));
    } finally {
      setBusy(false);
    }
  }

  async function addFullText() {
    if (!selected) return;
    const pid = selected.id;
    const stillMine = () => selectedRef.current === pid;
    setError(null);
    if (fullText.trim().length === 0) {
      setError({ code: "E_TEXT", message: t("precedents.errorEmptyText"), retryable: false });
      return;
    }
    // Uçuşta yazılan yeni metin silinmez: yalnız gönderilen metin hâlâ
    // ekrandaysa alan temizlenir.
    const sentText = fullText;
    setBusy(true);
    try {
      await api.precedentTextAdd(pid, {
        sourceKind: "paste",
        text: fullText,
        documentVersionId: null,
      });
      const versions = await api.precedentVersionList(pid);
      const bibliography = await api.precedentBibliography(pid);
      if (stillMine()) {
        setFullText((current) => (current === sentText ? "" : current));
        setVersions(versions);
        setBibliography(bibliography);
        // Metin değişti: önceki doğrulama bu sürüme ait değil.
        setVerification(null);
      }
      // Yeni tam metin dağıtım kapısının sayılarını değiştirir.
      await loadCoverage();
    } catch (e) {
      if (stillMine()) setError(toApiError(e));
    } finally {
      setBusy(false);
    }
  }

  /**
   * F12-T13 — kasadaki belge sürümünün çıkarılmış metnini emsale aktarır.
   * Kaynak (hangi belge/sürüm) kullanıcı seçer; çekirdek ayrıştırma koşusunu
   * bulamazsa metin yazılmaz ve hata kodu gösterilir.
   */
  async function transferFromDocument() {
    if (!selected) return;
    const pid = selected.id;
    const stillMine = () => selectedRef.current === pid;
    const blocked = transferBlockedReason({
      hasPrecedent: true,
      documentCount: srcDocs.length,
      versionCount: srcVersions.length,
      selectedVersionId: srcVersionId,
    });
    if (blocked) {
      setError({ code: "E_TEXT_SOURCE", message: blocked, retryable: false });
      return;
    }
    setSrcBusy(true);
    setError(null);
    setSrcResult(null);
    try {
      const result = await api.precedentTextFromDocument(pid, srcVersionId);
      const versions = await api.precedentVersionList(pid);
      const bibliography = await api.precedentBibliography(pid);
      if (stillMine()) {
        setSrcResult(result);
        setVersions(versions);
        setBibliography(bibliography);
        // Metin değişti: önceki alıntı doğrulaması bu sürüme ait değil.
        setVerification(null);
      }
      await loadCoverage();
    } catch (e) {
      if (stillMine()) setError(toApiError(e));
    } finally {
      setSrcBusy(false);
    }
  }

  async function saveTerms() {
    if (!selected) return;
    const pid = selected.id;
    const stillMine = () => selectedRef.current === pid;
    // Yanıt, gönderilen koşul değerlerine bağlanır: uçuşta düzenlenen alan
    // sunucudan gelen eski değerle ezilmez.
    const sent = {
      usageBasis: termsBasis,
      redistribution: termsRedistribution,
      termsUrl: termsUrl.trim() || null,
      termsNote: termsNote.trim(),
    };
    setBusy(true);
    setError(null);
    try {
      const saved = await api.precedentTermsSet(pid, {
        usageBasis: sent.usageBasis,
        redistribution: sent.redistribution,
        termsUrl: sent.termsUrl,
        termsNote: sent.termsNote,
      });
      if (stillMine()) {
        setTerms(saved);
        setTermsBasis((current) => (current === sent.usageBasis ? saved.usageBasis : current));
        setTermsRedistribution((current) =>
          current === sent.redistribution ? saved.redistribution : current,
        );
        setTermsUrl((current) =>
          (current.trim() || null) === sent.termsUrl ? (saved.termsUrl ?? "") : current,
        );
        setTermsNote((current) => (current.trim() === sent.termsNote ? saved.termsNote : current));
      }
      await Promise.all([load(), loadCoverage()]);
    } catch (e) {
      if (stillMine()) setError(toApiError(e));
    } finally {
      setBusy(false);
    }
  }

  async function exportCorpus() {
    const target = await saveFile({
      title: t("precedents.dialogSaveCorpus"),
      defaultPath: "emsal-korpusu.json",
      filters: [{ name: "JSON", extensions: ["json"] }],
    });
    if (typeof target !== "string") return;
    setCorpusBusy(true);
    setError(null);
    setCorpusResult(null);
    try {
      // `corpusMode` bu render'ın değeridir: pencere açıkken kip değişse bile
      // dosya, düğmeye basıldığı anda görünen kiple yazılır.
      const result = await api.precedentCorpusExport(corpusMode, target);
      setCorpusResult(result);
      await loadCoverage();
    } catch (e) {
      setError(toApiError(e));
    } finally {
      setCorpusBusy(false);
    }
  }

  async function verifyQuote() {
    if (!selected) return;
    // Yeni doğrulama: önceki hüküm bu alıntıya ait değildir, ekranda kalmaz.
    setError(null);
    setVerification(null);
    if (quoteInput.trim().length === 0) {
      setError({
        code: "E_QUOTE",
        message: t("precedents.errorEmptyQuote"),
        retryable: false,
      });
      return;
    }
    // Yanıt, istek atıldığı andaki metne bağlanır: kullanıcı beklerken metni
    // değiştirirse geç gelen hüküm yeni metnin altında görünmez.
    const req = ++quoteReq.current;
    const edit = quoteEdit.current;
    setBusy(true);
    try {
      const result = await api.precedentQuoteVerify(selected.id, quoteInput);
      if (req === quoteReq.current && edit === quoteEdit.current) setVerification(result);
    } catch (e) {
      if (req === quoteReq.current && edit === quoteEdit.current) setError(toApiError(e));
    } finally {
      // Yalnız en son istek kilidi açar: eski yanıt yeni doğrulamanın düğmesini
      // erken açmaz.
      if (req === quoteReq.current) setBusy(false);
    }
  }

  /** Metindeki tüm alıntıları seçili kararın tam metninde denetler (F12-T14j). */
  async function runInTextCheck() {
    if (!selected) return;
    // Yeni denetim: önceki rapor bu metne ait değildir, ekranda kalmaz.
    setError(null);
    setInTextCheck(null);
    if (inTextText.trim().length === 0) return;
    // Yanıt, istek atıldığı andaki metne ve emsale bağlanır.
    const req = ++inTextReq.current;
    const edit = inTextEdit.current;
    const precedentId = selected.id;
    setInTextBusy(true);
    try {
      const result = await api.precedentInTextCheck(precedentId, inTextText);
      if (req === inTextReq.current && edit === inTextEdit.current) setInTextCheck(result);
    } catch (e) {
      if (req === inTextReq.current && edit === inTextEdit.current) setError(toApiError(e));
    } finally {
      if (req === inTextReq.current) setInTextBusy(false);
    }
  }

  /** Metindeki alıntıları bütün kütüphanenin güncel tam metinlerinde arar (F12-T14k). */
  async function runLibraryCheck() {
    setError(null);
    setLibraryCheck(null);
    if (libraryText.trim().length === 0) return;
    const req = ++libraryReq.current;
    const edit = libraryEdit.current;
    setLibraryBusy(true);
    try {
      const result = await api.precedentLibraryInTextCheck(libraryText);
      if (req === libraryReq.current && edit === libraryEdit.current) setLibraryCheck(result);
    } catch (e) {
      if (req === libraryReq.current && edit === libraryEdit.current) setError(toApiError(e));
    } finally {
      if (req === libraryReq.current) setLibraryBusy(false);
    }
  }

  async function copyBibliography() {
    if (!bibliography) return;
    // Kopya etiketi istek anındaki künyeye bağlıdır: uçuşta emsal değişirse
    // geç yanıt yeni künyenin "Kopyalandı" etiketini yazmaz.
    const seq = ++copySeq.current;
    setCopied(false);
    try {
      await navigator.clipboard.writeText(bibliography.text);
      if (seq === copySeq.current) setCopied(true);
    } catch {
      if (seq === copySeq.current) {
        setError({
          code: "E_CLIPBOARD",
          message: t("precedents.errorClipboard"),
          retryable: false,
        });
      }
    }
  }

  async function pickBulkFiles() {
    setPickBusy(true);
    setError(null);
    try {
      const picked = await openFiles({
        multiple: true,
        title: t("precedents.dialogPickFiles"),
        filters: [
          {
            name: t("precedents.filterDecisionFiles"),
            extensions: ["pdf", "docx", "udf", "txt", "md"],
          },
        ],
      });
      if (!picked) return;
      setBulkFiles(Array.isArray(picked) ? picked : [picked]);
      setBulkReport(null);
    } catch (e) {
      setError(toApiError(e));
    } finally {
      setPickBusy(false);
    }
  }

  async function pickManifest() {
    setPickBusy(true);
    setError(null);
    try {
      const picked = await openFiles({
        multiple: false,
        title: t("precedents.dialogManifest"),
        filters: [{ name: t("precedents.filterManifest"), extensions: ["csv", "txt"] }],
      });
      if (!picked) return;
      setManifestPath(Array.isArray(picked) ? (picked[0] ?? null) : picked);
      setBulkReport(null);
    } catch (e) {
      setError(toApiError(e));
    } finally {
      setPickBusy(false);
    }
  }

  async function runBulkImport() {
    setError(null);
    if (bulkFiles.length === 0) {
      setError({
        code: "E_BULK_EMPTY",
        message: t("precedents.errorBulkEmpty"),
        retryable: false,
      });
      return;
    }
    setBulkBusy(true);
    setBulkReport(null);
    try {
      const report = await api.precedentBulkImport({
        files: bulkFiles,
        manifestPath,
        defaults: {
          court: bulkCourt.trim(),
          chamber: bulkChamber.trim(),
          sourceUrl: bulkSourceUrl.trim(),
          tags: bulkTags.split(",").map((t) => t.trim()).filter(Boolean),
          legalIssue: "",
        },
      });
      setBulkReport(report);
      await load();
    } catch (e) {
      setError(toApiError(e));
    } finally {
      setBulkBusy(false);
    }
  }

  /**
   * Açık panelli kontrolün bağlamını okur. Düşen okuma **"yükleniyor"da
   * bırakmaz**: panel kendi hatasını yazar ve yeniden denenebilir.
   */
  async function loadMeaning(id: string) {
    const req = ++meaningSeq.current;
    setMeaningError(null);
    setMeaningContext(null);
    try {
      const context = await api.citationContext(id);
      if (req !== meaningSeq.current) return;
      setMeaningContext(context);
    } catch (e) {
      if (req !== meaningSeq.current) return;
      setMeaningError(toApiError(e));
    }
  }

  function openMeaning(id: string) {
    setError(null);
    // Tek panel: hangi kontrol açıksa bağlam **onun** olmalı; geç gelen bağlam
    // başka kontrolün panelinde çizilmez.
    const next = meaningForRef.current === id ? null : id;
    meaningForRef.current = next;
    setMeaningFor(next);
    setMeaningNote("");
    setMeaningContext(null);
    meaningSeq.current += 1;
    if (!next) return;
    void loadMeaning(id);
  }

  async function reviewMeaning(id: string, review: string) {
    // Hukuki karar tek uçuşta yazılır: düğmeler uçuş boyunca kapalı, ikinci
    // tık ikinci bir hüküm göndermez.
    setReviewBusy(true);
    setError(null);
    // Kabul/ret, istek anındaki belge sürümünün listesini tazeler.
    const vid = versionId;
    const cid = caseRef.current;
    try {
      await api.citationMeaningReview(id, review, meaningNote);
      // Hüküm yazıldı: liste ve **okuma durumu** aynı yoldan tazelenir.
      if (versionRef.current === vid && caseRef.current === cid)
        await fetchChecks(cid, vid);
      if (meaningForRef.current === id) {
        meaningForRef.current = null;
        setMeaningFor(null);
        setMeaningContext(null);
        setMeaningNote("");
      }
    } catch (e) {
      // Hüküm eski belge sürümünün listesine aitti: hatası yeni sürümün
      // altında görünmez.
      if (versionRef.current === vid) setError(toApiError(e));
    } finally {
      setReviewBusy(false);
    }
  }

  async function addCheck() {
    setError(null);
    if (!versionId || citation.trim().length === 0) {
      setError({
        code: "E_CITATION",
        message: t("precedents.errorCitation"),
        retryable: false,
      });
      return;
    }
    // Kontrol, istek anındaki **dosya + belge sürümüne** yazılır; yanıt başka
    // sürümün/dosyanın listesini ezmez (kapsam iki anahtarlı).
    const vid = versionId;
    const cid = caseId;
    const sent = citation.trim();
    setBusy(true);
    try {
      await api.citationCheckCreate({
        caseId: cid,
        inputDocumentVersionId: vid,
        extractedCitation: sent,
        candidatePrecedentId: candidate || null,
        identityMatch: identity,
        // Alıntı hükmü gönderilmez (v59): çekirdek, bu pasajı adayın tam
        // metninde **kendisi** arar ve hükmü yazar. «Eşleşti» diyen bir alan
        // olsaydı ölçülmemiş iddia kayda girerdi.
        quoteText: quoteText.trim() === "" ? null : quoteText.trim(),
        reasonCodes: [],
      });
      if (citationRef.current.trim() === sent) {
        citationRef.current = "";
        setCitation("");
        setQuoteText("");
      }
      // Tazeleme **okuma durumunu** da taşır: düşen tazeleme "kontrol yok" demez.
      if (versionRef.current === vid && caseRef.current === cid)
        await fetchChecks(cid, vid);
    } catch (e) {
      // Yazma eski sürüme aitti: hatası yeni sürümün altında görünmez.
      if (versionRef.current === vid) setError(toApiError(e));
    } finally {
      setBusy(false);
    }
  }

  return (
    <div className="page" style={{ maxWidth: 1000 }}>
      <div className="page-head">
        <h1>{t("precedents.title")}</h1>
        <p className="lead">{t("precedents.lead")}</p>
        <p className="hint">
          {t("precedents.hintIntro")} <strong>{t("precedents.hintLibrary")}</strong>{" "}
          {t("precedents.hintMid")} <em>{t("precedents.hintDocScope")}</em>{" "}
          {t("precedents.hintMid2")}
          <em>{t("precedents.hintPrecedentScope")}</em>
          {t("precedents.hintTail")}
        </p>
      </div>

      {error ? (
        <div className="notice danger" role="alert">
          <strong>{error.code}</strong> — {error.message}
        </div>
      ) : null}

      <div className="card">
        <div className="card-head">
          <div>
            <h2>{t("precedents.libraryTitle")}</h2>
            <p className="card-sub">
              {t("precedents.libraryCount", { count: rows.length })}
            </p>
          </div>
        </div>
        <div className="row">
          <div className="field"><label htmlFor="p-court">{t("precedents.fieldCourt")}</label><input id="p-court" className="input" value={draft.court} onChange={(e) => setDraft({ ...draft, court: e.target.value })} /></div>
          <div className="field"><label htmlFor="p-chamber">{t("precedents.fieldChamber")}</label><input id="p-chamber" className="input" value={draft.chamber} onChange={(e) => setDraft({ ...draft, chamber: e.target.value })} /></div>
          <div className="field"><label htmlFor="p-docket">{t("precedents.fieldDocket")}</label><input id="p-docket" className="input" value={draft.docketNo} onChange={(e) => setDraft({ ...draft, docketNo: e.target.value })} placeholder={t("precedents.phDocket")} /></div>
          <div className="field"><label htmlFor="p-decision">{t("precedents.fieldDecision")}</label><input id="p-decision" className="input" value={draft.decisionNo} onChange={(e) => setDraft({ ...draft, decisionNo: e.target.value })} placeholder={t("precedents.phDecision")} /></div>
          <div className="field"><label htmlFor="p-date">{t("precedents.fieldDate")}</label><input id="p-date" className="input" type="date" value={draft.decisionDate} onChange={(e) => setDraft({ ...draft, decisionDate: e.target.value })} /></div>
        </div>
        <div className="row">
          <div className="field" style={{ flex: "2 1 300px" }}><label htmlFor="p-title">{t("precedents.fieldTitle")}</label><input id="p-title" className="input" value={draft.title} onChange={(e) => setDraft({ ...draft, title: e.target.value })} /></div>
          <div className="field" style={{ flex: "2 1 300px" }}><label htmlFor="p-url">{t("precedents.fieldUrl")}</label><input id="p-url" className="input" value={draft.sourceUrl} onChange={(e) => setDraft({ ...draft, sourceUrl: e.target.value })} placeholder={t("precedents.phUrl")} /></div>
          <div className="field"><label htmlFor="p-tags">{t("precedents.fieldTags")}</label><input id="p-tags" className="input" value={draft.tags} onChange={(e) => setDraft({ ...draft, tags: e.target.value })} placeholder={t("precedents.phTags")} /></div>
          <button className="btn primary" disabled={busy} onClick={() => void add()}>{t("precedents.add")}</button>
        </div>

        {rows.length === 0 ? (
          <div className="empty"><p style={{ margin: 0 }}>{t("precedents.emptyLibrary")}</p></div>
        ) : (
          <div style={{ display: "flex", flexDirection: "column", gap: 6 }}>
            {rows.map((row) => (
              <button
                key={row.id}
                onClick={() => setSelected(row)}
                style={{
                  textAlign: "left",
                  padding: "9px 12px",
                  border: "1px solid var(--line)",
                  borderRadius: "var(--radius)",
                  background: selected?.id === row.id ? "var(--surface)" : "var(--bg)",
                  cursor: "pointer",
                }}
              >
                <span style={{ display: "flex", justifyContent: "space-between", gap: 8 }}>
                  <strong style={{ fontWeight: 500 }}>
                    {row.court} {row.chamber ?? ""} {row.docketNo ?? ""}{" "}
                    {row.decisionNo
                      ? t("precedents.decisionShort", { no: row.decisionNo })
                      : ""}
                  </strong>
                  <span style={{ display: "flex", gap: 4 }}>
                    <span className={`badge ${termsBadge(row).tone}`}>{termsBadge(row).text}</span>
                    <span className={`badge ${row.completeness === "complete" ? "ok" : "warn"}`}>{row.completeness}</span>
                  </span>
                </span>
                <span className="muted small">
                  {row.title ?? t("precedents.untitled")} ·{" "}
                  {row.decisionDate ?? t("precedents.noDate")}
                </span>
              </button>
            ))}
          </div>
        )}
      </div>

      <div className="card">
        <div className="card-head">
          <div>
            <h2>{t("precedentLib.libraryTitle")}</h2>
            <p className="card-sub">{t("precedentLib.librarySub")}</p>
          </div>
        </div>
        <div className="field">
          <label htmlFor="p-library-text">{t("precedentLib.libraryLabel")}</label>
          <textarea
            id="p-library-text"
            className="input"
            rows={4}
            style={{ height: "auto", minHeight: 88, padding: "8px 10px", resize: "vertical" }}
            value={libraryText}
            onChange={(e) => {
              // Metin değişti: önceki sonuç artık bu metne ait değil.
              libraryEdit.current += 1;
              setLibraryText(e.target.value);
              setLibraryCheck(null);
            }}
            placeholder={t("precedentLib.libraryPlaceholder")}
          />
        </div>
        <div className="row">
          <button
            className="btn"
            disabled={libraryBusy || libraryText.trim().length === 0}
            onClick={() => void runLibraryCheck()}
          >
            {libraryBusy ? t("precedentLib.libraryBusy") : t("precedentLib.libraryRun")}
          </button>
          <span className="hint" style={{ flex: "1 1 260px", margin: 0 }}>
            {t("precedentLib.libraryHint")}
          </span>
        </div>
        {libraryCheck ? (
          <div className="notice" role="status">
            <div>
              {libraryCheck.spansFound === 0
                ? t("precedentLib.libraryEmpty")
                : libraryCheck.libraryTotal === 0
                  ? t("precedentLib.libraryNoText")
                  : libraryCheckSummary(libraryCheck)}
            </div>
            {libraryCheckSkipped(libraryCheck) ? (
              <div className="hint" style={{ marginTop: 6 }}>
                {libraryCheckSkipped(libraryCheck)}
              </div>
            ) : null}
            {libraryCheck.truncated ? (
              <div className="hint" style={{ marginTop: 6 }}>
                {t("precedentLib.libraryTruncated", { scanned: libraryCheck.scanned })}
              </div>
            ) : null}
            {libraryCheck.historyTruncated ? (
              <div className="hint" style={{ marginTop: 6 }}>
                {t("precedentLib.intextTruncated")}
              </div>
            ) : null}
            {libraryCheck.quotes.length > 0 ? (
              <ul style={{ margin: "8px 0 0", paddingLeft: 18 }}>
                {libraryCheck.quotes.map((finding) => {
                  const tone = libraryQuoteFindingTone(finding);
                  return (
                    <li key={finding.index} style={{ marginTop: 6 }}>
                      <span
                        className={
                          tone === "ok" ? "badge ok" : tone === "warn" ? "badge warn" : "badge"
                        }
                      >
                        {libraryQuoteFindingText(finding)}
                      </span>{" "}
                      <span>“{finding.quote}”</span>
                      {finding.hiddenMatches > 0 ? (
                        <div className="hint" style={{ marginTop: 2 }}>
                          {t("precedentLib.libraryHidden", { count: finding.hiddenMatches })}
                        </div>
                      ) : null}
                      {finding.matches.map((match) => (
                        <div key={match.precedentId} className="hint" style={{ marginTop: 2 }}>
                          {libraryMatchCitation(match)} ·{" "}
                          {t("precedentLib.librarySource")}: “{match.sourceText}”
                          {libraryMatchVersionNote(match) ? (
                            <> · {libraryMatchVersionNote(match)}</>
                          ) : null}
                          {match.occurrences > 1 ? (
                            <> · {t("precedentLib.libraryOccurrences", { count: match.occurrences })}</>
                          ) : null}
                        </div>
                      ))}
                    </li>
                  );
                })}
              </ul>
            ) : null}
            {libraryCheck.notes.map((note) => (
              <p key={note} className="hint" style={{ margin: "6px 0 0" }}>
                {note}
              </p>
            ))}
          </div>
        ) : null}
      </div>

      <div className="card">
        <div className="card-head">
          <div>
            <h2>{t("precedents.bulkTitle")}</h2>
            <p className="card-sub">{t("precedents.bulkSub")}</p>
          </div>
        </div>
        <div className="row">
          <button className="btn" disabled={pickBusy || bulkBusy} onClick={() => void pickBulkFiles()}>
            {bulkFiles.length === 0
              ? t("precedents.bulkPick")
              : t("precedents.bulkPicked", { count: bulkFiles.length })}
          </button>
          <button className="btn ghost" disabled={pickBusy || bulkBusy} onClick={() => void pickManifest()}>
            {manifestPath
              ? t("precedents.bulkManifestChosen", {
                  name: manifestPath.split("/").pop() ?? "",
                })
              : t("precedents.bulkPickManifest")}
          </button>
          {bulkFiles.length > 0 ? (
            <button
              className="btn ghost"
              disabled={bulkBusy}
              onClick={() => {
                setBulkFiles([]);
                setBulkReport(null);
              }}
            >
              {t("precedents.bulkClear")}
            </button>
          ) : null}
        </div>
        <div className="row">
          <div className="field"><label htmlFor="b-court">{t("precedents.bulkDefaultCourt")}</label><input id="b-court" className="input" value={bulkCourt} onChange={(e) => setBulkCourt(e.target.value)} /></div>
          <div className="field"><label htmlFor="b-chamber">{t("precedents.bulkDefaultChamber")}</label><input id="b-chamber" className="input" value={bulkChamber} onChange={(e) => setBulkChamber(e.target.value)} /></div>
          <div className="field"><label htmlFor="b-url">{t("precedents.fieldUrl")}</label><input id="b-url" className="input" value={bulkSourceUrl} onChange={(e) => setBulkSourceUrl(e.target.value)} placeholder={t("precedents.phUrl")} /></div>
          <div className="field"><label htmlFor="b-tags">{t("precedents.fieldTags")}</label><input id="b-tags" className="input" value={bulkTags} onChange={(e) => setBulkTags(e.target.value)} placeholder={t("precedents.phTags")} /></div>
        </div>
        <div className="row">
          <button
            className="btn primary"
            disabled={bulkBusy || bulkFiles.length === 0}
            onClick={() => void runBulkImport()}
          >
            {bulkBusy ? t("precedents.bulkBusy") : t("precedents.bulkRun")}
          </button>
          <span className="hint" style={{ flex: "1 1 280px", margin: 0 }}>
            {t("precedents.bulkColumns")}
          </span>
        </div>
        {bulkReport ? (
          <div role="status">
            <p className="small" style={{ margin: "4px 0" }}>
              {bulkReportSummary(bulkReport)}
              {bulkReport.manifestHash
                ? ` · ${t("precedents.bulkManifestHash", {
                    hash: bulkReport.manifestHash.slice(0, 12),
                  })}`
                : ""}
            </p>
            {bulkReport.manifestWarnings.map((warning) => (
              <p key={warning} className="hint" style={{ margin: 0 }}>{warning}</p>
            ))}
            {bulkReport.manifestUnmatched > 0 ? (
              <p className="hint" style={{ margin: 0 }}>
                {t("precedents.bulkManifestUnmatched", { count: bulkReport.manifestUnmatched })}
              </p>
            ) : null}
            {bulkReport.manifestUnusedRows.length > 0 ? (
              <p className="hint" style={{ margin: 0 }}>
                {t("precedents.bulkManifestUnused", {
                  files: bulkReport.manifestUnusedRows.join(", "),
                })}
              </p>
            ) : null}
            {bulkReport.manifestAmbiguousRows.length > 0 ? (
              <p className="hint" style={{ margin: 0 }}>
                {t("precedents.bulkManifestAmbiguous", {
                  files: bulkReport.manifestAmbiguousRows.join(", "),
                })}
              </p>
            ) : null}
            <div style={{ display: "flex", flexDirection: "column", gap: 4 }}>
              {bulkReport.items.map((item) => (
                <div
                  key={`${item.fileName}-${item.outcome}-${item.code ?? ""}`}
                  className="row"
                  style={{ justifyContent: "space-between", padding: "6px 8px", border: "1px solid var(--line)", borderRadius: "var(--radius)" }}
                >
                  <span className="small">{item.fileName}</span>
                  {item.manifestAmbiguous ? (
                    <span className="hint">{t("precedents.bulkManifestSameName")}</span>
                  ) : item.manifestMatched === false ? (
                    <span className="hint">{t("precedents.bulkManifestDefault")}</span>
                  ) : null}
                  <span className={`badge ${bulkOutcomeTone(item)}`}>{bulkOutcomeLabel(item)}</span>
                </div>
              ))}
            </div>
            {bulkReport.conflicts > 0 ? (
              <p className="hint" style={{ margin: 0 }}>
                {t("precedents.bulkConflictNote")}
              </p>
            ) : null}
          </div>
        ) : null}
      </div>

      <div className="card">
        <div className="card-head">
          <div>
            <h2>{t("precedents.corpusTitle")}</h2>
            <p className="card-sub">{t("precedents.corpusSub")}</p>
          </div>
          {coverage ? (
            <span className={`badge ${corpusGateOpen(coverage) ? "ok" : "warn"}`}>
              {corpusGateOpen(coverage)
                ? t("precedents.corpusGateOpen")
                : t("precedents.corpusGateClosed")}
            </span>
          ) : null}
        </div>
        {coverage ? (
          <>
            <p className="small" style={{ margin: "0 0 4px" }}>{coverageText(coverage)}</p>
            <p className="hint" style={{ margin: "0 0 8px" }}>{corpusGateText(coverage)}</p>
            {coverage.blocked.length > 0 ? (
              <div style={{ display: "flex", flexDirection: "column", gap: 4, marginBottom: 8 }}>
                {coverage.blocked.map((blocked) => (
                  <div
                    key={blocked.precedentId}
                    className="row"
                    style={{ justifyContent: "space-between", padding: "6px 8px", border: "1px solid var(--line)", borderRadius: "var(--radius)" }}
                  >
                    <span className="small">{blocked.court} {blocked.docketNo ?? ""}</span>
                    <span className="badge warn">{exclusionReasonLabel(blocked.reason)}</span>
                  </div>
                ))}
                {coverage.blockedTotal > coverage.blocked.length ? (
                  <p className="hint" style={{ margin: 0 }}>
                    {t("precedents.corpusMoreBlocked", {
                      count: coverage.blockedTotal - coverage.blocked.length,
                    })}
                  </p>
                ) : null}
              </div>
            ) : null}
            <div className="row">
              <div className="field">
                <label htmlFor="corpus-mode">{t("precedents.modeLabel")}</label>
                <select
                  id="corpus-mode"
                  className="input"
                  value={corpusMode}
                  disabled={corpusBusy}
                  onChange={(e) => {
                    setCorpusMode(e.target.value as "permitted_only" | "all");
                    // Sonuç hangi kiple yazıldığını taşımıyor: kip değişince
                    // önceki aktarımın yeşil satırı ekranda kalmaz.
                    setCorpusResult(null);
                  }}
                >
                  <option value="permitted_only">{t("precedents.modePermitted")}</option>
                  <option value="all">{t("precedents.modeAll")}</option>
                </select>
              </div>
              <button
                className="btn primary"
                disabled={corpusBusy || coverage.allowed === 0}
                onClick={() => void exportCorpus()}
              >
                {corpusBusy ? t("precedents.corpusBusy") : t("precedents.corpusExport")}
              </button>
            </div>
            {corpusMode === "all" && !corpusGateOpen(coverage) ? (
              <p className="hint" style={{ margin: 0 }}>
                {t("precedents.corpusClosedNote", { blocked: coverage.blockedTotal })}
              </p>
            ) : null}
            {corpusResult ? (
              <div className="notice ok" role="status">
                {corpusResultText(corpusResult)}
                <div className="hint" style={{ marginTop: 4 }}>
                  {corpusResult.path} · {formatSize(corpusResult.bytes)}
                </div>
              </div>
            ) : null}
          </>
        ) : (
          <p className="hint" style={{ margin: 0 }}>{t("precedents.coverageLoading")}</p>
        )}
      </div>

      {selected ? (
        <>
        <div className="card">
          <div className="card-head">
            <div>
              <h2>{t("precedents.termsTitle")}</h2>
              <p className="card-sub">{t("precedents.termsSub")}</p>
            </div>
            <span className={`badge ${terms ? termsBadge(terms).tone : "warn"}`}>
              {terms ? termsBadge(terms).text : t("precedents.termsNoRecord")}
            </span>
          </div>
          <div className="row">
            <div className="field">
              <label htmlFor="t-basis">{t("precedents.termsBasis")}</label>
              <select
                id="t-basis"
                className="input"
                value={termsBasis}
                onChange={(e) => setTermsBasis(e.target.value as UsageBasis)}
              >
                <option value="unknown">{t("precedents.basisUnknown")}</option>
                <option value="official_public">{t("precedents.basisOfficial")}</option>
                <option value="licence">{t("precedents.basisLicence")}</option>
                <option value="permission">{t("precedents.basisPermission")}</option>
                <option value="internal_only">{t("precedents.basisInternal")}</option>
              </select>
            </div>
            <div className="field">
              <label htmlFor="t-redistribution">{t("precedents.termsRedistribution")}</label>
              <select
                id="t-redistribution"
                className="input"
                value={termsRedistribution}
                onChange={(e) => setTermsRedistribution(e.target.value as Redistribution)}
              >
                <option value="unknown">{t("precedents.redistributionUnknown")}</option>
                <option value="allowed">{t("precedents.redistributionAllowed")}</option>
                <option value="not_allowed">{t("precedents.redistributionNotAllowed")}</option>
              </select>
            </div>
            <div className="field" style={{ flex: "2 1 300px" }}>
              <label htmlFor="t-url">{t("precedents.termsUrl")}</label>
              <input
                id="t-url"
                className="input"
                value={termsUrl}
                onChange={(e) => setTermsUrl(e.target.value)}
                placeholder={t("precedents.phUrl")}
              />
            </div>
          </div>
          <div className="field">
            <label htmlFor="t-note">{t("precedents.termsNote")}</label>
            <textarea
              id="t-note"
              className="input"
              rows={3}
              style={{ height: "auto", minHeight: 70, padding: "8px 10px", resize: "vertical" }}
              value={termsNote}
              onChange={(e) => setTermsNote(e.target.value)}
              placeholder={t("precedents.phTermsNote")}
            />
          </div>
          <div className="row">
            <button className="btn primary" disabled={busy} onClick={() => void saveTerms()}>
              {t("precedents.termsSave")}
            </button>
            <span className="hint" style={{ flex: "1 1 280px", margin: 0 }}>
              {terms ? termsRecordedText(terms) : t("terms.recordedNone")}
              {terms ? ` · ${usageBasisLabel(terms.usageBasis)} · ${redistributionLabel(terms.redistribution)}` : ""}
            </span>
          </div>
          {needsWrittenBasis(termsRedistribution) && !termsUrl.trim() && !termsNote.trim() ? (
            <p className="hint" style={{ margin: 0 }}>
              {t("precedents.termsBasisNeeded")} <code>E_TERMS</code>{" "}
              {t("precedents.termsBasisNeededTail")}
            </p>
          ) : null}
          <p className="hint" style={{ margin: 0 }}>
            {t("precedents.termsDisclaimer")}
          </p>
        </div>

        <div className="card">
          <div className="card-head">
            <div>
              <h2>{t("precedents.bibTitle")}</h2>
              <p className="card-sub">{t("precedents.bibSub")}</p>
            </div>
            {bibliography ? (
              <button className="btn ghost" onClick={() => void copyBibliography()}>
                {copied ? t("precedents.bibCopied") : t("precedents.bibCopy")}
              </button>
            ) : null}
          </div>
          {bibliography ? (
            <>
              <p
                className="small"
                style={{
                  margin: "0 0 6px",
                  padding: "8px 10px",
                  border: "1px solid var(--line)",
                  borderRadius: "var(--radius)",
                  background: "var(--surface)",
                  userSelect: "text",
                }}
              >
                {bibliography.text}
              </p>
              <div className="row" style={{ gap: 6 }}>
                <span className={`badge ${bibliography.missing.length === 0 ? "ok" : "warn"}`}>
                  {bibliographyMissingText(bibliography.missing)}
                </span>
                <span className="badge plain">
                  {t("precedents.bibAccessed", { at: bibliography.accessedAt })}
                </span>
                <span className={`badge ${bibliography.hasFullText ? "ok" : "warn"}`}>
                  {bibliography.hasFullText
                    ? t("precedents.bibHasText")
                    : t("precedents.bibNoText")}
                </span>
              </div>
              <p className="hint" style={{ margin: "6px 0 0" }}>
                {accessBasisLabel(bibliography.accessBasis)}
              </p>
              {bibliography.warnings.map((warning) => (
                <p key={warning} className="hint" style={{ margin: 0 }}>{warning}</p>
              ))}
              {bibliography.sourceUrl ? (
                <p className="hint" style={{ margin: 0 }}>
                  <a href={bibliography.sourceUrl} target="_blank" rel="noreferrer">
                    {t("precedents.bibOpenSource")}
                  </a>
                </p>
              ) : null}
            </>
          ) : (
            <p className="hint" style={{ margin: 0 }}>{t("precedents.bibLoading")}</p>
          )}
        </div>

        <div className="card">
          <div className="card-head">
            <div>
              <h2>{t("precedents.notesTitle")}</h2>
              <p className="card-sub">{t("precedents.notesSub", { count: notes.length })}</p>
            </div>
            <button className="btn ghost" onClick={() => setSelected(null)}>
              {t("precedents.close")}
            </button>
          </div>
          {notes.map((note) => (
            <div key={note.id} className="card tight" style={{ background: "var(--surface)" }}>
              <div className="muted small">
                {note.caseIdOptional
                  ? t("precedents.noteCaseScoped")
                  : t("precedents.noteLibrary")}{" "}
                · {formatTimestamp(note.createdAt)}
              </div>
              {note.similarityNote ? <p style={{ margin: "4px 0" }}><strong>{t("precedents.noteSimilarity")}</strong> {note.similarityNote}</p> : null}
              {note.distinguishingNote ? <p style={{ margin: "4px 0" }}><strong>{t("precedents.noteDistinguishing")}</strong> {note.distinguishingNote}</p> : null}
              {note.userConclusion ? <p style={{ margin: "4px 0" }}><strong>{t("precedents.noteConclusion")}</strong> {note.userConclusion}</p> : null}
            </div>
          ))}
          <div className="row">
            <div className="field"><label htmlFor="n-sim">{t("precedents.fieldSimilarity")}</label><input id="n-sim" className="input" value={similarity} onChange={(e) => setSimilarity(e.target.value)} /></div>
            <div className="field"><label htmlFor="n-dist">{t("precedents.fieldDistinguishing")}</label><input id="n-dist" className="input" value={distinguishing} onChange={(e) => setDistinguishing(e.target.value)} /></div>
            <div className="field"><label htmlFor="n-conc">{t("precedents.fieldConclusion")}</label><input id="n-conc" className="input" value={conclusion} onChange={(e) => setConclusion(e.target.value)} /></div>
            <button className="btn" disabled={busy} onClick={() => void addNote()}>{t("precedents.noteAdd")}</button>
          </div>
          <p className="hint" style={{ margin: 0 }}>{t("precedents.noteDisclaimer")}</p>
        </div>

        <div className="card">
          <div className="card-head">
            <div>
              <h2>{t("precedents.textTitle")}</h2>
              <p className="card-sub">
                {t("precedents.textSub", {
                  versions: versions.length,
                  withText: versionSummary.withText,
                })}
                {versions.length > 0 && !versionSummary.latestHasText
                  ? ` · ${t("precedents.textSubNoLatest")}`
                  : ""}
              </p>
            </div>
          </div>

          {versions.length === 0 ? (
            <div className="empty"><p style={{ margin: 0 }}>{t("precedents.textEmpty")}</p></div>
          ) : (
            <div style={{ display: "flex", flexDirection: "column", gap: 4 }}>
              {versions.map((version) => (
                <div
                  key={version.id}
                  className="row"
                  style={{ justifyContent: "space-between", padding: "6px 8px", border: "1px solid var(--line)", borderRadius: "var(--radius)" }}
                >
                  <span className="small">
                    {versionSourceLabel(version)} · {formatTimestamp(version.acquiredAt)}
                    <span className="muted">
                      {" "}
                      · {t("precedents.textHash", { hash: version.bodyHash.slice(0, 12) })}
                    </span>
                  </span>
                  <span style={{ display: "flex", gap: 6 }}>
                    {versionConflictText(version) ? (
                      <span className="badge warn">{versionConflictText(version)}</span>
                    ) : null}
                    <span className={`badge ${version.hasText ? "ok" : "warn"}`}>{versionStateText(version)}</span>
                  </span>
                </div>
              ))}
            </div>
          )}

          <div
            style={{
              borderTop: "1px solid var(--line)",
              paddingTop: 10,
              display: "flex",
              flexDirection: "column",
              gap: 8,
            }}
          >
            <div>
              <strong style={{ fontSize: 13 }}>{t("precedents.transferTitle")}</strong>
              <p className="hint" style={{ margin: "2px 0 0" }}>
                {t("precedents.transferLead1")} <b>{t("precedents.transferLeadStrong")}</b>{" "}
                {t("precedents.transferLead2")}
              </p>
            </div>
            <div className="row">
              <div className="field" style={{ flex: "1 1 180px" }}>
                <label htmlFor="src-case">{t("precedents.fieldCase")}</label>
                <select
                  id="src-case"
                  className="input"
                  value={srcCaseId}
                  onChange={(e) => {
                    setSrcCaseId(e.target.value);
                    setSrcResult(null);
                  }}
                  disabled={cases.length === 0}
                >
                  {cases.length === 0 ? (
                    <option value="">{t("precedents.noCaseOption")}</option>
                  ) : null}
                  {cases.map((row) => (
                    <option key={row.id} value={row.id}>
                      {row.title}
                    </option>
                  ))}
                </select>
              </div>
              <div className="field" style={{ flex: "1 1 200px" }}>
                <label htmlFor="src-doc">{t("precedents.fieldDocument")}</label>
                <select
                  id="src-doc"
                  className="input"
                  value={srcDocId}
                  onChange={(e) => {
                    setSrcDocId(e.target.value);
                    setSrcResult(null);
                  }}
                  disabled={srcDocs.length === 0}
                >
                  {srcDocs.length === 0 ? (
                    <option value="">{t("precedents.noDocumentOption")}</option>
                  ) : null}
                  {srcDocs.map((row) => (
                    <option key={row.id} value={row.id}>
                      {row.displayName}
                    </option>
                  ))}
                </select>
              </div>
              <div className="field" style={{ flex: "1 1 170px" }}>
                <label htmlFor="src-version">{t("precedents.fieldVersion")}</label>
                <select
                  id="src-version"
                  className="input"
                  value={srcVersionId}
                  onChange={(e) => {
                    setSrcVersionId(e.target.value);
                    setSrcResult(null);
                  }}
                  disabled={srcVersions.length === 0}
                >
                  {srcVersions.length === 0 ? (
                    <option value="">{t("precedents.noVersionOption")}</option>
                  ) : null}
                  {srcVersions.map((row) => (
                    <option key={row.id} value={row.id}>
                      {versionOptionLabel(row)}
                    </option>
                  ))}
                </select>
              </div>
              <button
                className="btn"
                disabled={
                  srcBusy ||
                  transferBlockedReason({
                    hasPrecedent: Boolean(selected),
                    documentCount: srcDocs.length,
                    versionCount: srcVersions.length,
                    selectedVersionId: srcVersionId,
                  }) !== null
                }
                onClick={() => void transferFromDocument()}
              >
                {srcBusy ? t("precedents.transferBusy") : t("precedents.transferRun")}
              </button>
            </div>
            {srcResult ? (
              <div
                style={{
                  border: "1px solid var(--line)",
                  borderRadius: "var(--radius)",
                  padding: "8px 10px",
                  display: "flex",
                  flexDirection: "column",
                  gap: 4,
                }}
              >
                <span className="small">{documentTextSummary(srcResult)}</span>
                <span className="small muted">
                  {srcResult.engine} · {srcResult.parseStatus} ·{" "}
                  {t("precedents.transferRunLabel", {
                    id: srcResult.parseRunId.slice(0, 8),
                  })}
                </span>
                <span className="small">
                  {srcResult.written
                    ? t("precedents.transferWritten")
                    : t("precedents.transferUnchanged")}
                </span>
                {documentTextWarnings(srcResult).map((warning) => (
                  <span key={warning} className="small" style={{ color: "var(--warn)" }}>
                    {warning}
                  </span>
                ))}
                {srcResult.notes.map((note) => (
                  <span key={note} className="small muted">
                    {note}
                  </span>
                ))}
              </div>
            ) : (
              <span className="hint" style={{ margin: 0 }}>
                {transferBlockedReason({
                  hasPrecedent: Boolean(selected),
                  documentCount: srcDocs.length,
                  versionCount: srcVersions.length,
                  selectedVersionId: srcVersionId,
                }) ?? t("precedents.transferHint")}
              </span>
            )}
          </div>

          <div className="field">
            <label htmlFor="p-fulltext">{t("precedents.fullTextLabel")}</label>
            <textarea
              id="p-fulltext"
              className="input"
              rows={5}
              style={{ height: "auto", minHeight: 110, padding: "8px 10px", resize: "vertical" }}
              value={fullText}
              onChange={(e) => setFullText(e.target.value)}
              placeholder={t("precedents.phFullText")}
            />
          </div>
          <div className="row">
            <button className="btn" disabled={busy || fullText.trim().length === 0} onClick={() => void addFullText()}>
              {t("precedents.fullTextSave")}
            </button>
            <span className="hint" style={{ flex: "1 1 260px", margin: 0 }}>
              {t("precedents.fullTextHint")}
            </span>
          </div>

          <div className="row">
            <div className="field" style={{ flex: "2 1 320px" }}>
              <label htmlFor="p-quote">{t("precedents.quoteLabel")}</label>
              <input
                id="p-quote"
                className="input"
                value={quoteInput}
                onChange={(e) => {
                  // Metin değişti: önceki hüküm artık bu alıntıya ait değil.
                  quoteEdit.current += 1;
                  setQuoteInput(e.target.value);
                  setVerification(null);
                }}
                placeholder={t("precedents.phQuote")}
              />
            </div>
            <button
              className="btn primary"
              disabled={busy || versionSummary.withText === 0 || quoteInput.trim().length === 0}
              onClick={() => void verifyQuote()}
            >
              {t("precedents.quoteVerify")}
            </button>
          </div>

          {verification ? (
            <div className={`notice${quoteStateTone(verification) === "ok" ? " ok" : quoteStateTone(verification) === "warn" ? " danger" : ""}`} role="status">
              {quoteStateText(verification)}
              {quoteScanNote(verification) ? (
                <div className="hint" style={{ marginTop: 6 }}>{quoteScanNote(verification)}</div>
              ) : null}
            </div>
          ) : null}
          <p className="hint" style={{ margin: 0 }}>
            {t("precedents.quoteHint")}
          </p>

          <hr style={{ border: 0, borderTop: "1px solid var(--line)", margin: "4px 0" }} />
          <h3 style={{ margin: 0, fontSize: 14 }}>{t("precedentLib.intextTitle")}</h3>
          <div className="field">
            <label htmlFor="p-intext">{t("precedentLib.intextLabel")}</label>
            <textarea
              id="p-intext"
              className="input"
              rows={4}
              style={{ height: "auto", minHeight: 88, padding: "8px 10px", resize: "vertical" }}
              value={inTextText}
              onChange={(e) => {
                // Metin değişti: önceki rapor artık bu metne ait değil.
                inTextEdit.current += 1;
                setInTextText(e.target.value);
                setInTextCheck(null);
              }}
              placeholder={t("precedentLib.intextPlaceholder")}
            />
          </div>
          <div className="row">
            <button
              className="btn"
              disabled={
                inTextBusy || versionSummary.withText === 0 || inTextText.trim().length === 0
              }
              onClick={() => void runInTextCheck()}
            >
              {inTextBusy ? t("precedentLib.intextBusy") : t("precedentLib.intextRun")}
            </button>
            <span className="hint" style={{ flex: "1 1 260px", margin: 0 }}>
              {versionSummary.withText === 0
                ? t("precedentLib.intextNoText")
                : t("precedentLib.intextVersions", {
                    total: versionSummary.withText,
                    scanned: inTextCheck?.versionsScanned ?? versionSummary.withText,
                  })}
            </span>
          </div>
          <p className="hint" style={{ margin: 0 }}>
            {t("precedentLib.intextHint")}
          </p>
          {inTextCheck ? (
            <div className="notice" role="status">
              <div>
                {inTextCheck.spansFound === 0
                  ? t("precedentLib.intextEmpty")
                  : precedentInTextSummary(inTextCheck)}
              </div>
              {precedentInTextSkipped(inTextCheck) ? (
                <div className="hint" style={{ marginTop: 6 }}>
                  {precedentInTextSkipped(inTextCheck)}
                </div>
              ) : null}
              {inTextCheck.historicalTruncated ? (
                <div className="hint" style={{ marginTop: 6 }}>
                  {t("precedentLib.intextTruncated")}
                </div>
              ) : null}
              {inTextCheck.quotes.length > 0 ? (
                <ul style={{ margin: "8px 0 0", paddingLeft: 18 }}>
                  {inTextCheck.quotes.map((finding) => {
                    const tone = precedentQuoteFindingTone(finding);
                    return (
                      <li key={finding.index} style={{ marginTop: 6 }}>
                        <span
                          className={
                            tone === "ok" ? "badge ok" : tone === "warn" ? "badge warn" : "badge"
                          }
                        >
                          {precedentQuoteFindingText(finding)}
                        </span>{" "}
                        <span>“{finding.quote}”</span>
                        {finding.position ? (
                          <div className="hint" style={{ marginTop: 2 }}>
                            {precedentPositionText(finding.position)} ·{" "}
                            {t("precedentLib.intextSource")}: “{finding.position.sourceText}”
                          </div>
                        ) : null}
                        {finding.candidates.length > 0 ? (
                          <div className="hint" style={{ marginTop: 2 }}>
                            {finding.candidates.map((candidate, index) => (
                              <div key={index}>{precedentPositionText(candidate)}</div>
                            ))}
                          </div>
                        ) : null}
                      </li>
                    );
                  })}
                </ul>
              ) : null}
            </div>
          ) : null}
        </div>
        </>
      ) : null}

      <div className="card">
        <div className="card-head">
          <div>
            <h2>{t("precedents.checkTitle")}</h2>
            <p className="card-sub">
              {checksStatus === "ready"
                ? t("precedents.checkSub", { count: checks.length })
                : checksStatus === "idle"
                  ? t("precedents.checkSubIdle")
                  : checksStatus === "loading"
                    ? t("precedents.checkSubLoading")
                    : t("precedents.checkSubUnreadable")}
            </p>
          </div>
        </div>
        <div className="row">
          <div className="field">
            <label htmlFor="c-case">{t("precedents.fieldCase")}</label>
            <select id="c-case" className="input" value={caseId} onChange={(e) => setCaseId(e.target.value)}>
              {cases.map((c) => <option key={c.id} value={c.id}>{c.title}</option>)}
            </select>
          </div>
          <div className="field">
            <label htmlFor="c-doc">{t("precedents.fieldDocVersion")}</label>
            <select id="c-doc" className="input" value={versionId} onChange={(e) => setVersionId(e.target.value)}>
              <option value="">{t("common.select")}</option>
              {docs.filter((d) => d.currentVersionId).map((d) => (
                <option key={d.id} value={d.currentVersionId!}>{d.displayName}</option>
              ))}
            </select>
          </div>
          <div className="field" style={{ flex: "2 1 260px" }}>
            <label htmlFor="c-text">{t("precedents.fieldCitation")}</label>
            <input id="c-text" className="input" value={citation} onChange={(e) => { citationRef.current = e.target.value; setCitation(e.target.value); }} placeholder={t("precedents.phCitation")} />
          </div>
        </div>
        <div className="row">
          <div className="field">
            <label htmlFor="c-cand">{t("precedents.fieldCandidate")}</label>
            <select id="c-cand" className="input" value={candidate} onChange={(e) => setCandidate(e.target.value)}>
              <option value="">{t("precedents.noCandidate")}</option>
              {rows.map((r) => <option key={r.id} value={r.id}>{r.court} {r.docketNo ?? ""}</option>)}
            </select>
          </div>
          <div className="field">
            <label htmlFor="c-id">{t("precedents.fieldIdentity")}</label>
            <select id="c-id" className="input" value={identity} onChange={(e) => setIdentity(e.target.value as typeof identity)}>
              <option value="unknown">{t("precedents.identityUnknown")}</option>
              <option value="match">{t("precedents.identityMatch")}</option>
              <option value="mismatch">{t("precedents.identityMismatch")}</option>
            </select>
          </div>
          <div className="field" style={{ flex: "2 1 240px" }}>
            <label htmlFor="c-quote-text">{t("precedents.fieldQuote")}</label>
            <input
              id="c-quote-text"
              className="input"
              value={quoteText}
              onChange={(e) => setQuoteText(e.target.value)}
              placeholder={t("precedents.phQuote")}
            />
          </div>
          <button className="btn" disabled={busy} onClick={() => void addCheck()}>{t("precedents.checkSave")}</button>
        </div>
        {checksStatus === "loading" ? (
          <p className="hint" role="status" style={{ margin: 0 }}>
            {t("precedents.checksLoading")}
          </p>
        ) : null}
        {checksStatus === "error" && checksError ? (
          <div className="notice danger" role="alert">
            {t("precedents.checksUnreadable")} <strong>{checksError.code}</strong> — {checksError.message}
            <button
              className="btn ghost"
              style={{ marginLeft: 8 }}
              onClick={() => {
                if (caseId && versionId) void fetchChecks(caseId, versionId);
              }}
            >
              {t("precedents.checksRetry")}
            </button>
          </div>
        ) : null}
        {checksStatus === "ready" && checks.length === 0 ? (
          <p className="hint" style={{ margin: 0 }}>{t("precedents.checksNone")}</p>
        ) : null}
        {checks.length > 0 ? (
          <div style={{ display: "flex", flexDirection: "column", gap: 4 }}>
            {checks.map((check) => (
              <div key={check.id} style={{ padding: "6px 8px", border: "1px solid var(--line)", borderRadius: "var(--radius)" }}>
                <div className="row" style={{ justifyContent: "space-between" }}>
                  <span className="small">{check.extractedCitation}</span>
                  <span style={{ display: "flex", gap: 6, alignItems: "center" }}>
                    <span className="badge plain">
                      {t("precedents.badgeIdentity", { value: check.identityMatch })}
                    </span>
                    <span className="badge plain">
                      {t("precedents.badgeQuote", { value: check.quoteMatch })}
                    </span>
                    <span className={`badge ${check.meaningReview === "accurate" ? "ok" : check.meaningReview === "not_reviewed" ? "plain" : "warn"}`}>
                      {t("precedents.badgeMeaning", {
                        value: meaningLabel(check.meaningReview),
                      })}
                    </span>
                    <button className="btn ghost" onClick={() => void openMeaning(check.id)}>
                      {meaningFor === check.id
                        ? t("precedents.close")
                        : t("precedents.meaning")}
                    </button>
                  </span>
                </div>
                {meaningFor === check.id ? (
                  <div style={{ marginTop: 8, borderTop: "1px solid var(--line)", paddingTop: 8 }}>
                    {meaningError ? (
                      <div className="notice danger" role="alert" style={{ marginBottom: 6 }}>
                        <strong>{meaningError.code}</strong> — {meaningError.message}
                        <button
                          className="btn ghost"
                          style={{ marginLeft: 8 }}
                          onClick={() => void loadMeaning(check.id)}
                        >
                          {t("precedents.contextRetry")}
                        </button>
                      </div>
                    ) : meaningContext ? (
                      meaningContext.found ? (
                        <p className="small" style={{ margin: "0 0 6px" }}>
                          …{meaningContext.before}
                          <mark>{meaningContext.quote}</mark>
                          {meaningContext.after}…
                        </p>
                      ) : (
                        <p className="hint" style={{ margin: "0 0 6px" }}>
                          {t("precedents.contextMissing", {
                            reason: meaningContext.reason ?? meaningContext.state,
                          })}
                        </p>
                      )
                    ) : (
                      <p className="hint" style={{ margin: "0 0 6px" }}>
                        {t("precedents.contextLoading")}
                      </p>
                    )}
                    <div className="field">
                      <label htmlFor={`mn-${check.id}`}>
                        {t("precedents.meaningNoteLabel")}
                      </label>
                      <input
                        id={`mn-${check.id}`}
                        className="input"
                        value={meaningNote}
                        onChange={(e) => setMeaningNote(e.target.value)}
                        placeholder={t("precedents.phMeaningNote")}
                      />
                    </div>
                    <div className="row" style={{ gap: 6 }}>
                      <button className="btn" disabled={reviewBusy} onClick={() => void reviewMeaning(check.id, "accurate")}>
                        {t("precedents.meaningAccurate")}
                      </button>
                      <button className="btn ghost" disabled={reviewBusy} onClick={() => void reviewMeaning(check.id, "misleading")}>
                        {t("precedents.meaningMisleading")}
                      </button>
                      <button className="btn ghost" disabled={reviewBusy} onClick={() => void reviewMeaning(check.id, "off_context")}>
                        {t("precedents.meaningOffContext")}
                      </button>
                    </div>
                  </div>
                ) : null}
              </div>
            ))}
          </div>
        ) : null}
        <p className="hint" style={{ margin: 0 }}>
          {t("precedents.checkHint")}
        </p>
      </div>

      <div className="card">
        <div className="card-head">
          <div>
            <h2>{t("precedents.connectorsTitle")}</h2>
            <p className="card-sub">
              {connectors
                ? t("precedents.connectorsCount", {
                    count: connectors.connectors.length,
                  })
                : t("precedents.connectorsLoading")}
            </p>
          </div>
        </div>
        {connectors ? (
          <>
            {connectors.connectors.map((connector) => (
              <div key={connector.id} className="card tight" style={{ background: "var(--surface)" }}>
                <div className="row" style={{ justifyContent: "space-between" }}>
                  <strong style={{ fontWeight: 500 }}>{connector.name}</strong>
                  <span className="badge warn">{t("precedents.connectorInactive")}</span>
                </div>
                <p className="muted small" style={{ margin: "2px 0" }}>{connector.operator}</p>
                <p className="small" style={{ margin: "4px 0" }}>{connector.scope}</p>
                <p className="small" style={{ margin: "4px 0" }}>{connector.reuseNote}</p>
                <p className="hint" style={{ margin: 0 }}>
                  {connector.accessMethod}{" "}
                  <a href={connector.termsUrl} target="_blank" rel="noreferrer">
                    {t("precedents.connectorTerms")}
                  </a>
                </p>
              </div>
            ))}
            <p className="hint" style={{ margin: 0 }}>
              {connectors.note}{" "}
              <span className="muted">
                {t("precedents.connectorHash", {
                  hash: connectors.catalogHash.slice(0, 12),
                })}
              </span>
            </p>
          </>
        ) : null}
      </div>
    </div>
  );
}

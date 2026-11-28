// F04-T08 kapısı: yerelleştirme **tek yerde** yaşar.
//
// 1) Tarih/sayı biçimlendirmesi `lib/format.ts` dışında yapılmaz — bileşenler
//    `toLocaleString`/`new Intl` çağırırsa aynı değer iki ayrı biçimde görünür
//    (ölçüldü: "1.5 KB" / "1,5 KiB" / "1.5 MB").
// 2) Sözlük anahtarı kullanılmadan bırakılmaz (çürüyen sözlük sessizce büyür).
// 3) Sözlüğe taşınmış ekranlara gömülü metin geri sızmaz.

import { readdirSync, readFileSync, statSync } from "node:fs";
import { join, relative } from "node:path";
import { fileURLToPath } from "node:url";
import * as ts from "typescript";
import { describe, expect, it } from "vitest";
import { messageKeys } from "./i18n";

const SRC = fileURLToPath(new URL("..", import.meta.url));

function walk(dir: string): string[] {
  const out: string[] = [];
  for (const name of readdirSync(dir)) {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) {
      out.push(...walk(path));
      continue;
    }
    if (name.endsWith(".ts") || name.endsWith(".tsx")) out.push(path);
  }
  return out;
}

const files = walk(SRC)
  .filter((path) => !path.includes(".test."))
  .map((path) => ({ path, rel: relative(SRC, path).replaceAll("\\", "/"), source: readFileSync(path, "utf8") }));

/** Biçimlendirme yalnız burada yapılır. */
const FORMAT_MODULE = "lib/format.ts";

/**
 * Yorumları ayıklar; **satır sayısı korunur** (rapor edilen satır numarası koda
 * işaret etsin). Blok yorumlar boşlukla, satır başı `//` yorumları boş satırla
 * değiştirilir.
 *
 * Neden: kapı metni ham kaynakta arıyordu ve `/// Kasa kilitliyken …` gibi bir
 * **yorum** "gömülü metin sızdı" diye kırmızı verdi (2026-10-28'de iki CI koşusu
 * bu yüzden düştü — kusur #62). Yorum kullanıcıya görünmez; kapı yalnız gerçekten
 * render edilen metni aramalıdır.
 *
 * Sınır: satır **sonundaki** `// …` yorumu ayıklanmaz (dize içindeki `://` ile
 * karışmaması için bilinçli); böyle bir yorumda gömülü metin geçerse kapı yine
 * yanlış pozitif verir.
 */
export function stripComments(source: string): string {
  const withoutBlocks = source.replace(/\/\*[\s\S]*?\*\//g, (block) =>
    block.replace(/[^\n]/g, " "),
  );
  return withoutBlocks
    .split("\n")
    .map((line) => (line.trimStart().startsWith("//") ? "" : line))
    .join("\n");
}

const FORBIDDEN: Array<{ name: string; pattern: RegExp }> = [
  { name: "toLocaleString", pattern: /toLocaleString\s*\(/ },
  { name: "toLocaleDateString", pattern: /toLocaleDateString\s*\(/ },
  { name: "toLocaleTimeString", pattern: /toLocaleTimeString\s*\(/ },
  { name: "new Intl.", pattern: /new Intl\./ },
  { name: "tr-TR sabiti", pattern: /["']tr-TR["']/ },
];

/** Sözlüğe taşınmış dosyalar: gömülü Türkçe metin taşımaz. */
const MIGRATED = [
  "App.tsx",
  "components/JobQueueCard.tsx",
  "components/Notes.tsx",
  "components/WorkerBudgetCard.tsx",
  "screens/Unlock.tsx",
  "screens/Cases.tsx",
  "screens/Workspace.tsx",
  "screens/Tasks.tsx",
  "screens/Exports.tsx",
  "screens/Redaction.tsx",
  "screens/Timeline.tsx",
  "screens/Checklists.tsx",
  "screens/Ai.tsx",
  "screens/Search.tsx",
  "screens/Settings.tsx",
  "screens/Precedents.tsx",
  "lib/precedents.ts",
  "lib/precedent-terms.ts",
  "lib/precedent-document.ts",
  "lib/checklist.ts",
  "lib/candidate.ts",
  "lib/ai-quality.ts",
  "lib/transferScope.ts",
  "lib/jobs.ts",
  "lib/parseProgress.ts",
  "lib/budget.ts",
  "lib/export-coverage.ts",
  "lib/reminders.ts",
  "lib/search.ts",
  "lib/search-scope.ts",
  "lib/rollback.ts",
  "lib/notes.ts",
  "lib/ocr.ts",
  "lib/vault-input.ts",
  "screens/Providers.tsx",
  "lib/providers.ts",
  "lib/arch.ts",
  "lib/package.ts",
  "lib/attack.ts",
  "screens/Review.tsx",
  "lib/intext.ts",
  "lib/reviewTarget.ts",
  "components/DualReader.tsx",
  "components/Parties.tsx",
  "components/PageMap.tsx",
  "components/DiagnosticsCard.tsx",
  "lib/reader.ts",
  "lib/inventory.ts",
  "lib/diagnostics.ts",
  "lib/api.ts",
];

const TURKISH_LETTER = /[ığüşöçİĞÜŞÖÇ]/;

/**
 * Harf kapısının kör noktası: Türkçeye özgü harf taşımayan (tamamen ASCII)
 * arayüz kelimeleri gömülü metin olarak kalabiliyordu. Ölçülen vaka: okuyucuda
 * not başlığı `` `${… ?? "Sayfa"} notu` `` idi — iki kelime de ASCII olduğu
 * için kapı görmedi; ürün başka dile açıldığında başlık Türkçe kalırdı.
 * Kural **dize/template literal** içeriği için geçerlidir (yorumlar ayıklanır,
 * `t("…")` anahtarları kelime listesine girmez).
 */
const ASCII_TURKISH_WORDS = /\b(Sayfa|notu|Belge|Dosya|Kaydet|Tümü|Kapat|Liste)\b/;
const STRING_LITERAL = /"(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*'|`(?:[^`\\]|\\.)*`/g;

/** Satır başına, dize literalinde ASCII Türkçe kelime taşıyanları döndürür. */
export function literalLeaks(source: string): string[] {
  const out: string[] = [];
  stripComments(source)
    .split("\n")
    .forEach((line, index) => {
      for (const literal of line.match(STRING_LITERAL) ?? []) {
        if (ASCII_TURKISH_WORDS.test(literal)) out.push(`${index + 1}: ${literal.slice(0, 100)}`);
      }
    });
  return out;
}

/**
 * JSX kapısı: **görünen metin** yalnız `t()` üzerinden gelir.
 *
 * Nişan aldığı kör nokta: harf kapısı Türkçeye özgü harf arar, ASCII kelime
 * listesi de sınırlıdır; JSX **metin düğümü** ise dize literali olmadığı için
 * `literalLeaks` hiç görmez. Ölçülen vaka: `Cases.tsx` alıntı künyesinde
 * `· karakter 120–139` gömülüydü — kullanıcıya görünen Türkçe sözcük sözlük
 * dışında yaşıyordu ve iki kapı da görmüyordu.
 *
 * Kural: JSX metni ve metin taşıyan öznitelikler (`aria-label`, `title`,
 * `placeholder`, `alt` …) **ya `t()` ifadesidir ya da aşağıdaki teknik belirteç
 * listesindedir**. Teknik belirteç = klavye tuşu, ortam değişkeni, kod/hata adı,
 * biçim kalıbı — çevrilmez. Liste bilinçli ve kapalıdır: yeni bir teknik belirteç
 * eklemek burada görünür bir diff üretir; yeni bir **cümle** eklemek sözlük ister.
 */
const TECHNICAL_JSX = new Set([
  "Alt",
  "PageUp",
  "PageDown",
  "Home",
  "End",
  "/PageLabels",
  "E_WORKER_BUDGET",
  "E_AI_OFF",
  "E_TERMS",
  "ulimit",
  "off",
  "sha256",
  "--help",
  "HOME",
  "YYYY",
  "XXXX-XXXX-XXXX-...",
]);

const JSX_TEXT_ATTRS = new Set(["aria-label", "aria-description", "placeholder", "title", "alt"]);
const LETTER = /[A-Za-zÇĞİÖŞÜçğıöşü]/;

/** Baştaki ayırıcıyı (`· `, `• `, boşluk) atar: `· sha256` → `sha256`. Tireye dokunmaz (`--help` teknik belirteçtir). */
function bareToken(text: string): string {
  return text.replace(/^[·•\s]+/, "").trim();
}

/** Gövdedeki gömülü JSX metnini/öznitelik metnini satır numarasıyla döndürür. */
export function jsxTextLeaks(source: string, fileName = "Kaynak.tsx"): string[] {
  const sf = ts.createSourceFile(fileName, source, ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
  const out: string[] = [];
  const lineOf = (node: ts.Node) => sf.getLineAndCharacterOfPosition(node.getStart(sf)).line + 1;
  const visit = (node: ts.Node): void => {
    if (ts.isJsxText(node)) {
      const text = node.text.trim();
      if (LETTER.test(text) && !TECHNICAL_JSX.has(bareToken(text))) out.push(`${lineOf(node)}: ${text.slice(0, 80)}`);
    } else if (ts.isJsxAttribute(node)) {
      const name = node.name.getText(sf);
      const init = node.initializer;
      if (JSX_TEXT_ATTRS.has(name) && init && ts.isStringLiteral(init)) {
        const text = init.text;
        if (LETTER.test(text) && !TECHNICAL_JSX.has(text)) out.push(`${lineOf(node)}: ${name}="${text.slice(0, 80)}"`);
      }
    }
    ts.forEachChild(node, visit);
  };
  visit(sf);
  return out;
}

/** Yorumlar ayıklandıktan sonra Türkçe harf taşıyan satır numaraları. */
export function turkishLines(source: string): number[] {
  const out: number[] = [];
  stripComments(source)
    .split("\n")
    .forEach((line, index) => {
      if (TURKISH_LETTER.test(line)) out.push(index + 1);
    });
  return out;
}

describe("yerelleştirme kapısı", () => {
  it("tarih/sayı biçimlendirmesi yalnız lib/format.ts içinde", () => {
    const offences: string[] = [];
    for (const { rel, source } of files) {
      if (rel === FORMAT_MODULE) continue;
      const lines = stripComments(source).split("\n");
      for (const { name, pattern } of FORBIDDEN) {
        lines.forEach((line, index) => {
          if (pattern.test(line)) offences.push(`${rel}:${index + 1} ${name}`);
        });
      }
    }
    expect(offences).toEqual([]);
  });

  it("sözlükte kullanılmayan anahtar kalmaz", () => {
    const haystack = files
      .filter(({ rel }) => rel !== "lib/i18n.ts")
      .map(({ source }) => source)
      .join("\n");
    // `labels.*` anahtarları `format.ts`te harita olarak dışa açılır; metin
    // anahtarı olarak geçmezler.
    const unused = messageKeys().filter(
      (key) => !key.startsWith("labels.") && !haystack.includes(`"${key}"`),
    );
    expect(unused).toEqual([]);
  });

  it("sözlüğe taşınmış ekranlarda gömülü Türkçe metin kalmaz", () => {
    const leaks: string[] = [];
    for (const { rel, source } of files) {
      if (!MIGRATED.includes(rel)) continue;
      for (const line of turkishLines(source)) leaks.push(`${rel}:${line}`);
    }
    expect(leaks).toEqual([]);
  });

  it("gömülü metin dedektörü gerçekten yakalar (canary)", () => {
    // Geçmişte tek tek metin listesiyle aranıyordu ve yeni bir metin sızınca
    // kapı sessiz kalıyordu. Bu ölçüm dedektörün kör olmadığını gösterir.
    expect(turkishLines('const label = "Görev listesi";')).toEqual([1]);
    expect(turkishLines('const label = {t("tasks.listTitle")};')).toEqual([]);
    expect(turkishLines('// yorumda Türkçe serbest\nconst x = 1;')).toEqual([]);
  });

  it("ASCII Türkçe arayüz kelimeleri de sızmaz (harf kapısının kör noktası)", () => {
    // Ölçülen vaka: `const title = `${… ?? "Sayfa"} notu`` — iki kelime de
    // Türkçeye özgü harf taşımadığı için harf kapısı görmedi.
    expect(literalLeaks('const title = `${page ?? "Sayfa"} notu`;')).toEqual([
      '1: `${page ?? "Sayfa"} notu`',
    ]);
    expect(literalLeaks('const label = t("readerUi.noteTitle", { page });')).toEqual([]);
    expect(literalLeaks('// "Sayfa" yorumda serbest\nconst a = 1;')).toEqual([]);

    const leaks: string[] = [];
    for (const { rel, source } of files) {
      if (!MIGRATED.includes(rel)) continue;
      for (const leak of literalLeaks(source)) leaks.push(`${rel}:${leak}`);
    }
    expect(leaks).toEqual([]);
  });

  it("JSX metni ve metin öznitelikleri sözlük dışına sızmaz", () => {
    // Ölçülen kör nokta: `literalLeaks` yalnız dize literaline bakar; JSX
    // **metin düğümü** (`<span>· karakter …</span>`) ne dizedir ne Türkçe
    // harf taşır → iki kapı da görmez. Kural: JSX metni ya `t()` ya teknik
    // belirteçtir (bkz. TECHNICAL_JSX).
    expect(jsxTextLeaks("const a = <span>Kaydet</span>;")).toEqual(["1: Kaydet"]);
    expect(jsxTextLeaks("const a = <span>{t(\"common.save\")}</span>;")).toEqual([]);
    expect(jsxTextLeaks('const a = <span title="Kaydet" />;')).toEqual(['1: title="Kaydet"']);
    expect(jsxTextLeaks('const a = <span title={t("common.save")} />;')).toEqual([]);
    expect(jsxTextLeaks("const a = <span>Alt</span>;")).toEqual([]);
    // Ayırıcılı teknik belirteç serbest, ayırıcılı **sözcük** değil:
    expect(jsxTextLeaks("const a = <span>· Alt</span>;")).toEqual([]);
    expect(jsxTextLeaks("const a = <span>· Kaydet</span>;")).toEqual(["1: · Kaydet"]);

    const leaks: string[] = [];
    for (const { path, rel, source } of files) {
      if (!MIGRATED.includes(rel) || !rel.endsWith(".tsx")) continue;
      for (const leak of jsxTextLeaks(source, path)) leaks.push(`${rel}:${leak}`);
    }
    expect(leaks).toEqual([]);
  });

  it("kabuk sürümü paketten okunur, gömülü sürüm etiketi yok", () => {
    const app = files.find(({ rel }) => rel === "App.tsx");
    expect(app).toBeDefined();
    expect(app!.source).toContain('from "../package.json"');
    expect(stripComments(app!.source)).not.toContain("v0.1.0 · F02");
  });

  it("Ayarlar ekranı sürüm etiketini paketten okur, gömülü sürüm yazmaz", () => {
    // Ölçülen kusur: ekranda `0.2.0 (pre-alpha)` gömülüydü; kök package.json
    // 0.2.0, uygulama 0.1.0 olduğu için kabuk "v0.1.0", Ayarlar "0.2.0"
    // yazıyordu — aynı ürün iki sürüm gösteriyordu.
    const settings = files.find(({ rel }) => rel === "screens/Settings.tsx");
    expect(settings).toBeDefined();
    expect(settings!.source).toContain('from "../../package.json"');
    expect(stripComments(settings!.source)).not.toContain("0.2.0");
  });
});

describe("yorum ayıklama (kapı yanlış pozitif üretmesin)", () => {
  it("satır başı ve blok yorumdaki metin sızıntı sayılmaz", () => {
    const source = [
      "/// Kasa kilitliyken ekran ağacı sökülür.",
      "const a = 1;",
      "/* Kasa kilitli */",
      "const b = 2;",
    ].join("\n");
    const code = stripComments(source);
    expect(code).not.toContain("Kasa kilitli");
    expect(code).toContain("const a = 1;");
    expect(code).toContain("const b = 2;");
  });

  it("kod içindeki gerçek metin korunur (kapı hâlâ yakalar)", () => {
    expect(stripComments('const label = "Kasa kilitli";')).toContain("Kasa kilitli");
    expect(stripComments('throw new Error("toLocaleString(");')).toContain("toLocaleString(");
  });

  it("blok yorum satır numaralarını kaydırmaz", () => {
    const source = ["/*", " * toLocaleString(", " */", "const x = 1;"].join("\n");
    const lines = stripComments(source).split("\n");
    expect(lines).toHaveLength(4);
    expect(lines[3]).toBe("const x = 1;");
  });
});

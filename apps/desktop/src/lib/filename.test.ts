import { describe, expect, it } from "vitest";
import { fileStem } from "./filename";

describe("dosya adı gövdesi", () => {
  it("Türkçe harfleri korur, yasak karakterleri alt çizgiye çevirir", () => {
    expect(fileStem("Açık: Dava/2")).toBe("Açık_ Dava_2");
    expect(fileStem("Şüpheli ığüşöçİĞÜŞÖÇ")).toBe("Şüpheli ığüşöçİĞÜŞÖÇ");
  });

  it("izin verilen küme dışında karakter bırakmaz", () => {
    const stem = fileStem('Rapor "2026" *?<>|\\/:');
    expect(stem).toMatch(/^[\w\- ığüşöçİĞÜŞÖÇ]*$/);
    expect(stem).not.toMatch(/["*?<>|\\/:]/);
  });

  it("tire, alt çizgi ve boşluğu olduğu gibi bırakır", () => {
    expect(fileStem("2026-10-30_duruşma notu")).toBe("2026-10-30_duruşma notu");
  });

  it("boş başlıkta boş gövde verir (ad uydurmaz)", () => {
    expect(fileStem("")).toBe("");
  });

  it("Türkçe şapkalı harfleri korur (kâr, resmî, hâkim, îcap, meskûn)", () => {
    // Ölçülen kusur: `â Â î Î û Û` izinli kümede değildi → "Kâr Payı" adı
    // "K_r Payı" oluyordu. Şapka Türkçe yazımın parçasıdır (kâr/kar ayrımı).
    expect(fileStem("Kâr Payı Alacağı")).toBe("Kâr Payı Alacağı");
    expect(fileStem("Resmî Gazete İlanı")).toBe("Resmî Gazete İlanı");
    expect(fileStem("Hâkim raporu · îcap · meskûn")).toBe("Hâkim raporu _ îcap _ meskûn");
  });

  it("baştaki/sondaki boşluğu kırpar (Windows adı sessizce kırpar)", () => {
    expect(fileStem("  Duruşma notu  ")).toBe("Duruşma notu");
    expect(fileStem("   ")).toBe("");
  });

  it("Windows aygıt adlarına çakışmaz (CON.pdf açılamaz)", () => {
    for (const name of ["CON", "con", "Prn", "AUX", "nul", "COM1", "com9", "LPT1", "lpt9"]) {
      expect(fileStem(name)).toBe(`${name}_`);
    }
    // Aygıt adı olmayanlar dokunulmaz (gereksiz sonek yok).
    for (const name of ["CONS", "CON 2", "COM10", "LPT0", "CONSOLE", "con-2"]) {
      expect(fileStem(name)).toBe(name);
    }
    // Nokta zaten alt çizgiye çevrilir → aygıt adı kalmaz.
    expect(fileStem("CON.pdf")).toBe("CON_pdf");
  });
});

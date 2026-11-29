/**
 * Dışa aktarma dosya adı (F04-T08).
 *
 * Dosya adı kullanıcıya görünen dosya başlığından üretilir. Ad, işletim
 * sisteminde sorun çıkaran karakterlerden arındırılır; **Türkçe harfler
 * korunur** (dosya adı Türkçe kalır — ASCII'ye çevirmek kullanıcı için
 * tanınmaz ad üretirdi). Türkçe yazımın parçası olan **şapkalı harfler**
 * (`â Â î Î û Û`: kâr/kar, resmî, hâkim, îcap, meskûn) da korunur — ölçülen
 * kusur: bu harfler izinli kümede değildi, "Kâr Payı" adı "K_r Payı" oluyordu.
 *
 * Ad **öneridir** (kaydet diyaloğunun `defaultPath`i); kullanıcı değiştirebilir.
 * Bu yüzden burada gizli bir "ad uydurma" yok: boş başlık boş gövde verir.
 *
 * İki işletim sistemi tuzağı kapatılır:
 * - Windows adın **sonundaki boşluğu sessizce kırpar** → yazılan ad, önerilen
 *   addan farklı olurdu; baş/son boşluk burada kırpılır.
 * - Windows **aygıt adları** (`CON`, `PRN`, `AUX`, `NUL`, `COM1`–`COM9`,
 *   `LPT1`–`LPT9`) uzantıdan bağımsız olarak aygıt sayılır → `CON.pdf`
 *   oluşturulamaz. Böyle bir gövdeye `_` eklenir (`CON_.pdf`).
 *
 * Bu yardımcı ekrandan çıkarıldı çünkü Türkçe harf kümesi ekran dosyasında
 * gömülü metin sayılıyordu; yerelleştirme kapısı "taşınmış ekranda Türkçe harf
 * yok" kuralıyla çalışır ve bu kural gerçek bir metin sızıntısını yakalar.
 */

/** İzin verilen: kelime karakterleri, tire, boşluk, Türkçe harfler (şapkalılar dahil). */
const UNSAFE = /[^\w\- ığüşöçİĞÜŞÖÇâÂîÎûÛ]+/g;

/** Windows aygıt adları — uzantıdan bağımsız; büyük/küçük harf duyarsız. */
const WINDOWS_DEVICE = /^(con|prn|aux|nul|com[1-9]|lpt[1-9])$/i;

/** Başlıktan dosya adı gövdesi. Boş başlık boş gövde verir (çağıran karar verir). */
export function fileStem(title: string): string {
  const replaced = title.replace(UNSAFE, "_").trim();
  if (replaced === "") return "";
  return WINDOWS_DEVICE.test(replaced) ? `${replaced}_` : replaced;
}

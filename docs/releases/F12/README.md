# F12 — Emsal kütüphanesi ve atıf kontrolü

- **Sürüm etiketi:** `v0.11.0` (hedef)
- **Durum:** Devam ediyor
- **Tarih:** 2026-10-24

| İş | Durum | Kanıt |
|---|---|---|
| F12-T01 | ✅ | emsal künyesi, etiket, konu; eksik künye `incomplete` |
| F12-T02 | ✅ | kullanım notu: benzerlik / ayrışan nokta / kullanıcı sonucu |
| F12-T03 | ✅ | atıf kontrolü: künye ve alıntı boyutları ayrı |
| F12-T04 | ✅ | “bulunamadı” ile “uydurulmuş” ayrımı korunur; sahte hükmü yok |
| F12-T05 | ✅ | karar tam metni (şema v13) + metin içi alıntı doğrulama; **tire ile bölünmüş kelime** katmanı ve gerçek kaynak aralığı (2026-10-27). **Arayüz davranış testi eklendi** (`screens/Precedents.test.tsx`, **18 test**; 3 yeni mutasyonla kanıtlandı; alıntı metni değişince **bayat hüküm + “atıf alanına taşı” düğmesi** ekranda kalıyordu, uçuştaki doğrulama yanıtı **yeni metnin** hükmü gibi yazılıyordu ve emsal değişiminde eski emsalin hükmü yeni emsalin alanında görünüyordu) — 2026-11-03 |
| F12-T06 | ✅ | toplu içe alma (CSV künye listesi, çakışma işareti) + dış bağlayıcı sicili (etkin değil). **Excel TR listesi** (noktalı virgül + Windows-1254) kabul edilir, karışık ayırıcı tahmin edilmez; **dosya adı eşleşmesi Türkçe harf duyarsız** (İ↔i, I↔ı; NFD birleşir); **eşleşmeyen dosya ve kullanılmayan satır raporda görünür**; **satıra dosya yolu yazılabilir; yol kimliktir** (satır `C:\Davalar\2024\ihtar.pdf` yalnız yol soneki uyan dosyaya uyar; ad satırı aynı adlı birden çok dosyaya uyarsa hiçbirine uygulanmaz ve nedeniyle raporlanır; klasör yolu eşleşmez); **büyük harfli Türkçe başlık (`DAİRE`/`TARİH`) ve ayrışmış (NFD) başlık kabul edilir, İngilizce `ISSUE` korunur**; **yardımcı sütun (`SIRA`/`Sıra No`) yok sayılır ve görünür uyarı bırakır — çıplak `NO` belirsizdir, açık hatadır**; **başlıkta iç boşluk (Alt+Enter/NBSP) ve sondaki `.`/`:` yazım artefaktıdır: `ESAS NO.` tanınır, `OKUL.` hâlâ açık hata**; **klasik Mac CSV'nin yalnız `\r` (CR) satır sonu kabul edilir — liste tek kayda düşmez, tırnak içi CR alan içeriğidir** (2026-12-03); **Excel'in “Unicode Text” çıktısı (UTF-16LE/BE + BOM, sekmeli) kabul edilir; BOM'suz çift baytlı içerik tahmin edilmez** (2026-12-04); **Excel/LibreOffice'in `sep=;` sihirli satırı tanınır: yönerge ayırıcıyı belirler, satır veri sayılmaz ve görünür uyarı bırakır; desteklenmeyen ayırıcı açık hatadır** (2026-12-04); **UTF-32LE/BE BOM'u açıkça reddedilir** (UTF-32 desteklenmez; UTF-16LE BOM'uyla karıştırılmaz) (2026-12-05); **künye kimliği (mahkeme + daire + esas/karar numaraları) iki tarafta aynı normalizasyondan geçer: Türkçe büyük harf (`İstanbul` ↔ `İSTANBUL`) ve ayrışmış (NFD) yazım aynı emsaldir — aynı karar sessizce ikinci kez yazılmaz** (2026-12-06) |
| F12-T07 | ✅ | alıntı çevresi + anlam incelemesi (şema v15; gerekçesiz olumsuz hüküm yok) |
| F12-T10 | ✅ | kütüphane araması dosya aramasından ayrı (şema değişikliği yok; sızıntı testi). **Alıntı kopyalama** etiketi kendi sonucuna bağlandı, geç yanıtlar yeni sonuç kümesine yazılmaz (**10 test**, 2026-11-03) |
| F12-T11 | ✅ | kaynak kullanım koşulu (şema v16) + izinsiz toplu korpus dağıtım kapısı |
| F12-T12 | ✅ | bibliyografik künye: künye + kaynak bağlantısı + erişim tarihi (eksik alan tahmin edilmez) |
| F12-T13 | ✅ | kasadaki belge sürümünden tam metin aktarma (ayrıştırılmış sayfa metni; sürümü kullanıcı seçer) |
| F12-T14 | ✅ | metin içi alıntı denetimi: iddia/özet metnindeki tırnaklı pasajlar dosya belgelerinde aranır; birebir tek konum kaynağa bağlanır; sayfa sınırını aşan alıntı bulunur ama bağlanmaz; güncel sürümde bulunamayan alıntı belgenin **eski sürümlerinde** de aranır; **satır/sayfa sonunda tire ile bölünmüş kelime** birleştirilerek aranır (en zayıf katman, bağlanmaz); **font ligatürü** (`ﬂ`) açılarak aranır (kendi katmanı, bağlanmaz). Gerçek PDF + gerçek worker ile uçtan uca (2026-10-30) |
| F12-T14j | ✅ | metindeki tüm tırnaklı alıntılar **seçili kararın** tam metninde tek turda doğrulanır — tek alıntı doğrulamasıyla **aynı** katman sırası ve sürüm kuralı (tek yol); alıntı başına yöntem/konum/kaynak, belirsizde adaylar, eski sürümde bulunan işaretlenir; tam metin yoksa düğme kapalı ve nedeni yazılı (2026-11-20) |
| F12-T14k | ✅ | metindeki tırnaklı alıntılar **bütün kütüphanenin** güncel tam metinlerinde aranır — aynı çıkarım ve **aynı** katman sırası (tek yol); alıntı başına `found` / `not_found` / `partial_scan` / `no_library_text`, eşleşen emsalde künye + yöntem + konum + ham kaynak + kaç geçiş; 200 emsal sınırı → `truncated` («bulunamadı» kesin sayılmaz), 20 eşleşme sınırı → `hidden_matches`; kalıcı yazma yok (2026-11-22) |
| F12-T14l | ✅ | kütüphane araması güncel metinde bulunamayan alıntı için emsallerin **eski sürümlerini** de tarar — aynı çıkarım ve **aynı** katman sırası (tek yol); eşleşme `foundInOldVersion` taşır, emsal başına **tek satır** (en yeni eşleşen eski sürüm), emsal başına **5** sürüm + toplam **4.000.000** karakter bütçesi → `historyTruncated` + `partial_scan` (kesin «bulunamadı» yok); güncel metinde bulunan emsal için geçmiş hiç taranmaz; kalıcı yazma yok (2026-11-24) |
| F12-T14m | ✅ | metin içi alıntı çıkarımı **iç içe tırnakları** tanır: açılış **kendi ailesinin** kapanışıyla eşleşir (`“…”`, `„…“`, `«…»`, `"…"`), dış alıntı iç alıntıyla bölünmez ve tek satır kalır (`“A «B» C”` → `A «B» C`); kapanışı olmayan açılış **sonraki alıntıları gizlemez** (`unclosed` sayılır, tarama sürer); şema (v68) ve arayüz değişmedi, üç yol aynı çıkarımı kullanır (2026-11-24) |
| F12-T14n | ✅ | metin içi alıntı çıkarımı **tek tırnak ailesini** de tanır (`‘…’` · `'…'`); Türkçe kesme işareti alıntı **açmaz/kapatmaz** (`İstanbul'da`, `‘İstanbul’da yaşanan olay’`), düz tek tırnak yalnız kelime başında açılır, iç içe tek tırnak dış çift tırnak alıntısını bölmez; kapsam notu üç yolda **tek sabitten** (`QUOTE_EXTRACTION_NOTE`); şema (v68) değişmedi, arayüzde beş dize gerçeğe uyarlandı (2026-11-24) |
| F12-T14o | ✅ | metin içi alıntı **yalnız kelime/rakam sınırında** açılır: ölçü işareti (`15"`, `15“`) ve kelime ortası düz tırnak alıntı **başlatmaz** — `15" … 2"` arasındaki metin sahte alıntı olarak raporlanmaz (önceden `exact` bulunan bağlanabilir sahte aday üretiyordu); noktalama/boşluk sonrası gerçek açılışlar korunur; şema (v68) değişmedi (2026-11-24) |
| F12-T14p | ✅ | metin içi alıntı `…`/`...`/`[…]`/`[...]` ile **kısaltılmışsa** parçalara ayrılır: her parça ≥ 8 karakter, parçalar kaynakta **aynı sırayla** (örtüşmeden) aranır; beş taban normalizasyonun her biri ayrı katmandır (tek yöntem etiketi `elided`), eşleşme `normalized` sayılır ve **bağlanmaz**, kaynak metin **atlanan kısmıyla** gösterilir; üç yol aynı kuralı kullanır; şema (v68) değişmedi (2026-11-25) |
| F12-T14q | ✅ | metin içi alıntı **başı/sonu `…`/`...`/`[…]`/`[...]` ile kırpılmışsa** da doğrulanır: uçtaki boş parça atılır, kalan **tek parça** yeterlidir (yine ≥ 8 karakter); iç kısaltmanın iki parça + sıra kuralı (T14p) değişmedi; eşleşme `normalized`/`elided`, **bağlanmaz**, kaynak eşleşen aralık olarak gösterilir; üç yol aynı kuralı kullanır; şema (v68) değişmedi (2026-11-25) |
| F12-T14r | ✅ | metin içi alıntı **kesme işareti yazımı yüzünden düşmez**: yeni `apostrophe` katmanı harfleri koruyup `’` (U+2019) / `ʼ` (U+02BC) işaretlerini ASCII `'` sayar; kesme işareti **silinmez** (eksik/fazla eşleşmez); harf ve tire katmanları da kesme işaretini eşitler, böylece birleşik farklar eşleşir; eşleşme `normalized`, **bağlanmaz**; üç yol aynı kuralı kullanır; şema (v68) değişmedi (2026-11-25) |
| F12-T14s | ✅ | **arama** kesme işareti yazımını eşitler (T14r sınırı e kapandı): `Tam` kipinde `'` yazan sorgu `’` yazan metni ve tersi bulunur; kütüphane aramasında eşleşmenin **konumu** da bulunur (`match_start`/`match_length`); işaret **silinmez** (eksik/fazla eşleşmez), referans uygulama birebir aynı hükmü verir; `İfade`/`Esnek` belirteç kuralı ve şema (v68) değişmedi (2026-11-25) |
| F12-T14t | ✅ | **arama konumu noktalama köprüsünü kurar** (T14s sınırı d kapandı): `İfade`/`Esnek` kipinde `kredi kartı` sorgusu `kredi-kartı` metninde eşleşince `match_start`/`match_length` artık **kaynak aralığını** verir, snippet metnin başından değil eşleşmeden gösterilir; `İfade` son belirteçte tam, `Esnek` önek kabul eder (eşleştiriciyle aynı kural); `Tam` kipi **noktalamaya duyarlı kalır** (F15 #35/#36), künye kipi konum üretmez; eşleştirici doğrulaması ve şema (v68) değişmedi (2026-11-25) |
| F12-T14u | ✅ | **arama tek belirteçteki satır sonu tiresini birleştirir** (T14t sınırı a kapandı): iki yana yaslı PDF/OCR `bedel-\nlini` yazar, kullanıcı `bedellini` arar — `İfade`/`Esnek` kipinde eşleşme artık **bulunur** (`matched=0` yanlış negatifi kapandı) ve konum **kaynak aralığını** verir (tire + satır sonu dahil, 11 karakter), snippet kaynağı gösterir; birleştirme **tek çekirdekten** (`parsing::dehyphenated_chars`; alıntı doğrulamasının `dehyphenate_with_map`i de aynı çekirdeği kullanır), gerçek tire (`kredi-kartı`) ve paragraf ayrımı (iki satır sonu) birleştirilmez, yumuşak tire (`U+00AD`) atılır; `Tam` kipi **noktalamaya duyarlı kalır**, harf kuralı kipten gelir (`İfade` sadeleştirmez, `Esnek` sadeleştirir); şema (v68) ve arayüz kodu değişmedi (2026-11-25) |
| F12-T14v | ✅ | **kütüphane snippet vurgusu kaynak aralığından çizilir** (T14t/T14u ortak sınırı d kapandı, arayüz): ekran eşleşmeyi birebir `indexOf` ile arıyordu — noktalama köprüsü (`kredi kartı` ↔ `Kredi-kartı`) ve satır sonu tiresi (`bedellini` ↔ `bedel-\nlini`) eşleşmelerinde snippet vurgusuz kalıyordu. Vurgu artık çekirdeğin ölçtüğü `matchStart`/`matchLength`/`snippetStart` üçlüsünden **kod noktası** sayımıyla çizilir; `…` pencere öneki hesaba katılır, pencereyi taşan aralık görünen kısmıyla kırpılır, konum yoksa (künye eşleşmesi) vurgu **uydurulmaz**. Dosya sonuçları değişmedi (konum alanı taşımaz, birebir vurgu sürer). Şema (v68) ve çekirdek değişmedi (2026-11-25) |
| F12-T14w | ✅ | **dosya sonucu eşleşmenin konumunu ve penceresini taşır** (T14v sınırı c kapandı, arayüz + okuma yolu): `SearchHit` artık `matchStart`/`matchLength` + `snippet`/`snippetStart` taşır; konum kütüphanenin **aynı** `locate_in_text` konumlayıcısından, pencere **aynı** `snippet_window` kuralından (240/60) gelir — ikinci uygulama yok. Doğrulayıcının sözcük başı çapası `anchored_find`e ayrıldı; `İfade` **tam belirteç** ister (`kiraathane` içindeki `kira` işaretlenmez), `Esnek` son belirteç önekini kabul eder, `Tam` yalnız baş sınırına bakar, künyede konum **uydurulmaz**. Kart metni 600 karakterden kesmeyi bıraktı: eşleşme geç gelse bile pencereye gelir ve `snippetHighlightSpan` ile çizilir. Ayrıca dosya aramasında **ölçülen yeni kusur**: FTS aday üretimi satır sonu tiresiyle bölünmüş kelimeyi aday yapmıyor (`bedellini` → 0 sonuç; kütüphane bulur) — T14u eşleştirici katmanı bu yolda ulaşılamaz, ayrı dilim. Şema (v68) değişmedi (2026-11-26) |
| F12-T14x | ✅ | **dosya aramasının aday üretimi satır sonu tiresini bilir** (T14w'de ölçülen kusur kapandı, okuma yolu): FTS aday ifadesi `İfade`/`Esnek` kipinde her sorgu belirtecinin **her olası bölünmesini** `NEAR(ilk parça, son parça)` olarak da arar (`Esnek`te son parça önek; kararı yine doğrulayıcı verir) — `bedellini` sorgusu `bedel-\nlini` metninde artık **bulunur**, `matchStart`/`matchLength` kaynak aralığını (11) verir. Aynı dilimde ölçülen **ikinci kusur**: `Esnek` doğrulamasına yalnız `normalized_text` veriliyordu (satır sonu boşluğa dönüştüğü için dehyphenate katmanı dosya yolunda hiç çalışmıyordu) — sayfa taraması ve SQL sayımı artık `dim_search_verify(raw_text, normalized_text)` çağırır, "hangi sütun okunur" ayrımı kaldırıldı. Gerçek tire (`kredi-kartı`), paragraf ayrımı (iki satır sonu) ve boşluklu yazım **eşleşmez**; `Tam` dar kalır (F15 #35/#36); alternatif sınırı **64**, tek belirtecin iki kez bölünmesi aday ifadesinde yok (dürüst sınır). F15 (3.420 segment): ifade 47→749 B, FTS sayım p50 1,11→2,90 ms; sayfa p50 9,95 ms. Şema (v68) ve arayüz değişmedi (2026-11-26) |
| F12-T14y | ✅ | **çok bölünmüş belirteç aday ifadesinde** (T14x dürüst sınırı (a) kapandı): bir kelime satır sonunda **iki kez** bölünürse (`be-\ndel-\nlini` → FTS'te üç ham belirteç) aday ifadesi satırı hiç seçmiyordu → `İfade` kipinde 0 sonuç. Artık her belirtecin her olası **iki bölünmesi** `NEAR(ilk parça, orta parça, son parça)` olarak da aranır; tek ve çift bölünmenin **ayrı 64'lük bütçesi** var (200 karakterlik belirteçte tek bütçe dolsa bile 64 çift aday; ifade < 40.000 B). Parça üretimi tek yardımcıda (`token_parts`), ifade biçimi tek üreticide (`near_expression`); dört+ parça bilinçli olarak aday değil. Kararı yine `SearchMatcher` verir — gerçek tire, paragraf ve boşluklu yazım eşleşmez, `Tam` dar kalır. F15 (3.420 segment): ifade `bedellini` 398→1.770 B, `itirazın reddine` 749→2.801 B; FTS sayım p50 0,87→3,15 / 2,90→7,25 ms; sayfa p50 4,19→17,83 / 9,95→31,25 ms. Şema (v68) ve arayüz değişmedi (2026-11-26) |
| F12-T14z | ✅ | **satır sonundaki tipografik tire ailesi birleştirilir** (T14u dürüst sınırı (a) **kısmen** kapandı; en/em tire bilinçli dışarıda): çekirdek yalnız ASCII `-` biliyordu — `‐` (U+2010) ve `‑` (U+2011) ile bölünmüş kelime alıntıda `not_found`, dosya aramasında 0 sonuç veriyordu (sessiz yanlış negatif); satır sonundaki **yumuşak tire** (`U+00AD`) de birleştirilmiyordu (yalnız kendisi atılıyordu). Artık `is_line_hyphen` ailesi (ASCII + U+2010 + U+2011) ve yumuşak tire satır sonunda birleştirilir; **en/em tire (`–`,`—`) çizgi işaretidir, birleştirilmez** (negatif kontrol), gerçek tire ve paragraf ayrımı korunur, `Tam` dar kalır; üç yol (dosya araması, tek emsal, belge) aynı çekirdekten okur; aday ifadesi ve şema (v68) değişmedi (2026-11-26) |
| F12-T14aa | ✅ | **sorgu tarafı satır sonu tiresi** (T14z dürüst sınırı (f) kapandı): PDF'ten kopyalanan alıntı sorguya tire + satır sonu taşır (`bedel‐\nlini`, `bedel-\nlini`); belge tarafı birleştiriyordu ama sorgu iki belirtece ayrıldığı için **düz yazılmış** belge (`bedellini`) `İfade`/`Esnek` kiplerinde bulunamıyordu (sessiz 0 sonuç; eski davranış paragraf ayrımlı belgeyi yanlış eşliyordu). Artık `SearchQuery::resolve` sorguyu belgeyle **aynı** çekirdekten (`dehyphenated_chars`) geçirir — tire ailesi (ASCII, `U+2010`, `U+2011`) birleşir, yumuşak tire (`U+00AD`) atılır; `Tam` noktalamaya duyarlı kalır, gerçek tire / en tire / paragraf ayrımı birleştirilmez. Tek nokta: sayfa, sayım ve kütüphane araması aynı birleşik sorguyu görür (`resolvedQuery` dönüşümü görünür); konum kaynak aralığıdır (11). Şema (v68) ve arayüz değişmedi (2026-11-27) |
| F12-T14ab | ✅ | **aramada PDF ligatürü** (T14 dürüst sınırı kapandı): PDF fontu `fi`/`fl` çiftlerini tek glif yazar (`taraﬂar` `U+FB02`, `Tasﬁye` `U+FB01`); alıntı doğrulaması ligatürü açıyordu, **arama** açmıyordu — aday satır `normalized_text`ten (ligatür açık) seçiliyor, `Tam`/`İfade` doğrulayıcısı ham metni ligatür açmadan okuduğu için atıyordu: `taraflar` sorgusu ligatürlü sayfada **0 sonuç** (ters yön de aynı; kip ayrımı sessiz yanlış negatif). Artık üç kip de ligatürü açar (tek tablo `dim_evidence::ligature_expansion`); `Tam` noktalamaya duyarlı kalır, harfler korunur; `Tam` iğnesi ve samanlığı **tek üreticiden** geçer (`fold_ws`). Konum yeni `fold_ws_with_map` katmanından **kaynak aralığı** olarak gelir (`taraﬂar` = 7; `taraﬂar, arasında` = 17); tire + ligatür bileşimi (`tas-\nﬁye`) `İfade`te birleşir; `Esnek` değişmedi. Şema (v68) ve arayüz değişmedi (2026-11-27) |
| F12-T14ac | ✅ | **aramada görünmez biçim karakterleri** (T14z'in aramadaki karşılığı): PDF/DOCX metin katmanı ve pano kelimenin **içine** yumuşak tire (`U+00AD`), sıfır genişlikli boşluk (`U+200B`), `U+200C`/`U+200D`, kelime birleştirici (`U+2060`) ya da BOM (`U+FEFF`) sokabilir; FTS (`unicode61`) bunları ayırıcı saydığı için kelime indekste **iki belirtece** bölünüyordu — `bedellini` sorgusu görünmez karakterli sayfada **üç kipte 0 sonuç** (kütüphanede `Tam` 1/3). Artık üç kip yok sayar (`fold_ws`, `tokens_with`, `token_spans`/`token_equals`); `Tam` aday ifadesi bölünme alternatiflerini taşır (hükmü yine doğrulayıcı verir — tire birleştirme sızmaz); konum **kaynak aralığıdır** (görünmez karakter uzunluğa dahil); dilim öncesi satırlar yeniden ayrıştırma istemez. Alıntı doğrulaması değişmedi (ZWSP orada açık kayıt). Şema (v68) ve arayüz değişmedi (2026-11-27) |
| F12-T14ae | ✅ | **arama aday ifadesinde üç satır sonu bölünmesi** (T14y dürüst sınırı (a) kapandı): dar sütunlu tablo/dipnot metni bir kelimeyi **üç** satır sonuyla dörde bölebilir (`be-\ndel-\nli-\nni`); FTS dört ham belirteç indeksler, tek/çift bölünme alternatifleri satırı aday yapmadığı için `İfade`/`Esnek` kipinde sessiz **0 sonuç** vardı. Artık üç bölünme de adaydır (dört parça, `NEAR` payı 4): ayrı ve küçük bütçe (**8**), **dengeli** bölünmeler önce (sözlüksel sıra bütçeyi `b|e|d|ellini` gibi tek harfli parçalara harcıyordu — ölçüldü, gerçek bölünme hiç aday olmuyordu), yalnız **4–40** karakterlik belirteçlerde. Hükmü yine `SearchMatcher` verir: paragraf ayrımı, gerçek tire ve boşluk eşleşmez; `Tam` noktalamaya duyarlı kalır. Ölçülen maliyet (debug): aday ifadesi 2.851 → **3.761 B**, FTS sayım p50 7,33 → 9,16 ms, sayfa p50 +~%35. Şema (v68) ve arayüz değişmedi (2026-11-27) |
| F12-T14ad | ✅ | **alıntı doğrulamasında görünmez biçim karakteri katmanı** (T14ac'ın alıntıdaki karşılığı): PDF/DOCX metin katmanı ve panodan kopyalama kelimenin **içine** yumuşak tire (`U+00AD`), ZWSP (`U+200B`), ZWNJ/ZWJ (`U+200C`/`U+200D`), kelime birleştirici (`U+2060`) ya da BOM (`U+FEFF`) sokar; kullanıcı göremez, kaynak `kira bedel<ZWSP>ini` yazarken dilekçe `kira bedelini` yazar → metin içi alıntı, emsal ve kütüphane doğrulaması üç yolda `not_found` düşüyordu. Yeni `invisible` katmanı (`exact → whitespace → invisible → ligature → apostrophe → turkish_fold → dehyphenated`) yalnız bu aileyi yok sayar, harfleri korur; harf/ligatür/kesme/tire katmanları da ayıklar, alıntı iğnesi de; konum **kaynak aralığıdır** (görünmez uzunluğa dahil: 26/25), eşleşme `exact` sayılmaz ve anchor'a **bağlanmaz**. Gerçek boşluk ve aile dışı Cf (`U+061C`) yok sayılmaz (negatif kontrol); aynı görünmez karakteri taşıyan alıntı yine `exact`. Arayüzde "görünmez biçim karakteri" etiketi. Şema (v68) ve kalıcı yazma değişmedi (2026-11-28) |
| F12-T14af | ✅ | **ayrışmış (NFD) Türkçe harf hem aramada hem alıntı doğrulamasında** (T14ac/T14ad'ın Unicode yazım karşılığı): LaTeX/Word kaynaklı PDF'ler `ş`yi `s`+`U+0327` (sedil), `ğ`yi `g`+`U+0306` (breve), `ö`/`ü`yü taban+`U+0308`, `İ`yi `I`+`U+0307` olarak **iki kod noktasıyla** yazar; FTS aday üretiyordu ama doğrulayıcı harf harf karşılaştırdığı ve belirteç ayırıcısı birleşen işareti gördüğü için `Tam`/`İfade` kipinde sessiz **0 sonuç**, alıntı doğrulamasında üç yolda `not_found` vardı. Tek tablo `dim_evidence::compose_turkish` (kapalı: yalnız beş işaret + Türkçe tabanlar); yeni `decomposed` katmanı (`exact → whitespace → invisible → decomposed → ligature → apostrophe → turkish_fold → dehyphenated`) görünmezleri de yok sayar, harf kimliğini korur (`ü` ≠ `ö`), `turkish_fold`dan güçlüdür. Arama tarafında `fold_ws`, belirteç üretimi/sınırı ve `dim_evidence::normalize` aynı tabloyu okur — ikinci eşleme yok; konum **kaynak aralığıdır** (ş = 2 kod noktası: 8/10), iki yön simetrik; dilim öncesi satırlar yeniden ayrıştırma istemez. Eşleşme `exact` sayılmaz ve anchor'a **bağlanmaz**; arayüzde "ayrışmış harf (Unicode)" etiketi ve bağlanamama nedeni. Şema (v68) ve kalıcı yazma değişmedi (2026-11-28) |
| F12-T14ag | ✅ | **ayrışmış (NFD) Türkçe harfte konum kaynak aralığı birleşen işareti kapsar** (T14af dürüst sınırı (d) kapandı): `MappedText` yalnız taban indeksini (`map`) taşıyordu, eşleşme ayrışmış harfle **bittiğinde** bitiş `map[last] + 1` birleşen işareti kaçırıyordu — `“kira bedelş”` alıntısı 12 karakterlik kaynakta **11** gösteriliyordu; aynı sınıf belirteç köprüsünde ve `citation_context` diliminde de vardı. Her çıktı karakterinin **kaynak kümesi bitişi** tek vektörde (`ends`) ve tek yardımcıda (`mapped_text`) `compose_turkish` tablosundan üretilir — ikinci eşleme yok, kaynak bir kez toplanır (O(n²) yok: 4M karakterlik kütüphane bütçesi testi 3,40 s). Üç konum üreticisi (`source_span`, `locate_token_sequence`, `mapped_span`) bitişi `ends`den okur; NFC harfte fazladan uzunluk yok, sondaki satır sonu yutulmaz (negatif kontroller). Şema (v68) ve arayüz değişmedi (2026-11-28) |
| F12-T14ah | ✅ | **konum aralığı birleşen işaret ailesinin tamamını kapsar** (T14ag dürüst sınırları (b) ve (c) kapandı): küme kuralı yalnız `compose_turkish` tablosunun **beş** işaretini biliyordu — Türkçe olmayan aksanla (`s`+`U+0301`) ya da aynı harften sonra gelen ikinci işaretle biten eşleşmede kaynak aralığı **1 eksik** çıkıyordu (`bedels` 6 yerine 7 olmalıydı); ayrıca **alıntı** yolunun birebir katmanı uzunluğu `alıntı.chars().count()` diye hesaplıyordu (kuralın **dördüncü kopyası**: `scan_quote_tier` + `scan_page_break_tier`). Yeni `dim_evidence::is_combining_mark` **kapalı blok ailesi** (Latin/Grek/Kiril diyakritikleri, İbrani/Arap/Süryani/Thaana/NKo/Devanagari **Mn** + dört combining bloğu; **Mc** ve biçim karakterleri dışarıda); `MappedText.ends` her birleşen işarette ilerler, `mapped_span` eşleşme metnin ortasında bitse de `max(sonraki başlangıç, küme sonu)` okur ve yeni `extend_over_cluster` birebir katmanlarla (arama + alıntı, tek sayfa + sayfa sınırı) **tek** kuralı paylaşır. Hükümler değişmedi (yalnız uzunluk); NFC harfte fazladan uzunluk yok, virgül/ZWSP kümeye girmez (negatif kontroller). Şema (v68) ve arayüz değişmedi (2026-11-28) |
| F12-T14ai | ✅ | **kalan iki konum katmanı kaynak aralığından okur** (T14ah sonrası son kopyalar): `locate_in_text_plain`in **boşluk katlama** katmanı uzunluğu katlanmış metinden (`extend_over_cluster(&haystack.text, …)`), **harf katlama** katmanı iğnenin sadeleştirilmiş karakter sayısından alıyordu — kaynakta `\n`+boşluk iki karakter tek boşluğa katlanınca `kira bedelini` eşleşmesi 14 yerine **13** (son harf vurgudan düşüyordu), `I`→`i` katlaması katlanmış boşlukla birleşince 12 yerine **10**, NFD son harfte birleşen işaret aralık dışında kalıyordu. İki katman da artık `mapped_span` okur (`map` başlangıcı + `ends` küme bitişi); kullanılmayan `mapped_start` silindi — konumlayıcıda kaynak dışı uzunluk kopyası kalmadı. Kipler/hükümler değişmedi (yalnız `matchStart`/`matchLength`). Şema (v68) ve arayüz değişmedi (2026-11-28) |
| F12-T14ao | ✅ | **görünmez satır kırma işareti (ZWSP) kelimeyi birleştirir; konum kaynak aralığını korur**: `U+00AD` yumuşak tire satır sonunda birleşiyordu ama **sıfır genişlikli boşluk** (`U+200B`) kırılma işareti sayılmıyordu — `bedel<ZWSP>\nini` görsel olarak `bedelini` okunur; metin içi alıntı `not_found`, dosya araması (`İfade`/`Esnek`) **0 sonuç** veriyordu. Tire ile satır sonu **arasına**/satır **başına** giren görünmez de birleştirmeyi engelliyordu. Ayrıca `locate_in_text` görünmezleri ön temizlikte sildiği için **yumuşak tire + satır sonunda bile konum (vurgu) üretilmiyordu** (`match_length=None`, ölçüldü). Tek çekirdek: `is_invisible_break_marker` = `U+00AD`\|`U+200B` (ZWNJ/ZWJ/WJ/BOM **değil**), `continuation_after_line_hyphen` görünmezleri atlar, `may_dehyphenate` sınıfı bilir, `strip_invisible_for_location` kırılma işaretlerini korur. `Tam` noktalama/boşluk duyarlılığını korur (yalnız düz yazım); paragraf, ZWNJ ve gerçek tire birleşmez. Şema (v68) ve arayüz değişmedi (2026-12-01) |
| F12-T14ap | ✅ | **bidi yön işaretleri (LRM/RLM/ALM) görünmez sunum artefaktıdır** (T14ao'da «ayrı ürün kararı» bırakılan aile kapandı): Word/PDF karışık yönlü satırlarda `U+200E` (LRM), `U+200F` (RLM) ve `U+061C` (ALM) bırakır — üçü de harf taşımaz, kullanıcı göremez; alıntı `not_found` (beklenen 0), dosya araması `Tam` kipinde 2 sayfadan **1**'i (sessiz yanlış negatif) veriyordu. Tek yüklem `parsing::is_bidi_direction_mark`; `is_invisible_format` kapsar — arama belirteçleri, alıntı katmanları ve konum temizliği aynı yüklemi okur. Aile **kapalı**: bidi override/embedding (`U+202A–202E`, `U+2066–2069`) **yok sayılmaz** (görsel yeniden sıralama = gizleme aracı; negatif kontrol `U+202E`/`U+2067`). Yön işareti **kırılma noktası değildir** (`is_invisible_break_marker` yalnız `U+00AD`/`U+200B`); tire ile satır sonu arasındaysa birleştirmeyi engellemez. Eşleşme `exact` değil, anchor'a bağlanmaz; konum **kaynak aralığıdır** (alıntı 25 / kaynak 26). Şema (v68) ve arayüz değişmedi (2026-12-01) |
| F12-T14aq | ✅ | **ayrışmış (NFD) Türkçe olmayan Latin harfi arama ve alıntıda birleşir** (T14af/T14ap dürüst sınırı (e) kapandı): kaynak PDF/Word `é`yi `e` + `U+0301` yazar (LaTeX/InDesign çıktısı, macOS pano); alıntı `not_found` (kırmızı-önce: beklenen 0, alınan 1), dosya araması `Tam` kipinde 2 sayfadan **1**'i (sessiz yanlış negatif). Tek tablo `dim_evidence::compose_precomposed` (adı `compose_turkish`ten genişledi) — **Latin-1 Supplement + Latin Extended-A** kanonik çiftleri (Unicode verisinden **161 çift**, **13 işaret**); `is_composable_mark`, `ComposedChars`, `tokens_with`, `mapped_text` ve `normalize` aynı tabloyu okur; Türkçe kanonik + ek çiftler korunur. Aksan **harf kimliğidir**: `cafe` ↛ `café`, `é` ≠ `è` (negatif). Aile **kapalı**: Ext-B (`ș`/`ț`), dot below, hook above, Latin dışı dışarıda. Yan fayda: künye dosya adı eşleşmesi macOS/HFS ayrışmış adı (`cafe<U+0301>.pdf`) birleşik adla eşler (T14af negatifi tersine döndü). Şema (v68) ve arayüz değişmedi (2026-12-01) |
| F12-T14ar | ✅ | **kompozisyon ailesi Latin Extended-B + Latin Extended Additional'a açılır; kanonik zincir tek harfe iner** (T14aq dürüst sınırı (a) kapandı): T14aq tablosu yalnız Latin-1 + Ext-A'yı kapsıyordu — Romanian `Ștefan` (`s`+`U+0326`) ve Vietnamese `Nguyễn` (`e`+`U+0302`+`U+0303`, **üç kod noktası**) ayrışmış yazımda dosya aramasında 2 sayfadan **1**'ini buluyor (sessiz yanlış negatif), alıntı `not_found` düşüyordu (kırmızı-önce **3 KIRMIZI**). Tablo Unicode verisinden **497 kanonik çift / 25 işaret** (dört Latin bloğu) + 2 bilinçli Türkçe ek çift; kanonik **zincir** dört yolda kurulur (`normalize`, `ComposedChars`, `compose_precomposed_owned`, `token_equals`) — ikinci eşleme yok. Aksan **harf kimliğidir**: `Stefan` ↛ `Ștefan`, `ş` ≠ `ș`, `Nguyen` ↛ `Nguyễn` (negatif). Aile **kapalı**: Ext-C/D/E ve Latin dışı birleşmez; kanonik olmayan işaret sırası tam NFC değildir. Konum kaynak aralığıdır (`ễ` = 3, `ș` = 2). Şema (v68) ve arayüz değişmedi (2026-12-02) |
| F12-T14as | ✅ | **kanonik işaret sırası (ccc): kanonik olmayan yazım tek harfe iner** (T14ar dürüst sınırı (b): aile içi kanonik sıra kapandı): kaynak PDF/Word işaretleri ters sırada bırakabilir — Vietnamese `phở` = `o`+kanca (`U+0309`)+boynuz (`U+031B`), `ợ` = `o`+alt nokta (`U+0323`)+boynuz; T14ar zinciri yazım sırasına bağlıydı → harf `ỏ`+boynuz kalıyordu (sessiz yanlış negatif). Ardışık işaret koşusu `combining_class` (sedil/ogonek 202, boynuz 216, alt 220, üst 230) ile **kararlı kanonik sıralanır** (eşit ccc'de giriş sırası korunur) ve UAX #15 bloklamasıyla birleştirilir; dört yol aynı çekirdeği okur (`normalize`, `ComposedChars`, `compose_precomposed_owned`, `token_equals`). Aksan kimliği korunur (`ở` ≠ `ợ`); aile kapalı (`U+0305` sıralamaya girmez). Konum kaynak aralığıdır (`ợ`=3, `phở`=5). Şema (v68) ve arayüz değişmedi (2026-12-03) |

## F12-T11 — kaynak kullanım koşulu ve korpus dağıtım kapısı

**Şema v16** (`0016_precedent_usage_terms.sql`): `precedents.usage_basis`,
`redistribution`, `terms_url`, `terms_note`, `terms_recorded_at` +
`redistribution` indeksi. Varsayılan **`unknown`**; kayıt yokluğu izin sayılmaz.

- `set_precedent_usage_terms` — dayanak ve izin **ayrı** kaydedilir. `allowed`
  yalnız `official_public` / `licence` / `permission` dayanağıyla ve yazılı
  dayanakla (bağlantı veya not) işaretlenebilir; aksi hâlde `E_TERMS`, kayıt
  yazılmaz. Bağlantı http(s) olmalı; not/bağlantı denetime **yazılmaz**.
- `precedent_corpus_coverage` — toplam, tam metinli, izinli, izinsiz,
  bilinmiyor, engelli liste (en çok 100 + toplam).
- `build_precedent_corpus(mode)` — `permitted_only` yalnız izinlileri alır ve
  dışarıda kalanları gerekçesiyle raporlar; `all` tek izinsiz metinde
  `E_CORPUS_NOT_PERMITTED` verir ve **hiçbir metin** seçmez. `contentHash`
  kanonik `items` JSON'u üzerinden SHA-256; sıra kimliğe göre sabit.
- Tauri `precedent_terms_get`, `precedent_terms_set`, `precedent_corpus_coverage`,
  `precedent_corpus_export` (kaydetme iletişim kutusu → dosya → sha256 →
  denetim; ret denemesi `export_denied`, boş korpus `E_CORPUS_EMPTY`).
- Arayüz: listede izin rozeti; **Kaynak kullanım koşulu** kartı; **Toplu korpus
  dağıtımı** kartı (sayılar, engelli kayıtlar, kip, sonuç).
- Ayrıntı ve dürüst sınırlamalar: `docs/releases/F12/USAGE-TERMS.md`.
- **Test:** storage **212** (9 yeni), Web **175** (10 yeni); clippy storage +
  tauri `-D warnings`; rustfmt iki manifest.

## F12-T06 — toplu içe alma ve dış bağlayıcı sicili

**Şema v14** (`0014_precedent_conflict.sql`): `precedent_versions.identity_conflict`
ve `conflict_with_version_id`; `(precedent_id, body_hash)` indeksi.

- `Database::import_precedent_copy(&PrecedentCopyInput)` — metin **çıkarılmış**
  olarak gelir; bu katman ağ, dosya okuma veya worker çağrısı yapmaz.
  Sonuç: `created` | `duplicate` | `conflict` (+ `needs_review`).
  Aynı künye + aynı SHA-256 yeni sürüm yazmaz; aynı künye + farklı metin
  nüshayı **ayrı sürüm** olarak ekler ve incelemeye işaretler (sessiz
  birleştirme yok). Kimlik: mahkeme + daire + esas/karar/başvuru numarası
  birebir; numara yoksa birleştirme yapılmaz, farklı mahkeme ayrı emsaldir.
- `parse_manifest` — bağımlılıksız RFC 4180'e yakın CSV: tırnaklı alan,
  kaçırılmış tırnak, alan içi satır sonu, BOM. Türkçe/İngilizce başlıklar;
  bilinmeyen sütun ve aynı dosya adının tekrarı `E_MANIFEST` ile reddedilir.
  **Ayırıcı başlıktan** seçilir (virgül/noktalı virgül/sekme; karışıksa tahmin
  yok); **kodlama** UTF-8 ya da Windows-1254'tür (`parse_manifest_bytes`,
  2026-11-29 — aşağıdaki bölüm).
- `precedent_bulk_import` (Tauri): dosya seçimi → `dim_ingest::detect` →
  worker `extract_text` → künye (CSV satırı, yoksa varsayılan) → kasa yazımı.
  Mutlak yol, 200 dosya ve 250 MiB sınırları; görüntü dosyası reddi; boş
  metin yazılmaz. Bir dosyanın hatası diğerlerini durdurmaz.
- `connectors.rs` + `precedent_connector_list`: Yargıtay, Danıştay ve AYM için
  erişim yöntemi/kapsam/yeniden kullanım notu **belgelenir**, hiçbiri etkin
  değildir (`network_allowed=false`), sicil içerik özeti (sha256) taşır.
  Ayrıntı ve karar gerekçesi: `docs/releases/F12/CONNECTORS.md`.
- Arayüz: "Toplu içe alma" kartı (dosya seç, CSV seç, varsayılan künye, dosya
  başına sonuç rozetleri, çakışma uyarısı) ve "Dış bağlayıcılar" kartı
  (kaynak başına "etkin değil" + gerekçe + koşullar bağlantısı).
  Sürüm listesinde çakışan nüsha "aynı künye, farklı metin" rozetiyle görünür.

## F12-T05 — karar tam metni ve metin içi alıntı doğrulama

**Şema v13** (`0013_precedent_text.sql`): `precedent_versions.full_text`
(şifreli veritabanında) ve `text_char_count`; `precedent_id, acquired_at DESC`
indeksi.

- `add_precedent_text(precedent_id, {sourceKind, text, documentVersionId})`:
  kaynak türü `paste` | `document` | `file` ile sınırlı; verilen
  `document_version_id` kasadaki gerçek sürüm olmalı (`E_NOT_FOUND`). Boş metin
  ve bilinmeyen kaynak türü `E_DB_SETTING`. `body_hash` = SHA-256(tam metin),
  `verification_state='text_verified'`, denetime **metin yazılmaz** (yalnız
  hash + karakter sayısı).
- `precedent_versions` / `get_precedent_version`: metin gövdesi **dönmez**;
  yalnız `has_text`, `charCount`, `bodyHash`, `sourceKind`, tarih.
- `verify_precedent_quote(precedent_id, quote)`: kararın **en yeni** tam metnine
  karşı dört aşamalı doğrulama —
  1. birebir (`method='exact'`, kaynak metindeki **karakter** konumu),
  2. yalnız satır/boşluk farkı (`method='whitespace'`),
  3. Türkçe harf sadeleştirmesi (`method='turkish_fold'`, OCR/klavye farkı),
  4. satır sonunda tire ile bölünmüş kelime birleştirme (`method='dehyphenated'`).
  Güncel metinde bulunamazsa emsalin **eski tam metin sürümleri** yeniden eskiye
  taranır (en çok 5; sınır aşılırsa `historicalTruncated=true`, sessiz kesme yok).
  Katman sırası belge tarafıyla aynıdır: her katmanda önce güncel sürüm, sonra
  eskiler — yani eski sürümdeki birebir eşleşme günceldeki zayıf eşleşmeyi yener,
  aynı katmanda güncel kazanır. Eşleşme sayısı (`occurrences`) yalnız **eşleşen**
  sürümün metninden sayılır. Sonuç `match` | `mismatch` | `not_checked`;
  `not_checked` nedenleri `no_full_text`, `quote_too_short` (< 8 karakter — yanlış
  kesinlik üretmemek için), `mismatch` nedeni `not_found`. Yanıt
  `versionsScanned`, `historicalVersionsScanned`, `foundInOldVersion`,
  `historicalTruncated` alanlarını taşır; `foundInOldVersion=true` “alıntı güncel
  metinde geçmiyor” demektir, sessizce gizlenmez.
- `normalize_with_map`, `dim_evidence::normalize` ile **aynı** sadeleştirmeyi
  yapar ama konum eşlemesi taşır; ikisinin ayrışmasını
  `fold_matches_evidence_normalize` testi yakalar.
- Tauri: `precedent_text_add`, `precedent_version_list`,
  `precedent_quote_verify`.
- Arayüz (`Precedents.tsx` → “Tam metin ve alıntı doğrulama” kartı): sürüm
  listesi (kaynak türü, tarih, sha256 kısa, `tam metin · N karakter` /
  `tam metin yok`), tam metin yapıştırma, alıntı doğrulama; sonuç dürüst metinle
  gösterilir (“birebir bulundu (konum 1.234)” / “yalnız satır/boşluk farkıyla —
  birebir değil” / “bulunamadı … uydurulmuş demek değildir” / “tam metin yok;
  doğrulanamadı”). Sonuç, tek düğmeyle atıf kontrolü formunun `quote_match`
  alanına taşınır; künye ve anlam boyutları ayrı kalır.
- `apps/desktop/src/lib/precedents.ts`: durum metinleri/tonları saf fonksiyon
  olarak; `precedents.test.ts` 11 test.

## Dürüst durum

Karar **tam metni** yoksa alıntı doğrulanamaz; kontrol `not_checked` olarak
kalır ve “uydurulmuş” anlamına gelmez. Emsal notu hukuki uygunluk
değerlendirmesidir; sistem hükmü değildir.

## Sınırlamalar

- Tam metin **yapıştırma**, **toplu içe alma** (dosyadan, `source_kind=file`) veya
  **kasadaki belge sürümünden aktarma** (`source_kind=document`, F12-T13) ile
  girer. Belgeden aktarımda dosya kopyalanmaz: o sürümün en yeni başarılı/kısmi
  ayrıştırmasının sayfa metinleri birleştirilir.
- Doğrulama yalnız metin eşleşmesidir; **anlam/bağlam** incelemesi ayrı boyut
  olarak kalır (F12-T07).
- Sadeleştirme Türkçe harf katlamasıyla ve **satır sonunda tire ile bölünmüş
  kelime birleştirmesiyle** sınırlı (2026-10-27); kelime değişikliği, çeviri
  veya özet metin eşleşmez — bu durumda sonuç `mismatch` (“bulunamadı”) olur,
  “uydurulmuş” değil.
- Tauri penceresi bu ortamda açılmadı: kart, yapıştırma ve doğrulama akışı
  typecheck + birim testleri + üretim derlemesiyle doğrulandı; gerçek tıklama ve
  görsel QA yok.

## Doğrulama

- Rust: `cargo test -p dim-storage precedents::` → **14/14** (8 yeni);
  `cargo test --workspace --all-targets` → **256** (storage 169); clippy
  workspace + tauri `-D warnings`; rustfmt iki manifest.
- Web: `pnpm typecheck`, `pnpm test` → **146** (11 yeni), `pnpm build` yeşil.
- CI: bu commit ile doğrulanacak (aşağıdaki kayıt güncellenir).

## F12-T07 — Alıntı çevresi ve anlam incelemesi (ek)

- **Şema v15** (`0015_citation_meaning.sql`): `meaning_note`, `meaning_reviewed_at`.
- `review_citation_meaning`: `accurate | misleading | off_context`; olumsuz
  hükümde **gerekçe zorunlu** (gerekçesiz "yanıltıcı" damgası basılamaz), denetim
  kaydı yazılır.
- `citation_context`: alıntıyı mevcut `verify_precedent_quote` ile birebir doğrular,
  sonra tam metinden `radius` karakter öncesi/sonrası döndürür. Metin yoksa
  `found=false` + neden (`no_full_text` / `no_candidate`) — uydurma bağlam yok.
- Arayüz: atıf kontrolü satırında anlam rozeti; panelde alıntı çevresi (vurgulu)
  ve üç karar + gerekçe alanı.
- Test: 3 yeni storage testi (gerekçe zorunluluğu, bağlam çevresi, dürüst
  "metin yok" durumu).

Künye doğruluğu, alıntının birebir bulunması ve **anlamın kararı yansıtması**
üç ayrı boyuttur; biri diğerinin yerine geçmez.

## F12-T12 — Bibliyografik künye, kaynak bağlantısı ve erişim tarihi

- `precedent_bibliography(precedent_id)` → `PrecedentBibliography`:
  `text`, `missing[]`, `warnings[]`, `sourceUrl`, `accessedAt`, `accessBasis`,
  `hasFullText`. Şema değişikliği yok; veri mevcut alanlardan okunur.
- **Biçim:** `{mahkeme} {daire}, {GG.AA.YYYY}, E. {esas}, K. {karar}, B. No: {başvuru}, “{başlık}”.
  Kaynak: {url} (erişim: {GG.AA.YYYY})` — yalnız **var olan** alanlar yazılır.
- **Eksik alan tahmin edilmez:** tarih/esas/karar/başlık/kaynak yoksa
  `missing` listesine girer ve uyarı üretilir; künye metnine yer tutucu
  (`-`, `[tarih]`) konmaz. Mahkeme her zaman zorunlu alandır.
- **Erişim tarihi:** en yeni **tam metin** sürümünün `acquired_at` değeri
  (`access_basis=version`); tam metin yoksa künye kaydının oluşturulma zamanı
  (`access_basis=record`) ve bu durum arayüzde açıkça yazılır. Kaynak siteye
  yeniden erişilmez; tarih kasadaki kayıttan gelir.
- **Tarih biçimi:** yalnız `YYYY-AA-GG` (saat kısmı varsa ilk 10 karakter)
  `GG.AA.YYYY`'ye çevrilir. Başka biçim olduğu gibi yazılır ve uyarı verir;
  geçersiz ay/gün (`2025-13-01`) çevrilmez.
- Tauri `precedent_bibliography`; arayüzde seçili emsalde “Bibliyografik künye”
  kartı: kopyalanabilir metin, eksik alan rozeti, erişim tarihi ve kaynağı,
  tam metin durumu, “Künyeyi kopyala”. Pano izni yoksa metni seçip elle
  kopyalama önerilir (sessiz başarısızlık yok).
- Test: 5 yeni storage testi (tam künye + sürüm erişim tarihi, eksik alan
  listesi, ISO olmayan tarih, bulunmayan emsal, tarih ayrıştırıcı sınırları);
  2 yeni web testi (eksik alan metni, erişim tarihi kaynağı).

### Dürüst sınırlama

Künye biçimi tek bir TR hukuk geleneğine göre sabittir; dipnot/atıf stili
seçimi (örn. makale stili, kısaltmalar) yoktur. Erişim tarihi kasadaki edinim
kaydıdır — kaynağın bugün hâlâ erişilebilir olduğu doğrulanmaz.

## F12-T10 — Emsal kütüphanesi kapsamının dosya aramasından ayrılması

- **Ayrı çekirdek:** `Database::search_precedents(PrecedentSearchQuery { text, mode, limit })`
  → `PrecedentSearchPage`. Kapsam alanı **her zaman** `precedent_library`;
  dosya araması (`search_page`) `scope="case"` döndürmeye devam eder. İki
  arama aynı sonuç listesini paylaşmaz, birbirinin sonucunu filtrelemez.
- **Ne taranır:** her emsal için **en yeni tam metin** sürümü
  (`precedent_versions.full_text`) ve docket kipinde künye numaraları
  (esas/karar/başvuru). Metin gövdesi arayüze çıkmaz; yalnız eşleşme
  çevresinden en çok 240 karakterlik pencere (+ en çok 60 karakter ön bağlam).
- **Kip/tırnak kuralı tek yerde:** kütüphane araması da dosya aramasının
  `SearchQuery::resolve` + `SearchMatcher` yolunu kullanır (auto → tırnaklı
  metin ifade, `2024/123 E.` docket, diğerleri esnek). `dim_evidence::normalize`
  ile Türkçe katlama aynı.
- **Kapsam sızıntısı testi:** kütüphaneye yazılan belirteç dosya aramasında
  (`search_page`) **0** sonuç verir ve `text_segments` tablosunda hiç
  bulunmaz; emsal metni segment indeksine yazılmaz.
- **Eksik bilgi gizlenmez:** tam metni olmayan emsal sayısı `withoutText` ve
  `notes` ile bildirilir; bu kayıtlar metin aramasında taranmaz. Eşleşme yoksa
  not “karar yok hükmü değildir” der.
- **Eşleşme kaynağı ayrı:** `matchSource=full_text|metadata`; künye
  eşleşmesinde karakter konumu (`matchStart`) **uydurulmaz**, `null` kalır.
  Konum yalnız birebir → boşluk sadeleştirmesi → Türkçe katlama ile
  bulunabildiğinde dolar.
- **Arayüz:** Arama ekranında iki düğmeli kapsam seçici (`aria-pressed`),
  kalıcı kapsam uyarısı, kütüphane kapsamında dosya seçimi ve belge
  filtrelerinin gizlenmesi + nedeni; sonuç kartında künye, eşleşme kaynağı,
  pencere ve “Alıntıyı kopyala” (pano reddederse açık hata). Emsal ekranı da
  kendi kapsamını yazar. Kapsam değişince öteki kapsamın sonuçları temizlenir.
- Test: 6 yeni storage testi (kapsam+sızıntı, metinsiz kayıt sayımı, Türkçe
  katlama + pencere/konum, docket künye eşleşmesi, limit/toplam, boş sorgu);
  5 yeni web testi (kapsam etiketleri, künye, eşleşme etiketi, özet, kopya
  metni).

### Dürüst sınırlama

Kütüphane araması **sayfalanmaz**: tek turda en çok 50 sonuç döner
(`truncated`, `matched` ile toplam bildirilir); imleç yok. Arama, tam metinleri
Rust tarafında tek tek tarar (emsal sayısı binlerle sınırlıyken hızlı, on
binlerde doğrusal) — FTS indeksi yok. Pencere konumu yalnız üç yöntemle
bulunur; noktalama araya girdiği ifade eşleşmelerinde konum `null` kalabilir
(snippet baştan gösterilir). Kütüphane sonucu dosyaya delil olarak eklenmez;
bunu yapan bir düğme bilinçli olarak yok.

## F12-T13 — Kasadaki belge sürümünden tam metin aktarma

`source_kind=document` yolu artık arayüzden çalışır; `add_precedent_text`'in
"verilen `document_version_id` kasadaki gerçek sürüm olmalı" kuralı korunur,
üzerine **metin üretimi** eklenir.

- `Database::precedent_text_from_document(precedent_id, document_version_id)` →
  `PrecedentDocumentText { version, parseRunId, engine, parseStatus, pages,
  ocrPages, emptyPages, charCount, written, notes }`.
  - Metin **çıkarılmış** sayfa metnidir: o sürümün **en yeni** `succeeded` /
    `partial` ayrıştırma koşusunun sayfaları çift satır sonuyla birleştirilir.
    Dosya baytları kopyalanmaz; PDF/DOCX'in kendisi saklanmaz.
  - **Hiçbir şey uydurulmaz:** ayrıştırma yoksa, yalnız `failed` koşu varsa,
    sayfalar boşsa ya da metin 16 MiB'ı aşarsa metin **yazılmaz** →
    `E_PRECEDENT_SOURCE`. Sayfa numarası/başlık metne eklenmez.
  - **Eksik bilgi gizlenmez:** `ocrPages` (`text_origin IN ('ocr','mixed')`),
    `emptyPages` (birleştirmeye girmeyen), `parseStatus=partial` uyarısı ve
    "metin dosyanın kopyası değil" notu döner.
  - **Tekrar yazım yok:** aynı `body_hash` bu emsalde zaten varsa yeni sürüm
    yazılmaz (`written=false`) ve var olan sürüm döner.
  - Denetime `text_from_document` kaydı düşer: `documentVersionId`,
    `parseRunId`, sayfa/OCR/boş sayfa sayıları, karakter sayısı — **metin
    yazılmaz**.
- `Database::list_versions(document_id)` — belgenin sürümleri en yeniden eskiye;
  arayüz seçimi bu gerçek listeden yapılır ("en yeni sürüm" varsayımı yok,
  varsayılan seçim kutuda görünür).
- Tauri: `precedent_text_from_document`, `document_version_list`.
- Arayüz (`Precedents.tsx` → "Tam metin ve alıntı doğrulama" kartı): **Kasadaki
  belgeden aktar** bölümü — dosya / belge / sürüm seçicileri, aktar düğmesi,
  sonuç kartı (sayfa, karakter, sha256, motor, koşu kimliği, uyarılar, notlar).
  Liste boşsa düğme kapalı ve **nedeni yazılır**.
- Test: 5 yeni storage testi (`precedents::document_text_transfer_*`) +
  `list_versions` sırası; 12 yeni web testi (`precedent-document.test.ts`).
- Commit/CI: `18fef37` → run `40099826596` **7/7 yeşil**.

### Dürüst sınırlama

- Aktarım **çıkarılmış metindir**: OCR sayfalarında yazım hatası, taranmış
  görüntüde hiç metin olmaması mümkündür; ürün kaynak PDF'e bakıp metni
  doğrulamaz.
- Sayfa sınırları çift satır sonudur; **basılı sayfa numarası/başlık metne
  eklenmez**, dolayısıyla alıntı konumu belge sayfasıyla birebir eşlenmez
  (alıntı doğrulaması karakter düzeyindedir).
- Kısmi (`partial`) ayrıştırma "tam" sayılmaz; eksik sayfa olabilir ve bu
  yazılır. Ayrıştırma yoksa kullanıcı önce belgeyi ayrıştırmalıdır.
- Tauri penceresi bu ortamda açılmadı: akış typecheck + birim testleri +
  üretim derlemesiyle doğrulandı; gerçek tıklama ve görsel QA yok.

## F12-T14 — Metin içi alıntı denetimi

İddia, özet veya not metninin içine gömülü alıntılar artık ayrı bir çekirdek
komutla dosya belgelerinde aranır. Girdi **serbest metindir**; kullanıcı alıntıyı
tek tek işaretlemez, metindeki tırnaklı pasajlar çıkarılır.

- **Çekirdek (`crates/storage/src/intext_quotes.rs`):**
  `Database::check_in_text_quotes(case_id, InTextQuoteInput { text, document_id })`.
  - **Çıkarım:** yalnız çift tırnak ailesi — `“…”`, `„…“`, `«…»`, `"…"`.
    Tek tırnak/apostrof sınır değildir (`İstanbul'da` alıntı sayılmaz). En az
    **8** karakter (daha kısa alıntı yanlış kesinlik üretir), en çok 1.000
    karakter; kapanmayan/kısa/uzun tırnaklar **sayılır**, alıntı üretilmez.
  - **Kapsam:** `document_id` yoksa dosyadaki bütün belgeler, varsa yalnız o
    belge. Her belgenin **güncel sürümünün en yeni** `succeeded`/`partial`
    ayrıştırması taranır; ayrıştırması olmayan belge sayılır ve yazılır. Güncel
    sürümde bulunamayan alıntı için belgenin **eski sürümleri** de taranır
    (2026-10-27 genişletmesi, aşağıda).
  - **Üç eşleşme katmanı ayrı:** `exact` (birebir) → `whitespace` (yalnız
    boşluk/satır farkı) → `turkish_fold` (harf sadeleştirmesi). Üst katman
    bulunduysa alt katman aranmaz; hangi katmanın tuttuğu konumda yazar.
  - **Durumlar:** `exact` (tek konum), `normalized` (birebir değil, tek konum),
    `ambiguous` (birden çok konum; `occurrences` ve `distinctDocuments`),
    `not_found`, `unverifiable` (`no_text`: taranacak metin yok). “Bulunamadı”
    **uydurma hükmü değildir**.
  - **Konum:** belge/sürüm/parse koşusu/segment, fiziksel sayfa, Unicode scalar
    `charStart`/`charEnd`, `textOrigin` (metin katmanı/OCR) ve **kaynak metnin
    ham hâli** (`sourceText`) döner. Normalize eşleşmede `sourceText` yazılan
    alıntıdan farklıdır ve fark kullanıcıya gösterilir.
  - **Sınırlar:** metin 50.000 karakter, alıntı 30, taranan sayfa 20.000;
    aşılırsa `E_QUOTE_TEXT` / `E_QUOTE_TOO_MANY` / `E_QUOTE_SCOPE` — sessiz
    kesme yok.
- **Arayüz (`Review.tsx` → “Metin içi alıntı denetimi” kartı):** iddia
  listesinden metin seçme veya yapıştırma, kapsam (tüm dosya / tek belge),
  “Alıntıları denetle”, özet satırı, alıntı başına rozet + konum + aday listesi.
  **“Kaynağa bağla”** yalnız `exact` tek konumda açılır; `anchor_create` ile
  gerçek `source_anchors` kaydı oluşturur ve delil bağı listesine düşer.
  Normalize/belirsiz/bulunamadı satırları bağlanmaz (nedeni yazılır).
- **Test:** storage **257** (+18: çıkarım 4, uçtan uca 14); Web **280** (+7).
  `tsc --noEmit`, `vite build`, clippy storage + tauri `-D warnings`, rustfmt
  iki manifest temiz.

### Dürüst sınırlamalar

- Denetim **metin katmanındadır**: OCR'sız taranmış sayfada görünen yazı
  bulunamaz; OCR metni varsa yazım hatası eşleşmeyi düşürebilir.
- Alıntı **sayfa sınırını aşabiliyorsa** bulunur (2026-10-27 genişletmesi, aşağıda);
  ancak sayfa sınırını aşan eşleşme **tek sayfalık anchor'a bağlanmaz** — tek
  segmentlik bir aralık olarak ifade edilemez, kaynak metin gösterilir.
- Sayfa sınırı taraması **sınırlı bir pencere** kullanır (son ~1.000 karakter):
  çok kısa sayfalar üzerinden üç ve daha fazla sayfaya yayılan çok uzun alıntı
  kaçabilir. Tek sayfa içinde bulunan eşleşme her zaman üstündür; sayfa sınırı
  yalnız alıntı başka yerde bulunamazsa aranır.
- Normalize eşleşme anchor'a **bağlanmaz**: kaynak metin farklı olduğu için
  birebir alıntı yerine geçmez; kullanıcı kaynak metni görüp karar verir.
- Eski sürüm taraması **belge başına 5 sürümle** sınırlıdır (yeniden yeniye);
  daha eskiler taranmaz ve durum notlarda yazılır. Eski sürümde bulunan alıntı
  `isCurrentVersion=false` + sürüm numarasıyla işaretlenir: güncel metinde
  geçmiyor demektir, “uydurma” hükmü değildir. Belge seçimi hâlâ güncel sürüme
  çözülür; sürüm seçici yoktur (eski sürümler yalnız arama kapsamına girer).
- Aynı metin birden çok yerde geçiyorsa tek kaynağa bağlanmaz; seçim
  kullanıcıya bırakılır (aday listesi gösterilir).
- Tauri penceresi bu ortamda açılmadı: kart typecheck + birim testleri +
  üretim derlemesiyle doğrulandı; gerçek tıklama ve görsel QA yok.

## F12-T14 genişletmesi — sayfa sınırını aşan alıntı (2026-10-27)

Önceki turun **açık kaydı** “alıntı tek sayfa içinde aranır; iki sayfaya bölünen
cümle bulunamaz (`not_found`)” kapandı: PDF sayfa sonuna denk gelen alıntı artık
bulunuyor ve hangi sayfalar arasında olduğu yazılıyor.

- **Çekirdek (`crates/storage/src/intext_quotes.rs`):** tek sayfa taramasından
  sonra, hâlâ bulunamayan alıntılar için **sayfa sınırı** taraması
  (`scan_page_break_tier`). Ardışık sayfalar tek pencerede birleştirilir (araya
  bir ayırıcı konur); **yalnız iki sayfaya da gerçekten yayılan** eşleşmeler
  kaydedilir — tek sayfa içinde kalanlar birinci taramada bulunduğu için
  yinelenmez, `occurrences` şişmez.
- **Katman sırası korunur:** her katmanda (birebir → boşluk → harf) önce tek
  sayfa, sonra sayfa sınırı taranır. Böylece birebir ama sayfa sonuna denk gelen
  eşleşme, başka yerdeki normalize eşleşmeden **üstün** kalır. Alıntı sayfa
  sonundaki satır sonunu taşıyorsa (`“Karar gerekçesi\nşöyledir”`) katman yine
  `exact` olur.
- **Konum:** `InTextQuotePosition` iki alan kazandı — `endPageIndex` ve
  `spansPages`. Sayfa sınırını aşmayan eşleşmede `endPageIndex == pageIndex` ve
  `spansPages=false`; aşanda `charStart` **ilk** sayfadaki, `charEnd` **son**
  sayfadaki konumdur.
- **Bağlanamaz:** sayfa sınırını aşan konum tek segmentlik anchor olarak ifade
  edilemez; çekirdek reddeder (`E_DB_SETTING`, aralık/uzunluk kapısı), arayüz
  “Kaynağa bağla” düğmesini **açmaz** ve nedenini yazar. “Birebir tek konumda
  bulundu; kaynak bağlanabilir” notu artık yalnız **tek sayfada** birebir
  bulunanları sayar; sayfa sınırını aşanlar ayrı notla bildirilir.
- **Arayüz (`lib/intext.ts`, `Review.tsx`):** `pageSpanLabel` (“s. 3–4”),
  `canBind` içinde `!spansPages` kapısı, `bindHint` (bağlanamama nedeni), kaynak
  metinde satır sonu `⏎` ile gösterilir ve “Sayfa sınırını aşıyor: 3. sayfa → 4.
  sayfa” satırı düşer.
- **Test (gerçek çekirdek, bellek içi kasa):** `intext_quotes` **21** test
  (önceki 18; kapanan “bulunamaz” testi yerine 4 yeni: sayfa aralığı + bağlanmama,
  satır sonu taşıyan `exact`, iki sınırda tekrar → `ambiguous`, harf katmanında
  sayfa sınırı). `cargo test -p dim-storage --lib` **342/342**; clippy
  `-p dim-storage --all-targets -D warnings` temiz; rustfmt iki manifest temiz.
  Arayüz: `tsc --noEmit` temiz, `vitest run` **373/373** (intext 8).
- **DİKKAT (dürüst):** ölçüm **bellek içi kasa + elle yazılmış sayfa metinleri**;
  gerçek PDF/worker ile uçtan uca denenmedi (sayfa sonu boşlukları, tire ile
  bölünmüş kelime kapsam dışı). Pencere ~1.000 karakter; çok kısa sayfalar
  üzerinden üç+ sayfaya yayılan çok uzun alıntı kaçabilir. Tauri penceresi
  açılmadı → yeni satırın görsel QA'si yok. macOS aarch64 + rustc 1.99.1 ile
  ölçüldü.

## F12-T14 genişletmesi — eski sürümlerde arama (2026-10-27)

Sayfa sınırı turunun **açık kaydı** “yalnız güncel sürüm taranır; eski sürümde
kalmış alıntı `not_found` görünür” kapandı. Hukukta bir belgenin önceki nüshası
(uzman raporunun ilk hâli, düzeltilmiş sözleşme) sıkça alıntılanır; belge
güncellendiğinde alıntının sessizce “bulunamadı” olması denetimin en olası
**yanlış negatifiydi**.

- **Çekirdek (`crates/storage/src/intext_quotes.rs`):** yeni
  `resolve_historical_scopes` — her belgenin güncel sürüm **dışındaki**
  sürümleri yeniden eskiye alınır, belge başına `MAX_HISTORICAL_VERSIONS_PER_DOCUMENT`
  (**5**) ile sınırlanır; sınırın ötesinde sürüm varsa belge sayılır ve not
  düşülür (sessiz kesme yok). Kapsam `document_id` verildiğinde yalnız o belgeye
  daralır.
- **Katman sırası korunur ve genişler:** her katmanda (birebir → boşluk → harf)
  önce güncel sürümün tek sayfası, sonra sayfa sınırı, **sonra eski sürümler**
  taranır. Böylece eski sürümdeki **birebir** eşleşme, güncel sürümdeki
  **normalize** eşleşmeden üstün kalır; güncel sürümde bulunan alıntı hiçbir
  zaman eski sürüm taramasına düşmez (`historical_versions_scanned = 0`).
- **Veri modeli:** `InTextQuotePosition` + `versionNo`, `isCurrentVersion`.
  `InTextQuoteCheck` + `versionsScanned`, `historicalVersionsScanned`,
  `foundInOldVersion`. Eski sürüm kapsamları **yalnız** güncel sürümde
  bulunamayan alıntı olduğunda çözülür → sık durumda ek maliyet yok.
- **Bağlama:** `source_anchors` zaten `document_version_id` + `parse_run_id`
  taşıdığı için eski sürümdeki birebir tek konum **bağlanabilir**; arayüz bunu
  “eski sürüm” rozeti + “Kaynak v1 sürümüne bağlanır; alıntı güncel sürümde
  geçmiyor.” satırıyla yazar. Anchor uydurma değil: hangi sürümde doğrulandığı
  kayıtta durur.
- **Arayüz (`lib/intext.ts`, `Review.tsx`):** `positionLabel` eski sürümde
  “· eski sürüm (v1)” ekler; `oldVersionNote` bağlama uyarısını üretir;
  `versionsLabel` “3 sürüm tarandı · 1 eski sürüm” satırını başlıkta gösterir;
  kartta “eski sürüm” rozeti.
- **Sayfa sınırı:** eski sürüm sayfaları da `pages_scanned` sayımına girer;
  toplam 20.000 sayfa sınırını aşacaksa eski sürüm taraması **hiç yapılmaz** ve
  nedeni notlarda yazılır (yarım tarama yok).
- **Test (gerçek çekirdek, bellek içi kasa):** `intext_quotes` **27** test
  (önceki 21 + 6 yeni: güncelde yok/eski sürümde var; eski sürüm konumu
  `create_anchor` ile **gerçekten** bağlanıyor (`quote_intact`); güncel sürüm
  kazanır ve eski sürüm taranmaz; eski sürümdeki `exact` günceldeki `whitespace`i
  yener; belge kapsamı başka belgenin geçmişini taramaz; 5 sürüm sınırı aşılınca
  not düşer). `cargo test -p dim-storage --lib` **348/348**; clippy
  `-p dim-storage --all-targets -D warnings` temiz; rustfmt iki manifest temiz.
  Arayüz: `tsc --noEmit` temiz, `vitest run` **375/375** (intext 10).
- **Dürüst sınırlar:** ölçüm **bellek içi kasa + elle yazılmış sayfa metinleri**;
  gerçek PDF/worker ile uçtan uca denenmedi. Eski sürüm taraması belge başına
  5 sürümle sınırlı; daha eskisi taranmaz. Katman kuralı gereği **eski sürümdeki
  birebir** eşleşme, güncel sürümdeki normalize eşleşmeden üstündür (hangisinin
  raporlandığı `isCurrentVersion` + `versionNo` ile yazılır). Aynı alıntı hem
  güncelde hem eski sürümde geçiyorsa `occurrences` yalnız güncel sürümü sayar
  (yinelenmez); **birden çok eski sürümde** geçiyorsa da tek konum sayılır (en yeni
  sürüm seçilir — 2026-10-28 bölümü, kusur #59). Pencere ~1.064 karakter
  sınırı ve tire ile bölünmüş kelime sınırı aynen sürüyor. Tauri penceresi
  açılmadı → “eski sürüm” rozetinin görsel QA'si yok.

## F12-T14 genişletmesi — tire ile bölünmüş kelime (2026-10-27)

Sayfa sınırı turunun **açık kaydı** “sayfa sonunda tire ile bölünmüş kelime
(`bedel-\lini`) kapsam dışı” kapandı. Hukuk metinlerinde iki yana yaslı dizgi ve
OCR, kelimeyi satır sonunda tireyle böler; avukat alıntıyı doğal olarak
`bedellini` diye yazar. Bu durumda alıntı **sessizce** `not_found` oluyordu —
sayfa sınırı ve eski sürüm turlarında kapatılan sınıfın aynısı: **yanlış
negatif**.

- **Çekirdek (`crates/storage/src/precedents.rs` → `dehyphenate_with_map`):**
  harf sadeleştirmesi + iki kural.
  - **Tire + tek satır sonu + harf/rakam** → tire ve satır sonu atılır, kelime
    birleşir (`bedel-\nlini` → `bedellini`; `\r\n` de tek satır sonu sayılır).
  - **Yumuşak tire** (`U+00AD`) her yerde atılır: görünmez, yazım farkı değildir.
  - **Yalnız kanıtlı bölünme:** tire ile kelime arasında satır sonu yoksa
    (`kredi-kartı`) tire **korunur**; iki ve daha çok satır sonu (paragraf/sayfa
    ayrımı) birleştirilmez. Böylece “kredikartı” gibi uydurma birleştirme
    yapılmaz — bu kural testle tutuluyor.
- **Yeni katman `MatchTier::Dehyphenated` (`kind = "dehyphenated"`):** en
  **zayıf** katman, `Fold`'dan sonra taranır. Katman sırası korunur: birebir →
  boşluk → harf → tire birleştirme; her katmanda önce güncel sürümün tek sayfası,
  sonra sayfa sınırı, sonra eski sürümler. Yani güncel sürümdeki harf farkı
  eşleşmesi, eski sürümdeki tire birleştirmesinden üstündür.
- **Veri modeli:** `InTextQuotePosition.matchKind = "dehyphenated"`;
  `InTextQuoteCheck` + `dehyphenated` (yalnız bu katmanda bulunan alıntı sayısı).
  Notlar: “N alıntı yalnız **tire ile bölünmüş kelime** birleştirilerek bulundu
  (kaynakta `kelime-\nsatır` gibi); birebir sayılmaz ve anchor'a bağlanmaz,
  kaynak metin gösterilir.”
- **Bağlama kapısı:** birebir olmadığı için `canBind` **false**; `bindHint`
  nedeni yazar (“…tire ile bölünmüş kelime birleştirilerek bulundu; birebir
  sayılmaz, kaynağa bağlanmaz.”). Anchor `source_text`'i kaynak aralığından
  üretildiği için tire + satır sonu **gerçekten** görünür (uydurulmuş düz metin
  yok).
- **Arayüz (`lib/intext.ts`):** `MATCH_KIND_LABEL.dehyphenated = "tire
  birleştirme"`, özet satırında yalnız sayı sıfırdan büyükse “N tire birleştirme”
  (gürültü yok), `bindHint` tire nedeni, `candidateLabel` aynı etiket.
- **Test (gerçek çekirdek, bellek içi kasa):** `intext_quotes` **33** test
  (önceki 27 + 6 yeni: satır sonu tiresi bulunur + konum kaynağı tireyi gösterir;
  yumuşak tire fark değildir; **gerçek tire birleştirilmez**; sayfa sınırındaki
  tire bulunur ve `spansPages=true`; paragraf ayrımındaki tire birleştirilmez;
  birebir eşleşme en güçlü katmanda kalır). `precedents` +1 birim testi
  (`dehyphenation_joins_only_a_word_broken_at_one_line_end`: CRLF, gerçek tire,
  iki satır sonu, yumuşak tire, metin sonu tiresi).
- **Dürüst sınırlar:**
  - Ölçüm **bellek içi kasa + elle yazılmış sayfa metinleri**; gerçek PDF/worker
    ile uçtan uca denenmedi (taranmış/OCR metinde tire karakteri `-` yerine
    `–`/`—` gelirse eşleşmez — yalnız `-` tanınır).
  - Alıntı **da** tireyle yazılmışsa (`bedel-lini`) ve kaynakta satır sonu yoksa
    birleştirme yapılmaz (gerçek tire kabul edilir); iki yön aynı kurala tabidir.
  - Kelime ortasındaki tire kaynakta **gerçekten** satır sonundaysa (ör.
    `Türk-\nAlman`) birleştirilir; bu, satır sonu tiresinden ayırt edilemez
    (tasarım gereği, katman en zayıf ve bağlanmaz).
  - Tauri penceresi açılmadı → etiketin görsel QA'si yok.

## F12-T05 genişletmesi — tire ile bölünmüş kelime + gerçek kaynak aralığı (2026-10-27)

**Neden:** son dört turda **belge** alıntılarında kapatılan yanlış negatif sınıfı
(sayfa sınırı, eski sürüm, satır sonu tiresi) emsal **tam metninde** açıktı.
`check_in_text_quotes` `bedel-\nlini` yazılmış metinde `bedellini` alıntısını
bulurken aynı alıntı `verify_precedent_quote`'da `mismatch` (“bulunamadı”)
dönüyordu: iki amiral gemisi özellik aynı olguda farklı hüküm veriyordu. Karar
metinleri çoğunlukla iki yana yaslı PDF'ten geldiği için bu tipografi beklenen
durumdur.

**Ölçülen ikinci kusur (aynı turda):** `matched_length` her katmanda **alıntının**
karakter sayısıydı. Boşluk katlama ve tire birleştirmede kaynak aralığı farklıdır
(ölçüm: kaynak `ödeme    yapılmadığı` = 20 karakter, alıntı 17). `citation_context`
“sonrası” dilimini bu yanlış uzunlukla başlattığı için bağlam **kelimenin
ortasından** başlıyordu. Artık `matched_length` **kaynak aralığıdır**.

**Çekirdek (`crates/storage/src/precedents.rs`):**

- `mapped_span` — eşleşmenin kaynak metindeki (başlangıç, uzunluk) aralığı;
  `map` her çıktı karakterinin kaynak indeksini taşıdığı için tire, satır sonu ve
  katlanan boşluklar aralığa **dahil** edilir.
- Katman sırası: `exact` → `whitespace` → `turkish_fold` → **`dehyphenated`**
  (en zayıf). `dehyphenate_with_map` aynı kuralları uygular: `-` + **tek** satır
  sonu + harf birleşir; satır sonu yoksa gerçek tire korunur; iki+ satır sonu
  paragraf ayrımıdır, birleşmez; yumuşak tire (`U+00AD`) atılır.
- `citation_context` artık `matched_length`'i kullanır (yoksa alıntı uzunluğuna
  düşer) — “sonrası” bağlam eşleşmenin **bittiği** yerden başlar.

**Arayüz:** `QuoteVerificationRow.method` birleşimine `"dehyphenated"`;
`quoteStateText` “yalnız satır sonunda tire ile bölünmüş kelime birleştirilerek
bulundu … Birebir değil, gözle doğrulayın.”; ton `warn` (birebir sayılmaz).

**Test (gerçek çekirdek, bellek içi kasa):** `precedents` **39** (34 + 5 yeni:
satır sonu tiresi bulunur + kaynak aralığı 32; gerçek tire birleştirilmez;
yumuşak tire fark değildir; birebir eşleşme en güçlü katmanda kalır;
`citation_context` kaynak aralığını kullanır — boşluk katlamalı ve tireli iki
vaka). Önce **3 test kırmızı** koştu (dehyphenated ve yumuşak tire `mismatch`;
aralık 17).

**Dürüst sınırlar:**

- Yalnız ASCII `-` tanınır; OCR `–`/`—` üretirse birleşmez.
- Alıntı **da** tireyle yazılmışsa ve kaynakta satır sonu yoksa birleştirme
  yapılmaz (gerçek tire sayılır; iki yön aynı kural).
- Yalnız **en yeni** tam metin sürümü taranır; eski sürümde kalmış alıntı hâlâ
  `mismatch` — belge tarafında kapatılan sürüm sınıfı emsal tarafında **açık
  kayıt**.
- Tire birleştirme `method=dehyphenated` ile raporlanır ve `quote_match`
  boyutuna `match` olarak taşınır (bugünkü `whitespace`/`turkish_fold` gibi);
  birebir olmadığı arayüzde yazılır.
- Ölçüm bellek içi kasa + elle yazılmış metinler; gerçek PDF/worker uçtan uca
  denenmedi. Tauri penceresi açılmadı → etiketin görsel QA'si yok.

## F12-T05 genişletmesi — emsal tam metninde **eski sürüm** taraması (2026-10-27, ikinci tur)

**Neden:** önceki turun açık kaydı: “yalnız **en yeni** tam metin sürümü taranır;
eski sürümde kalmış alıntı hâlâ `mismatch` — belge tarafında kapatılan sürüm sınıfı
emsal tarafında açık”. Aynı sınıf `check_in_text_quotes`'ta 25 Eki'de kapatılmıştı
(belge güncellenince eski nüshadan alınan alıntı “bulunamadı” görünüyordu). Emsalde
nüsha değişimi daha sık: aynı kararın düzeltilmiş/uzun nüshası yüklenir, kullanıcı
alıntıyı önceki nüshadan almış olabilir. “Bulunamadı” hükmü bu durumda yanlış negatifti.

**Çekirdek (`crates/storage/src/precedents.rs`):**

- `quote_scopes(precedent_id)` — en yeni **metinli** sürüm `is_current=true`,
  ardından eski sürümler yeniden eskiye `MAX_HISTORICAL_VERSIONS_PER_PRECEDENT`
  (**5**) ile sınırlı; sınır aşılırsa ikinci dönüş `true` (`historicalTruncated`).
  Metinsiz sürümler kapsama girmez (güncel seçimi de metne göre yapılır).
- Eşleşme döngüsü **katman-major**: `exact → whitespace → turkish_fold →
  dehyphenated`; her katmanda önce güncel sürüm, sonra eskiler. Yani eski sürümdeki
  **birebir** eşleşme, günceldeki zayıf (boşluk/harf/tire) eşleşmesini yener; aynı
  katmanda güncel sürüm kazanır. Sıra belge tarafıyla birebir aynı.
- `find_in_scope` tek sürümde tek katmanı arar; konum/uzunluk **kaynak metnin**
  karakter cinsindendir (`mapped_span`), `occurrences` yalnız **eşleşen** sürümün
  metninden sayılır. `version_id` eşleşen sürümü gösterir → `citation_context`
  bağlamı **o sürümün** metninden alır.
- Tembel: güncel sürümde birebir bulunan alıntı için eski sürüm hiç taranmaz
  (`historicalVersionsScanned=0`); normalizasyon katman başına sürüm başına bir kez.

**Veri modeli:** `QuoteVerification` + `versions_scanned` (bakılan **farklı** sürüm
sayısı: güncel + eşleşmeden öncekiler), `historical_versions_scanned`,
`found_in_old_version`, `historical_truncated`. `mismatch` artık kaç sürümün
tarandığını söyler; kesme varsa sonuç **kesin değildir** ve bu yazılır.

**Arayüz:** `quoteStateText` eski sürüm eşleşmesini “**eski bir sürümde** birebir
bulundu … Güncel tam metinde geçmiyor; karar metni güncellenmiş olabilir.” diye
yazar; `quoteStateTone` bu durumda **birebir olsa da** `warn` döner. Yeni
`quoteScanNote` “3 sürüm tarandı · 2 eski sürüm [· daha eski sürümler taranmadı]”
satırını üretir; `mismatch` metni taranan sürüm sayısını ve kesmeyi taşır.
“Alıntıyı doğrula” düğmesi artık `latestHasText` yerine `withText > 0` ile açılır:
en yeni sürüm metinsiz olsa da eski metinli sürüm doğrulanabilir.

**Test (gerçek çekirdek, bellek içi kasa):** `precedents` **45** (39 + 6 yeni:
yalnız eski sürümde bulunur + sürüm kimliği; eski sürümdeki `exact` günceldeki
`whitespace`i yener; alıntı iki sürümde de varsa güncel kazanır ve `occurrences`
güncelden sayılır; 5 sürüm sınırı + `historical_truncated` + sınır içindeki alıntı
yine bulunur; `citation_context` **eşleşen** sürümün metninden bağlam verir;
taranmayan durumlarda sayaç 0). Önce **3 test kırmızı** koştu (`mismatch` 2,
`whitespace` 1). `cargo test -p dim-storage --lib` **366/366** (178 sn); clippy
`-p dim-storage --all-targets -D warnings` temiz; rustfmt iki manifest temiz.
Arayüz: `tsc --noEmit` temiz (node 22.23.1), `vitest run` **379/379** (28 dosya),
`vite build` temiz. `precedents.test.ts` 11 → 13 test.

**Dürüst sınırlar:**

- Tarama emsal başına **5 eski sürümle** sınırlı; daha eskisi taranmaz
  (`historicalTruncated=true` ile bildirilir) — sessiz kesme yok ama sonuç kesin
  değildir.
- Eski sürümdeki eşleşme **bugünkü metni doğrulamaz**: `quote_match` boyutuna
  `match` taşınır (belge tarafındaki sürüm davranışıyla aynı), arayüz ayrıca uyarır.
- Katman-major sıra bilinçli: eski nüshadaki birebir eşleşme günceldeki zayıf
  eşleşmeden **daha güçlü kanıt** sayılır. Tersi tercih edilirse sıra değişmeli.
- Tüm sürümler belleğe alınır (en çok 6 metin); emsal tam metni üst sınırı 16 MiB
  olduğundan teorik tepe ~96 MiB — ölçülmedi.
- Ölçüm bellek içi kasa + elle yazılmış metinler; gerçek PDF/worker uçtan uca
  denenmedi. Tauri penceresi açılmadı → yeni satırın görsel QA'si yok.

## Alıntı sayımında sürüm kopyası birleştirmesi (2026-10-28, kusur #59)

**Ölçülen kusur (işlevsel, yanlış hüküm):** belge tarafı (`check_in_text_quotes`)
aynı pasajı bir belgenin **birden çok sürümünde** bulunca her nüshayı ayrı konum
sayıyordu. Ölçüm (bellek içi kasa, önce kırmızı koşan test): v1 ve v2 birebir aynı
cümleyi taşıyor, güncel v3'te cümle yok → `ambiguous` **1** · `occurrences` **2** ·
`position` **null**. Avukat “alıntı birden fazla konumda geçiyor, seçin” görüyordu;
oysa tek bir pasajın iki nüshası vardı ve **hiçbiri güncel sürümde değildi**. Dahası
“yalnız eski sürümde” uyarısı hiç çıkmıyordu (`found_in_old_version=0`), çünkü o
sayaç yalnız **tek konum** varken artıyordu — yani en önemli olgu (alıntı güncel
metinde geçmiyor) tam da belirsiz durumda kayboluyordu. Emsal tarafı
(`verify_precedent_quote`) aynı olguda **tek** konum ve `occurrences=1` döndürüyordu:
iki amiral gemisi aynı olguda farklı hüküm veriyordu.

**Düzeltme (`crates/storage/src/intext_quotes.rs`):**

- `QuoteAccum` artık (belge, sürüm) başına eşleşme sayısı tutar (`VersionHit`).
- `resolve_version_copies()` belge başına **en yeni** sürümü seçer (güncel varsa
  güncel, yoksa en yüksek `version_no`); `occurrences` yalnız seçilen sürümün
  **içindeki** konumları sayar, aday listesi kazanan sürümün konumlarından gelir.
  Ham sayı yalnız “bulundu mu” kapısında (`pending_quotes`) kalır; katman sırası ve
  tembel eski-sürüm taraması **değişmedi**.
- Eşleşme yalnız eski sürümdeyse `found_in_old_version` artık **belirsiz eşleşmede
  de** artar; sürüm kopyası birleştirildiğinde not düşülür (“N alıntı aynı belgenin
  birden çok sürümünde geçiyordu; sürüm kopyaları ayrı konum sayılmadı, **en yeni**
  sürümdeki konum kullanıldı”). “Yalnız eski sürümde” notu artık “belirsiz eşleşme
  bağlanmaz” diye tamamlanır.

**Arayüz (`lib/intext.ts` + `Review.tsx`):** `oldVersionNote` konum yokken de çalışır —
adayların **hepsi** eski sürümdeyse “Alıntı güncel sürümde geçmiyor; yalnız v2
sürümünde 2 konumda bulundu.” yazar; adaylardan biri güncel sürümdeyse susar. Önceden
bu olgu yalnız katlanmış “Denetimin sınırları” notunda kalıyordu. `Review.tsx` satırı
da `position?.isCurrentVersion === false` koşulu yerine **notun kendisine** bakar;
yoksa belirsiz eşleşmede uyarı hiç görünmezdi (ölçülen ikinci kusur: yeni metin
yazılmış ama render kapısı eski koşulda kalmıştı).

**Test:** önce **2 test kırmızı** koştu (`ambiguous` 1 → 0 bekleniyordu;
`found_in_old_version` 0 → 1). `intext_quotes` **35** (33 + 2: “iki eski sürüm tek
konum”, “belirsiz ama yalnız eski sürümde”), `precedents` **46** (+1 eşlik testi: aynı
olguda emsal tarafı en yeni eşleşen sürümü seçer, `occurrences=1`),
`cargo test -p dim-storage --lib` **372/372** (184 sn); clippy
`-p dim-storage --all-targets -D warnings` temiz; rustfmt iki manifest temiz.
Arayüz: `tsc --noEmit` temiz (node 22.23.1), `vitest run` **414/414** (30 dosya;
`intext.test.ts` +1), `vite build` temiz (83 modül, 486,04 kB).

**Dürüst sınırlar:** seçim **en yeni** sürümle sınırlı — daha eski nüshada kalan
farklı bir metin ayrı konum olarak raporlanmaz (aynı pasajın nüshası sayılır);
kullanıcı eski nüshayı görmek isterse belge geçmişini açmalı. Sayım seçilen sürümün
**içindeki** tekrarları sayar (aynı sayfada 3 kez → 3, `ambiguous` korunur). Konum
kapağı 8; `occurrences` kapağa takılmaz. Ölçüm bellek içi kasa + elle yazılmış
sayfa metinleri; gerçek PDF/worker uçtan uca denenmedi. Tauri penceresi açılmadı →
yeni uyarı satırının görsel QA'si yok.

**Commit/CI:** `bad747c` (çekirdek + test + arayüz + belge) → CI **`40730120844` 7/7
yeşil**; `6628f23` (render kapısı + belge) → CI **`40731762280` 7/7 yeşil**
(sözleşmeler, arayüz tsc+vitest+build, rust macos-14 + ubuntu-latest, masaüstü kabuk,
belge worker'ı, SBOM). `774a650` (yalnız belge) koşusu yeni push'un eşzamanlılık
grubuyla **cancelled** oldu — yeşil olan koşu HEAD'i kapsar.

## Gerçek PDF düzeniyle uçtan uca alıntı doğrulaması (2026-10-30, kusur #74–#75)

**Neden:** F12'nin her ölçümü **elle yazılmış sayfa metinleriyle** koşuyordu; dürüst
sınır olarak “gerçek PDF/worker ile uçtan uca denenmedi” yazılıydı. Bu tur o boşluk
kapatıldı ve **iki gerçek yanlış negatif** ölçüldü.

**Fikstür ve kayıt.** `fixtures/synthetic/intext-layout.pdf` — 3 sayfa, **74.295 bayt**,
gömülü Unicode font (MuPDF `Story` hattı; Türkçe diyakritik ve tipografik tırnak
korunur). Vakalar: sayfa içi satır sonu tiresi (`bedel-\nlini`), sayfa sonunda tire
(`karar ve-` → `rilmiştir`), tiresiz sayfa sınırı (`gerekçesi` → `şöyledir`) ve font
ligatürü (`taraﬂar`, U+FB02). Üretici `fixtures/synthetic/generate_intext.py`; aynı
komut ürün worker'ının çıktısını `fixtures/synthetic/intext-layout.extracted.json`
olarak yazar (PyMuPDF 1.24.14). Rust testi CI'da bu **kaydı** yükler; canlı çıkarımla
birebirliğini `#[ignore]` testi ölçer.

**ÖLÇÜLEN KUSUR #74 (yanlış negatif, sayfa sonu tiresi).** Sayfa metni `… karar ve-\n`
ile bitiyordu; sayfa-sınırı penceresi araya **bir `\n` daha** koyuyordu → tire kuralı
iki satır sonunu “paragraf ayrımı” sayıp birleştirmiyordu. Ölçüm (gerçek PDF + gerçek
worker): `“reddine karar verilmiştir”` → **`not_found`** (alıntı metinde duruyor).
Düzeltme: ayırıcı yalnız taşınan metin satır sonuyla **bitmiyorsa** eklenir; sınır,
yeni sayfanın ilk karakterinin indeksidir (`end > boundary`).

**ÖLÇÜLEN KUSUR #75 (yanlış negatif, ligatür).** Font `fl` çiftini tek glif yazıyor;
PyMuPDF `U+FB02` döndürüyor. `normalize` ligatürü açmadığı için avukatın `taraflar`
yazdığı alıntı **hiçbir katmanda** bulunmuyordu. Ölçüm: `“taraflar arasındaki
sözleşme”` → **`not_found`**. Düzeltme: (a) `dim_evidence::normalize` ligatürleri
açar (`U+FB00–U+FB06`), (b) belge tarafında **`ligature`** katmanı eklendi
(`exact → whitespace → ligature → turkish_fold → dehyphenated`), (c) emsal tarafında
aynı katman (`QuoteTier::Ligature`), (d) arayüz etiketi + sayaç + neden satırı.

**Kanıt (gerçek çıkarım, 7 alıntı — `crates/storage/tests/intext_real_layout.rs`):**

| Alıntı | Hüküm | Katman | Sayfa |
|---|---|---|---|
| `KARAR GEREKÇESİ` | exact | exact | 1 |
| `bedellini ödemediğini` | normalized | dehyphenated | 1 |
| `reddine karar verilmiştir` | normalized | dehyphenated | 1→2 (sınırı aşıyor) |
| `gerekçesi şöyledir` | normalized | whitespace | 2→3 (sınırı aşıyor) |
| `ödeme yapılmadığı sabit olup` | normalized | whitespace | 2 |
| `taraflar arasındaki sözleşme` | normalized | **ligature** | 3 |
| `faiz işletilmesine yer vardır` | not_found | — | — |

Sayaçlar: `exact=1 · normalized=5 · ambiguous=0 · not_found=1 · dehyphenated=2 ·
ligature=1`. Birebir tek konum gerçekten bağlanıyor (`create_anchor` →
`locate_anchor`, `quote_intact`, s. 1); ligatür ve tire eşleşmeleri bağlanmıyor
(kaynak metin ham hâli gösterir: `bedel-\nlini ödemediğini`, `taraﬂar…`).

**Testler:** `intext_quotes` **37** (+2: ligatür katmanı, sayfa sonu tiresi),
`precedents` **47** (+1: karar metninde ligatür, kaynak aralık ligatürü **tek
karakter** kapsar), `dim-evidence` **8** (+1: `normalize` ligatür açma),
`crates/storage/tests/intext_real_layout.rs` **1/1** (CI'da kayıtla koşar).
Canlı ölçüm (elle): `DIM_WORKER_PYTHON=… cargo test -p dim-ingest --test
intext_layout_live -- --ignored --nocapture` → canlı çıkarım kayıtla **birebir**.
Arayüz: `tsc --noEmit` temiz, `vitest run` **437/437** (34 dosya; +2 test).

**Dürüst sınırlar:** tek font (MuPDF'in gömülü serif'i) ve tek düzen; gerçek
tarama/eğim/çok kolon denenmedi. Ligatür listesi `U+FB00–U+FB06` ile sınırlı
(başka sunum karakterleri — ör. `U+2019` tırnak, `U+00A0` boşluk — kapsam dışı;
boşluk katmanı NBSP'yi zaten tekler). Tire kuralı **iki satır sonu**nu hâlâ paragraf
ayrımı sayar: gerçek paragraf sonunda tireyle bölünmüş kelime birleşmez (bilinçli,
yanlış pozitif kapısı). Sayfa-sınırı penceresi ~1.064 karakter taşır. Canlı test
Python/PyMuPDF ister (CI'da `#[ignore]`); kayıt PyMuPDF sürümüne bağlıdır — sürüm
değişince üretici yeniden koşmalıdır, aksi hâlde canlı test **düşer**. Tauri
penceresi açılmadı → yeni etiketin görsel QA'si yok; Windows denenmedi.

## Alıntı hükmü metne bağlanır (2026-11-03)

Emsal ekranının alıntı doğrulama kartı 2026-11-01'de davranış testine alınmıştı;
açık kayıt **`quoteInput` değişince önceki doğrulama sonucunun silinmemesiydi**.
Bu turda kayıt kapatıldı ve aynı sınıfın iki yarışı ölçüldü.

**Yazılanlar — `src/screens/Precedents.test.tsx` (+3 test; 15 → 18):** mevcut
harness (jsdom + RTL, `lib/api` kısmi mock) korundu. Sabitlenenler:
(1) başarılı doğrulamadan sonra alıntı metni değişince hüküm **ve** “atıf alanına
taşı” düğmesi kalkar; düzenleme kendiliğinden yeni istek üretmez; alan
boşaltılınca hüküm geri gelmez ve “Doğrula” kapalıdır; (2) doğrulama uçuşta
iken metin değişirse geç yanıt yeni metnin hükmü gibi yazılmaz, kilit açılır ve
yeni metin kendi isteğiyle doğrulanır; (3) doğrulama uçuşta iken başka emsal
seçilirse eski emsalin hükmü yeni emsalin (boş) alanında görünmez.

**Ölçülen kusurlar — ham koşu (düzeltme öncesi bileşen): 3 failed | 15 passed.**
- **Bayat hüküm + yanlış atıf (asıl kayıt):** alıntı alanı her değiştiğinde
  `verification` silinmiyordu. Kullanıcı yeni bir cümle yazdığında ekranda
  **önceki cümlenin yeşil “birebir bulundu”** satırı ve “Atıf alanına taşı”
  düğmesi kalıyordu; düğme, **doğrulanmamış** yeni metnin hükmünü atıf
  kontrolünün `quote_match` alanına yazabiliyordu.
- **Geç yanıt yeni metne yazılıyordu:** `verifyQuote` yanıtı istek anındaki
  metne bağlamıyordu. İstek askıdayken metin değişince dönen hüküm yeni metnin
  altında “güncel” gibi görünüyordu (yanlış alıntıya atıf taşıma riski).
- **Emsal değişiminde eski hüküm (INV-05):** seçim değişince `verification`
  sıfırlanıyordu ama uçuştaki yanıt sonradan yazıldığı için **önceki emsalin
  hükmü** yeni emsalin alıntı alanında beliriyordu (alan boşken bile).

**Düzeltme (`Precedents.tsx` +24/−5):** `quoteEdit` (her metin/emsal
değişiminde artar) ve `quoteReq` (her doğrulama isteğinde artar) sayaçları;
metin `onChange`’i `setVerification(null)` + sayaç artışı yapar; emsal değişimi
de sayacı artırır; yanıt yalnız **en son istek** ve **aynı metin** için yazılır;
kilidi yalnız en son istek açar. Hata bildirimi metin düzenlenince silinmez
(gerçekleşmiş bir denemenin bildirimi; sonraki doğrulama siler).

**Kapı kanıtı (3 mutasyon; her biri kendi testini düşürdü; geri alma sha256
`921fcb75…d33b0` birebir):** M1 `onChange`’deki `setVerification(null)` →
1 kırmızı; M2 yanıt yazımındaki `edit` kapısı → 2 kırmızı (metin + emsal
mutasyonu); M3 emsal değişimindeki `quoteEdit` artışı → 1 kırmızı. **Dürüst:**
ilk denemede M3 yeşil kaldı — test 3 yeni emsalde alanı doldurduğu için
`onChange` sayacı zaten artıyordu; test, alanı **boş bırakıp** yanıtı `act` ile
akıtacak şekilde düzeltildi, M3 de kırmızı verdi.

**Ölçüm:** `tsc --noEmit` temiz · `vitest` **801/801** (55 dosya; 798 → +3) ·
`pnpm build` temiz (**575,01 kB**, `index-N8N1uwex.js`, gzip **154,88 kB**).

**Dürüst sınırlar:** jsdom **tarayıcı değil** — CSS, gerçek Tauri penceresi,
gerçek `invoke`, yazma hızı ve **görsel QA yok**; `api` mock’lu olduğu için
`verify_precedent_quote` SQL’i ve dört katmanlı eşleştirme **koşmaz**. Hüküm
metinle (sayaçlarla) bağlanır, karakter aralığıyla değil; aynı metni yeniden
yazmak hükmü tazeler (yeniden “Doğrula” gerekir). Kapsam dışı: kopyala/yapıştır
ile metin değişimi (aynı `onChange`), IME, klavye, Windows.

## Türetilmiş okumalar seçim nesline bağlanır (2026-11-03)

Emsal ekranı 1497 satırdı ve 18 testi yalnız **kütüphane/künye/izin/atıf**
kararlarını ölçüyordu; türetilmiş okumaların **hangi emsale/dosyaya/sürüme**
yazıldığı ölçülmemişti. Yeni `describe` 15 test ekledi (18 → 33).

**Ölçülen kusurlar — ham koşu (düzeltme öncesi bileşen): 10 failed | 18 passed.**

- **Geç yanıt yeni seçimin verisini eziyordu (dört okuma, tek kök):** notlar,
  sürümler, künye ve **koşul kaydı** istekleri yalnız `selected` üzerinden
  yazıyordu, nesil kapısı yoktu. A seçilip B'ye geçildiğinde A'nın geç yanıtı
  B'nin altında çiziliyor; **koşul formu A'nın izin kaydıyla doluyor** ve
  “Koşulu kaydet” o kaydı **B'ye** yazabiliyordu (rozet/kapsam yalanı).
- **Belge listesi (dosya):** geç yanıt `docs` + `versionId`'yi eziyor →
  “Kontrolü kaydet” **eski dosyanın** belge sürümüne yazıyordu (INV-05,
  yalnız görsel değil **kapsam** ihlali).
- **Kasadan aktarım zinciri (iki halka):** geç gelen kaynak dosya listesi
  `srcDocId`'yi, geç gelen sürüm listesi `srcVersionId`'yi eziyor →
  `precedentTextFromDocument` **başka dosyanın belgesinden** metin alabiliyordu
  (kaynak izlenebilirliği — F12'nin çekirdek iddiası).
- **Atıf kontrol listesi:** eski sürümün kontrolleri yeni sürümün altında
  görünüyordu.
- **Anlam bağlamı:** A kontrolünün bağlamı B'nin panelinde “B'nin alıntısı”
  gibi çiziliyordu (hüküm yanlış metne bakılarak verilir).
- **Yazma sonrası tazelemeler (beş yol):** not, tam metin, aktarım, koşul ve
  anlam hükmü yanıtları seçim değiştikten sonra yeni emsalin kartlarını
  yazıyordu; not yazımı ayrıca **uçuşta yazılan yeni metni** siliyordu.

**Düzeltme (`Precedents.tsx` +160/−58):** altı kimlik ref'i (`selectedRef`,
`caseRef`, `srcCaseRef`, `srcDocRef`, `versionRef`, `meaningForRef`) + iki yeni
sayaç (`meaningSeq`, `citationRef`; `quoteReq` zaten vardı); her okuma yanıtı
**yalnız kendi kimliği hâlâ seçiliyse** yazar (hata yolu dâhil), her yazma
sonrası tazeleme aynı kapıdan geçer; anlam paneli sıra + açık kimlik kapısı
taşır; `addCheck` yalnız kullanıcının yazdığı metin **değişmediyse** alanı
temizler.

**Kapı kanıtı (16 mutasyon; her biri `1 failed | 32 passed`, geri alma sha256
`0b7a07f69e93…9cca43` birebir):** M1–M4 dört seçim okuması, M5 belge listesi,
M6–M7 aktarım zinciri, M8 kontrol listesi, M9 anlam bağlamı, M10–M11 not
tazeleme + taslak koruma, M12 atıf metni koruma, M13 anlam hükmü tazeleme,
M14 aktarım sonucu, M15 koşul formu, M16 tam metin yanıtı.

**Ölçüm:** `tsc --noEmit` temiz · `vitest` **856/856** (57 dosya; 841 → +15) ·
`npm run build` temiz (**577,71 kB**, `index-Bdwv-vK5.js`, gzip **155,74 kB**).

**Dürüst sınırlar:** jsdom **tarayıcı değil** — CSS, gerçek Tauri penceresi,
gerçek `invoke` ve **görsel QA yok**; `api` mock'lu olduğu için
`precedent_note_list`, `precedent_terms_get/set`, `document_list`,
`precedent_text_from_document`, `citation_check_list`, `citation_context` SQL'i
ve Rust **koşmaz**. Kapılar **kimlik** karşılaştırır (nesil sayacı değil): aynı
emset yeniden seçilirse eski istek ayırt edilmez (pratikte aynı veri döner).
Not besteci alanları (`n-sim`/`n-dist`/`n-conc`) emsal değişiminde
**temizlenmez** — kullanıcı girdisi korunur; A için yazılan metin B'de duruyorsa
kullanıcı görür (sessiz yazım yok), ama bu bir **açık kayıt**tır.
`addFullText` uçuşta aynı emsalde yazılan ek metni temizler (ölçülmedi).
Kapsam dışı: klavye, Windows, gerçek zamanlama.

## Emsal alıntısı kopyalama kendi sonucuna bağlanır (2026-11-03)

Kütüphane panelindeki “Alıntıyı kopyala” yolu bugüne dek **hiç ölçülmemişti**:
`copySnippet` panoya yazıyor, düğme “Kopyalandı” oluyordu; etiketin **hangi**
sonuca ait olduğu, yeni aramada taşınıp taşınmadığı ve uçuştaki yanıtların
nereye yazıldığı ölçülmemişti. Lib testleri (`search-scope`,
`i18n-bindings`) yalnız kopyalanacak **metni** doğruluyordu.

**Ölçülen kusurlar — ham koşu (düzeltme öncesi bileşen): 7 failed | 23 passed
(30 test).**

- **Bayat etiket:** `copiedHit` yalnız kapsam değişiminde temizleniyordu; yeni
  kütüphane aramasında aynı sürüm yine “Kopyalandı” görünüyordu — oysa o kopya
  **önceki** sonuç kümesinindi.
- **Geç yanıt:** kopya uçuşta iken yeni arama başlarsa, dönen kopya **yeni**
  sonuç kümesinin etiketini yazıyordu.
- **Sıra:** iki sonuca hızlı kopyada geç çözülen **ilk** kopya, son tıklananın
  etiketini eziyordu (pano ikinci metni taşırken etiket birincide kalıyordu).
- **Bayat yeşil:** düşen kopya önceki “Kopyalandı” satırını bırakıyordu; kırmızı
  `E_CLIPBOARD` ile yeşil etiket aynı anda ekranda duruyordu.
- **Geç hata (iki bağlam):** kapsam değişince ya da yeni arama başlayınca düşen
  kopya, o bağlama `E_CLIPBOARD` yazıyordu (dosya kapsamında kopyalama
  yapılmadığı hâlde clipboard hatası).

**Düzeltme (`Search.tsx` +16/−3):** tek `copySeq` sayacı; kopya denemesi
başında etiket kaldırılır (`setCopiedHit("")`), yalnız **en son** deneme yazar
(başarı ve hata yolu); yeni kütüphane araması ve kapsam değişimi sayacı artırır —
geç yanıt ne etiketi ne de aramanın hatasını yazar. Arama başında `copiedHit`
temizliği ayrıca yapılır.

**Test (`screens/Search.test.tsx` +283; yeni `describe`: 10 test; 20 → 30):**
`navigator.clipboard.writeText` testten kurulur (jsdom panosu yok). Sabitlenen:
panoya sonucun **tam** alıntısı gider (`precedentSnippetForCopy`) ve etiket
yalnız o karta konur; pano reddederse `E_CLIPBOARD` görünür, “Kopyalandı”
yazılmaz; başarılı kopya bayat hatayı siler; yeni arama eski etiketi bırakmaz;
uçuştaki kopyanın **başarısı** ve **hatası** yeni sonuç kümesine yazılmaz;
kapsam değişiminde geç hata öteki kapsama yazılmaz; iki hızlı kopyada son
tıklanan kazanır; düşen kopya önceki yeşili kaldırır; kopya sürerken düşen arama
hatası kopya başarısıyla silinmez.

**Kapı kanıtı (6 mutasyon; her biri en az bir testi düşürdü; geri alma sha256
`493ede78601f…7153d` birebir):** M1 arama başında etiket/kopya nesli temizliği
(**4** test), M2 başarı yolundaki sıra kapısı (**3**), M3 deneme başında eski
etiketi kaldırma (1), M4 başarılı kopyanın bayat hatayı silmesi (1), M5 hata
yolundaki sıra kapısı (**2**), M6 kapsam değişiminde kopya nesli artışı (1).
**Dürüst:** ilk yazımda ayrıca bir `searchAt === searchSeq.current` kapısı
denendi; mutasyonla **ölçülemedi** (her arama `copySeq`yi zaten artırdığı için
ölü koddu) → koddan çıkarıldı, yedekli kapı bırakılmadı.

**Ölçüm:** `tsc --noEmit` temiz · `vitest` **904/904** (59 dosya; 894 → +10) ·
`pnpm build` temiz (**578,40 kB**, `index-B3CTekXV.js`, gzip **155,97 kB**).
rustfmt iki manifestte fark üretmedi (Rust değişmedi).

**Dürüst sınırlar:** jsdom **tarayıcı değil** — gerçek pano izni, gerçek Tauri
penceresi ve **görsel QA yok**; pano sözleşmesi mock'ludur. Etiket bir
**bildirim** gibi kalıcıdır: zamanlayıcıyla kendiliğinden silinmez, yalnız yeni
deneme/arama/kapsam değişimi temizler. Snippet'i boş (tam metni olmayan) kayıtta
“Alıntıyı kopyala” künye + boş alıntı satırı yazar; kayıt **açık** bırakıldı
(metinsiz kayıt aramada künyeyle görünebilir). Kapsam dışı: klavye, Windows,
gerçek zamanlama.


## Korpus aktarımı ve anlam hükmü: kalan ölçülmemiş yollar (2026-11-04)

`Precedents` ekranının son iki ölçülmemiş yolu kapatıldı: **korpus dışa
aktarma** (izin kapsamına bağlı, dosyaya yazan işlem) ve **anlam hükmü**
(kasaya yazılan hukuki karar). Mevcut 33 test korpusun *kapısını* ve hükmün
*bağlamını* ölçüyordu; ikisinin de **uçuş** davranışı boştu.

**Ölçülen kusurlar — ham koşu (düzeltme öncesi bileşen): 4 failed | 2 passed |
33 skipped (7 yeni test).**

- **Bayat yeşil sonuç (izin kapsamı yalanı):** çekirdeğin
  `CorpusExportResult`u hangi kiple yazıldığını **taşımıyor** (kip alanı yok);
  arayüz de sonucu kip değişiminde temizlemiyordu. “İzinli” kiple yapılan
  aktarımın yeşil satırı (“N emsal dışa aktarıldı · sha256 …”) “Tüm korpus”
  kipine geçildikten sonra ekranda kalıyor, **tüm korpusun sayısı** sanılıyordu
  — izin/dağıtım kapsamı hakkında yanlış hüküm.
- **Uçuşta kaydırılabilen kapsam:** kip seçici `corpusBusy` ile kilitli
  değildi; dışa aktarma sürerken kapsam değiştirilebiliyordu.
- **Hukuki kararda çift yazma:** anlam hükmünün üç düğmesinde **hiç** uçuş
  kilidi yoktu (`disabled` yok). Çift tık iki `citationMeaningReview` yazısı
  gönderiyordu; iki farklı karar hızlı tıklanırsa sıra çekirdeğin kabul ettiği
  son sözü belirliyordu.
- **İki yerel pencere:** toplu içe alma dosya seçicisi kendi uçuşunda kilitli
  değildi (`bulkBusy` yalnız *içe aktarma* uçuşunu tutuyor); çift tık iki
  pencere açıyor, ikinci seçim birincinin seçimini eziyordu.

**Düzeltme (`Precedents.tsx` +35/−6):** kip `onChange`inde `setCorpusResult(null)`
ve seçicide `disabled={corpusBusy}`; `reviewBusy` tek uçuş bayrağı + üç karar
düğmesinde `disabled`; `pickBusy` bayrağı iki seçici düğmede `disabled` ve
`finally`de bırakılır. Dışa aktarmanın kipi **render değerinden** okunur
(pencere açıkken kip kaydırılsa bile dosya, düğmeye basıldığı anda görünen
kiple yazılır — bu bir kapanış garantisi, ayrı `ref` gerekmedi).

**Test (`screens/Precedents.test.tsx` +194; yeni `describe`: 7 test; 33 → 40):**
kip değişiminde sonuç satırı kalkar; uçuşta seçici + düğme kapalı ve istek ilk
kiple gider; pencere açıkken kip değişse de istek tıklama anındaki kiple gider;
düşen aktarım önceki yeşili bırakmaz (gerçek `E_IO` yazılır); hükümde çift tık
tek yazma + üç düğme uçuşta kapalı; düşen hüküm panel + gerekçe metnini korur,
düğmeler yeniden açılır; seçicide çift tık tek pencere açar.

**Kapı kanıtı (8 mutasyon; her biri en az bir testi düşürdü — 1 kırmızı; geri
alma sha256 `842aabcf0635…889985c` birebir):** M1 kip değişiminde sonuç
temizliği, M2 uçuşta seçici kilidi, M3 üç karar düğmesinin kilidi, M4 hüküm
uçuş bayrağı, M5 seçici düğme kilidi, M6 seçici uçuş bayrağı, M7 aktarma
başında sonuç temizliği, M8 hüküm sonrası kilit bırakma. **Dürüst:** ilk
mutasyon koşusu mutasyonları **biriktirdi** (6/9 okundu, son iki ölçüm
kirlendi) → betik her mutasyonu temiz dosyaya uygulayacak şekilde düzeltildi
ve 8/8 yeniden ölçüldü. Ayrıca üç aday kapı (pencere açıkken kipin `const`a
alınması, hüküm ve seçici için `ref` yeniden giriş kapıları) **tek başına
mutasyonla ölçülemedi** (kapanış zaten render değerini, React da `disabled`
düğmede tıklamayı tutuyor) → **koddan çıkarıldı**, yedekli kapı bırakılmadı.

**Ölçüm:** `tsc --noEmit` temiz · `vitest` **951/951** (60 dosya; 944 → +7) ·
`npm run build` temiz (**579,69 kB**, `index-DKjN0MM4.js`, gzip **156,27 kB**).
Rust değişmedi; rustfmt iki manifestte `--check` temiz.

**Dürüst sınırlar:** jsdom **tarayıcı değil** — gerçek Tauri penceresi, gerçek
yerel dosya pencereleri ve **görsel QA yok**; `api` ve `@tauri-apps/plugin-dialog`
mock'ludur, `precedent_corpus_export` / `citation_meaning_review` SQL'i ve Rust
**koşmaz**. Çift tık kapısı `disabled` üzerinden ölçülür (React disabled
düğmede `onClick` üretmez); gerçek işaretçi çift tıklaması ve zamanlaması
ölçülmedi. `reviewBusy` tek bayraktır: tek panel açık olduğu için sayaç
gerekmedi. Korpus sonucu hâlâ **kip taşımıyor** — kip değişimi satırı temizler,
ama aynı kip içinde iki farklı aktarım ayırt edilmez (açık kayıt).
`exportCorpus` sonrası `loadCoverage()` düşerse yeşil satır **ve** kırmızı hata
birlikte görünür (ikisi de doğru: dosya yazıldı, kapsam okunamadı) — kabul
edildi.

## F12-T15 genişletmesi — emsal yazma yolları: taslak koruması, geç hata ve kopya etiketi (2026-11-04)

`Precedents` ekranının (1686 satır, 50 test) kalan **yazma uçuşları** ölçüldü:
emsal oluşturma, kullanım notu, tam metin, kullanım koşulu, atıf kontrolü ve
anlam hükmü. Önceki turlar alıntı doğrulamayı, korpus aktarımını ve seçim
neslini kapatmıştı; bu turda **yanıt beklerken forma yazılan metin** ve **eski
sürümün geç hatası** hiç ölçülmemişti.

**Ölçülen kusurlar (düzeltme öncesi bileşende 9/9 kırmızı, mevcut 40 test yeşil):**

- **Sessiz kayıp (dört yol):** oluşturma başarısı `setDraft(emptyDraft())` ile
  formu kapatıp uçuşta yazılan yeni künyeyi siliyordu; not kaydı üç alanı,
  tam metin kaydı `setFullText("")` ile alanı, koşul kaydı sunucudan gelen
  değerlerle dört alanı koşulsuz eziyordu.
- **Geç hata (iki yol):** `citationCheckCreate` ve `citationMeaningReview`
  hataları sürüm kapısı taşımıyordu → eski belge sürümünün `E_DB`'si yeni
  sürümün/dosyanın altında görünüyordu.
- **Kopya etiketi (üç yol):** künye kopyası seçim nesli taşımıyordu (başka
  emsal seçilince geç başarı yeni künyeye "Kopyalandı" yazıyordu); düşen kopya
  önceki yeşil etiketi bırakıyordu; künye tazelenince (tam metin ekleme) etiket
  ekranda kalıyordu.

**Düzeltme (`Precedents.tsx` +85/−21):** modül düzeyinde `sameDraft()`; dört
yazma yanıtı gönderilen değere bağlandı (`setDraft`, üç not alanı,
`setFullText`, dört koşul alanı yalnız değişmemişse yazılır);
`citationCheckCreate`/`citationMeaningReview` hata yolları `versionRef`
kapısına alındı; `copySeq` nesil sayacı + `bibliography` effect'i (kopya
etiketi istek anındaki künyeye bağlı, künye tazelenince düşer).

**Testler (`Precedents.test.tsx` 40 → 50, +10):** yeni describe;
`deferredWithReject<T>()`, `BIB2`. Sabitlenenler: dört taslak koruması, iki geç
hata kapısı, üç kopya etiketi kapısı + düşen kopyanın yeşili kaldırması.

**Ham koşu (düzeltme öncesi bileşen, o günkü 49 test): 9 failed | 40 passed** —
dokuzu da gerçek kusur; mevcut 40 test düzeltme öncesinde de yeşildi. Onuncu
test (uçuştaki kopya **hatası** yeni emsale yazılmaz) düzeltmeden **sonra**
eklendi; kapısı yalnız M10 mutasyonuyla ölçüldü (düzeltme öncesi koşuda yoktu).

**Kapı kanıtı (10/10 tek kapı mutasyonu kırmızı; geri yükleme sha256
`b567866b7f980fc29e8dbc2f9a5159e4b255c04f2149f77700b5f122f1cf4732` birebir):**
M1 oluşturma taslağı (1), M2 not alanları (1), M3 tam metin (1), M4 koşul
alanları (1), M5 atıf kontrolü hatası (1), M6 anlam hükmü hatası (1), M7 kopya
başarı nesli (1), M8 kopya başında etiket temizliği (1), M9 künye tazeleme
effect'i (**3**), M10 kopya hata nesli (1).

**Ölçüm:** `tsc --noEmit` temiz · `vitest` **1043/1043** (60 dosya; 1033 → +10) ·
`npm run build` temiz (**584,30 kB**, `index-C5DATuH7.js`, gzip **157,65 kB**;
CSS `index-CPW4QqlF.css`). Rust değişmedi; rustfmt gerekmedi (Rust dosyası yok).

**Commit/CI (ölçüldü):** kod `fa84763` (2 dosya, +388/−21) → **`41881781105`
7/7 YEŞİL** (`arayüz` **60 dosya / 1043 test**, aynı paket `index-C5DATuH7.js`
584,30 kB / gzip 157,65 kB → yerel/CI **birebir**). `HEAD == origin/main`,
ağaç temiz.

**Dürüst sınırlar:** jsdom **tarayıcı değil** — gerçek Tauri penceresi, gerçek
pano izni, gerçek işaretçi tıklaması ve **görsel QA yok**; `api` mock'lu olduğu
için `precedent_*` ve `citation_*` SQL'i/Rust tarafı **koşmaz**. Taslak koruması
**arayüz sezgisi**: alan metni gönderilen değerle karşılaştırılır; kullanıcı aynı
metni yeniden yazdıysa temizlenir (anlam farkı yok). Kopya nesli **arayüz
düzeyinde**; doğrudan IPC bu kapıyı atlar. `busy` tek bayrak: bu ekranda farklı
yazmalar paralel başlamaz (düğmeler kapalı).

**Açık kayıt:** (a) not/tam metin/koşul yanıtı düşerse uçuşta yazılan metin
korunur ama kaydedilmemiş olabilir (hata görünür, kullanıcı yeniden dener);
(b) aynı künye metni yeniden yazıldıysa "değişmedi" sayılır ve alan temizlenir
(bilinçli); (c) görsel QA + gerçek Tauri penceresi **insan bekliyor**.

## F12-T14e — alıntı denetimi uçuşta girdi değişirse bayat hüküm yazılmaz (2026-11-13)

**Ölçülen kusur (düzeltme öncesi bileşen, dört yeni test):** Review ekranındaki
“Alıntıları denetle” isteği uçuşta iken kullanıcı **metni** düzenlerse hüküm
temizleniyordu (`setQuoteCheck(null)`) ama **uçuştaki yanıt** geldiğinde yalnız
dosya kapısı (`caseRef`) aranıyordu. Aynı dosyada metin değişmiş olsa da yanıt
yazılıyor, eski metnin hükmü **yeni metnin altında** beliriyordu. Sonuç yalnız
görsel değil: o hükümdeki “Kaynağa bağla” düğmesi **eski alıntının** çapasını
bağlıyor, yani delil ekrandaki metne değil başka bir alıntıya işaret ediyordu
(INV-05). Aynı boşluk **kapsam** (belge) ve **kaynak iddia** seçimlerinde de
vardı; düşen isteğin hatası da yeni metnin altında kırmızı satır bırakıyordu.

**Yazılan (`screens/Review.tsx`):** yeni `quoteCheckSeq` — denetimin **girdisi**
nesil taşır; başarı **ve** hata yolları kendi neslini karşılaştırır
(`caseRef` yalnız dosyayı kapsar). Üç girdi yolu (metin, kapsam, kaynak iddia)
tek yardımcıdan geçer: `invalidateQuoteCheck()` temizliği yapar **ve** nesli
artırır. Yazma kilidi `quoteSeq` ayrı tutuldu: bir “Kaynağa bağla” işlemi
uçuştaki denetimi sessizce düşürmemeli. Denetim düğmesi hâlâ `quoteBusy` ile
kapalı olduğundan **aynı dosyada iki denetim aynı anda uçuşta olamaz**; kusur
tek istek + girdi değişimiyle üretildi.

**Testler (`Review.test.tsx` 43 → 47, +4):** uçuşta metin değişimi (başarı
kapısı), uçuşta metin değişimi (hata kapısı), uçuşta kapsam değişimi, uçuşta
kaynak iddia değişimi. **Ham koşu:** düzeltme öncesi bileşenle
**4 failed | 43 passed**; düzeltmeyle **47/47**. Tam vitest yerel **66 dosya /
1423 test** (CI 1415 — fark ağaçtaki başka ajanın commit'siz testleri),
`tsc --noEmit` temiz, `npm run build` temiz.

**Kapı kanıtı (gerçek koşular; betik `scratch/dim-t12-gates.py`, her mutasyon
tek başına, `try/finally` + sha256 birebir — `Review.tsx 35369b98…`):**
**5/5 KIRMIZI, taban 47/47 yeşilken** — M1 geçersiz kılma nesli artmaz (4 test) ·
M2 başarı kapısı yalnız dosyaya bakar (3) · M3 hata kapısı yalnız dosyaya bakar
(1) · M4 kapsam değişimi geçersiz kılmaz (1) · M5 kaynak iddia değişimi geçersiz
kılmaz (1).

**CI (ölçüldü):** kod `351b352` → run `43316540150` **10/10 YEŞİL** (ilk koşu):
`arayüz` **66 dosya / 1415 test**, paket `index-BEc6nbia.js` **690,19 kB** /
gzip **184,10 kB**; `dim-storage` **562** (macos-15, 274,80 s); diğer sekiz iş
yeşil.

**Dürüst sınırlar:** (a) kapı **arayüz düzeyindedir** — doğrudan IPC bu kapıyı
atlar; çekirdek `check_in_text_quotes` zaten durumsuzdur (her istek kendi
girdisini taşır), kusur ekranın bayat yanıtı yazmasıydı. (b) Aynı metin/kapsamla
**yeniden** denetim yeni nesil açar ve eskisini düşürür; bu bilinçli (son istek
kazanır). (c) Uçuşta “Kaynağa bağla” + aynı anda ikinci denetim: çapa çekirdekte
gerçekten yazılır ama rapor kimliği değiştiği için **rozet ve kaynak listesi
güncellenmez** (INV-05 kapısı bilinçli; çapanın ekranda görünmesi **açık kayıt**).
(d) jsdom tarayıcı değil — gerçek Tauri penceresi, gerçek tıklama ve **görsel QA
insan bekliyor**; `api` mock'lu olduğu için `in_text_quote_check` SQL'i koşmaz.

## F12-T14f — uçuşta bağlanan çapa ekranda görünür, rozet yanlış alıntıya bağlanmaz (2026-11-13)

T14e'nin **açık kaydı** kapatıldı. Eski kayıt “uçuşta ‘Kaynağa bağla’ + aynı anda
ikinci denetim” diyordu; ölçüm kaydı düzeltti: denetim düğmesi `quoteBusy` ile
kapalı olduğu için **uçuştaki bağlama sırasında ikinci denetim başlatılamaz**.
Gerçek yol **girdi değişimidir** (metin kutusu, kapsam seçicisi, kaynak iddia
seçicisi — üçü de `quoteBusy`den bağımsız).

**Ölçülen kusur (düzeltme öncesi bileşende kırmızı):** `bindQuote` başarısı **tek**
kapının arkasındaydı: `caseRef.current !== asked || quoteRef.current !== captured`.
Girdi uçuşta değişince hüküm temizleniyor (`setQuoteCheck(null)`), dolayısıyla
yanıt geldiğinde kimlik tutmuyor ve **her iki liste de** yazılmıyordu. Oysa çapa
çekirdekte **gerçekten yazılmıştı** (dosyaya ait bir kanıt). Sonuç: kaynak
listesinde görünmeyen bir çapa, hiçbir bildirim yok — kullanıcı tıklamanın
başarısız olduğunu sanıp yeniden tıklıyor ve **ikinci** çapa üretiyor (aynı
alıntıya iki kanıt, biri görünmez). Sessiz başarı, sessiz hatadan daha pahalıydı.

**Yazılan (`screens/Review.tsx`, +34/−5):** kapı ikiye ayrıldı.
- **Dosya kapısı** (`caseRef !== asked`) aynen durur: başka dosyanın listesine
  hiçbir şey yazılmaz (öteki yazma yollarıyla aynı kural).
- Aynı dosyada `setAnchors` **her zaman** çalışır (çapa dosyaya aittir; kimlikle
  tekilleştirilir), **rozet** ise yalnız hüküm kimliği (`quoteRef === captured`)
  aynıysa bağlanır — değişmiş hükme rozet bağlamak INV-05'i çiğnerdi.
- Rozet bağlanamadığında yeni `quoteBindNotice` (rol `status`) yazılır:
  “Çapa yazıldı · {id} — alıntı listesi bu sırada değişti, bu yüzden rozete
  bağlanmadı; çapa kaynak listesinde.” Bildirim **hüküm bloğunun dışında**
  çizilir: girdi değiştiğinde o blok ekranda olmayabilir.
- Bildirimin ömrü bilinçli: **yeni denetimde**, aynı hükme **başarılı**
  bağlamada ve **dosya değişiminde** düşer; **girdi değişiminde düşmez** — cümle
  geçmişte kalmış bir yazmayı anlatır, sonraki tuş vuruşuyla yok olursa
  kullanıcı yazıldığını bir daha göremez.

**Testler (`Review.test.tsx` 47 → 50, +3):** uçuşta metin değişimi → çapa kaynak
listesinde + rozet yok + bildirim var; girdi değişmeden bağlama → rozet var,
bildirim yok; yeni denetim → bildirim düşer.

**Kapı kanıtı (gerçek koşular; betik `scratch/dim-t14f-gates.py`, her mutasyon tek
başına, `try/finally` + sha256 birebir — `Review.tsx 1e3a338c…`):** **6/6 KIRMIZI,
taban 50/50 yeşilken** — M1 çapa listesi hüküm kapısının arkasında · M2 bildirim
hiç yazılmaz · M3 yeni denetim bildirimi temizlemez · M4 rozet bağlanırken de
bildirim yazılır · M5 hüküm kimliği kapısı yok (rozet **değişmiş** hükme bağlanır,
INV-05) · M6 dosya kapısı yok (eski dosyanın çapası yeni dosyanın listesine
yazılır; bunu **mevcut** test yakalıyor).

**CI (ölçüldü):** kod `af0612c` → run `43328561678` **10/10 YEŞİL** (ilk koşu;
`arayüz` **66 dosya / 1418 test**, paket `index-BvT1Pd_d.js` **690,59 kB** / gzip
**184,26 kB**; `dim-storage` **562** hem `macos-15` 251,76 s hem `ubuntu-latest`
402,59 s — **birebir**; diğer sekiz iş yeşil).

**Dürüst sınırlar:** (a) kapı **arayüz düzeyinde**; doğrudan IPC bu kapıyı atlar
(çekirdek `anchorCreate` zaten dosya kapsamlı). (b) Aynı metinle **yeniden**
denetim rozeti düşürür: çapa kaynak listesinde kalır ama rozet yeni hükme
bağlanmaz (rozet hüküm kimliğine bağlı — bilinçli; “aynı alıntı metni” eşleştirmesi
yapılmaz). (c) Bildirim **tek satırlık** bir bilgi; tıklayıp çapayı gösterme,
rozeti elle bağlama gibi bir eylem yok. (d) Aynı çapayı **ikinci kez** bağlamayı
engelleyen bir çekirdek kapısı yok — bildirim yalnız kullanıcıyı uyarır; gerçek
tekilleştirme (`exactQuote` + aralık) ayrı iş. (e) jsdom tarayıcı değil; gerçek
Tauri penceresi, gerçek tıklama ve **görsel QA insan bekliyor**.

## F12-T14g — çapa kimliği çekirdekte doğrulanır: aynı kanıt iki kez yazılmaz, sürüm/koşu çelişkisi reddedilir (2026-11-13)

T14f'nin dürüst sınırı (d) — “aynı çapayı ikinci kez bağlamayı engelleyen bir
çekirdek kapısı yok; gerçek tekilleştirme ayrı iş” — kapandı. Ölçüm üç kusur
gösterdi (ikisi yeni):

1. **Kopya çapa:** `create_anchor` her çağrıda yeni satır açıyordu. Aynı kanıt
   (aynı segment + aralık + alıntı) ikinci kez bağlanınca `source_anchors`ta
   ikinci satır oluşuyordu; iki tıklama iki kaynak satırı. Tekilleştirme yalnız
   `ai.rs::ensure_anchor` içinde — yani **AI adayı yolunda** — vardı; çekirdeğin
   kendi kapısı değildi (ikinci uygulama, `segment_id` sorgusu).
2. **Sürüm çelişkisi:** `create_anchor` segmentin dosyasını (`case_id`) ve
   ayrıştırma koşusunu (`parse_run_id`) doğruluyor, ama `document_version_id`yi
   **okumuyordu**. v1 adına yazılan çapa, v2'nin koşusundaki segmente işaret
   edebiliyordu; `locate_anchor`/`rebind_*` sürümü bu alandan okur → “kaynağa
   git” yanlış sürümü açardı. Sürüm, çağırandan gelen **doğrulanmamış bir
   iddiaydı** (M3 mutasyonu bu davranışı yeniden üretir).
3. **Bayat bağlam (aynı sınıf):** `rebind_anchor` satırı yeni konuma taşıyor ama
   `prefix`/`suffix`i **tazelemiyordu**; `Notes` görünümü kanıtın çevresini bu
   alanlardan yazdığı için yeniden bağlanmış çapa **eski konumun metnini**
   gösterebiliyordu. Tekilleştirme rebound satırını yeniden kullandığı için bu
   boşluk kapatılmadan bırakılamazdı.

**Yazılan (çekirdek, `crates/storage/src/anchors.rs`):**
- `segment_scope(segment_id)` — segmenti dosya + ayrıştırma koşusu + **koşunun
  belge sürümü** ile tek sorguda çözer (`JOIN parse_runs pr ON
  pr.id=s.parse_run_id AND pr.case_id=s.case_id`). `create_anchor` ve
  `rebind_anchor` aynı çözümü kullanır: iki kopya SQL tek kaynağa indi,
  sürüm/koşu çelişkisi iki yolda da aynı kapıdan geçer.
- `create_anchor`: kapsam üçlüsü (dosya, koşu, sürüm) tutmazsa `E_NOT_FOUND`.
- **Tekilleştirme:** alıntı doğrulandıktan **sonra** aynı (dosya, sürüm, koşu,
  segment, aralık, alıntı) `active`/`rebound` çapa aranır; varsa **o satır döner**
  (yeni `INSERT` yok, yeni `create` denetim kaydı yok). Doğrulamadan önce
  bakılmaz: geçersiz istek var olan kayda dönemez. Farklı iddia/işaret/not aynı
  çapayı paylaşır — `source_anchor_ids`/`evidence_links` bunun için çokludur.
- `rebind_anchor`: bağlam (`prefix`/`suffix`) **yeni konumdan** yeniden üretilip
  yazılır.
- `ai.rs::ensure_anchor`: kendi kopya sorgusu silindi; `create_anchor`ı çağırır
  (kimlik ve tekilleştirme tek yerde).

**Yazılan (arayüz):** `review.bindKeptNote` metni “Çapa yazıldı” → “Çapa
kayıtlı” (aynı kanıt zaten varsa “yazıldı” demek yalan olurdu); `Review.tsx`
yorumu aynı gerçeğe çekildi. Davranış değişmedi: liste kimlikle tekilleştirilir,
rozet hüküm kimliğine bağlanır.

**Testler (güncel kodla):** `anchors::tests` **13 → 19** (+6: aynı kanıt tek
satır + tek `create` denetimi · aynı alıntı iki segmentte iki ayrı çapa · sürüm
çelişkisi reddedilir + doğru sürüm yazılır · aynı sürümün iki koşusu — koşu
çelişkisi reddedilir · rebound çapa yeni konumunda yeniden kullanılır · yeniden
bağlama bağlamı tazeler) → `dim-storage --lib` **568** (562 → +6, güncel kodla
354,28 s); tam vitest **66 dosya / 1426** (yerel; T14f'nin +3'ü dâhil), `tsc
--noEmit` temiz; `cargo fmt --all -- --check` temiz; `clippy -p dim-storage
--all-targets -- -D warnings` temiz.

**Kapı kanıtı (gerçek koşular; betik `scratch/dim-t14g-gates.py`, her mutasyon tek
başına, `try/finally` + sha256 birebir — `anchors.rs 253c9d75…`):** **6/6 KIRMIZI,
taban 19/19 yeşilken** — M1 tekilleştirme kapısı kapanır (2 test) · M2 segment
ayrımı yok sayılır (başka segmentteki aynı alıntı çalınır) · M3 sürüm çelişkisi
kabul edilir · M4 koşu çelişkisi kabul edilir · M5 dosya kapsamı düşer (mevcut
test) · M6 yeniden bağlama eski bağlamı taşır. **Dürüst (kendi hatam, iki ölçüm
hatası):** (1) ilk betikte M1 deseni **2 kez** eşleşti — `list_anchors` da aynı
status filtresini taşıyor; desen tekilleştirme sorgusuna özgü bağlamla
daraltıldı. (2) M4 **YEŞİL** kaldı: ilk koşu testi sürüm çelişkisiyle
üretilmişti, sürüm kapısı koşu kapısını gölgeliyordu → test **aynı sürümün iki
ayrıştırma koşusu** ile yeniden yazıldı (asıl kusur: segment run2'de, iddia
run1); 6/6 yeniden ölçüldü, ilk koşunun 3'ü kanıt sayılmadı.

**CI (ölçüldü):** kod `b15586f` (4 dosya, **+421/−57**) → run `43395760642`
**10/10 YEŞİL** (ilk koşu; `arayüz` **66 dosya / 1418 test**, paket
`index-4FIWsvOh.js` **690,59 kB** / gzip **184,26 kB**; `dim-storage` **568** hem
`macos-15` 268,03 s hem `ubuntu-latest` 674,28 s — **birebir**; diğer sekiz iş
yeşil).

**Dürüst sınırlar:** (a) tekilleştirme **çekirdek sorgusudur**; DB'de benzersizlik
kısıtı yok — şema v30 (kısmi benzersiz indeks) bugünkü kopyaları temizlemeyi
gerektirdiği için alınmadı; doğrudan SQL yazan bir yol kopya üretebilir. (b) Var
olan kopya satırlar **temizlenmez** (listede görünmeye devam eder); birleştirme,
`anchor_id`ye bağlı işaret/not/kanıt satırlarını yeniden işaretlemeyi gerektirir —
ayrı iş. (c) Yeniden kullanımda `created_at` eski kalır → yeniden yüklemede satır
listenin altında görünebilir (oturum içinde başa eklenir). (d) `active`/`rebound`
dışındaki durumlar (`ambiguous`, `unresolved`) yeniden kullanılmaz; bugün bu
durumları yazan kod yok. (e) Tauri komutu (`anchor_create`) ve gerçek pencere
**insan bekliyor**; davranış storage düzeyinde gerçek SQLite ile ölçüldü.
(f) T14f bildirimi artık “kayıtlı” diyor ama **yeni mi yazıldı, var olan mı
kullanıldı** ayrımını ekranda göstermiyor (tek satırlık bilgi) — bilinçli.


## F12-T14h — "kullanılabilir kaynak" tek tanım: yeniden bağlanmış çapa da kanıttır, not kaynağı çekirdekte doğrulanır (2026-11-13)

T14g'nin dürüst sınırları (a) "kopya satırlar temizlenmez" ve (f) "bildirim
yeni/var olan ayrımını göstermiyor" **veri/ürün kararı**; bu tur onlara
dokunmadı. Onun yerine aynı ailede **ölçülebilir üç kusur** kapatıldı. Dilim
F07-T09/T10/T12'nin kaynak bağını da kapsar (not, işaret, yeniden bağlama).

**Tur başında (dürüst):** `HEAD == origin/main` = `eea4c5f`. Ağaçta **başka
ajanın 11 dosyası** (2026-11-07'den beri; `DualReader`, `format*`, `i18n` üç
hunk, `Cases*`, `Precedents*`, `Redaction*`, `app.css`) — dokunulmadı;
`i18n.ts`te yalnız benim iki hunk'ım sahneye alındı (`git show :…i18n.ts |
grep -c parseStatus` → **0**). Disk tur başında **6,3 G**; commit'te `disk-guard`
temiz (repo 2 G → 0, boş 6 G).

**Ölçülen kusur (üç):**

1. **Ekranın sunduğu kaynağı çekirdek reddediyordu.** `list_anchors` çapa
   listesini `active` **ve** `rebound` ile döndürür; Review ekranındaki
   "Kaynağa bağla" seçimi bu listeden beslenir. Ama `anchor_in_case` yalnız
   `anchor_status='active'` sayıyordu → kullanıcı yeniden bağlanmış bir çapayı
   seçip "Bağla"ya bastığında istek **`E_NOT_FOUND`** ile dönüyordu; ekran
   "kaynak yok" diyordu, oysa kaynak listede duruyordu. Aynı sınıf
   `create_text_mark`ta: `anchor_status != "active"` → `E_DB_SETTING`
   (biçim hatası gibi okunuyordu).
2. **"Kullanılabilir çapa" tanımı iki yerde ayrı yazılıydı:** `anchors.rs`
   (liste + `create_anchor` tekilleştirmesi `IN ('active','rebound')`) ile
   `claims.rs`/`marks.rs` (yalnız `active`). İki liste ayrışınca ekran ile
   çekirdek ayrıştı; bunu tutan hiçbir kapı yoktu.
3. **Notun kaynak listesi hiç doğrulanmıyordu.** `notes.source_anchor_ids`
   `create_note`/`update_note` içinde olduğu gibi yazılıyordu: **var olmayan**
   kimlik, **başka dosyanın** çapası ve **doğrulanmamış** (`ambiguous`/
   `unresolved`) çapa kabul ediliyordu; yinelenen kimlik de iki "kaynak"
   olarak kalıyordu. `note_from_selection`'ın kendi dokümanı "doğrulanmamış
   kaynak kimliği notta kalmaz" diyordu — `create_note` bunu garanti etmiyordu
   (INV-02).

**Yazılan (çekirdek):**

- `USABLE_ANCHOR_STATUSES` (`active`, `rebound`) + `anchor_status_is_usable`
  + `usable_status_sql` — **tek kaynak**. `list_anchors`, `create_anchor`
  tekilleştirmesi, `anchor_in_case` ve `create_text_mark` aynı tanımı kullanır;
  sorgular durum listesini elle yazmaz (`format!` ile tek kaynaktan üretilir).
- Yeni hata `E_ANCHOR_NOT_USABLE` ("kaynak doğrulanmış değil; işaret
  bağlanmaz") — `E_DB_SETTING` (istek biçimi) ile aynı cümleye düşmez.
- `validate_note_anchors(case_id, ids)`: yinelenen kimlik **tekilleşir**
  (sıra korunur), en çok **50** kaynak (`MAX_NOTE_SOURCES`), her kimlik
  **var olmalı**, **bu dosyaya** ait olmalı ve **doğrulanmış** olmalı; hata
  nedeni taşır (`E_NOTE_SOURCE`): "bulunamadı" / "başka dosyaya ait" /
  "doğrulanmış değil (durum: …)". `create_note`, `update_note` **ve**
  geri/ileri al yazımı aynı kapıdan geçer (kapı her yazma yolunda aynı):
  kaynağı silinmiş bir revizyon, doğrulanmamış kimliği nota geri getiremez.
- Taslak katmanı (`note_drafts`) **bilinçli** olarak doğrulamaz: yarıda kalan
  otomatik kayıt kullanıcının metnini kaybettirmemeli; geçersiz kimlik
  taslakta durabilir, **kaydetmede** `E_NOTE_SOURCE` döner.

**Yazılan (arayüz):**

- Notes kaynak seçicisi `rebound` çapayı "· yeniden bağlandı" diye işaretler
  (kaynağın taşındığı görünür).
- **Listede olmayan seçili kaynak** artık görünür ve kaldırılabilir: çapa
  silinmişse kimlik `picked` içinde kalıyordu, onay kutusu çizilmediği için
  kullanıcı **kaldıramıyordu** ve not (çekirdek kapısıyla) hiç
  kaydedilemiyordu. Uyarı satırı + "Kaynağı seçimden kaldır" düğmesi (besteci
  ve düzenleme paneli).
- Review "Kaynağa bağla" seçiminde aynı işaret. 3 sözlük anahtarı.

**Testler (güncel kodla):** `dim-storage --lib` **568 → 584** (+16: notes 8,
claims 3, marks 2, anchors 3 — hepsi gerçek SQLite ile); tam vitest **66 dosya
/ 1429** (+3: `Notes.test.tsx` 37 → 39, `Review.test.tsx` 50 → 51);
`tsc --noEmit` temiz; iki manifest `cargo fmt --check` temiz; `clippy
-p dim-storage --all-targets -D warnings` temiz; masaüstü `cargo check
--all-targets` temiz (2 dk 12 s).

**Kapı kanıtı (gerçek koşular; betik `scratch/dim-note-source-gates.py`, her
mutasyon tek başına, `try/finally` + `os.utime` damgası + sha256 birebir —
`notes.rs a6caae07…`, `claims.rs d4473c3e…`, `marks.rs f5655049…`,
`anchors.rs 34b83b1e…`, `error.rs f7cff6a8…`):** **11/11 KIRMIZI, taban
yeşilken** (K0: dört filtre yeşil; geri yazma sonrası sha256 birebir) —
M1 `create_note` doğrulamaz (4 test) · M2 `update_note` doğrulamaz (1) ·
M3 geri al yolunda kapı düşer (1) · M4 dosya aidiyeti düşer (2) ·
M5 doğrulanmışlık kapısı düşer (1) · M6 tekilleştirme düşer (1) ·
M7 iddia/delil kapısı `active`e döner (2) · M8 işaret kapısı `active`e döner
(1) · M9 çapa listesi `rebound`u düşürür (1) · M10 durum listesi daralır (1) ·
M11 hata kodu `E_DB_SETTING`e döner (1).
**Dürüst (kendi hatam, bir ölçüm hatası):** M2'nin deseni ilk koşuda
**EŞLEŞMEDİ (0)** — `cargo fmt` satırı ikiye bölmüştü; desen sarılı hâliyle
güncellendi, M2 **tek başına yeniden ölçüldü** (1/1 kırmızı). İlk koşunun
M2'si kanıt sayılmadı; 10/11 + 1/1 = 11/11.

**CI (ölçüldü):** kod `482c795` (10 dosya, **+849/−14**) → run
`43410744336` **10/10 YEŞİL** (ilk koşu): ölçülen işler:
`dim-storage` **584** hem `ubuntu-latest` 426,88 s hem `macos-15` 261,33 s —
**birebir**; `arayüz` **66 dosya / 1421 test** (yerel 1429 farkı ağaçtaki
başka ajanın commit'siz testleri); `masaüstü kabuk` 51 koştu · 0 düştü ·
5 yoksayıldı + yoksayılan koşu 5 passed; `dim-cli-adapters` **161**; diğer
beş iş yeşil.

**Dürüst sınırlar:** (a) `notes.source_anchor_ids` **JSON kimlik listesidir**;
DB'de FK yok — doğrudan SQL yazan bir yol (bugün yok) kapıyı atlar, tek
savunma çekirdek sorgusu. (b) `ambiguous`/`unresolved` üreten kod bugün
**yok**; o durumların reddedildiği yalnız birim testiyle ölçülür (kapı
ileride yazan kodu bekler). (c) Geri/ileri alma kaynağı **silinmişse
yazmaz** — sessizce düşürmez, `E_NOTE_SOURCE` döner; yani eski bir revizyon
kaynağı yoksa geri alınamaz (bilinçli: doğrulanmamış kimlik nota giremez).
(d) Taslak (`note_drafts`) geçersiz kimlik taşıyabilir; kullanıcı taslağı
kaydetmeye çalışınca hata görür — otomatik kayıt metni kaybettirmez.
(e) `rebound` çapa durumu `list_anchors`ta zaten dönüyordu; bu tur yalnız
**tanımı tek kaynağa** indirdi, veri değişmedi. (f) Tauri komutları
(`note_create`/`note_update`) ve gerçek pencere **insan bekliyor** — davranış
storage düzeyinde gerçek SQLite ile ölçüldü.

## F12-T14i — metin katmanı olmayan sayfa “tarandı” sayılmaz: okunamayan kapsam “Bulunamadı” hükmü almaz (2026-11-13)

T14h'in dürüst sınırları (a) `notes.source_anchor_ids` JSON kimlik listesi ve
(b) `ambiguous`/`unresolved` üreten kodun bugün olmaması **veri/ürün** konusu;
bu tur onlara dokunmadı. Aynı ailede **ölçülebilir bir doğruluk kusuru**
kapatıldı: denetimin “tarandı” dediği sayfa ile gerçekten okuduğu sayfa aynı
değildi.

**Tur başında (dürüst):** `HEAD == origin/main` = `eea4c5f`; ağaçta önceki
turun bıraktığı tek artık **F12 T14h belgesiydi** (kod `482c795`, CI
`43410744336` bu turda ölçüldü: **10/10 YEŞİL**; `dim-storage` **584** iki
OS'ta birebir 426,88 s / 261,33 s, `arayüz` 66 dosya / **1421** test). Belge
ölçülen CI kanıtı + dürüst sınırlarla tamamlanıp commit edildi (`02680c7`,
CI `43417276438` **10/10 YEŞİL**). Ağaçta **başka ajanın 11 dosyası**
(2026-11-07'den beri) — dokunulmadı; `i18n.ts`te yalnız benim bir satırlık
hunk'ım sahneye alındı (`git show :…i18n.ts | grep -c parseStatus` → **0**).
Disk tur başında **6,9 G**; commit'te `disk-guard` temiz.

**Ölçülen kusur (üç yüzü):**

1. `pages_scanned` **kapsamdaki bütün `pages` satırlarını** sayıyordu
   (`SELECT count(*) FROM pages`), oysa tarayıcı metni boş sayfayı atlıyordu.
   OCR'sız taranmış bir PDF'te `store_pages` her sayfa için `pages` satırı
   yazar (`text_origin='none'`) ama **metin segmenti yazmaz** (ölçüldü:
   `parsing.rs::parse_run_stores_pages_and_search_finds_them` — 2 sayfadan
   `stored == 1`). Sonuç: hiçbir sayfası okunamayan belge “2 sayfa tarandı”
   görünüyordu.
2. Bu yüzden tek “doğrulanamadı” yolu (`pages_scanned == 0`) hiç
   tetiklenmiyordu: **hiç okunamayan** kapsamda bile alıntılar `not_found`
   (“Bulunamadı”) hükmü alıyordu. Modülün kendi dokümanı “taranmış (OCR'sız)
   sayfada görünen metin bu denetimde bulunamaz” diyor; ekran bunu yazmıyordu
   → avukat müvekkilin alıntısını **uydurma** sanabilirdi (INV-02 sınıfı).
3. `documents_with_text` “ayrıştırma koşusu var mı”ya bakıyordu: bütün
   sayfaları metinsiz taranmış belge “metni var” sayılıyor, “N belgenin güncel
   sürümünde ayrıştırılmış metin yok (bu belgeler taranamadı)” notu
   verilmiyordu.

**Yazılan (çekirdek, `intext_quotes.rs`):**

- `PAGE_TEXT_EXPR` — “sayfada kullanılabilir metin var mı” tanımı **tek
  yerde**; `scope_page_sql()` (tarayıcı) ve `page_counts()` (sayım) aynı
  ifadeyi kullanır. Tarayıcı da aynı ölçütle atlar (`text.trim().is_empty()`);
  iki tanım ayrışırsa “tarandı” denilen sayfa taranmaz.
- `PageCounts { with_text, without_text }`: `pages_scanned` artık **gerçekten
  aranan** sayfa; yeni `pages_without_text` güncel sürümlerde aranamayan
  sayfa. Maliyet kapısı (20.000 sayfa) **toplam** üzerinden işler (eski
  davranış korunur).
- `documents_with_text` = **en az bir aranabilir sayfası olan** belge; notu
  artık OCR'sız taranmış belgeyi de sayar.
- Yeni not: “Güncel sürümlerde N sayfanın metin katmanı yok (OCR'sız tarama);
  alıntı yalnız bu sayfalarda geçiyorsa bulunamaz — bu sayfalar taranmadı.”
- Eski sürüm taramasında aranamayan sayfalar `pages_without_text`e
  **eklenmez** (alan güncel sürümü anlatır); yalnız aranan sayfalar
  `pages_scanned`a eklenir.

**Yazılan (arayüz):** `InTextQuoteCheck.pagesWithoutText`; Review özetinin
hemen altında “N sayfada metin katmanı yok (taranamadı)” satırı — gerekçe
`<details>` içindeki notlarda gizli kalmaz. 1 sözlük anahtarı.

**Testler (güncel kodla):** `intext_quotes::tests` **37 → 40** (+3: metinsiz
sayfa “tarandı” sayılmaz + `not_found` hükmü nitelenir · hiç okunamayan belge
`unverifiable`+`no_text`, belge sayımı ve notlar · karışık kapsamda belge
sayımı/notlar) → `dim-storage --lib` **587** (368,36 s); `Review.test.tsx`
**51 → 52** → tam vitest **66 dosya / 1430** (yerel); `intext_real_layout`
entegrasyonu **1 passed**; `tsc --noEmit` temiz; iki manifest `cargo fmt
--check` temiz; `clippy -p dim-storage --all-targets -D warnings` temiz;
masaüstü `cargo check --all-targets` temiz (1 dk 11 s).

**Kapı kanıtı (gerçek koşular; betik
`~/.hermes/cache/scratch/dim-intext-page-gates.py`, her mutasyon tek başına,
`try/finally` + `os.utime` damgası + sha256 birebir — `intext_quotes.rs
5e6a6eaa…`, `Review.tsx cd612369…`):** **6/6 KIRMIZI, taban 40/40 yeşilken**
— G1 sayım eski davranışa döner (3 test) · G2 belge “metinli” sayılırken
ayrıştırma koşusu yeter (2) · G3 hiç okunamayan kapsam `not_found` alır (2) ·
G4 raporda metinsiz sayı sıfırlanır (2) · G5 metinsiz sayfa notu yazılmaz (3) ·
U1 arayüz satırı çizilmez. Geri yazım sonrası sha256 birebir; taban tekrar
40/40.
**Dürüst (kendi hatam, iki ölçüm hatası):** (1) betiğin ilk koşusunda
`test result:` ayrıştırıcısı `part.split()[0]` ile “test” kelimesini sayıya
çevirmeye çalıştı → `ValueError`, hiçbir kapı ölçülmedi; regex'e çevrildi.
(2) İlk 6/6 koşusundan sonra `cargo fmt` çalıştırdım; kanıtın sha256'sının
commit'lenecek baytlarla aynı olduğunu **ölçmeden** bilemezdim → gate'ler
**son hâl üzerinde yeniden koşuldu**; yalnız ikinci koşu kanıt sayıldı.
Sha256 iki koşuda da `5e6a6eaa…` (dosya değişmemiş), yani biçimlendirme
kanıtı bozmamıştı. **Düzeltme öncesi ham koşu yapılmadı:** yeni testler yeni
alanları (`pages_without_text`) kullandığı için eski dosyayla derlenmez;
eski davranış üç ayrı mutasyonla (G1/G2/G3) birebir yeniden üretildi.

**CI (ölçüldü):** kod `0988330` (6 dosya, **+281/−27**) → run
`43421361613` **10/10 YEŞİL** (ilk koşu): `dim-storage` **587** hem
`macos-15` 272,77 s hem `ubuntu-latest` 544,88 s — **birebir**; `arayüz`
66 dosya / **1422** test (yerel 1430 farkı ağaçtaki başka ajanın commit'siz
testleri), paket `index-BxnDNJl2.js` **691,72 kB** / gzip **184,55 kB**;
`masaüstü kabuk` 51 koştu · 0 düştü · 5 yoksayıldı + yoksayılan koşu 5
passed; `dim-cli-adapters` **161**; diğer beş iş yeşil.

**Dürüst sınırlar:** (a) “Metin var” ölçütü sayfa düzeyindedir: bir sayfada
tek satır metin varsa sayfa aranmış sayılır; sayfanın **kalanı** OCR'sız
görüntüyse alıntı yine bulunamaz — rapor bunu ayırmaz (parmak izi yok).
(b) `pages_without_text` yalnız **güncel** sürümler içindir; eski sürümlerin
metinsiz sayfaları ayrıca raporlanmaz. (c) `not_found` hükmü hâlâ
“bulunamadı” der; metinsiz sayfa varsa yanına not ve satır eklenir, hüküm
`unverifiable`a **yalnız** hiç aranabilir sayfa yoksa döner (tek sayfa bile
okunabildiyse hüküm `not_found` kalır — bilinçli: okunabilen metinde yok).
(d) Değişiklik `check_in_text_quotes` yolundadır; aynı sayımı kullanan başka
bir yol yok (tek tüketici `in_text_quote_check`). (e) Tauri komutu ve gerçek
pencere **insan bekliyor**; davranış storage düzeyinde gerçek SQLite ile
ölçüldü, arayüz jsdom'da.

## F12-T14j — metindeki alıntılar seçili kararın tam metninde doğrulanır (2026-11-20)

**Tur başında (dürüst):** iş önceki koşuda (21 Kas 00:15–00:47) yazılmış ve
yerelde tam doğrulanmış, ama araç tur sınırında **commit edilememişti**;
dosyalar `git add` ile sahnelenmiş hâlde duruyordu. Bu turda sahne içeriği
denetlendi (11 dosya, **+1293/−72**; `i18n.ts`te yalnız benim 26 satırlık
`intext` hunk'ım — `git show HEAD:…i18n.ts | grep -c parseStatus` → **0**;
başka ajanın 3 satırı çalışma ağacında unstaged kaldı), çalışma ağacının
sahneyle aynı olduğu doğrulandı, commit `b0461f1` atıldı ve CI ölçüldü.

**Neden bu dilim:** `check_in_text_quotes` yalnız **dosya belgelerini** tarar;
bir dilekçenin **emsalden** yaptığı alıntı bu yolda `not_found` görünür —
F12'nin amiral gemisi olguda **yanlış negatif**. Tek alıntı doğrulaması
(`verify_precedent_quote`) vardı ama alıntıları **tek tek** kopyalamak
gerekiyordu; dilekçede onlarca alıntı olur. Bu tur, aynı çıkarımı ve aynı
katman sırasını **seçili kararın** tam metnine uygulayan toplu okuma yolunu
ekler.

**Yazılan (çekirdek, `intext_quotes.rs`):**
`Database::check_in_text_quotes_in_precedent(precedent_id, { text })` — aynı
çıkarım (`extract_quoted_spans`: çift tırnak ailesi `“…”` · `„…“` · `«…»` ·
`"…"`, 8–1.000 karakter), aynı katman sırası (`exact → whitespace → ligature
→ turkish_fold → dehyphenated`), güncel metin + en çok
`MAX_HISTORICAL_VERSIONS_PER_PRECEDENT` (**5**) eski sürüm. Hükümler: `exact` /
`normalized` (+ yöntem) / `ambiguous` (konum sayısı + en çok 8 aday) /
`not_found` / `unverifiable` (`no_full_text`); alıntı başına **kaynak metnin
ham aralığı** (`sourceText`), `foundInOldVersion`, tarama kapsamı
(`versionsTotal`, `versionsScanned`, `historicalTruncated`) ve notlar (tire
birleştirme / ligatür / eski sürüm / sınır ayrı ayrı yazılır). **Tek yol:**
tek alıntı doğrulaması ile metin içi yol aynı `find_quote_in_scopes` +
`find_all_in_scope` işlevlerini kullanır; katman/sürüm kuralı iki yerde
yazılmaz (parite testi). **Kalıcı yazma yok:** rapor her denetimde yeniden
türetilir; `citation_checks` siciline satır yazmaz (kayıt yolu ayrı:
`record_citation_check`) — şema değişmedi.

**Yazılan (Tauri + arayüz):** `precedent_in_text_check` komutu,
`api.precedentInTextCheck`, `lib/precedents.ts` saf etiketler (yöntem, hüküm,
ton, konum, özet, atlananlar), `Precedents.tsx` kartı — özet satırı, alıntı
başına rozet/konum/`kaynak`, belirsizde adaylar; **tam metin yoksa düğme kapalı
ve nedeni yazılı**; metin ya da emsal değişince bayat rapor düşer; uçuştaki
yanıt yalnız hâlâ aynı metne/emsale aitse yazılır (nesil sayacı).

**Testler:** `dim-storage --lib` **729/729 yeşil, 692,73 s** (yerel;
`intext_quotes` 40 → **47**, +7). Arayüz **66 dosya / 1449 test yeşil**
(yerel; +5 `lib/precedents.test.ts`, +5 `screens/Precedents.test.tsx`),
`tsc --noEmit` temiz. İki manifest `cargo fmt --check`,
`clippy -p dim-storage --all-targets -D warnings`, masaüstü
`cargo check --all-targets` temiz.

**Kapı kanıtı (13/13 KIRMIZI · YEŞİL 0):** çekirdek 7 mutant (belirsizlik
yutulur; eski sürüm «güncel» sayılır; tam metinsiz karar `not_found` alır;
alıntı sayısı sınırı kalkar; normalize «birebir» raporlanır; taranan sürüm
sayısı sıfırlanır), arayüz 6 mutant (bayat rapor kalır; uçuştaki yanıt yeni
metne yazılır; emsal/metin nesli artmaz; tam metinsiz kararda düğme açık
kalır; emsal değişince metin temizlenmez). Her mutasyondan sonra dosya sha256
**birebir** geri yazıldı (`precedents.rs 16525cdc…`, `intext_quotes.rs
c7a6c5e9…`, `Precedents.tsx f8f537d0…`). **Dürüst (iki koşu):** ilk koşu
**12/13** — U5 YEŞİL kaldı çünkü test düğmeyi **boş girdiyle** ölçüyordu
(kilit zaten boş metinden geliyordu); test metin doluyken ölçecek şekilde
düzeltildi, **ikinci koşu 13/13**; ilk koşunun hükümleri kanıt sayılmadı.

**CI (ölçüldü):** kod `b0461f1` (11 dosya, **+1293/−72**) → run
`44830125392` **10/10 YEŞİL** (`dim-storage` **729** iki OS'ta birebir:
`macos-15` **516,53 s** / `ubuntu-latest` **1012,54 s**; `arayüz` 66 dosya /
**1446** test — yerel 1449 farkı ağaçtaki başka ajanın commit'siz testleri —,
paket `index-DRbbRLgI.js` **699,54 kB** / gzip **186,53 kB**; `masaüstü kabuk`
51 koştu · 0 düştü · 5 yoksayıldı + yoksayılan koşu 5 passed; `windows güvenli
depo`, SBOM, sözleşmeler, belge worker'ı, sürüm paketi manifesti, kaynak
arşivi yeşil).

**Dürüst sınırlar:** (a) Kapsam **tek emsal**dir: kütüphane geneli arama
değildir (F12-T10 kapsam ayrımı); başka kararda geçen alıntı burada
`not_found` görünür. (b) Sonuç **metin eşleşmesi**dir; alıntının anlamı ve
bağlamı incelenmez (anlam incelemesi `citation_checks` yolunun işi). (c)
`not_found` **uydurma hükmü değildir**; yalnız taranan metinde bulunmadığını
söyler. (d) Eski sürümde bulunan eşleşme **güncel metni doğrulamaz** (rozet
«eski sürüm» der, uyarı tonundadır). (e) Tarama en çok **5 eski sürümle**
sınırlıdır; sınır aşılırsa rapor bunu yazar ve `not_found` kesin sayılmaz.
(f) Yalnız **çift tırnak ailesi** alıntı sayılır; tek tırnak/apostrof alıntı
sayılmaz; 8 karakterden kısa, 1.000'den uzun ve kapanmamış tırnaklar
**denetlenmez** ve sayısı yazılır (sessizce yutulmaz). (g) Rapor **kalıcı
değildir**: atıf siciline yazılmaz, her denetim yeniden okur — «doğrulandı»
damgası üretmez. (h) Arayüz jsdom'da ölçüldü; gerçek Tauri penceresi + görsel
QA **insan bekliyor**.

## F12-T14k — metindeki alıntılar bütün kütüphanede aranır (2026-11-22)

**Neden bu dilim:** T14j'nin kapsamı **tek emsal**di; dilekçedeki bir alıntının
“hangi kararlarımda geçiyor?” sorusu, her emsalin tek tek seçilip denenmesini
gerektiriyordu. T14j'nin kapanış sınırı (a) tam bunu işaret ediyordu. Bu dilim
soruyu tersine çevirir: **pasaj → kütüphane**, yön; kapsam **bütün kütüphane**.

**Yazılan (çekirdek, `intext_quotes.rs`):**
`Database::check_in_text_quotes_across_library(&PrecedentInTextInput)` →
`LibraryInTextCheck`. Tarama kümesi: `precedent_versions.full_text` dolu
(kırpılmış boşluk değil) emsaller — her emsalde **güncel** sürüm
(`acquired_at DESC, id DESC` ilk satır); sıra deterministik (mahkeme, kimlik).
Çıkarım (`extract_quoted_spans`: çift tırnak ailesi, 8–1.000 karakter), katman
sırası (`exact → whitespace → ligature → turkish_fold → dehyphenated`) ve
arama işlevi (`find_quote_in_scopes`) **tek emsal yoluyla aynıdır** — kural iki
yerde yazılmaz, parite testi ölçer. Alıntı başına hüküm: `found` (≥1 emsalde
bulundu) / `not_found` (hiçbirinde yok) / `partial_scan` (kütüphane sınırı
yüzünden tamamı taranmadı — «bulunamadı» **kesin değil**) / `no_library_text`
(kütüphanede tam metinli emsal yok; hüküm değil). Eşleşme başına **künye**
(mahkeme, daire, esas/karar no, karar tarihi, başlık), `versionId`, **yöntem**,
`occurrences` (aynı kararın metninde kaç geçiş), `charStart`/`charEnd` ve **ham
kaynak aralığı** (`sourceText`). Sınırlar: `MAX_LIBRARY_PRECEDENTS` **200**
(aşılırsa `truncated` + not; eşleşmeyen alıntı `partial_scan`), alıntı başına
`MAX_LIBRARY_MATCHES_PER_QUOTE` **20** (fazlası `hidden_matches` olarak sayılır,
sessizce yutulmaz), giriş sınırları (`MAX_IN_TEXT_QUOTES`,
`MAX_IN_TEXT_CHECK_CHARS`) T14j ile aynı. **Eski sürümler bu yolda taranmaz**
(not yazılır; onlar tek emsal denetiminin işi). **Kalıcı yazma yok** — rapor her
aramada yeniden türetilir, `citation_checks` siciline satır yazmaz (şema
değişmedi).

**Yazılan (Tauri + arayüz):** `precedent_library_in_text_check` komutu,
`api.precedentLibraryInTextCheck`, `lib/precedents.ts`te saf etiketler
(`libraryCheckSummary`, `libraryCheckSkipped`, `libraryQuoteFindingText`,
`libraryQuoteFindingTone`, `libraryMatchCitation`), `Precedents.tsx`te
«Alıntıları kütüphanede ara» kartı: metin alanı, özet (kaç emsalde tam metin ·
kaç tarandı · dört sayaç), sınır uyarısı, alıntı başına rozet + künye + konum +
`kaynak` + gizlenen eşleşme sayısı; metin değişince **eski rapor düşer**,
uçuştaki yanıt yalnız hâlâ aynı metne aitse yazılır (düzenleme sayacı + istek
sırası; geç yanıt kapısı).

**Cila (aynı gün, ayrı commit `0a7f772`, 3 dosya +7/−1):** aynı kararda birden
çok geçiş artık **«N konum»** olarak yazılır. `occurrences` alanı çekirdekte
zaten vardı; arayüz tek geçişi gizliyordu — sessiz bilgi kaybı kapatıldı.
Cila CI run `45074278530` → **10/10 YEŞİL** (ölçüldü; `arayüz` 67 dosya /
**1482** test, `dim-storage` **766** iki OS'ta).

**Testler:** `dim-storage --lib` **766/766 yeşil, 692,12 s** (yerel,
`dim-libtest-t14k.log`; T14j sonrası 761 → **766**, +5 yeni test:
`library_search_reports_every_matching_precedent_and_keeps_scope_honest`,
`…scans_current_versions_only_whereas_single_check_finds_old_text`,
`…without_any_full_text_is_unverifiable_not_not_found`,
`…marks_a_capped_scan_as_partial_and_counts_hidden_matches`,
`…enforces_the_same_text_and_quote_limits`). Arayüz **67 dosya / 1485 test
yeşil** (yerel), `tsc --noEmit` temiz; iki manifest `cargo fmt --check`,
`clippy -p dim-storage --all-targets -D warnings`, masaüstü
`cargo check --all-targets` temiz.

**Kapı kanıtı (`scratch/dim-t14k-gates.py`, log `t14k_gates_run1.log`):**
**12/12 KIRMIZI · YEŞİL 0 · ÖLÇÜLEMEDİ 0** — çekirdek 6 mutant (güncel olmayan
sürüm taranır; `truncated` yutulur ve «bulunamadı» kesin sayılır; gizlenen
eşleşme sayılmaz; hüküm `no_library_text` yerine `not_found`; yöntem/katman
etiketi düşer; ham kaynak aralığı kayar), `lib` 3 mutant (özet sayaçları
birleşir; ton `not_found`u «bulundu» gösterir; künye satırı karar no yokken
uydurur), ekran 3 mutant (bayat rapor kalır; geç yanıt yeni metne yazılır; boş
metinde düğme açılır). Her mutasyondan sonra dosyalar sha256 **birebir** geri
yazıldı (`intext_quotes.rs 0cb39616…`, `precedents.ts 02344fe5…`,
`Precedents.tsx d5ebbc88…`); yeşil kalan mutant yok.

**CI (ölçüldü):** kod `80496c0` (10 dosya, **+1008/−18**) → run
`45068895979` **10/10 YEŞİL** (`dim-storage` **766** iki OS'ta: `macos-15`
**511,43 s** / `ubuntu-latest` **1.042,31 s**; `arayüz` **67 dosya / 1482
test** — yerel 1485 farkı ağaçtaki başka ajanın commit'siz testleri —, paket
`index-DQRWaWqM.js` **731,23 kB** / gzip **194,01 kB**; `masaüstü kabuk`,
`windows güvenli depo`, SBOM, sözleşmeler, belge worker'ı, sürüm paketi
manifesti, kaynak arşivi yeşil).

**Dürüst sınırlar:** (a) Yalnız **güncel** tam metinler taranır; eski sürümde
kalan bir alıntı bu yolda `not_found` görünür (tek emsal denetimi onları da
tarar). (b) Sonuç **metin eşleşmesi**dir; alıntının anlamı, kaynağın doğruluğu
ve atıf niteliği ayrıca incelenir — `not_found` **uydurma hükmü değildir**.
(c) Sınırlar sabittir: **200** emsal ve alıntı başına **20** eşleşme; aşılırsa
rapor `truncated`/`hidden_matches` yazar, kesinlik iddia edilmez. (d) Kütüphane
büyüklüğü kadar metin **belleğe** alınır (tek tek sürüm metni okunur); çok
büyük kütüphanede bellek/süre ölçülmedi. (e) `occurrences` sürüm metnindeki
geçiş sayısıdır; birleştirilmiş kopya sürümler tek metin sayılır. (f) Rapor
**kalıcı değildir**: atıf siciline yazmaz, «doğrulandı» damgası üretmez.
(g) Arayüz jsdom'da ölçüldü; gerçek Tauri penceresi + görsel QA **insan
bekliyor**.

## F12-T14l — kütüphane araması eski sürümleri de tarar (2026-11-24)

**Neden bu dilim:** T14k'nın kapsamı yalnız **güncel** tam metinlerdi; kapanış
sınırı (a) tam bunu işaret ediyordu: dilekçedeki bir alıntı emsalin **eski**
nüshasından alınmışsa kütüphane araması `bulunamadı` diyor, tek emsal denetimi
aynı alıntıyı `exact` buluyordu — **aynı alıntı için iki hüküm**. Bu dilim iki
yolu kapsamda buluşturur: önce güncel metin; orada yoksa emsallerin eski
sürümleri. Yeni bir kural yazılmadı: çıkarım (`extract_quoted_spans`), katman
sırası (`exact → whitespace → ligature → turkish_fold → dehyphenated`) ve
`find_quote_in_scopes` **aynı**; parite testleri tek yolu ölçer.

**Yazılan (çekirdek, `intext_quotes.rs`):**

- `check_in_text_quotes_across_library` **iki turlu** çalışır. Birinci tur
  (T14k aynen): her emsalin **güncel** metni. İkinci tur **yalnız hiç
  eşleşmeyen alıntılar** için ve **yalnız henüz eşleşmemiş emsallerin**
  geçmişi taranır; güncel metinde bulunan emsal iki kez eşleşmez (aynı emsal
  için ikinci satır doğmaz).
- Eski sürümler `acquired_at DESC, id DESC` sırasıyla, emsal başına en çok
  `MAX_HISTORICAL_VERSIONS_PER_PRECEDENT` (**5**) metin; toplam
  `MAX_LIBRARY_HISTORY_CHARS` (**4.000.000** karakter) bütçesi. Sorgu `LIMIT 6`
  ile bir fazla satır ister: altıncı satır «daha eskisi taranmadı»nın kanıtıdır
  (sessiz kesme yok).
- Eşleşme `LibraryQuoteMatch.found_in_old_version=true` ve **eşleşen sürümün**
  `version_id`'si ile yazılır; aynı emsalde alıntı birden çok eski sürümde
  geçse bile **tek satır** (en yeni eşleşen eski sürüm). Alıntı başına **20**
  eşleşme sınırı ve `hidden_matches` sayımı iki turda **ortaktır**.
- Sınır aşılırsa rapor `history_truncated=true` yazar ve eşleşmeyen alıntı
  `partial_scan` olur — **kesin «bulunamadı» yok** (T14k'nın `truncated`
  sözleşmesiyle aynı). `history_scanned` kaç eski sürüm metninin tarandığını
  taşır; notlar «kaç eşleşme yalnız eski sürümde bulundu»yu yazar. **Kalıcı
  yazma yok** — rapor her aramada yeniden türetilir, `citation_checks`e satır
  yazmaz (şema değişmedi, v68).

**Yazılan (Tauri + arayüz):** `LibraryInTextCheck.historyScanned` /
`historyTruncated` ve `LibraryQuoteMatch.foundInOldVersion` alanları;
`lib/precedents.ts`te saf etiket `libraryMatchVersionNote` («eski sürüm»,
güncel eşleşmede sessiz); `Precedents.tsx` eşleşme satırında eski sürüm
etiketi, sınırlı taramada kesinlik uyarısı. Kart alt metni ve ipucundaki
«eski sürümler bu aramada taranmaz» **iddiası kaldırıldı** — artık yanlıştı.

**Testler/yerel:** `dim-storage --lib` **777 → 781** (T14l: 5 test —
düşüş + eski sürüm işareti, güncel tercihi + geçmiş taranmaz, emsal başına tek
satır/en yeni eski sürüm, sürüm sınırı → `partial_scan`, karakter bütçesi →
`partial_scan`; mevcut «yalnız güncel» testi **davranış değişikliğine** göre
yeniden yazıldı, kapı gevşetilmedi) → tam paket **781/781 yeşil**
(`dim-t14l-libtest-final.log`, **711,06 s**; 0 failed). Arayüz **67 dosya / 1485 test** yeşil
(node 22.23.1, TZ=UTC; +3: `libraryMatchVersionNote` birim testi + iki ekran
senaryosu), `tsc --noEmit` temiz. İki manifest `cargo fmt --check`,
`clippy -p dim-storage --all-targets -D warnings` ve masaüstü
`check --all-targets` temiz.

**Kapı (`scratch/dim-t14l-gates.py`, log `dim-t14l-gates.log`):** taban iki
uçta YEŞİL; **14/14 mutant KIRMIZI** (11 çekirdek + 3 arayüz), dosyalar her
mutasyondan sonra sha256 **birebir** geri yazıldı (`intext_quotes.rs
2ce29601aab86404…`, `precedents.ts ba4ebaa6facd5ddf…`, `Precedents.tsx
21d8c451e8633185…`). **Dürüst (iki koşu):** ilk koşu **13/14** — U3 (eşleşme
satırındaki etiket gizlenir) YEŞİL kaldı çünkü testin aradığı «eski sürüm»
metni, sınırlı tarama **uyarısının** içindeki «eski sürümler» tarafından da
karşılanıyordu (eşdeğer cümle); senaryo ikiye ayrıldı (etiket senaryosunda
`historyTruncated=false`, uyarı senaryosunda etiketsiz rapor), **14/14**
yeniden ölçüldü; ilk koşunun hükümleri kanıt sayılmadı, kapı gevşetilmedi.

**CI (ölçüldü):** kod `ee25c91` (8 dosya, **+509/−42**) → run
`45367500772` **10/10 YEŞİL** (`dim-storage` **781** iki OS'ta: `macos-15`
**663,38 s** / `ubuntu-latest` **1.569,62 s**; `arayüz` **67 dosya / 1485
test**, paket `index-BZUj_w_h.js` **731,76 kB** / gzip **194,12 kB**;
`masaüstü kabuk`, `windows güvenli depo`, SBOM, `sözleşmeler`, belge worker'ı,
sürüm paketi manifesti, kaynak arşivi yeşil).

**Dürüst sınırlar:** (a) Geçmiş taraması **sınırlıdır**: emsal başına 5 sürüm
ve toplam 4.000.000 karakter; büyük kütüphanede eski metinlerin çoğu taranmaz
ve rapor bunu `history_truncated`/`partial_scan` ile söyler — «bulunamadı»
kesin değildir. (b) Sonuç **metin eşleşmesi**dir; alıntının anlamı ve kaynağın
doğruluğu ayrıca incelenir; eski sürümde bulunmak **uydurma hükmü değildir**,
güncel metnin değişmiş olabileceğini gösterir. (c) `occurrences` sürüm
metnindeki geçiş sayısıdır; birleştirilmiş kopya sürümler tek metin sayılır.
(d) Eski sürüm aynı `precedents` satırının sürümüdür (FK), ama sürümün o
karara **ait** olduğu ayrıca kanıtlanmaz — künye denetimi T12'nin işidir.
(e) Aynı emsalde birden çok eski sürümde geçen alıntı için yalnız **en yeni**
eşleşen sürüm gösterilir; diğer sürümlerin konumları listelenmez. (f) Rapor
**kalıcı değildir**: atıf siciline yazmaz, «doğrulandı» damgası üretmez.
(g) Arayüz jsdom'da ölçüldü; gerçek Tauri penceresi + görsel QA **insan
bekliyor**.

## F12-T14m — iç içe tırnaklar dış alıntıyı bölmez, kapanmamış tırnak sonrakileri gizlemez (2026-11-24)

**Neden bu dilim:** T14/T14j/T14k/T14l aynı çıkarımı (`extract_quoted_spans`)
kullanır ve bu çıkarım bir açılışı **ilk rastgele kapanışla** eşliyordu. Hukuk
metinlerinde yaygın olan iç içe tırnak (`“Mahkeme «iyi niyet» ilkesine atıf
yaptı”`) dış alıntıyı `»`da kesiyor, dilekçedeki tam pasaj hiç aranmıyordu
(yanlış negatif); düz tırnak içindeki tipografik alıntı (`"kararın “esas”
bölümünü"`) ise hiç çıkarılamıyordu. Ayrıca kapanışı olmayan tek bir tırnak
(`“...`) **metnin geri kalanının hiç taranmamasına** yol açıyordu — rapor
yalnız `unclosed` sayısını yazıyor, sonraki sağlam alıntıları sessizce
atlıyordu. Üç yol da aynı işlevi kullandığı için düzeltme tek yerde: çıkarım,
katman sırası (`exact → whitespace → ligature → turkish_fold → dehyphenated`),
sınırlar ve rapor biçimi **değişmedi**.

**Yazılan (çekirdek, `intext_quotes.rs`):**

- Açılış **kendi ailesinin** kapanışıyla eşleşir: `“…”` (typographic),
  `„…“` (german), `«…»` (guillemet), `"…"` (straight). İç içe açılışlar
  yığında tutulur; yığın boşalınca **dış** alıntı tek parça yayınlanır
  (`“A «B» C”` → `A «B» C`, tek satır; iç alıntı ayrı satır olmaz).
- Alman alıntısında `“` **kapanıştır**: `„A“` doğru kapanır, hemen ardından
  gelen `“B”` ayrı alıntıdır (eski çıkarım ilk `“`yı yanlışlıkla dış kapanış
  sayabiliyordu).
- Kapanışı **hiç olmayan** açılış yığına girmez; `unclosed` sayılır ve tarama
  durmaz — tek bozuk tırnak sonraki alıntıları gizlemez. Metin sonunda hâlâ
  açık kalan çerçeveler de `unclosed`a eklenir (iç alıntısı kapanıp dışı açık
  kalan alıntı sessizce yutulmaz).
- Konum/kırpma (iç boşluklar konumdan düşülür), `MIN_QUOTE_CHARS` /
  `MAX_SPAN_CHARS` ve "boş alıntı" kuralları **aynı**; `style` dış alıntının
  ailesini taşır.
- Şema değişmedi (v68), kalıcı yazma yok; Tauri/arayüz değişmedi — dosya, tek
  emsal ve kütüphane yolları aynı çıkarımı kullandığı için düzeltmeyi olduğu
  gibi alır.

**Testler/yerel:** `dim-storage --lib` **781 → 787** (6 test: iç içe
tipografik+guillemet dış sınırı ve konumu, düz tırnak içinde tipografik alıntı,
kapanmış iç alıntıya rağmen açık kalan dış alıntı sayımı, kapanışsız açılışın
sonraki alıntıyı gizlememesi, iç boşlukların konumdan düşülmesi, alman kapanışı
ile ardışık ayrı alıntı) → tam paket **787/787 yeşil**
(`dim-t14m-libtest-final.log`, **850,03 s**). İki manifest `cargo fmt --check`,
`clippy -p dim-storage --all-targets -D warnings`, masaüstü
`check --all-targets` (2 dk 23 s) temiz. Arayüz kodu değişmedi.

**Kapı (`scratch/dim-t14m-gates.py`, log `dim-t14m-gates.log`):** taban iki uçta
YEŞİL; **8/8 mutant KIRMIZI** (aile eşleşmesi, iç alıntının ayrı satır
yayınlanması, kapanışsız açılışın yığına girmesi, metin sonu `unclosed` sayımı,
alman kapanışı, iç boşluk konumu, stil adı, kapanışsız açılışın hiç sayılmaması)
ve her mutantta **hedef test adı logda**; dosya her mutasyondan sonra sha256
**birebir** geri yazıldı (`intext_quotes.rs ac3c865b…`). **Dürüst (iki koşu):**
ilk koşu **6/7** — M4 (metin sonu `unclosed` sayımı) YEŞİL kaldı çünkü o
senaryoda açılış zaten "kapanışı yok" dalında sayılıyordu (ölü cümle değil,
testin kapsamadığı yol); dış alıntısı iç alıntı kapanınca açık kalan senaryo
(`an_outer_quote_left_open…`) ve "kapanışsız açılış hiç sayılmaz" mutantı
eklendi, **8/8** yeniden ölçüldü; ilk koşunun hükümleri kanıt sayılmadı.

**CI (ölçüldü):** kod `b4bfa60` (1 dosya, **+187/−48**) → run `45390794656`
**10/10 YEŞİL** (`dim-storage` **787** iki OS'ta: `macos-15` **591,89 s** /
`ubuntu-latest` **1.008,99 s**; `arayüz` **67 dosya / 1485 test**, paket
`index-BZUj_w_h.js` **731,76 kB** / gzip **194,12 kB** — değişmedi;
`masaüstü kabuk`, `windows güvenli depo`, SBOM, `sözleşmeler`, belge worker'ı,
sürüm paketi manifesti, kaynak arşivi yeşil).

**Dürüst sınırlar:** (a) Yalnız **çift tırnak ailesi**; tek tırnak/apostrof
sınır değil (Türkçe'de `İstanbul'da` alıntı değildir). (b) Açılış ile kapanışın
**stili karışıksa** (ör. `“A"`) eşleşmez; açılış kapanmamış sayılır ve alıntı
denetlenmez — eski çıkarım her kapanışı kabul ediyordu, bu bilinçli
sıkılaşmadır ve raporda `unclosed` olarak görünür. (c) **Alman dış alıntı
içinde tipografik iç alıntı** belirsizdir: `“` alman kapanışı sayılır (nadir
kullanım; Türk hukuk metinlerinde alman tırnağı beklenmez). (d) `"` ölçü
işareti olarak kullanılırsa (ör. `15"`) yanlış açılış sayılabilir — çıkarım
sezgiseldir, dilbilgisi çözümlemesi değildir. (e) Sonuç **metin
eşleşmesi**dir; alıntının anlamı ve kaynağın doğruluğu ayrıca incelenir.
(f) Rapor **kalıcı değildir**: atıf siciline yazmaz, «doğrulandı» damgası
üretmez. (g) Arayüz değişmedi; gerçek Tauri penceresi + görsel QA **insan
bekliyor**.

## F12-T14n — tek tırnak ailesi de alıntı sınırıdır; Türkçe kesme işareti alıntıyı açmaz/kapatmaz (2026-11-24)

**Neden bu dilim:** T14m'in dürüst sınırı (a) "yalnız **çift tırnak ailesi**;
tek tırnak/apostrof sınır değil" idi. Word/PDF "akıllı tırnak" dönüşümü ve Türk
hukuk metinlerinde `‘…’` yaygındır; düz metin alanlarında `'…'` kullanılır. Bu
alıntılar bugüne dek **hiç denetlenmiyordu** (üç yol — dosya, tek emsal,
kütüphane — aynı çıkarımı kullanır). Tek tırnağı körlemesine sınır yapmak ise
Türkçe kesme işaretini (`İstanbul'da`, `Anayasa’nın`) alıntı sanmak olurdu;
bu yüzden iki koruma eklendi.

**Yazılan (çekirdek, `intext_quotes.rs`, tek dosya):**

- İki yeni aile: `‘…’` (`single-typographic`) ve `'…'` (`single-straight`).
  Açılış yine **kendi ailesinin** kapanışıyla eşleşir; yığın altı aileyi
  birlikte taşır — `“kararında ‘iyi niyet’ ilkesine atıf yaptı”` **tek** dış
  alıntıdır, iç alıntı ayrı satır olmaz.
- **Kapanış koruması:** tek tırnakta bir `’`/`'` ancak **harf ya da rakamdan
  önce gelmiyorsa** kapanıştır. `‘İstanbul’da yaşanan olay’` içindeki ilk `’`
  eke bitişiktir — kesme işaretidir, alıntıyı kapatmaz; son `’` kapatır.
- **Açılış koruması (yalnız düz tek tırnak):** `'` ancak **kelime başında**
  (önceki karakter harf/rakam değil) açılış olabilir; `İstanbul'da` alıntı
  açmaz. Tipografik `‘` Türkçe'de kesme işareti olarak kullanılmadığı için ek
  koruma istemez.
- **Önceden hesaplanan `closer_after`** aynı korumayı kullanır: kapanışı yalnız
  eke bitişik bir `’` olan açılış alıntı **uydurmaz**; `unclosed` sayılır ve
  sonraki sağlam alıntıları gizlemez (`‘yeterli sebep’te ve “sağlam alıntı
  metni”` → yalnız ikincisi çıkarılır).
- **Kapsam notu tek kaynak:** üç yolun kopyaladığı "yalnız çift tırnak ailesi"
  notu `QUOTE_EXTRACTION_NOTE` sabitine alındı; not artık tek tırnağı da sayar
  ve kesme işaretinin sınır olmadığını yazar. Üç yolda kopya kalmadı.
- Konum/kırpma, `MIN_QUOTE_CHARS`/`MAX_SPAN_CHARS`, katman sırası
  (`exact → whitespace → ligature → turkish_fold → dehyphenated`) ve rapor
  biçimi **değişmedi**; `style` dış ailenin adını taşır. Şema değişmedi (v68),
  kalıcı yazma yok.
- **Arayüz:** yalnız yanlışa düşen beş dize gerçeğe uyarlandı — `intextHint`,
  `quoteLead` ("yalnız çift tırnaklı" → "tırnaklı; tek tırnak dahil, kesme
  işareti hariç") ve üç boş-metin dizesi ("çift tırnaklı alıntı bulunamadı" →
  "tırnaklı alıntı bulunamadı"). Davranış/düzen değişmedi.

**Testler/yerel:** `dim-storage --lib` **787 → 795** (8 test: tipografik tek
tırnak + konum, kesme işaretli iç metin (`‘İstanbul’da …’`), düz tek tırnağın
kelime başı kuralı + iç kesme işareti, çift tırnak içinde tek tırnak yuvalama,
kapanışsız tek tırnağın sonrakini gizlememesi, yalnız eke bitişik kapanışlı
alıntının uydurulmaması + sonraki sağlam alıntı, yalnız kesme işaretli metnin
hiç alıntı üretmemesi, uçtan uca: `‘…’` alıntının belgede `exact` bulunması) →
tam paket **795/795 yeşil, 872,56 s** (`dim-t14n-libtest.log`). İki manifest
`cargo fmt --check`, `clippy -p dim-storage --all-targets -D warnings` (11,51 s)
ve masaüstü `check --all-targets` (2 dk 21 s) temiz. Arayüz **davranışı**
değişmedi (yalnız dize); vitest bu turda koşulmadı — CI ölçer.

**Kapı (`scratch/dim-t14n-gates.py`, log `dim-t14n-gates.log`):** taban
**YEŞİL**; **8/8 mutant KIRMIZI** ve her mutantta **hedef test adı logda**
(kapanış koruması, düz tek tırnak kelime başı koruması, `closer_after`
önceden hesabı, tipografik tek tırnak açılışı, düz tek tırnak açılışı, stil
adı, iç alıntının ayrı satır yayınlanması, `is_single` tümden kapalı); her
mutasyondan sonra dosya **sha256 birebir** geri yazıldı
(`intext_quotes.rs 5324a311aba1d732…`). **Dürüst (iki koşu):** ilk koşu
**7/8** — M8'in deseni `cargo fmt` sonrası satır bölünmesiyle eşleşmedi
(`HEDEF YOK`, hüküm değil); desen güncel biçime çevrildi, **8/8** yeniden
ölçüldü; ilk koşunun hükümleri kanıt sayılmadı.

**CI (ölçüldü):** kod `4e7e3be` (2 dosya, **+200/−35**) → run `45416526181`
**10/10 YEŞİL** (`dim-storage` **795** iki OS'ta: `macos-15` **599,59 s** /
`ubuntu-latest` **1.577,23 s**; `arayüz` **67 dosya / 1485 test** — davranış
değişmedi, yalnız dize, paket `index-CmSUYlRQ.js` **731,85 kB** / gzip
**194,15 kB** — önceki 731,76 kB; `masaüstü kabuk`, `windows güvenli depo`,
SBOM, `sözleşmeler`, belge worker'ı, sürüm paketi manifesti, kaynak arşivi
yeşil).

**Dürüst sınırlar:** (a) Kapanışı **eke bitişik** tek tırnak alıntı
çıkarılmaz — `‘yeterli sebep’te` `unclosed` sayılır (muhafazakâr seçim: sahte
alıntı üretmemek için); aynı cümledeki sonraki sağlam alıntı yine çıkarılır.
(b) Ters tek tırnak (`’…’`) açılış olarak tanınmaz. (c) Açılış/kapanış stili
**karışıksa** (`‘A"`) eşleşmez (T14m kuralı). (d) Yıl kısaltması (`'90'lar`)
kelime başında açılış sayılıp `unclosed` sayısını artırabilir; alıntı
üretmez. (e) Sonuç **metin eşleşmesi**, anlam değil. (f) Rapor **kalıcı
değil**. (g) Gerçek Tauri penceresi + görsel QA **insan bekliyor**.

## F12-T14o — ölçü işareti ve kelime ortası tırnak alıntı açmaz (2026-11-24)

**Neden bu dilim:** T14m'in dürüst sınırı (d) "`"` ölçü işareti (`15"`)
yanlış açılış sayılabilir — sezgisel" diyordu. Ölçüldü: bu yalnız gereksiz bir
`unclosed` sayısı değil, **sahte alıntı** üretiyordu. `Ekran 15" ve disk 2"
kapasiteli.` metninde iki ölçü işareti bir açılış/kapanış çifti gibi
eşleşiyor ve aradaki `ve disk 2` (8 karakter) alıntı olarak rapora düşüyordu.
Aynı cümle belgede geçtiği için bu sahte alıntı **`exact` (birebir)** hüküm
alıyor, tek konumlu olduğu için **kaynağa bağlanabilir** görünüyordu.
Tipografik ölçüde (`15“ … 2”`) de aynı sınıf vardı.

**Kural:** Bir alıntı yalnız **kelime/rakam sınırında** açılır — metin başı,
boşluk veya noktalama. Önceki karakter harf/rakam ise tırnak alıntı
başlatmaz. Böylece Türkçe kesme işareti (`İstanbul'da`, T14n) ve ölçü işareti
(`15"`, `15“`) aynı kurala girer; tek tırnakta zaten olan kelime başı koşulu
**bütün ailelere** genişletildi. `(“alıntı”)`, `2020 "alıntı"`, `…“alıntı”`,
`— «alıntı»` gibi gerçek açılışlar korunur.

- `closer_after` önceden hesabı, iç içe yığın, `MIN_QUOTE_CHARS` /
  `MAX_SPAN_CHARS` eşikleri, `unclosed` sayımı ve üç yolun (dosya, tek emsal,
  kütüphane) ortak çıkarımı **değişmedi**. Şema değişmedi (v68); kalıcı yazma
  yok.
- Kapsam notu (`QUOTE_EXTRACTION_NOTE`) değişmedi; not zaten yalnız tırnak
  ailelerini ve kesme işaretini anlatır. Arayüz davranışı/dizeleri değişmedi.

**Testler/yerel:** Ölçüm **önce 3 KIRMIZI** — `["ve disk 2", "Gerçek alıntı
metni burada geçer"]`, yani 2 bulgu (biri sahte `exact`); düzeltmeden sonra
**5 YEŞİL**. Yeni testler: ölçü işareti çifti (düz + tipografik) sahte alıntı
üretmez, kelime ortasında açılış yok, noktalama/boşluk sonrası açılışlar
korunur, uçtan uca raporda yalnız gerçek alıntı `exact` bulunur ve sahte aday
yok. `intext_quotes` modülü **75/75 yeşil**; tam paket **802/802 yeşil,
880,90 s** (`dim-t14o-libtest.log`; fark: ağaçtaki başka ajanın 2 testi).
İki manifest `cargo fmt --check`, `clippy -p dim-storage --all-targets
-D warnings` temiz.

**Kapı (`scratch/dim-t14o-gates.py`, log `dim-t14o-gates.log`):** taban iki
uçta YEŞİL; **6/6 mutant KIRMIZI** ve her mutantta **hedef test adı logda**
(kural tümden kapalı; harften sonra açılış serbest; rakamdan sonra açılış
serbest; noktalamadan sonra açılış kapalı; tipografik ölçü rakamdan sonra
özel açılış; düz çift tırnak harften sonra özel açılış). Her mutasyondan
sonra dosya sha256 **birebir** geri yazıldı
(`intext_quotes.rs 8a0789f29e1a5e4b…`).

**CI (ölçüldü):** kod `6a34d18` (1 dosya, **+91/−10**) → run `45476531330`
**10/10 YEŞİL** (`dim-storage` **800** iki OS'ta: macos-15 **570,96 s** /
ubuntu-latest **1.562,80 s**; `arayüz` **67 dosya / 1485 test**, paket
`index-CmSUYlRQ.js` **731,85 kB** / gzip **194,15 kB** — değişmedi;
`masaüstü kabuk`, `windows güvenli depo`, SBOM, `sözleşmeler`, belge worker'ı,
sürüm paketi manifesti, kaynak arşivi yeşil).

**Dürüst sınırlar:** (a) Ölçü işareti **rakamdan sonra** korunur; harften
sonra gelen `"` de artık açılış değildir. (b) Boşlukla ayrılmış ölçü
(`15 "`) hâlâ açılış sayılabilir — sezgisel. (c) Metin başında `"15"` gibi
bir ölçü niyeti alıntı sanılabilir. (d) Açılış/kapanış stili karışıksa
eşleşmez (T14m kuralı); `‘yeterli sebep’te` gibi eke bitişik kapanış yine
`unclosed` sayılır (T14n). (e) `…` ile çıkarılmış pasaj bu dilimde ele
alınmadı. (f) Sonuç **metin eşleşmesi**, anlam değil; rapor **kalıcı değil**.
(g) Gerçek Tauri penceresi + görsel QA **insan bekliyor**.

## F12-T14p — `…` ile kısaltılmış alıntı: parçalar kaynakta sırayla aranır (2026-11-25)

**Neden bu dilim:** T14o'nun dürüst sınırı (e) “`…` ile çıkarılmış pasaj bu dilimde
ele alınmadı” diyordu. Ölçüldü: hukuk metinlerinde yaygın `“A … B”` biçimindeki bir
alıntı, kaynakta A ile B arasında **atlanan metin** olduğu için hiçbir katmanda
bulunamıyor ve rapor `not_found` veriyordu — doğru bir alıntı “bulunamadı” görünüyordu
(yanlış negatif). Aynı cümle belgede birebir geçse bile `…` kaynakta olmadığı için
eşleşme kurulamıyordu.

**Kural:** Alıntı `…`, `...`, `[…]` veya `[...]` içeriyorsa **anlamlı parçalara**
ayrılır; en az **iki dolu parça** gerekir ve her parça en az `MIN_QUOTE_CHARS` (8)
karakter olmalıdır. Parçalar kaynakta **aynı sırayla** ve **birbirinin ardından**
aranır (araya başka metin girebilir; parçaların kendisi atlanamaz veya örtüşemez).
Beş taban normalizasyonun her biri ayrı katmandır: parçalar sırasıyla birebir →
boşluk → ligatür → harf → tire birleştirme ile denenir; raporlanan yöntem etiketi
tek: `elided`. Eşleşme `normalized` (birebir değil) sayılır ve **kaynağa bağlanmaz**;
kaynak metin, atlanan kısmı **içeren** ham aralık olarak gösterilir. Atlanan kısım
denetlenmez — not bunu açıkça yazar. `…` kaynakta gerçekten geçiyorsa tam alıntı
katmanları önce denenir ve eşleşme `exact` kalır. Üç yol (dosya, tek emsal,
kütüphane) aynı kısaltma çözümünü (`elided_segments` +
`find_elided_sequences_in_text`) ve aynı katman sırasını kullanır; şema değişmedi
(v68) ve kalıcı yazma yok.

- Kısaltma işaretleri: `…` (U+2026), `...`, `[…]`, `[...]`; yan yana gelen boş
  parçalar atılır, en çok 16 parça.
- Arama yönü tek yönlüdür: ilk parçanın her konumu denenir, kalan parçalar
  öncekinin bittiği yerden **sonra** aranır (sıra ve örtüşmeme böyle zorlanır).
- Sayfa sınırı: parçalar tek sayfada ya da **ardışık sayfalar penceresinde** aranır;
  sınırı aşan eşleşme `spansPages=true` taşır ve tek sayfalık anchor'a bağlanmaz.
- Tekrar: aynı kısaltılmış pasaj birden çok yerde geçerse `ambiguous` ve adaylar
  `elided` etiketiyle listelenir.
- Kapsam notu (`QUOTE_EXTRACTION_NOTE`) üç yolda tek sabitten güncellendi; arayüzde
  yöntem etiketi (“… ile kısaltılmış”), özet satırı ve bağlanamama nedeni eklendi.

**Testler/yerel:** Yeni **11** test: parça kuralı (iki parça/eşik/üç nokta/köşeli),
dosya yolunda sıralı eşleşme + atlanan kısmı içeren ham kaynak + anchor reddi, sıra
ihlali (ve doğru sıra kontrolü), kısa parça, boşluk katmanı, sayfa sınırı, tekrar →
`ambiguous`, kaynakta gerçek `…` → `exact`, emsal metni + tek alıntı paritesi, emsal
sıra ihlali, kütüphane araması. `intext_quotes` modülü **75 → 86**; tam paket
**813/813 yeşil, 860,77 s** (`dim-t14p-libtest.log`). Arayüz **67 dosya / 1490
test** yeşil (`tsc --noEmit` temiz; bu dilimin +2'si, kalan fark ağaçtaki başka
ajanın testleri). İki manifest `cargo fmt --check`,
`clippy -p dim-storage --all-targets -D warnings` temiz.

**Kapı (`scratch/dim-t14p-gates.py`, log `dim-t14p-gates.log`):** taban YEŞİL;
**10/10** mutant KIRMIZI ve her mutantta hedef test adı logda; her mutasyondan
sonra iki dosya sha256 **birebir** geri yazıldı.

**CI (ölçüldü):** kod `fe6a016` (11 dosya, **+796/−16**) → run `45500698994`
**10/10 YEŞİL** (`dim-storage` **811** iki OS'ta: macos-15 **606,42 s** /
ubuntu-latest **621,73 s**; `arayüz` **67 dosya / 1487 test** — yerel 1490
farkı ağaçtaki başka ajanın commit'siz testleri —, paket
`index-7QqQOak0.js` **732,70 kB** / gzip **194,37 kB**;
`masaüstü kabuk`, `windows güvenli depo`, SBOM, `sözleşmeler`, belge worker'ı,
sürüm paketi manifesti, kaynak arşivi yeşil).

**Dürüst sınırlar:** (a) Yalnız **orta** kısaltma: başta/sonda tek kalan `…`
(kırpık alıntı) ve tek parçaya inen kısaltma eşleştirilmez. (b) Her parça ≥ 8
karakter: kısa parçalı alıntı (ör. `“Mahkeme … fesih”`) eşleştirilmez ve
`bulunamadı` der — “uydurma” değil. (c) Sıra zorlanır ama **anlam** doğrulanmaz;
parçalar kaynakta ayrı bağlamlarda geçebilir, atlanan kısım hiç denetlenmez
(kaynak metin gösterilir). (d) Eşleşme uzunluğu alıntının uzunluğu **değildir**:
aralık ilk parçanın başından son parçanın sonuna kadardır; bu yüzden anchor bağı
kapalıdır. (e) Parçalar **tek kapsam içinde** (aynı sayfa/ardışık sayfa penceresi)
aranır; çok uzak sayfalara yayılan kısaltma eşleşmez. (f) Türkçe kesme işareti ve
ölçü işareti kuralları (T14n/T14o) değişmedi. (g) Sonuç **metin eşleşmesi**, anlam
değil; rapor kalıcı değil. (h) Gerçek Tauri penceresi + görsel QA **insan bekliyor**.

## F12-T14q — başı/sonu `…` ile kırpılmış alıntı da doğrulanır (2026-11-25)

**Ölçülen kusur (T14p'nin açık sınırı):** `…` yalnız alıntının **ortasında**
kısaltma sayılıyordu; `“… B”`, `“A …”` gibi **kırpık** alıntılar (hukuk
metinlerinde yaygın: cümlenin başı/sonu gösterilmeden yapılan alıntılar)
hiçbir katmanda bulunamıyor ve `not_found` (yanlış negatif) veriyordu.
`elided_segments` en az iki dolu parça istediği için tek parçalı kırpık alıntı
`elided` katmanlarına hiç girmiyor, tam alıntı katmanları da `…` karakterini
birebir aradığı için eşleşemiyordu (T14p dürüst sınır (a)).

**Kural:** `elided_segments` artık **kenar kırpmasını** ayrı tanır: alıntının
başında/sonunda kısaltma işareti varsa boş kalan uç parça atılır ve **tek
parça** yeterlidir (yine en az `MIN_QUOTE_CHARS` = 8 karakter). İç kısaltma
(`A … B`) değişmedi: en az iki dolu parça, her biri ≥ 8, kaynakta sırayla ve
örtüşmeden. Yalnız işaretlerden oluşan alıntı (`…`) kısaltılmış sayılmaz.
Eşleşme `normalized` + `elided` yöntemiyle raporlanır, **bağlanmaz** (alıntı
metni `…` taşıdığı için çekirdek `create_anchor` reddeder); kaynak metin
eşleşen aralık olarak gösterilir. Üç yol (dosya, tek emsal, kütüphane) aynı
`elided_segments` çözümünü kullanır; şema değişmedi (v68), kalıcı yazma yok.

- Kenar kırpması: `…` (U+2026), `...`, `[…]`, `[...]`; boş uç parça atılır.
- Kısa parça kuralı kırpmada da geçerli: `“Mahkeme…”` (7 karakter) eşleşmez.
- Tekrar: kırpık pasaj birden çok yerde geçerse `ambiguous`, adaylar `elided`.
- Kapsam notu (`QUOTE_EXTRACTION_NOTE`) ve üç yolun özet notları kırpmayı yazar.

**Testler/yerel:** Yeni **6** test: birim kuralı (kenar kabul / kısa ret /
yalnız işaret ret), dosya yolunda iki uç kırpma + eşleşen aralık + anchor
reddi, iki uç ayrı ayrı, kısa kalan parça → `not_found`, tekrar → `ambiguous`,
emsal yolunda tek alıntı **paritesi**, kütüphane araması. `intext_quotes`
modülü **86 → 92**; tam paket **819/819 yeşil, 928,67 s**
(`dim-t14q-libtest.log`). İki manifest `cargo fmt --check`,
`clippy -p dim-storage --all-targets -D warnings` temiz. Arayüz kodu
değişmedi (dize değişikliği yok).

**Kapı (`scratch/dim-t14q-gates.py`, log `dim-t14q-gates.log`):** taban YEŞİL
(8/8); **9/9 mutant KIRMIZI**, her mutantta hedef test adı logda; iki dosya
sha256 **birebir** geri yazıldı (`precedents.rs fafe5677…`,
`intext_quotes.rs 1e1b452e…`). **Dürüst (üç koşu):** ilk koşu araç `kill`'i
M2 mutantı yazılmışken kesti — ağaçta `clipped_start = false` kaldı; betiğe
SIGTERM'de geri yazma koruması eklendi, kaynak elle doğrulandı. İkinci koşu
temiz tabanla 6/9: M2 hedefi iki-uçlu senaryoydu (yanlış hedef) ve M8/M9 not
testleri kapsam notundaki `kırpılmıştır` sözcüğüne takılıyordu (eşdeğer
cümle); hedefler ve üç not iddiası `başı/sonu kırpılmış` ile keskinleştirildi,
**9/9** yeniden ölçüldü; ilk iki koşunun hükümleri kanıt sayılmadı.

**CI (ölçüldü):** kod `696ab7e` (2 dosya, **+256/−33**) → run `45515712295`
**10/10 YEŞİL** (`dim-storage` **817** iki OS'ta: macos-15 **575,05 s** /
ubuntu-latest **975,53 s**; `arayüz` 67 dosya / **1487** test — yerel 1490 farkı
ağaçtaki başka ajanın commit'siz 3 testi; paket `index-7QqQOak0.js`
**732,70 kB** / gzip 194,37 kB; `masaüstü kabuk`, `windows güvenli depo`,
SBOM, `sözleşmeler`, belge worker'ı, sürüm paketi manifesti, kaynak arşivi
yeşil). Yerel tam paket **819/819** (ağaçta başka ajanın 2 testi dâhil).

**Dürüst sınırlar:** (a) Kırpılan kısmın **ne olduğu denetlenmez** — kaynakta
yok; yalnız gösterilen parça aranır. (b) Tek parça eşiği 8 karakter: daha kısa
kırpık alıntı (`“Mahkeme…”`) eşleşmez — “uydurma” değil, `not_found`. (c)
Kırpık eşleşme **bağlanmaz** (kırpma iddiası doğrulanamaz); arayüz etiketi
“…” ile kısaltılmış kırpmayı da kapsar, dize değişmedi. (d) İç kısaltma
kuralları (T14p) ve çıkarım kuralları (T14n/T14o) değişmedi. (e) Sonuç
**metin eşleşmesi**, anlam değil; rapor kalıcı değil. (f) Gerçek Tauri
penceresi + görsel QA **insan bekliyor**.

## F12-T14r — kesme işareti yazımı (`’` ↔ `'`) alıntıyı düşürmez (2026-11-25)

**Ölçülen kusur:** Türkçe hukuk metinleri kesme işaretini tipografik `’` ile
yazar (`Anayasa’nın`, `6098 sayılı Kanun’un`, `İstanbul’da`); dilekçeye alıntı
çoğu zaman ASCII `'` ile geçer. Eşleşme katmanları harf/boşluk/ligatür/tire
farklarını eşitliyordu ama **kesme işaretini eşitlemiyordu**: doğru bir alıntı
dosya yolunda `not_found`, emsal/kütüphane yolunda `bulunamadı` veriyordu —
T14 serisinin kapattığı sınıftan bir yanlış negatif. Önce 5 test yazıldı:
4'ü kırmızı (`not_found`), biri (kesme işaretinin **silinmediği** kuralı) yeşil.

**Kural:** Yeni `apostrophe` katmanı (`ligature` ile `turkish_fold` arasında):
boşluklar teklenir; `’` (U+2019) ve `ʼ` (U+02BC) ASCII `'` sayılır; **harfler
korunur**. Kesme işareti **silinmez** — eksik/fazla kesme işareti eşleşmez.
`turkish_fold` ve `dehyphenated` katmanları da kesme işaretini eşitler, böylece
harf + kesme işareti (veya tire + kesme işareti) farkı birleştiğinde eşleşme
düşmez; saf kesme işareti farkı yine `apostrophe` olarak raporlanır. Kısaltılmış
alıntıda aynı eşitleme kısaltılmış harf/tire katmanlarında geçerlidir
(`method` = `elided`). Üç yol (dosya, tek emsal, kütüphane) aynı `QuoteTier`
çözümünü kullanır; dosya yolunun kendi katman listesi (`MatchTier`) aynı sırayla
güncellendi. Şema değişmedi (v68), kalıcı yazma yok. Eşleşme `normalized`
sayılır ve **bağlanmaz** (anchor birebir alıntı ister — T14q ile aynı kural).

**Arayüz:** `matchKind`/`method` tiplerine `apostrophe`; yöntem etiketi
(“kesme işareti”) hem `precedentMethodLabel` hem `MATCH_KIND_LABEL` üzerinden
gösterilir; normalize hükmü “normalize · kesme işareti” yazar. İki sözlük
anahtarı eklendi (`intextMethodApostrophe`, `matchApostrophe`); ekran kodu
değişmedi.

**Testler/yerel:** Yeni **8** test: saf kesme işareti farkı (dosya yolu, kaynak
metin, anchor reddi), **ters yön** (alıntı `’` ↔ kaynak `'`), harf + kesme
işareti, tire + kesme işareti, kırpık + kesme işareti (elided), **sayfa sınırını
aşan** alıntı + kesme işareti, silinmezlik (negatif), emsal/tek alıntı/kütüphane
paritesi. `intext_quotes` modülü **92 → 100**; tam paket **827/827**
yeşil, **734,08 s** (`dim-t14r-libtest.log`). İki manifest `cargo fmt --check`,
`clippy -p dim-storage --all-targets -D warnings` temiz. Arayüz **67 dosya /
1490 test** yeşil (3 assert), `tsc --noEmit` temiz.

**Kapı (`scratch/dim-t14r-gates.py`, log `dim-t14r-gates.log`):** taban YEŞİL
(Rust 12 apostrophe testi + iki arayüz dosyası); **12/12 mutant KIRMIZI**, her
mutantta hedef test adı logda; dört dosya sha256 **birebir** geri yazıldı
(`precedents.rs 7304e084…`, `intext_quotes.rs 73b1245b…`, `intext.ts
93651134…`, `precedents.ts 7fabfc0c…`). **Dürüst (üç koşu):** ilk koşu
**7/13 KIRMIZI · 5 YEŞİL · 1 ÖLÇÜLEMEDİ** — (i) M6 deseni iki kez eşleşti,
(ii) sayfa-sınırı testi yoktu (M8 yeşil), (iii) arayüz mutantları yanlış dosyada
koşuldu, (iv) **ElidedApostrophe katmanı gözlemlenebilir fark üretmiyordu**
(kısaltılmış alıntıyı ElidedTurkishFold/ElidedDehyphenated zaten yakalıyor,
raporlanan yöntem ikisinde de `elided`) → katman **kaldırıldı** (ölü karmaşıklık)
ve yerine iki eşitleme yolunu birlikte kapatan M9 kondu. İkinci koşu **10/12** —
M6 yeşil çünkü test yalnız bir yönü ölçüyordu (**ters yön testi eklendi**); M9
yeşil çünkü kısaltılmış alıntı ikinci eşitleme yoluyla yakalanıyordu (**M9 iki
yolu birlikte kapattı**). Üçüncü koşu **12/12**; ilk iki koşunun hükümleri kanıt
sayılmadı, kapı gevşetilmedi.

**CI (ölçüldü):** kod `149526e` (8 dosya, **+319/−22**) → run `45590044587`
**10/10 YEŞİL** (`dim-storage` **825** iki OS'ta: macos-15 **631,28 s** /
ubuntu-latest **1.626,00 s**; `arayüz` 67 dosya / **1487** test, paket
`index-FTO4acPO.js` **732,87 kB** / gzip **194,42 kB**; `masaüstü kabuk` 52
passed + 5 ignored, `windows güvenli depo` 30, SBOM, sözleşmeler, belge
worker'ı, sürüm paketi manifesti, kaynak arşivi yeşil).

**Dürüst sınırlar:** (a) Kesme işareti yalnız **eşitlenir**, silinmez: kaynakta
hiç kesme işareti yokken alıntıda varsa (ya da tersi) eşleşmez — Türkçe yazımda
bu gerçek bir farktır. (b) `‘` (U+2018, açılış tek tırnak) ve `´` eşitlenmez;
yalnız `'` / `’` / `ʼ` ailesi. (c) Katman **harf** sadeleştirmez; harf farkı
varsa eşleşme `turkish_fold`/`dehyphenated` etiketiyle gelir. (d) Kesme işareti
eşleşmesi `normalized`dır, kaynağa **bağlanmaz**; arayüz “birebir değil” yazar.
(e) Kütüphane **arama** eşleştiricisi (`dim_evidence::normalize` /
`locate_in_text`) bu turda değişmedi — arama sorgusunda kesme işareti farkı
eşleşmeyebilir; ayrı iş — **T14s'de kapatıldı** (aşağıda). (f) Sonuç **metin
eşleşmesi**, anlam değil; rapor kalıcı değil. (g) Gerçek Tauri penceresi +
görsel QA **insan bekliyor**.

## F12-T14s — arama kesme işareti yazımını eşitler (Tam kip + kütüphane konumu) (2026-11-25)

**Ölçülen kusur:** T14r alıntı doğrulamasında `’` ↔ `'` farkını kapattı; ama
**arama** yolu (`SearchMatcher` / `search_match`) kesme işaretini
eşitlemiyordu. İki görünür sonuç: (1) **Tam** kipinde `Anayasa'nın` yazan sorgu
`Anayasa’nın` yazan belgeyi bulamıyordu — doğrulama bayt bayt
`turkish_lower(collapse_ws())` karşılaştırıyor, `’` ile `'` farklı kod noktası;
`İfade`/`Esnek` kipleri belirteçlere ayırdığı için zaten eşleşiyordu, yani kip
ayrımı sessiz bir yanlış negatif üretiyordu. (2) Kütüphane aramasında eşleşme
bulunsa bile `locate_in_text` konumu bulamıyor, `match_start`/`match_length`
boş kalıyor, snippet metnin başından gösteriliyordu. Önce 4 test yazıldı:
**2 KIRMIZI** (Tam kip iki yönü, kütüphane konumu), negatif kural testleri
(işaret silinmez) yeşil.

**Kural:** `fold_apostrophe` — `’` (U+2019) ve `ʼ` (U+02BC) ASCII `'` sayılır;
harf ve boşluk korunur, işaret **silinmez** (T14r kuralının arama karşılığı).
`Tam` kipinin samanlığı (`fold_ws_into`) ve iğnesi (`SearchMatcher::new`) aynı
eşitlemeyi kullanır; referans uygulama (`search_match`) da eşitler, böylece
hızlı doğrulayıcı ile referans birebir kalır (eşdeğerlik testi kesme işareti
örnekleriyle genişletildi). Kütüphane konumu `locate_in_text` son katmanı
`normalize_with_map` yerine `turkish_fold_with_map` kullanır (harf + kesme
işareti birlikte; konum eşlemesi korunur). `İfade`/`Esnek` belirteç kuralı
değişmedi (kesme işareti zaten ayırıcıdır). Şema değişmedi (v68), kalıcı yazma
yok, arayüz kodu değişmedi.

**Testler/yerel:** Yeni **4** test: Tam kip iki yön + üç kip paritesi;
eşleştirici düzeyinde silinmezlik (üç kip + referans); dosya aramasında uçtan
uca silinmezlik negatifi; kütüphanede üç kip + konum/uzunluk + silinmezlik.
Eşdeğerlik testine 2 metin + 3 iğne kesme işareti örneği eklendi. Tam paket
**831/831** yeşil, **736,07 s** (`dim-t14s-libtest-final.log`); iki manifest
`cargo fmt --check`, `clippy -p dim-storage --all-targets -D warnings` temiz.
Arayüz kodu değişmedi (yerel vitest koşulmadı; CI `arayüz` işi kapsar).

**Kapı (`scratch/dim-t14s-gates.py`, log `dim-t14s-gates.log`):** taban YEŞİL
(16 apostrophe testi + eşdeğerlik testi); **5/5 mutant KIRMIZI** (Tam samanlık,
Tam iğne, referans, silme, kütüphane konumu), her mutantta hedef test adı
logda; iki dosya sha256 **birebir** geri yazıldı (`parsing.rs 3ed33a0c…`,
`precedents.rs 380f1c09…`). **Dürüst (iki koşu):** ilk koşu **4/5** — M4 (silme
mutantı) YEŞİL kaldı çünkü FTS **aday daraltması** işaretsiz sorguya hiç aday
üretmiyor, eşleştirici kuralı ölçülmüyordu → eşleştirici düzeyinde birim testi
eklendi (`search_matcher_does_not_treat_missing_apostrophe_as_equal`), kapı
**baştan** koşuldu; ilk koşunun hükümleri kanıt sayılmadı.

**CI (ölçüldü):** kod `3724e93` (2 dosya, **+186/−8**) → run `45607307259`
**10/10 YEŞİL** (`dim-storage` **829** iki OS'ta: macos-15 **612,41 s** /
ubuntu-latest **1.234,68 s**; yerel 831 farkı ağaçtaki başka ajanın commit'siz
**2** testi; `arayüz` 67 dosya / **1487** test, paket `index-FTO4acPO.js`
**732,87 kB** / gzip **194,42 kB**; `masaüstü kabuk` 52 passed + 5 ignored,
`windows güvenli depo` 30, SBOM, sözleşmeler, belge worker'ı, sürüm paketi
manifesti, kaynak arşivi yeşil).

**Dürüst sınırlar:** (a) Kesme işareti yalnız **eşitlenir**, silinmez —
eksik/fazla işaret eşleşmez; (b) `‘` (U+2018) ve `´` eşitlenmez; yalnız
`'`/`’`/`ʼ` ailesi; (c) `Tam` kipi artık kesme işareti **yazımına** duyarsız,
noktalamaya duyarlı kaldı (virgül/tire eşitlenmez — F15 kusur #35/#36
davranışı korunur); (d) kütüphane konumu harf + kesme işaretini birlikte
eşitler; satır sonu tire birleştirmesi (`dehyphenate`) konum katmanında yok,
`kredi-kartı` ↔ `kredi kartı` gibi noktalama farklarında konum bulunmayabilir
— **noktalama köprüsü T14t'de kapatıldı** (aşağıda); tek belirteçteki satır
sonu tiresi (`bedellini`) **T14u'da kapatıldı** (aşağıda); (e) sonuç **metin eşleşmesi**,
anlam değil; (f) gerçek Tauri
penceresi + görsel QA **insan bekliyor**.

## F12-T14t — arama konumu noktalama köprüsünü kurar (İfade/Esnek) (2026-11-25)

**Ölçülen kusur:** `İfade`/`Esnek` eşleştiricisi sorguyu **belirteç dizisi**
olarak doğrular ve belirteçlerin arasına noktalama girebilir (`kredi kartı`
→ `kredi-kartı`, `reddine karar` → `reddine, karar`); ama `locate_in_text`
katmanları (birebir → boşluk → harf + kesme işareti) yalnız **bitişik alt
dize** arıyordu. Sonuç: kütüphane aramasında eşleşme bulunuyor (`matched=1`)
ama `match_start`/`match_length` boş kalıyor, snippet metnin **başından**
gösteriliyor ve arayüz «konum bulunamadı» yazıyordu (T14s dürüst sınır (d);
T14s'in `kredi-kartı` ↔ `kredi kartı` örneği tam bu sınıftı). Önce uçtan uca
test yazıldı: **KIRMIZI** (`kip Phrase snippet eşleşmeyi göstermeli`); testin
`matched=1` assert'i geçtiği için kusurun eşleşmede değil **konum**
katmanında olduğu ölçüldü.

**Kural:** `locate_in_text` artık **kip farkındadır** ve son katman **belirteç
köprüsüdür**:

- `İfade`: iğne belirteçleri (eşleştiricinin kendi `exact_tokens`'ı) konum
  eşlemeli `turkish_lower` metninde **bitişik** aranır (arada noktalama
  serbest); son belirteç **tam** olmalı.
- `Esnek`: aynı arama `normalize_with_map` (≡ `dim_evidence::normalize`)
  üzerinde; son belirteç **önek** olabilir (`kredi kart` → `kredi-kartı`).
- Konum, ilk belirtecin başından son belirtecin sonuna **kaynak aralığıdır**;
  aradaki noktalama (tire, virgül, eğik çizgi, tırnak, satır sonu) uzunluğa
  dahildir — «`match_length` = kaynak aralığı» kuralı; konum uydurulmaz.
- `Tam` kipi **noktalamaya duyarlı kalır** (F15 #35/#36): köprü katmanı
  yalnız belirteç kiplerinde çalışır; `Tam`'da `kredi kartı` sorgusu
  `kredi-kartı` metnini bulmaz. Künye kipi metin konumu üretmez.
- Eşleştirici doğrulaması **değişmedi** (aynı `SearchMatcher`/`search_match`);
  köprü yalnız eşleşmenin **yerini** bulur. İğne tokenizer'ı ikinci kez
  yazılmadı: `parsing::exact_tokens`/`fold_tokens` `pub(crate)` açıldı
  (drift kaynağı yok).

**Testler/yerel:** Yeni **2** test: (1) uçtan uca (`search_precedents`) —
`Kredi-kartı` yazan kararda `kredi kartı` sorgusu `İfade` **ve** `Esnek`
kipinde eşleşir, snippet `…Kredi-kartı…` penceresini gösterir (metnin
başından değil), `match_start` 11 karakterlik kaynak aralığını verir;
`Esnek` öneği (`kredi kart`) aynı aralığı verir; `Tam` kipi 0 eşleşme.
(2) birim — kip sınırı (`Tam`/künye konum üretmez), `İfade` son belirteçte
önek kabul etmez, `Esnek` eder, virgül köprüsü `(9,14)`, bitişik olmayan
belirteçte konum **uydurulmaz**. Eşdeğerlik testine 2 metin eklendi.
Tam paket **833/833 yeşil, 826,73 s** (`dim-t14t-libtest.log`; fark: ağaçta
başka ajanın commit'siz testleri); iki manifest `cargo fmt --check`,
`clippy -p dim-storage --all-targets -- -D warnings` temiz. Arayüz kodu
değişmedi.

**Kapı (`scratch/dim-t14t-gates.py`, log `dim-t14t-gates.log`):** taban
YEŞİL; **7/7 mutant KIRMIZI** (Tam kip sınırı, İfade önek sınırı, konum
başlangıcı, uzunluk, bitişiklik kapısı, Esnek tokenizer kayması, ±1 kaynak
aralığı), her satırda hedef test adı; kaynak sha256 `11570f21…`
**birebir** geri yazıldı. Tek koşu (EŞLEŞMEDİ/etkisiz mutant yok).

**CI (ölçüldü):** kod `d70a91f` (2 dosya, **+238/−7**) → run `45625674115`
**10/10 YEŞİL** (`dim-storage` **831** iki OS'ta: macos-15 **604,58 s** /
ubuntu-latest **1.019,37 s**; yerel 833 farkı ağaçtaki başka ajanın commit'siz
2 testi; `arayüz` 67 dosya / **1487** test, paket `index-FTO4acPO.js`
**732,87 kB** / gzip **194,42 kB**; `masaüstü kabuk` 52 passed + 5 ignored,
`windows güvenli depo` 30, SBOM, sözleşmeler, belge worker'ı, sürüm paketi
manifesti, kaynak arşivi yeşil).

**Dürüst sınırlar:** (a) Köprü **noktalama** farkını kapatır; tek belirtecin
içindeki satır sonu tiresi (`bedel-\nlini` → `bedellini`) **T14u'da kapatıldı**
(aşağıda) — arama eşleştiricisi artık `dehyphenate` çekirdeğini bilir; (b) `Tam` kipi
noktalamaya duyarlı kaldı (F15 #35/#36 korunur) ve köprü orada hiç çalışmaz;
(c) konum **kaynak aralığıdır** — sorgu dizesinden uzun olabilir (aradaki
noktalama dahil), bu bilinçli; (d) snippet içindeki vurgu (`Highlight`) hâlâ
**birebir** sorgu dizesini arar; köprülenmiş eşleşme vurgulanmaz, yalnız
pencere ve konum satırı düzelir — **T14v'de kütüphane yolu için kapatıldı**
(aşağıda); dosya sonuçları konum alanı taşımadığı için orada birebir vurgu
sürer; (e) sonuç **metin
eşleşmesi**, anlam değil; (f) gerçek Tauri penceresi + görsel QA **insan
bekliyor**.

## F12-T14u — arama tek belirteçteki satır sonu tiresini birleştirir (2026-11-25)

**Ölçülen kusur:** İki yana yaslı PDF/OCR metni kelimeyi satır sonunda böler
(`bedel-\nlini`); kullanıcı bitişik yazar (`bedellini`). Alıntı doğrulaması
`dehyphenate` katmanını **biliyordu** (T14r'den beri `dehyphenate_with_map`),
ama **arama** eşleştiricisi (`SearchMatcher`/`search_match`) ve kütüphane
konumu (`locate_in_text`) bilmiyordu: `İfade`/`Esnek` kipinde `matched=0` —
sessiz yanlış negatif (T14t dürüst sınır (a)). Önce testler yazıldı:
**KIRMIZI** (`kip Phrase: satır sonu tiresi`, `kip Phrase snippet eşleşmeyi
göstermeli`).

**Kural:**

- **Tek çekirdek:** birleştirme kuralı `parsing::dehyphenated_chars`tır
  (her çıktı karakteriyle **kaynak indeksini** verir). Alıntı doğrulamasının
  `dehyphenate_with_map`i kendi kopyasını bırakıp bu çekirdeği okur — ikinci
  uygulama drift kaynağıdır; artık yok.
- **Eşleştirici:** `İfade`/`Esnek` kipinde önce mevcut doğrulama koşar
  (değişmedi); bulunamazsa **dehyphenate edilmiş metinde** aynı belirteç
  dizisi aranır. `İfade` harfleri korur, `Esnek` `dim_evidence::normalize`
  uygular (kipin kendi kuralı). `Tam` kipi **noktalamaya duyarlı kalır**
  (F15 #35/#36) — birleştirme orada çalışmaz; künye kipi konum üretmez.
- **Referans uygulama:** `search_match` aynı katmanı bilir; eşleştirici ile
  referans birebir aynı hükmü verir (eşdeğerlik testi dört yeni metin/iğne
  çiftiyle genişletildi).
- **Konum:** `locate_in_text` `İfade`de harf koruyan, `Esnek`te harf
  sadeleştiren dehyphenate metni üzerinde belirteç dizisini arar; konum
  **kaynak aralığıdır** — tire ve satır sonu uzunluğa dahildir
  (`bedel-\nlini` → 11 karakter), snippet kaynağı gösterir.
- **Yanlış birleştirme kapıları:** tire ile kelime arasında satır sonu
  **yoksa** tire gerçektir, korunur (`kredi-kartı` → birleştirilmez);
  **iki ve daha çok** satır sonu paragraf/sayfa ayrımıdır, birleştirilmez;
  yumuşak tire (`U+00AD`) görünmez yazım farkıdır, her yerde atılır.

**Testler/yerel:** Yeni **3** test: (1) `parsing` — eşleştirici + referans
paritesi: `İfade`/`Esnek` eşleşir, `Tam` eşleşmez, `BEDEL-\nLİNİ` Türkçe
küçültmeyle eşleşir, yumuşak tire atılır, gerçek tire ve paragraf ayrımı
birleştirilmez, harf kuralı kipten gelir (`şir-\nket` ↔ `sirket` yalnız
`Esnek`). (2) `precedents` uçtan uca (`search_precedents`) — `bedellini`
sorgusu iki kipte `matched=1`, snippet `…bedel-\nlini…` penceresini gösterir,
`match_start` + **11** karakter kaynak aralığı; `Tam` 0; `kredikartı` 0.
(3) birim — konum kip sınırı (`Tam` None), `(11,11)` iki kipte, gerçek tire
None, iki satır sonu None, `İfade` harf sadeleştirmez / `Esnek` sadeleştirir
`(0,8)`, yumuşak tire `(0,10)`. Eşdeğerlik testine 4 metin + 4 iğne.
Tam paket **836/836 yeşil, 761,69 s** (`dim-t14u-libtest.log`); iki manifest
`cargo fmt --check`, `clippy -p dim-storage --all-targets -- -D warnings`
temiz. Arayüz kodu değişmedi.

**Kapı (`scratch/dim-t14u-gates.py`, log `dim-t14u-gates.log`):** taban
YEŞİL; **14/14 mutant KIRMIZI** (İfade/Esnek katmanı kaldırma, kip sızıntısı
iki yönde, `Tam` kipi bulaşması, yumuşak tire, iki satır sonu, satır sonu
kapısı, ucuz ön kapı, konum katmanı iki kip, konum harf sızıntısı, kaynak
indeksi eşlemesi, referans eşdeğerliği iki kip), her satırda hedef test adı;
kaynak sha256 `69be5b47…` / `48c14bcb…` **birebir** geri yazıldı. İki dürüst
yeniden koşu: (1) 19:16 koşusu cron turu kesintisiyle **SIGTERM** aldı —
betik kaynakları geri yazdı (sha256 doğrulandı), o koşunun hükmü kanıt
sayılmadı; (2) yeniden koşuda **13/14** — M7 (`breaks == 1` → `breaks <= 1`)
**YEŞİL kaldı** çünkü bu dalda dış satır-sonu kapısı aynı kuralı zaten
koruyor (iki savunma yedekli; mutasyon cebirsel olarak etkisiz). Mutant
«satır sonu yoksa tire gerçektir» kuralını iki savunmayı **birlikte**
kaldırarak kıracak biçimde düzeltildi → **14/14 KIRMIZI**; ilk 13/14
koşusunun hükümleri kanıt sayılmadı.

**CI (ölçüldü):** kod `72615b6` (2 dosya, **+420/−51**) → run
`45663070421` **10/10 YEŞİL** (`dim-storage` **834** iki OS'ta: macos-15
**589,29 s** / ubuntu-latest **1.259,61 s**; yerel 836 farkı ağaçtaki başka
ajanın commit'siz 2 testi; `arayüz` 67 dosya / **1487** test, paket
`index-FTO4acPO.js` **732,87 kB** / gzip **194,42 kB** — değişmedi;
`masaüstü kabuk` 52 passed + 5 ignored, `windows güvenli depo` 30, SBOM,
sözleşmeler, belge worker'ı, sürüm paketi manifesti, kaynak arşivi yeşil).

**Dürüst sınırlar:** (a) Birleştirme yalnız **ASCII tire** (`-`) + tek satır
sonu + harf/rakam içindir; en/em tire (`–`, `—`) ve `U+2011` kapsam dışı —
PDF üreticisi onları yazarsa eşleşmez; (b) `Tam` kipi noktalamaya duyarlı
kaldı, birleştirme orada çalışmaz; (c) konum **kaynak aralığıdır** (tire +
satır sonu dahil), sorgu dizesinden uzundur — bilinçli; (d) snippet vurgusu
(`Highlight`) hâlâ birebir sorguyu arar; birleştirilmiş eşleşme vurgulanmaz,
yalnız pencere ve konum satırı düzelir (ayrı arayüz işi) — **T14v'de
kütüphane, T14w'de dosya yolu için kapatıldı** (aşağıda); ancak dosya
**aday üretimi** satır sonu tiresini bilmez (`bedellini` → 0 sonuç, T14w'de
ölçüldü — ayrı dilim);
(e) sonuç **metin
eşleşmesi**, anlam değil; (f) gerçek Tauri penceresi + görsel QA **insan
bekliyor**.

## F12-T14v — kütüphane snippet vurgusu kaynak aralığından çizilir (2026-11-25)

**Ölçülen kusur:** T14t (noktalama köprüsü) ve T14u (satır sonu tiresi)
aramanın **eşleştiğini** ve `match_start`/`match_length`in **kaynak
aralığını** verdiğini kanıtladı; ama sonuç kartı vurguyu hâlâ birebir
`indexOf` ile arıyordu. `kredi kartı` sorgusu `Kredi-kartı` metninde,
`bedellini` sorgusu `bedel-\nlini` penceresinde eşleşiyor; snippet görünüyor,
**vurgu yok** — kullanıcının eşleşmenin *nerede* olduğunu göremediği sessiz
arayüz kusuru (iki dilimin ortak dürüst sınırı (d)). Önce testler yazıldı:
eski vurgu koduyla ekran testleri **2 KIRMIZI** (köprü ve tire senaryoları;
üçüncü negatif test yeşil), yeni kodla **3/3 yeşil** ölçüldü.

**Kural:**

- **Tek kaynak konum:** vurgu çekirdeğin ölçtüğü üçlüden türetilir —
  `snippetHighlightSpan(hit)` = `matchStart - snippetStart + (… öneki)` ve
  `matchLength` (`lib/search-scope.ts`). Arayüz kendi eşleştirmesini
  **yapmaz**; ikinci bir eşleştirme uygulaması drift kaynağıdır.
- **Kod noktası sayımı:** çekirdek konumları Rust `char` sayısıdır; arayüz
  `Array.from` ile kod noktası indeksleri kullanır (astral karakter UTF-16
  birim sayımını kaydırmaz).
- **Pencere kuralı:** snippet metnin ortasından başlarsa başına `…` eklenir
  (`snippet_window`); önek yalnız `snippetStart > 0` **ve** ilk karakter `…`
  iken sayılır. Pencereyi taşan aralık **görünen kısmıyla** kırpılır;
  eşleşme pencereyle kesişmiyorsa `null` — **uydurma vurgu yok**.
- **Kapsam:** yalnız emsal kütüphanesi sonuçları (konum alanlarını taşıyan
  tek yol). Dosya sonuçları (`SearchHit`) konum alanı taşımaz; orada birebir
  vurgu aynen sürer — ayrı dilim.

**Testler/yerel:** Yeni **9** test. Lib (`search-scope.test.ts`, +6): kaynak
konumunun snippet kod noktasına çevrimi `…` önekiyle; satır sonu tiresi 11
kod noktası; pencere baştan başlarken kaydırma yok; pencere sonunu taşan
aralık kırpılır; astral karakter (😀) kod noktası sayımı; `matchStart`/
`matchLength` boş, 0 ya da pencere dışı → `null`. Ekran testleri
(`Search.test.tsx`, +3): uçtan uca `bedellini` sorgusu `bedel-\nlini` işaretini
çizer (birebir arama bu metinde bulamaz), `kredi kartı` sorgusu `Kredi-kartı`
işaretini çizer, künye eşleşmesinde (`matchStart=null`) işaret **yok**.
Arayüz tam paket **67 dosya / 1499 test yeşil** (`TZ=UTC`, node 22.23.1;
fark: ağaçtaki başka ajanın commit'siz testleri), `tsc --noEmit` temiz. Rust
kodu değişmedi.

**CI (ölçüldü):** kod `56d8f0b` (4 dosya, **+222/−6**) → run
`45689775795` **10/10 YEŞİL** (`dim-storage` **834** iki OS'ta: macos-15
**597,19 s** / ubuntu-latest **1.633,01 s**; `arayüz` 67 dosya / **1496**
test — 1487 + bu dilimin 9 testi, paket `index-DserMZ2E.js` **733,36 kB** /
gzip **194,60 kB**, +0,49 kB; `masaüstü kabuk` 52 passed + 5 ignored,
`windows güvenli depo` 30, SBOM, sözleşmeler, belge worker'ı, sürüm paketi
manifesti, kaynak arşivi yeşil).

**Dürüst sınırlar:** (a) vurgu **kaynak aralığını** gösterir; noktalama
köprüsünde `Kredi-kartı` (aradaki tire dahil) boyanır, sorgu dizgesi değil —
bilinçli; (b) pencereyi taşan uzun eşleşmede yalnız görünen kısım
işaretlenir; (c) **dosya** sonuçlarında konum alanı yok — vurgu orada
birebir sorguyla sınırlıydı — **T14w'de kapatıldı** (aşağıda); `Tam` kipinin
noktalama duyarlılığı (F15 #35/#36) değişmedi; (d) sonuç **metin eşleşmesi**,
anlam değil; (e) gerçek Tauri penceresi + görsel QA **insan bekliyor**.

## F12-T14w — dosya sonucu eşleşmenin konumunu ve penceresini taşır (2026-11-26)

**Ölçülen kusur:** T14v kütüphane kartının vurgusunu çekirdeğin ölçtüğü
kaynak aralığına bağladı, ama **dosya** sonuçları (`SearchHit`) konum alanı
taşımıyordu: kart eşleşmeyi birebir `indexOf` ile arıyor, metni **baştan**
600 karakterde kesiyordu. Sonuç: (1) `İfade` köprüsüyle bulunan eşleşme
(`kredi kartı` ↔ `Kredi-kartı`) **vurgusuz** kalıyordu; (2) eşleşme 600.
karakterden sonraysa **hiç görünmüyordu** — kullanıcı sonucu görüyor,
eşleşmenin *yerini* göremiyordu (T14v dürüst sınırı c).

**Kural:**

- **Tek konumlayıcı:** `SearchHit` artık `matchStart`/`matchLength` taşır;
  değer kütüphanenin **aynı** `locate_in_text` fonksiyonundan gelir
  (`precedents::locate_in_text` `pub(crate)` — ikinci uygulama yok).
- **Tek pencere:** `snippet`/`snippetStart` kütüphanenin **aynı**
  `snippet_window` kuralıyla (240 karakter, 60 öncül) üretilir; `rawText`
  tam metin olarak kalır (okuyucu/uyum). Eşleşme geç gelse bile pencere onu
  içerir; metnin tamamı artık karta basılmaz.
- **Çapa tek çekirdek:** doğrulayıcının sözcük başı çapası
  (`anchored_contains`) `anchored_find`e ayrıldı; konumlayıcının alt dize
  katmanları **aynı** fonksiyonu okur. `İfade` **tam belirteç** ister
  (`kiraathane` içindeki `kira` işaretlenmez), `Esnek` son belirteç önekini
  kabul eder (vurgu **eşleşen tam belirteci** kapsar), `Tam` doğrulayıcının
  kendi kuralına (yalnız baş sınırı) uyar.
- **Uydurma yok:** künye kipinde ya da konum bulunamadığında `matchStart`
  `null`; arayüz `snippetHighlightSpan` ile **yalnız** ölçülmüş aralığı
  çizer, yoksa birebir aramaya düşer.
- **Arayüz:** dosya kartı `hit.snippet` gösterir ve
  `snippetHighlightSpan(hit)` kullanır; span fonksiyonu iki kapsamın ortak
  tipiyle (`SnippetPositioned`) genişletildi — kütüphane ve dosya **tek**
  vurgu kuralı okur.

**Testler/yerel:** Yeni **8** test. Rust (`parsing`, +5): köprü konumu
(`Kredi-kartı` → 7/11), geç eşleşmede pencere (`matchStart` 360,
`snippetStart` 300, `…` öneki), sözcük başı çapası (`kiraathane` atlanır →
19/4), kod noktası + kesme işareti (😀 → 2/11), künyede konum **yok**
(`match_start None`, snippet baştan). Arayüz (`Search.test.tsx`, +3): köprü
eşleşmesi işaretlenir, geç eşleşme pencereye gelir ve `…` vurguya sayılmaz,
konum yoksa işaret çizilmez. **Kırmızı-önce dürüst ölçüm:** Rust testleri
alanlar yer tutucuyken **5/5 KIRMIZI** (`dim-t14w-red.log`); arayüz testleri
eski `Search.tsx` ile **2 KIRMIZI · 1 yeşil** (negatif kontrol), yedek
sha256 `19bc200d…` **birebir** geri yazıldı. Yerel: arayüz tam paket
**67 dosya / 1502 test yeşil** (`TZ=UTC`, node 22.23.1), `tsc --noEmit`
temiz; Rust tam paket **841/841 yeşil, 863,80 s** (`dim-t14w-libtest-full.log`;
fark: ağaçtaki başka ajanın commit'siz 2 testi); iki manifest fmt,
`clippy -p dim-storage --all-targets -- -D warnings` temiz (ilk koşu
`filter_next` lint'iyle kırmızıydı — `rfind`e çevrildi, **tam paket
düzeltmeden sonra** koşuldu), masaüstü `check --all-targets` temiz.
Kütüphane regresyonu: `library_search*` **20/20** ve iki kip-sınırı testi
yeşil — çapa kuralı kütüphane konumunu bozmadı.

**Kapı (`scratch/dim-t14w-gates.py`, log `dim-t14w-gates.log`):** taban iki
uçta YEŞİL; **7/7 KANIT** (tam-belirteç son sınırı, kip kuralı, konum
ölçümü, pencere başı, snippet penceresi, arayüz span çevrimi, kartın span
kullanımı), her satırda hedef test adı; dört dosya sha256 **birebir** geri
yazıldı (`Search.tsx 403859a54e9b…`, `parsing.rs ef1b29ea0c40…`,
`search-scope.ts 3d9572493b66…`, `precedents.rs 5075c2ed3069…`). Dürüst:
ilk koşu **6/7** — U2 deseni `span={snippetHighlightSpan(hit)}` iki kartta
da geçtiği için **HEDEF YOK**; desen dosya kartına daraltıldı, kapı
**baştan** koşuldu; ilk koşunun hükümleri kanıt sayılmadı.

**Ölçülen yeni kusur (bu dilimde kapatılmadı → T14x'te kapatıldı):** dosya
aramasında **FTS aday üretimi** satır sonu tiresiyle bölünmüş kelimeyi hiç
aday yapmıyor:
`bedellini` sorgusu `bedel-\nlini` metninde `İfade` kipinde **0 sonuç**
(ölçüldü; kütüphane yolu bulur). T14u'nun eşleştirici katmanı bu yolda
**ulaşılamaz** — doğrulayıcıya aday gelmiyor; yanlış negatif sürüyor. Ayrı
dilim (aday ifadesi + F15 maliyet ölçümü); bu dilimin konumu yalnız **dönen**
sonuçlar içindir.

**CI (ölçüldü):** kod `b4a0e47` (8 dosya, **+320/−16**) → run
`45709097229` **10/10 YEŞİL** (`dim-storage` **839** iki OS'ta: macos-15
**636,60 s** / ubuntu-latest **644,32 s**; `arayüz` 67 dosya / **1499** test
— 1496 + bu dilimin 3 ekran testi, paket `index-BP1oZUhg.js`
**733,32 kB** / gzip **194,60 kB**, −0,04 kB; `masaüstü kabuk` 52 passed +
5 ignored, `windows güvenli depo` 30, SBOM, sözleşmeler, belge worker'ı,
sürüm paketi manifesti, kaynak arşivi yeşil).

**Dürüst sınırlar:** (a) konum, katmanlı konumlayıcının ilk **çapalı**
geçişidir; eşleşmenin yeridir, anlamın kanıtı değil; (b) `Esnek` kipinde son
belirteç önek olabildiği için vurgu **eşleşen tam belirteci** kapsar (sorgu
dizesinden uzun olabilir); (c) `Tam` kipinin doğrulayıcısı yalnız **baş**
sınırına bakar — `kiraathane`nin başındaki `kira` `Tam` kipinde eşleşme
sayılır ve işaretlenir (doğrulayıcı davranışı değişmedi); (d) künye kipinde
konum üretilmez — vurgu yok (uydurulmaz); (e) dosya aramasında satır sonu
tiresiyle bölünmüş kelime bu dilimde aday olmuyordu — **T14x'te kapatıldı**
(aşağıda);
(f) `snippet` metnin tamamı değildir (240 karakter pencere) — `rawText` tam
metin olarak yük taşımaya devam eder; (g) sonuç **metin eşleşmesi**, anlam
değil; (h) gerçek Tauri penceresi + görsel QA **insan bekliyor**.

## F12-T14x — dosya aramasının aday üretimi satır sonu tiresini bilir (2026-11-26)

**Ölçülen kusur (T14w'den devralındı; bu turda yeniden üretildi):** T14u
eşleştiricisi `bedel-\nlini` metnini `bedellini` sorgusuna eşitler, ama dosya
aramasında FTS **aday** ifadesi yalnız düz belirteci arıyordu
(`normalized_text : "bedellini"`); satır doğrulayıcıya hiç gelmediği için
`İfade` kipinde **0 sonuç** dönüyordu. Aynı dilimde ikinci, daha derin bir
kusur ölçüldü: aday üretimi düzeltilse bile `Esnek` kipinde doğrulayıcıya
yalnız `normalized_text` veriliyordu; o sütun tireyi korur ama **satır sonunu
boşluğa** çevirdiği için dehyphenate katmanı (T14u) dosya yolunda **hiç
çalışmıyordu** (`bedel- lini`). İki kusur birlikte kapatıldı.

**Kural:**

- **Aday ifadesi bölünmeyi bilir:** `İfade` ve `Esnek` kipinde ifade, her sorgu
  belirtecinin **her olası bölünmesini** `NEAR(ilk parça, son parça)` olarak
  ayrıca arar (`dehyphenated_expression`); `Esnek` kipinde son parça önek
  kalır (doğrulayıcının son-belirteç önek kuralıyla aynı). Kararı yine
  `SearchMatcher` verir — genişleme yalnız **aday** kümesidir: gerçek tire
  (`kredi-kartı`), paragraf ayrımı (iki satır sonu) ve boşluklu yazım
  (`bedel lini`) aday olsa bile **eşleşmez** (test).
- **Tek üretici:** `narrow_expression` tek ifade üreticisine indirildi
  (`near_expression`); alternatifler aynı sütunu, aynı `NEAR` payını ve aynı
  önek kuralını okur — ikinci bir ifade biçimi yok.
- **Doğrulayıcı iki metni de alır:** sayfa taraması ve SQL sayımı
  `dim_search_verify(s.raw_text, s.normalized_text)` çağırır; `Tam`/`İfade`
  ikinci sütunu yok sayar, `Esnek` ham metinde dehyphenate katmanını koşar.
  "Hangi sütun okunur" ayrımı (`wants_normalized`) kaldırıldı; `search_total`
  de sayfayla **aynı** doğrulamayı kullanır.
- **`Tam` dar kalır:** doğrulayıcısı dehyphenate bilmediği için aday ifadesi
  genişletilmez (F15 #35/#36 noktalama duyarlılığı korunur).

**Testler/yerel:** Yeni **2** test + iki mevcut test genişletildi. Rust
(`parsing`): (1) `file_search_finds_a_word_broken_across_a_line` — iki kipte
`bedel-\nlini` ve yumuşak tire (`U+00AD`) eşleşir, gerçek tire/paragraf/boşluk
eşleşmez; `matchStart` 21 / `matchLength` 11 (kaynak aralığı), snippet kaynağı
gösterir; `Esnek` son-belirteç öneki (`bedelli`) bölünmüş kelimeyi yakalar;
sayım yolu ayrıca kırılır (`limit=1` → `hasMore` + SQL toplam, ve
`search_total`) — kısayol yolu SQL doğrulamasını gizlemesin; `Tam` 0 sonuç.
(2) `dehyphenate_candidates_are_bounded_and_mode_aware` — ifade biçimi
(`NEAR("b" "edellini", 2)`), `Esnek` önek kuralı, `Tam` dar kalır, alternatif
sınırı **64** (200 karakterlik belirteçte ifade < 20.000 bayt).
(3) `narrowing_matches_full_verification_set` korpusuna `itiraz-\nın reddine`
ve `itirazın red-\ndine` satırları eklendi (bölünme birinci ve ikinci
belirteçte; aday üretimi doğrulayıcının kabul ettiği satırı kaçırmamalı).
**Kırmızı-önce dürüst ölçüm:** eski aday ifadesiyle üç test de **KIRMIZI**
(`dim-t14x-red.log`): `file_search` `left: []`, `narrowing` beklenen satırı
kaybetti, ifade testi alternatifsiz; yedek sha256 `fc4e3160…` **birebir** geri
yazıldı. İkinci dürüst kırmızı: aday üretimi düzeltilip doğrulayıcı düzeltmesi
yapılmadan `Esnek` **0 sonuç** verdi — kusurun ikinci yarısı böylece
kanıtlandı. Test kurgusu da düzeltildi:
`narrowing_matches_full_verification_set` beklentisi artık üretimle **aynı
girdiyi** (iki metin) kullanır — yalnız `normalized_text` geçen eski kurgu
dehyphenate katmanını gizliyordu.

Yerel: `dim-storage` tam paket **843/843 yeşil, 824,23 s** (`1 ignored` =
ölçüm testi; fark: ağaçtaki başka ajanın commit'siz 2 testi); `parsing`
modülü **56/56**; iki manifest fmt, `clippy -p dim-storage --all-targets -- -D
warnings` temiz; masaüstü `check --all-targets` temiz (2 dk 18 s).

**F15 maliyeti (yerel ölçüm: `cargo test -p dim-storage --lib
measure_dehyphenate_cost -- --ignored --nocapture`; 3.000 tuzak + 30 bölünmüş
+ 30 düz, 21 tur):** ifade boyu `itirazın reddine` dar **47 B** → geniş
**749 B**, `bedellini` **30 B** → **398 B**. FTS sayımı (yalnız aday taraması,
3.420 segment): `itirazın reddine` p50 **1,11 → 2,90 ms** (eşleşen 30 → 60),
`bedellini` p50 **0,13 → 0,87 ms** (0 → 30). Sayfa (sayı hariç) `Esnek
bedellini` p50 **4,19 ms** / 21 aday; `İfade itirazın reddine` p50 **9,95 ms**
/ 21 aday; aynı sorgu sayı dahil p50 **13,94 ms** (toplam 60). Maliyet
genişlemenin doğal bedeli (16 alternatif); sıralama/küme değişmez.

**Kapı (`scratch/dim-t14x-gates.py`, log `dim-t14x-gates.log`):** ilk koşu
**8/11** — üç dürüst delik: (a) M6 (sınır 64→8) YEŞİL kaldı çünkü test sayıyı
**sabitin kendisiyle** karşılaştırıyordu → test 64'ü **sayıyla** pinler;
(b) M9 (sayımda yalnız `normalized_text`) YEŞİL kaldı çünkü sayfa `limit`i
dolmamıştı ve toplam **kısayoldan** geliyordu, SQL doğrulaması hiç koşmadı →
`limit=1` + `search_total` ölçümü eklendi; (c) M11 ("ardıl belirteçler düşer")
YEŞİL kaldı çünkü bu bir **gevşetme**, daraltma değil (aday kümesi büyür,
eşleşme kaybolmaz) → geçersiz mutant çıkarıldı, yerine "yalnız ilk belirteç
bölünür" (daraltma) kondu ve korpusa ikinci-belirteç bölünmesi eklendi. Kapı
**baştan** koşuldu: taban üç test YEŞİL, **11/11 KANIT** (İfade/Esnek adayı,
Tam kipi ayrımı, alternatifsiz üretim, ilk bölünme noktası, sınır 64→8, önek
kuralı, ham metinsiz doğrulama, yalnız-normalized sayım, ters parça sırası,
yalnız-ilk-belirteç); her satırda hedef test adı, kaynak sha256
`53e55d27…` **birebir** geri yazıldı; ilk koşunun hükümleri kanıt sayılmadı.

**CI (ölçüldü):** kod `baae531` (1 dosya, **+409/−39**) → run `45725632818` **10/10 YEŞİL** (`dim-storage` **841** iki OS'ta — 839 + bu dilimin 2 testi, `1 ignored` = ölçüm testi: macos-15 **628,67 s** / ubuntu-latest **617,37 s**; `arayüz` 67 dosya / **1499** test, paket `index-BP1oZUhg.js` **733,32 kB** / gzip **194,60 kB** — değişmedi; `masaüstü kabuk`, `windows güvenli depo` 30, SBOM, sözleşmeler, belge worker'ı, sürüm paketi manifesti, kaynak arşivi yeşil).

**Dürüst sınırlar:** (a) aday genişlemesi **tek bölünmeyi** kapsar — bir
belirteç satır sonunda **iki kez** bölünürse (`be-\ndel-\nlini`, üç ham
belirteç) FTS adayı üretilmez; söz dizimi üstel olurdu — **T14y'de
kapatıldı**; (b) alternatif sayısı
**64** ile sınırlı — çok uzun sorgularda kalan bölünmeler aday olmaz (düz
ifade korunur); (c) genişleme yalnız `normalized_text` indeksindedir; `Tam`
kipi bilinçli olarak dar kalır (noktalama duyarlı, F15 #35/#36); (d) FTS hâlâ
yalnız **aday** üretir — kesin hüküm `SearchMatcher`ın dehyphenate
katmanındadır; eşleşme **metin eşleşmesi**, anlam değil; (e) maliyet ölçümü
3.420 segmentlik yerel korpusta ve bu makinede alındı; 100k belge ölçeği (F15)
ve Windows/Linux donanımı ayrı; (f) `Esnek` sayımı artık ham metni de okur —
sayfa/sayım uyumu için gerekli, ölçülen p50 farkı yukarıda; (g) gerçek Tauri
penceresi + görsel QA **insan bekliyor**.

## F12-T14y — çok bölünmüş belirteç aday ifadesinde (2026-11-26)

**Ölçülen kusur (T14x'in dürüst sınırı (a); bu turda kırmızı-önce ölçüldü):**
T14x aday genişlemesi tek bölünmeyi kapsıyordu. Bir kelime satır sonunda **iki
kez** bölünürse (`be-\ndel-\nlini` → FTS'te üç ham belirteç) aday ifadesi
satırı hiç seçmiyordu; eşleştirici birleştirir ama satır doğrulayıcıya hiç
gelmediği için dosya aramasında **0 sonuç** dönüyordu. Devralınan iki test eski
aday ifadesiyle **2/2 KIRMIZI** (`dim-t14y-red.log`): uçtan uca test yalnız tek
bölünmüş satırı buldu (`left: ["Ödemede bedel-\nlini kalemi vardı."]`), ifade
testi iki bölünmeli alternatifi bulamadı.

**Kural:**

- **İki bölünme de aday olur:** `dehyphenate_alternatives` iki tur üretir:
  (1) T14x tek bölünmesi `NEAR(ilk parça, son parça)`; (2) **iki bölünme**
  `NEAR(ilk parça, orta parça, son parça)` — üç parça, aynı sütun, aynı `NEAR`
  payı (3), `Esnek` kipinde son parça yine önek. Dört+ parça bilinçli olarak
  aday değil; söz dizimi üstel olurdu.
- **Ayrı bütçe:** tek ve çift bölünmenin **ayrı 64'lük** bütçesi vardır
  (`MAX_DEHYPHENATE_ALTERNATIVES` / `MAX_DEHYPHENATE_MULTI_ALTERNATIVES`).
  200 karakterlik tek belirteçte tek bütçe dolsa bile 64 çift aday üretilir;
  sözleşme "64 tek + 64 çift", ifade **< 40.000 bayt** (test sayıyla pinler).
- **Tek üretici iki yardımcı:** parça üretimi `token_parts`ta, ifade biçimi
  `near_expression`da — ikinci bir biçim yok. Kararı yine `SearchMatcher`
  verir: genişleme yalnız **aday** kümesidir; gerçek tire (`be-del-lini`),
  paragraf ayrımı (iki satır sonu) ve boşluklu yazım (`be del lini`) aday olsa
  bile **eşleşmez**; `Tam` dar kalır (F15 #35/#36).

**Testler/yerel:** Yeni **1** test + iki mevcut test genişletildi (kırmızı
iskelet devralındı, hükümleri bu turda yeniden üretildi):
`file_search_finds_a_word_broken_across_two_line_breaks` — iki kez bölünmüş
kelime `İfade`/`Esnek` iki kipte bulunur (tek bölünme de bulunmaya devam eder),
paragraf/gerçek tire/boşluk eşleşmez, `matchStart`/`matchLength` kaynak
aralığını (**13** karakter) verir, snippet kaynağı gösterir, `Esnek` öneki
(`bedelli`) yakalar, sayı 2, `Tam` 0.
`dehyphenate_candidates_are_bounded_and_mode_aware` — `NEAR("be" "del"
"lini", 3)` biçimi, `Esnek`te `NEAR("be" "del" "li"*, 3)`, dört parça yok,
alternatif sayısı **128** (64 tek + 64 çift, sayıyla), ifade < 40.000 B.
`narrowing_matches_full_verification_set` korpusuna iki kez bölünmüş iki satır
eklendi (bölünme **birinci** ve **ikinci** belirteçte) — daraltma
doğrulayıcının kabul ettiği satırı kaçırmamalı. Yerel: `dim-storage` tam paket
**844 passed · 1 ignored · 0 failed, 779,95 s** (`dim-t14y-libtest-v2.log`;
`1 ignored` = ölçüm testi); `parsing` modülü **57/57**;
`library_search*` **20/20**; iki manifest `cargo fmt --check`, `clippy -p
dim-storage --all-targets -- -D warnings` temiz; masaüstü `check --all-targets`
**1 dk 10 s, temiz**.

**F15 maliyeti (aynı ölçüm testi: 3.000 tuzak + 30 bölünmüş + 30 düz, 21 tur;
3.420 segment):** ifade boyu `itirazın reddine` **749 → 2.801 B**, `bedellini`
**398 → 1.770 B**; FTS sayımı p50 **2,90 → 7,25 ms** / **0,87 → 3,15 ms**
(eşleşen 60); sayfa p50 (sayı hariç) `Esnek bedellini` **4,19 → 17,83 ms**,
`İfade itirazın reddine` **9,95 → 31,25 ms**; aynı sorgu sayı dahil **13,94 →
39,10 ms**. Aday/dönen küme değişmedi (21/20): maliyet **aday ifadesinin**
genişlemesidir (42 alternatif), doğrulama kümesinin değil. B-01 p95 hedefi 2 sn;
bu ölçüm 3.420 segmentlik korpusta ifade ayrıştırma ağırlıklıdır — 100k
belgede (F15) ayrıca ölçülmeli.

**Kapı (`scratch/dim-t14y-gates.py`, log `dim-t14y-gates.log`):** taban üç
test (uçtan uca, ifade biçimi, eşdeğerlik) YEŞİL; **11/11 KANIT · YEŞİL 0 ·
ÖLÇÜLEMEDİ 0**, her satırda hedef test adı yazılı; kaynak sha256 `78d9a79a…`
koşu öncesi ve sonrası **birebir** (bugün bu turda da doğrulandı). Mutantlar:
iki bölünme hiç üretilmez, çift bütçe 64→8, tek karakterlik orta parça, yalnız
ilk belirteç, yalnız `İfade` kipi, son parça öneki düşer, ilk bölünme atılır,
son geçerli nokta dışlanır, bütçe paylaşımı, bütçesiz üretim, tek bütçe
dolunca erken dönüş (T14x davranışı).

**CI (ölçüldü):** kod `0b095f8` (1 dosya, **+169/−25**) → run `45828943984`
**10/10 YEŞİL** (`dim-storage` **842** iki OS'ta — T14x 841 + 1 yeni, `1
ignored` ölçüm: macos-15 **667,63 s** / ubuntu-latest **1.006,21 s**; iş
süresi macos-15 13 dk 53 s / ubuntu 18 dk 22 s; `arayüz` 67 dosya / **1499**
test, paket `index-BP1oZUhg.js` 733,32 kB / gzip 194,60 kB — değişmedi;
masaüstü kabuk, windows güvenli depo 30, SBOM, sözleşmeler, belge worker'ı,
sürüm paketi manifesti, kaynak arşivi yeşil).

**Dürüst sınırlar:** (a) kapsam **iki bölünmedir** — üç+ bölünme (dört+ ham
parça) aday olmaz, söz dizimi üstel olurdu; (b) tek ve çift bütçe ayrı **64** —
çok uzun sorguda kalan bölünmeler aday olmaz (düz ifade korunur); (c) genişleme
yalnız `normalized_text` indeksindedir, `Tam` kipi bilinçli olarak dar kalır
(noktalama duyarlı, F15 #35/#36); (d) FTS yalnız **aday** üretir — kesin hüküm
`SearchMatcher`ın dehyphenate katmanındadır; eşleşme **metin eşleşmesi**,
anlam değil; (e) maliyet 3.420 segmentlik yerel korpusta ve bu makinede alındı;
100k belge ölçeği (F15) ve Windows/Linux donanımı ayrı; (f) gerçek Tauri
penceresi + görsel QA **insan bekliyor**.

## F12-T14z — satır sonundaki tipografik tire ailesi (2026-11-26)

**Ölçülen kusur (kırmızı-önce, bu turda):** `parsing::dehyphenated_chars`
tire olarak yalnız ASCII `-` biliyordu; yumuşak tire (`U+00AD`) her yerde
atılıyor ama **satır sonundaki** kırılma noktası birleştirilmiyordu. Word /
InDesign kaynaklı PDF'ler satır sonunda tipografik tire `‐` (`U+2010`) ya da
bölünmez tire `‑` (`U+2011`) yazar:

- `bedel‐\nlini` metni `bedellini` alıntısıyla **bulunmuyordu** — dosya
  aramasında 0 sonuç, tek emsal yolunda `mismatch`, belge yolunda `not_found`
  (üç yol da aynı çekirdeği okur).
- `bedel\u{00AD}\nlini` (yumuşak tire + satır sonu) de birleşmiyordu: yumuşak
  tire atılıyor, satır sonu kalıyordu — kelime yine iki belirteç.

Ham ölçüm (`dim-t14z-red.log`): `6 passed; 3 failed` — dosya araması
`left: []`, belge `not_found` 1, emsal `mismatch`.

**Kural:**

- **Tire ailesi:** `is_line_hyphen` = ASCII `-`, `U+2010`, `U+2011`. Satır
  sonu kuralı aynı: tire + (yalnız boşluk/sekme) + **tek** satır sonu
  (`\r\n` tek sayılır) + harf/rakam → tire ve satır sonu atılır.
- **Yumuşak tire:** görünmez; birleşme yoksa yine atılır (eski davranış),
  satır sonundaysa satır sonu da atılır.
- **En/em tire (`–`, `—`) aileye girmez** — çizgi/aralık işaretidir;
  `bedel–\nlini` birleştirilmez (negatif kontrol testle pinli).
- **Gerçek tire** (`kredi‑kartı`, satır sonu yok) ve **paragraf ayrımı** (iki
  satır sonu) korunur; `Tam` kipi noktalamaya duyarlı kalır (F15 #35/#36).
- **Tek çekirdek:** kural `parsing::dehyphenated_chars` ve ön kapısı
  `may_dehyphenate`te; alıntı doğrulamasının `dehyphenate_with_map` /
  `dehyphenate_turkish_with_map` katmanları, `locate_in_text` konumu ve
  `SearchMatcher` aynı yerden okur — ikinci uygulama yok.
- **Aday ifadesi değişmedi:** FTS tarafı zaten her bölünme noktasını `NEAR`
  ile arıyor (T14x/T14y); tipografik tire de bir ayırıcıdır, aday kümesi aynı.

**Testler/yerel:** Yeni **3** test (üç yol):

1. `file_search_finds_a_word_broken_with_a_typographic_hyphen` — `U+2010`
   tek bölünme, `U+2011` iki bölünme, yumuşak tire + satır sonu `İfade`/`Esnek`
   iki kipte bulunur; en tire `–`, satır sonu olmayan `U+2011` ve iki satır
   sonu **eşleşmez**; `matchStart`/`matchLength` kaynak aralığı (11 / 13),
   snippet kaynağı gösterir, sayı 3, `Tam` 0.
2. `quote_broken_with_a_typographic_hyphen_is_found_as_a_loose_match` — tek
   emsal yolu: `dehyphenated`, kaynak aralığı 32, tek geçiş; en tire
   `not_found`.
3. `quote_with_a_typographic_line_hyphen_is_found` — belge yolu:
   `dehyphenated` sayısı 1, `source_text` tireyi gösterir; en tire `not_found`.

Yerel: `dim-storage` tam paket **847 passed · 1 ignored · 0 failed, 815,07 s**
(`dim-t14z-libtest.log`; önceki 844 + 3); `hyphen` filtresi **19 passed ·
1 ignored**; iki manifest `cargo fmt --check`, `clippy -p dim-storage
--all-targets -- -D warnings` temiz; masaüstü `check --all-targets`
**2 dk 15 s, temiz**.

**F15 maliyeti (aynı ölçüm testi):** aday ifadesine dokunulmadı — ifade boyu
**birebir aynı** (`itirazın reddine` 2.801 B, `bedellini` 1.770 B), aday/dönen
kümesi **21/20**, eşleşen 60. Sayfa p50 (sayı hariç) `Esnek bedellini`
**18,46–19,78 ms**, `İfade itirazın reddine` **33,38–35,56 ms** (üç koşu;
T14y raporundaki 17,83/31,25 ms ile fark koşular arası salınım mertebesinde —
kod yolu değişmedi). Yeni kural yalnız tire ailesi taşıyan metinde ek tarama
yapar; bu korpusta tire ailesi ASCII.

**Kapı (`scratch/dim-t14z-gates.py`, log `dim-t14z-gates.log`):** taban
`hyphen` filtresi YEŞİL (19 passed); **8/8 KANIT · YEŞİL 0 · ÖLÇÜLEMEDİ/
EŞLEŞMEDİ 0**, her satırda hedef test adı; kaynak sha256 `254a8306…` koşu
öncesi/sonrası **birebir**. Mutantlar: `U+2010` aileden çıkar, `U+2011`
çıkar, en tire aileye **eklenir** (gevşetme — negatif kontrol testleri
düşürür, daraltma kanıtı değildir), yumuşak tire satır sonunda birleşmez,
paragraf ayrımı da birleştirilir (`breaks <= 2`), ASCII tire aileden çıkar
(regresyon), `may_dehyphenate` tipografik tireyi görmez, yumuşak tire
birleşme yoksa korunur.

**CI (ölçüldü):** kod `adf0fdc` (3 dosya, **+209/−32**) → run `45890911938`
**10/10 YEŞİL** (`dim-storage` **845** iki OS'ta — T14y 842 + bu dilimin 3
testi, `1 ignored` = ölçüm testi: macos-15 **593,20 s** / ubuntu-latest
**1.676,40 s**; iş süresi macos-15 **11 dk 50 s** / ubuntu **30 dk 42 s** —
ubuntu soğuk önbellek; entegrasyon testleri de yeşil, gerçek PDF düzeni
`intext_real_layout` dâhil; `arayüz` 67 dosya / **1499** test, paket
`index-BP1oZUhg.js` **733,32 kB** / gzip **194,60 kB** — değişmedi; masaüstü
kabuk, windows güvenli depo 30, SBOM, sözleşmeler, belge worker'ı, sürüm
paketi manifesti, kaynak arşivi yeşil).

**Dürüst sınırlar:** (a) aile ASCII + `U+2010` + `U+2011` + yumuşak tiredir;
en/em tire (`–`,`—`), figure dash (`U+2012`) ve `U+2015` **bilinçli olarak**
birleştirilmez (çizgi işaretleri — `bedel–\nlini` → `bedellini` eşleşmez);
(b) `U+2011` satır sonunda **değilse** gerçek tiredir, korunur; (c)
birleştirme tek satır sonuyla sınırlı, iki+ satır sonu paragraf/sayfa
ayrımıdır; (d) `Tam` kipi noktalamaya duyarlı kalır; (e) eşleşme **metin
eşleşmesi**, anlam değil; (f) sorgu PDF'ten satır sonu tiresiyle kopyalanmışsa
(`bedel-\nlini`) eşleştirici sorguyu birleştirmez — belge yine bulunur (düz
belirteç eşleşmesi), birleştirilmiş kelimeyle değil; bu durum bu dilimde
ölçülmedi (açık kayıt); (g) gerçek Tauri penceresi + görsel QA **insan
bekliyor**.

**T14aa kapatma notu (2026-11-27):** sınır (f) ölçüldü ve **kapandı** —
yukarıdaki «belge yine bulunur» ifadesi **eksikti**: düz yazılmış belge
(`bedellini`) kopyalanmış sorguyla **bulunmuyordu** (sorgu iki belirtece
ayrılıyordu); yalnız tireyi aynen taşıyan belge eşleşiyordu. Artık sorgu da
birleştirilir (§F12-T14aa).

## F12-T14aa — sorgu tarafı satır sonu tiresi (2026-11-27)

**Ölçülen kusur:** Kullanıcı alıntıyı PDF'ten kopyaladığında kelime ortasında
tire + satır sonu **sorguya** da girer (`bedel‐\nlini`, `bedel-\nlini`). Belge
tarafı bu yazımı T14u/T14z'den beri birleştiriyordu; ama sorgu iki belirtece
ayrıldığı için **düz yazılmış** belge (`bedellini`) hiç bulunamıyordu —
`İfade` ve `Esnek` kiplerinde sessiz **0 sonuç** (T14z dürüst sınır (f)).
Kırmızı-önce ölçüm bunu üç testte gösterdi; ayrıca eski davranışın **yanlış
pozitifi** de görüldü: aynı sorgu paragraf ayrımı taşıyan belgeyi
(`bedel-\n\nlini`) eşliyordu (iki belirteç iki belirtece).

**Kural:** `SearchQuery::resolve` — kip çözümlendikten sonra `İfade`/`Esnek`
sorgusu belgeyle **aynı çekirdekten** (`dehyphenated_chars`, tek uygulama)
geçirilir: satır sonundaki tire ailesi (ASCII, `U+2010`, `U+2011`) birleşir,
yumuşak tire (`U+00AD`) atılır. `Tam` noktalamaya duyarlı kalır (F15 #35/#36),
`Esas/karar` sorgusu serbest metin değildir. Ön kapı `may_dehyphenate`: tire
taşımayan normal sorguda tarama da, yeni dizge de yoktur — maliyet sorgu
başına **bir kez**, aday satırı başına değil.

**Neden tek nokta:** Üç tüketici de (sayfa, sayım, kütüphane araması) aynı
`resolve()` yolundan geçer → aday ifadesi (`fts_expression`), doğrulayıcı
(`SearchMatcher`) ve konum katmanı (`locate_in_text`) **aynı** birleşik
sorguyu görür; ikinci bir birleştirme kuralı yazılmaz, drift yok. Dönüşüm
gizli değil: `resolvedQuery` alanı birleşik biçimi taşır.

**Testler (kırmızı-önce 3/3 KIRMIZI, `dim-t14aa-red.log`):** (1) dosya
araması uçtan uca — düz + ASCII tireli + tipografik tireli belge kopyalanmış
sorguyla birlikte bulunur, gerçek tire / en tire / paragraf eşleşmez, konum 9
ve kaynak aralığı 11, tipografik ve yumuşak tire sorguda da birleşir, `Tam`
sınırı; (2) kütüphane araması uçtan uca — iki emsal, kaynak aralığı
`Kira bedel-\nlini ödemeyen`, snippet eşleşmeyi gösterir, `Tam` yalnız tireli
emsal; (3) çözümleme birimi — kip sınırları, gerçek tire, en tire, paragraf,
`Auto` → `Esnek`/`İfade`. Kırmızı koşuda eski davranışın yanlış pozitifi de
kayda geçti (`bedel-\n\nlini` belgesi eşleşiyordu).

**Yerel:** `dim-storage` tam paket **850 passed · 1 ignored · 0 failed,
858,39 s** (`dim-t14aa-libtest.log`; önceki 847 + bu dilimin 3 testi —
ağaçta başka ajanın commit'siz 2 testi dâhil, CI sayısı 848); `hyphen`
filtresi **22 passed** (`1 ignored` = ölçüm testi); iki manifest `cargo fmt
--check`, `clippy -p dim-storage --all-targets -- -D warnings` temiz; masaüstü
`check --all-targets` **2 dk 25 s** temiz.

**F15 maliyeti (aynı ölçüm testi):** aday ifadesine dokunulmadı — ifade boyu
**birebir aynı** (`itirazın reddine` 2.801 B, `bedellini` 1.770 B), aday/dönen
kümesi **21/20**, eşleşen 60; sayfa p50 (sayı hariç) `Esnek bedellini`
**19,28 ms**, `İfade itirazın reddine` **33,57 ms** — T14z aralığında
(18,46–19,78 / 33,38–35,56 ms). Yeni iş yalnız sorgu çözümlemesinde bir kez
(`may_dehyphenate` + ≤300 karakterlik tarama); aday satırı yolunda ek maliyet
yok.

**Kapı (`scratch/dim-t14aa-gates.py`, log `dim-t14aa-gates.log`):** taban
`hyphen` filtresi YEŞİL (**22 passed**); **8/8 KANIT · YEŞİL 0 · ÖLÇÜLEMEDİ/
EŞLEŞMEDİ 0**, her satırda hedef test adı; kaynak sha256 `7207de98…` koşu
öncesi/sonrası **birebir**. Mutantlar: sorgu birleştirmesi tümden kaldırılır,
birleştirme `Tam`a da uygulanır (gevşetme), yalnız yumuşak tire atılır, yalnız
`İfade` birleştirir (`Esnek` dışarıda), çekirdek yalnız ASCII tireyi tanır,
yalnız tek belirteçli sorgu birleştirilir, sorgudaki **tüm** tireler atılır
(gerçek tire de birleşir — gevşetme), çekirdek paragraf ayrımını da birleştirir
(`breaks <= 2`).

**CI (ölçüldü):** kod `a06ff09` (2 dosya, **+286/−0**) → run `45905743436`
**10/10 YEŞİL** (`dim-storage` **848** iki OS'ta — T14z 845 + bu dilimin 3
testi, `1 ignored` = ölçüm testi: macos-15 **638,67 s** / ubuntu-latest
**1.639,52 s**; iş süresi macos-15 **13 dk 09 s** / ubuntu **29 dk 58 s**;
`arayüz` 67 dosya / **1499** test, paket `index-BP1oZUhg.js` **733,32 kB** /
gzip **194,60 kB** — değişmedi; masaüstü kabuk, windows güvenli depo, SBOM,
sözleşmeler, belge worker'ı, sürüm paketi manifesti, kaynak arşivi yeşil).

**Dürüst sınırlar:** (a) birleştirme yine **tek** satır sonuyla sınırlıdır;
iki+ satır sonu paragraf ayrımıdır — ancak `Tam` kipi boşluğu sadeleştirdiği
için paragraf ayrımını ayırt **edemez** (`bedel- lini`), bu birleştirmeden
önce de böyleydi; (b) sorgu **bir kez** normalleşir: satır sonu tiresi taşıyan
sorgu, o noktada **gerçek** tire yazan belgeyi artık eşlemez
(`bedel-lini`) — düz yazılmış kelimeyi yazan sorguyla aynı davranış (bilinçli
tutarlılık); (c) `Tam` noktalamaya duyarlı kalır, birleştirme oraya sızmaz
(F15 #35/#36); (d) eşleşme **metin eşleşmesi**, anlam değil; (e) konum kaynak
aralığıdır (tire + satır sonu dahil) — uzunluk sorgu uzunluğundan farklı
olabilir; (f) vurgu: eşleşen sonuçlarda konum alanları kullanılır (bozulmadı);
konum **yoksa** yedek vurgu birleşik sorguyu snippet'te birebir arar — sonuç
değil, yalnız vurgu etkilenebilir; (g) 100k (F15) ve Windows/Linux donanımı bu
dilimde ölçülmedi; gerçek Tauri penceresi + görsel QA **insan bekliyor**.

## F12-T14ab — aramada PDF ligatürü (2026-11-27)

**Ölçülen kusur:** PDF fontları `fi`/`fl` çiftlerini **tek glif** yazar; metin
katmanından `taraﬂar` (`U+FB02`), `Tasﬁye` (`U+FB01`) döner. Alıntı
doğrulaması ligatürü F12-T14'ten beri açıyordu (`ligature` katmanı), **arama**
açmıyordu. Arama **aday** ifadesi `normalized_text` sütunundan gelir ve o sütun
ligatürü açar (`dim_evidence::normalize`) — yani FTS aday satırını **seçiyor**,
`Tam`/`İfade` **doğrulayıcısı** ham metni ligatür açmadan okuduğu için
**atıyordu**: `taraflar` sorgusu `taraﬂar` yazan sayfada sessiz **0 sonuç**
(kırmızı-önce: iki uçtan uca test KIRMIZI, `dim-t14ab-red.log`). Kusur **iki
yönlüydü**: PDF'ten kopyalanan ligatürlü sorgu (`taraﬂar`) düz yazılmış metni de
bulamıyordu. `Esnek` etkilenmiyordu (doğrulaması `normalized_text` okur) — kip
ayrımı sessiz yanlış negatif üretiyordu (T14x'te ölçülen "aday var, doğrulayıcı
atıyor" sınıfının aynısı).

**Kural:** ligatür bir **sunum** artefaktıdır — aynı harflerdir; bu yüzden
eşitlenmesi `Tam`ın noktalama duyarlılığını bozmaz (tire, virgül, boşluk
eşitlenmez; F15 #35/#36). Eşleme tablosu **tek yerde**: `dim_evidence::
ligature_expansion` (alıntı doğrulamasıyla aynı; ikinci eşleme yazılmadı).

- `Tam`: iğne ve samanlık **tek üreticiden** geçer (`fold_ws` / `fold_ws_into`:
  Türkçe küçük harf + boşluk tek + kesme işareti + ligatür). Önceden iğne
  `turkish_lower(collapse_ws())` ile, samanlık ayrı bir döngüyle katlanıyordu;
  bu dilim ikisini tek üreticiye indirdi (drift kaynağı kapandı).
- `İfade`: belirteçler ligatür açılmış ham metinde de aranır; **tire birleştirme
  katmanı** da ligatürü açar (bileşim: `tas-\nﬁye` → `tasfiye`).
- `Esnek`: değişmedi (`normalize` ligatürü zaten açıyordu) — üç kip artık aynı
  hükmü verir.
- Konum (`locate_in_text`, dosya + kütüphane aynı yol): yeni `fold_ws_with_map`
  katmanı harf sadeleştirmeden (Türkçe küçük harf + kesme işareti + ligatür)
  eşleşir; uzunluk **kaynak aralığından** gelir (`mapped_span`) — ligatür tek
  glif olduğu için `taraﬂar` aralığı **7** karakterdir (harf sadeleştiren eski
  katman 8 verirdi). `İfade` belirteç köprüsü (`turkish_lower_with_map`) de
  ligatürü açar: `taraflar arasında` sorgusu `taraﬂar, arasında` metninde
  köprüyle bulunur, konum virgül dahil **17** karakter.
- Ön kapı `may_expand_ligature`: ligatür taşımayan metinde ek dizge/tarama yok;
  `Tam` samanlığında açma zaten var olan katlama döngüsünün içinde (ek geçiş
  yok) — maliyet sorgu başına bir kez.

**Testler (kırmızı-önce 2/2 KIRMIZI):** (1) dosya araması uçtan uca — üç kipte
düz sorgu ligatürlü + düz sayfayı birlikte bulur (2), ligatürlü sorgu iki yönlü
eşleşir, ikinci aile (`ﬁ`), tire + ligatür bileşimi (`tas-\nﬁye`: `İfade`/
`Esnek` 2, `Tam` 1 — birleştirme `Tam`a sızmaz), ayrı yazılmış `taraﬂ ar`
birleşmez, `Tam` tireyi eşitlemez; konum `taraﬂar` için **9/7**, `tas-\nﬁye`
için **11/8**; snippet kaynağı gösterir. (2) kütüphane araması uçtan uca — üç
kipte ligatürlü ve düz emsal bulunur, ligatürlü emsalde konum kaynak aralığı
**7**; ters yön (ligatürlü sorgu) ve noktalama köprüsü + ligatür
(`taraflar arasında` → `taraﬂar, arasında`, **17**) doğrulanır.

**Yerel:** `dim-storage` tam paket **852 passed · 1 ignored · 0 failed,
752,72 s**; `ligature` filtresi **4 passed**; iki manifest `cargo fmt --check`,
`clippy -p dim-storage --all-targets -- -D warnings` temiz; masaüstü
`check --all-targets` **1 dk 13 s** temiz.

**F15 maliyeti (aynı ölçüm testi):** aday ifadesine dokunulmadı — ifade boyu
**birebir aynı** (2.801 / 1.770 B), aday/dönen 21/20, eşleşen 60; FTS sayım p50
1,05→7,16 ms / 0,12→3,11 ms; sayfa p50 `Esnek bedellini` **17,88 ms**, `İfade
itirazın reddine` **31,39 ms**, sayı dahil 39,28 ms — T14aa aralığında (19,28 /
33,57). Ligatür açma yalnız ligatür taşıyan metinde ve **doğrulayıcıda**
(ön kapı `may_expand_ligature`); ligatürsüz metinde ek dizge/tarama yok, FTS
ifadesi değişmedi.

**Kapı (`scratch/dim-t14ab-gates.py`, log `dim-t14ab-gates.log`):** taban
`ligature` filtresi YEŞİL (4 passed); **8/8 KANIT · YEŞİL 0 · ÖLÇÜLEMEDİ/
EŞLEŞMEDİ 0**, her satırda hedef test adı; iki kaynak sha256 koşu öncesi/
sonrası **birebir** (`parsing 4ae25170…`, `precedents 1325064b…`). Mutantlar:
`Tam` katmanı ligatürü açmaz, `Tam`/`İfade` belirteçleri açmaz, `İfade`
samanlığı ligatür açılmış metinde aranmaz, tire birleştirme katmanı ligatürü
açmaz, konum katmanı (`fold_ws_with_map`) yok, `İfade` konum belirteçleri
açmaz, ön kapı hep kapalı, ve **gevşetme negatif kontrolü**: `Tam` harfleri de
sadeleştirir (mevcut `search_exact_preserves_turkish_letters…` testi kırmızı).

**CI (ölçüldü):** kod `ddfdc18` (2 dosya, **+346/−28**) → run `45968402905`
**10/10 YEŞİL**: `dim-storage` **850** iki OS'ta (`1 ignored` ölçüm) — macos-15
**620,72 s** / ubuntu-latest **1.626,35 s**; iş süresi macos-15 12 dk 45 s /
ubuntu 29 dk 40 s; `arayüz` 67 dosya / **1499** test, paket
`index-BP1oZUhg.js` 733,32 kB / gzip 194,60 kB — değişmedi; masaüstü kabuk,
windows güvenli depo, SBOM, sözleşmeler, belge worker'ı, sürüm paketi
manifesti, kaynak arşivi yeşil.

**Dürüst sınırlar:** (a) ligatür tablosu `dim_evidence`deki yedi glifi kapsar
(`ff`, `fi`, `fl`, `ffi`, `ffl`, `ft`, `st`); diğer bitişik glifler (`U+0132`
IJ, `U+0133` ij, `U+0149` ŉ) kapsam dışı; (b) `Tam` ligatürü **eşitler** —
bu harf eşitlemesidir, noktalama duyarlılığı değişmez (tire/virgül/boşluk
eşitlenmez, F15 #35/#36); (c) ligatür açma **karakter** düzeyindedir: OCR'ın
`fi` yerine `fl` yazması gibi gerçek harf hatalarını düzeltmez; (d) tire
birleştirmenin üç+ bölünme sınırı (T14y) ve `Tam`ın boşluk sadeleştirmesi
(T14aa sınır b) aynen sürer; (e) eşleşme **metin eşleşmesi**, anlam değil;
konum kaynak aralığıdır, `matched_length` ligatürlü kelimede sorgudan **kısa**
olabilir (7 < 8) — arayüz `snippetHighlightSpan` kaynak aralığını beklediği
için vurgu doğrudur; (f) 100k (F15) ve Windows/Linux donanımı bu dilimde
ölçülmedi; gerçek Tauri penceresi + görsel QA **insan bekliyor**.

## F12-T14ac — aramada görünmez biçim karakterleri (2026-11-27)

**Ölçülen kusur:** PDF/DOCX metin katmanı ve panodan kopyalama, görünmez
**biçim** karakterlerini kelimenin **içine** sokar: yumuşak tire (`U+00AD`),
sıfır genişlikli boşluk (`U+200B`), sıfır genişlikli bitişmez/bitişir
(`U+200C`/`U+200D`), kelime birleştirici (`U+2060`), BOM (`U+FEFF`). Görünmez
oldukları için kullanıcı aradaki farkı göremez. FTS5 `unicode61` bu karakterleri
**ayırıcı** sayar: `bedel\u{200B}lini` indekste `bedel` + `lini` olur; düz
`"bedellini"` ifadesi satırı hiç aday yapmaz, doğrulayıcı da ham metni
katlamadığı için atardı → `bedellini` sorgusu görünmez karakterli sayfada
**üç kipte 0 sonuç** (kırmızı-önce **4/4 KIRMIZI**, `dim-t14ac-red.log`: dosya
`Tam` 1/5, kütüphane `Tam` 1/3). Sınıf T14ab'yle aynıdır: **sunum** artefaktı,
yazım farkı değil.

**Kural — görünmezler eşleşmede yok sayılır:**

- `fold_ws` (`Tam` iğnesi + samanlığı), `tokens_with` (`İfade`/`Esnek` iğne
  belirteçleri), `token_spans`/`token_equals` (`İfade`/`Esnek` samanlığı) tek
  yüklemi (`is_invisible_format`) okur; karakter belirteci **bölmez**, iki
  parça birleşir. Ayıklama **ön kapılıdır** (`strip_invisible`): görünmez
  taşımayan metinde ek dizge/tarama yok.
- `Tam` **aday** ifadesi artık bölünme alternatiflerini taşır
  (`dehyphenated_expression`): FTS belirteci böldüğü için düz ifade aday
  üretmez. Genişleme yalnız aday kümesidir; hükmü `SearchMatcher` verir —
  `Tam` tireyi birleştirmez (F15 #35/#36), noktalama duyarlılığı sızmaz.
  (T14x'in "`Tam` adayı dar kalır" kararı bu gerekçeyle gevşetildi;
  maliyeti aşağıda ölçülü.)
- Konum (`locate_in_text`, dosya + kütüphane aynı yol) metni bir kez ayıklayıp
  katmanları temiz metinde koşturur, sonucu **kaynak** karakter indekslerine
  geri eşler; görünmez karakter eşleşmenin içinde kaldığı için uzunluk onu
  **kapsar** (`bedel<ZWSP>lini` = 10; `tara<ZWSP>flar` = 9).
- **Dilim öncesi satırlar:** `normalized_text` sütunu yazıldığı anda donar;
  eski satırlarda görünmez karakter sütunda kalır ve FTS böler. Aday
  alternatifleri bölünmüş belirteci kapsadığı için arama yine bulur —
  **yeniden ayrıştırma gerekmez** (test:
  `file_search_finds_invisible_split_rows_parsed_before_the_fix`).
- Alıntı doğrulaması **değişmedi** (`dim_evidence::normalize` bu karakterleri
  korur); yumuşak tire T14z'den beri `dehyphenated` katmanında eşleşir,
  ZWSP'li alıntı hâlâ `not_found` — **açık kayıt** (sıradaki dilim adayı:
  alıntı katmanlarına ayrı `invisible` katmanı).
- Davranış değişikliği (dürüst): `Tam` artık **yumuşak tireli** kelimeyi bulur
  (`bedel\u{00AD}lini` → `bedellini`); T14u testinin "`Tam` birleştirmez"
  beklentisi bu tek durum için güncellendi — satır sonu tiresi hâlâ
  birleşmez.

**Testler (kırmızı-önce 4/4 KIRMIZI):** (1) dosya uçtan uca — dört görünmez
aile + düz yazım üç kipte bulunur (5), ayrı yazım/gerçek tire eşleşmez, konum
**11/10** + snippet kaynağı, görünmez karakterli sorgu iki yönlü; (2) birim —
altı karakterin hepsi `fold_ws`/`exact_tokens`/`fold_tokens`ta birleşir,
ligatürle bileşim (`taraﬂ<ZWSP>ar`), negatif `bedel lini`; (3) `Tam` aday
ifadesi bölünme alternatifi taşır; (4) kütüphane uçtan uca — ZWSP + SHY + düz
(3), konum **12/9**, snippet, kopyalanmış sorgu; (5) dilim öncesi satır
(yukarıda). `invisible` filtresi **5 passed**.

**F15 maliyeti (aynı ölçüm testi, 3.000 tuzak + 30 bölünmüş + 30 düz, 21 tur):**
`Tam` aday ifadesi **48 → 2.851 B** (`İfade` 2.801 B ile aynı bütçe); FTS sayım
p50 `Tam itirazın reddine` **1,20 → 7,33 ms**; sayfa p50 `Tam` **38,44 ms**
(aday 51 / dönen 20), `İfade` 31,20 ms (21/20), `Esnek bedellini` 17,86 ms —
T14ab aralığında; görünmez taşımayan metinde doğrulayıcıda ek tarama yok
(ön kapı).

**Yerel:** `dim-storage` tam paket **857 passed · 0 failed · 1 ignored,
769,35 s** (`dim-t14ac-libtest-v2.log`; fark: ağaçta başka ajanın commit'siz
2 testi → CI 855); `invisible` **5 passed**,
`hyphen` **22 passed · 1 ignored**; iki manifest `cargo fmt --check`,
`clippy -p dim-storage --all-targets -- -D warnings`, masaüstü
`check --all-targets` temiz.

**Kapı (`scratch/dim-t14ac-gates.py`, log `dim-t14ac-gates.log`):** taban
`invisible` filtresi YEŞİL (5 passed); **10/10 KANIT · YEŞİL 0 · ÖLÇÜLEMEDİ/
EŞLEŞMEDİ 0**, her satırda hedef test adı; iki kaynak sha256 koşu öncesi/
sonrası **birebir** (`parsing 141baa52…`, `precedents 9de27367…`). Mutantlar:
`Tam` katlaması yok saymaz, belirteçler bölünür (`tokens_with`), `İfade`
samanlık belirteçleri bölünür (`token_spans`), karşılaştırma ayıklamaz
(`token_equals`), `Tam` adayı dar, konum katmanı erken döner, `U+200B`
aileden çıkarılır (daraltma), **boşluk da görünmez sayılır (gevşetme —
negatif kontrol)**, konum haritası ±1 kayar, `Esnek` belirteçleri ayıklamaz.
Dürüst: ilk koşu **9/10** — M10 mutantı tip anotasyonu eksikliğinden
derlenmedi (INVALID); anotasyon eklendi, kapı **baştan** koşuldu; ilk koşunun
hükümleri kanıt sayılmadı.

**CI (ölçüldü):** kod `71cd563` (2 dosya, **+391/−11**) → run `45999604988`
**10/10 YEŞİL**: `dim-storage` **855** iki OS'ta (`1 ignored` ölçüm) — macos-15
**826,69 s** / ubuntu-latest **1.653,02 s**; iş süresi macos-15 16 dk 45 s /
ubuntu 30 dk 14 s; `arayüz` 67 dosya / **1499** test, paket
`index-BP1oZUhg.js` 733,32 kB / gzip 194,60 kB — değişmedi; masaüstü kabuk
(52 + yoksayılan 5, ikinci adım 5), windows güvenli depo, SBOM, sözleşmeler,
belge worker'ı, sürüm paketi manifesti, kaynak arşivi yeşil.

**Dürüst sınırlar:** (a) aile **altı** karakterdir (yukarıdaki liste); diğer
görünmez `Cf` işaretleri (ör. `U+061C`, `U+180E`) kapsam dışı; (b) görünmez
karakter **gerçek boşluğu** kapatmaz — `bedel lini` iki kelime kalır;
(c) görünmez karakter sayı/sözcük ayrımını da birleştirir (`2024<ZWSP>/123`
gibi) — biçim artefaktı olduğu için bilinçli; (d) `Tam` aday ifadesi `İfade`
ile aynı bütçeyi öder (ölçüldü); hüküm değişmez, noktalama duyarlılığı
sızmaz; (e) alıntı doğrulaması değişmedi — ZWSP'li alıntı **açık kayıt**;
(f) eşleşme **metin eşleşmesi**, anlam değil; konum kaynak aralığıdır;
(g) 100k (F15) ve Windows/Linux donanımı bu dilimde ölçülmedi; gerçek Tauri
penceresi + görsel QA **insan bekliyor**.

## F12-T14ae — aramada üç satır sonu bölünmesi (2026-11-27)

**Dilim (şema değişmedi — v68; okuma yolu, arayüz değişmedi):** T14y dürüst
sınırı (a) "üç+ bölünme aday olmaz" kapandı. Dar sütunlu PDF tablo/dipnot
metni bir kelimeyi **üç** satır sonuyla dörde böler (`be-\ndel-\nli-\nni`);
FTS (`unicode61`) dört ham belirteç indeksler, T14x/T14y yalnız tek ve iki
bölünme alternatifi üretiyordu → `İfade`/`Esnek` kipinde **sessiz 0 sonuç**
(aday satırı hiç doğmuyor, doğrulayıcının dehyphenate katmanı ulaşılamaz).

Kural: belirtecin **üç** bölünmesi de adaydır (dört parça, `NEAR` payı 4) —
ayrı ve küçük bütçeyle (**8**; tek ve çift bölünmenin 64'lük bütçeleri
aynen durur). Üç bölünme yalnız **4–40** karakterlik belirteçlerde aranır:
40'ı aşan belirteç satır sonu bölünmesi değil, OCR/yanlış birleşme adayıdır
ve bölünme uzayı (C(n−1,3)) hızla patlar. Aday sırası **dengeli bölünmeler
önce** gelecek biçimde sıralanır: satır genişlikleri benzer olduğu için
gerçek bölünme dengelidir; ilk yazımda sözlüksel sıra bütçeyi
`b|e|d|ellini` gibi tek harfli parçalara harcıyor, `be|del|li|ni` bütçeye
**hiç girmiyordu** (kapı M2'de ölçüldü). Hükmü yine `SearchMatcher` verir —
aday kümesi genişler, paragraf ayrımı/gerçek tire/boşluk eşleşmez, `Tam`
noktalamaya duyarlı kalır (F15 #35/#36). Karar `parsing.rs` çekirdeğinde
tek yerde; ikinci bir bölünme üreticisi yok.

**Testler (kırmızı-önce dürüst):** yeni uçtan uca test
`file_search_finds_a_word_broken_across_three_line_breaks` eski kodla
**KIRMIZI** (0 sonuç, `left: []`); sınır testi bütçe/sıra sözleşmesini
sayıyla pinler (44 alternatif = 8 tek + 28 çift + 8 üçlü; 200 karakterlik
belirteçte 128 = 64+64, üçlü aranmaz) ve `NEAR("be" "del" "li" "ni", 4)`
biçimini doğrular. Uçtan uca senaryo: üç kez bölünmüş metin iki kipte
bulunur; paragraf ayrımı, gerçek tire ve boşluk eşleşmez; konum **kaynak
aralığı 15** karakter, snippet kaynağı gösterir; `Tam` 0 (noktalama duyarlı).

**Yerel:** `hyphen` filtresi **23 passed · 1 ignored** (22 → 23);
`broken_across` **5 passed**; `dehyphenate_candidates` **1 passed**;
`cargo clippy -p dim-storage --all-targets -- -D warnings` ve `rustfmt`
temiz. Tam paket bu turda koşulmadı (CI kapsar).

**F15 maliyeti (aynı ölçüm testi, 3.000 tuzak + 30 bölünmüş + 30 düz, 21 tur;
debug):** bütçe 16 ilk denemede ifadeyi +1,9 KB büyütüp sayfa p50'sini ~%60
artırdı → bütçe **8**'e indirildi. Son ölçüm: aday ifadesi `itirazın reddine`
2.851 → **3.761 B**, `bedellini` 1.770 → **2.186 B**; FTS sayım p50
**7,33 → 9,16 ms** (eşleşen 60; `bedellini` 3,90 ms); sayfa p50 (sayı hariç)
`Esnek bedellini` **21,80 ms**, `İfade itirazın reddine` **41,68 ms**,
`Tam itirazın reddine` **52,04 ms** (T14ac: 17,86 / 31,20 / 38,44; aday/dönen
21/20). Maliyet **aday ifadesinin** büyümesidir; aday satırı başına iş yok.

**Kapı (`scratch/dim-t14ae-gates.py`, log `dim-t14ae-gates.log`):** taban iki
hedef test YEŞİL; **4/4 KANIT · YEŞİL 0 · ÖLÇÜLEMEDİ/EŞLEŞMEDİ 0**, her
satırda hedef test adı; kaynak sha256 `f01a0ffe…` koşu öncesi/sonrası
**birebir**. Mutantlar: üç bölünme bloğu kaldırılır (iki test KIRMIZI),
dengeli sıralama kaldırılır (iki test KIRMIZI), bütçe 8→64 (sınır testi
KIRMIZI, uçtan uca yeşil — beklenen), belirteç uzunluk tavanı kaldırılır
(sınır testi KIRMIZI).

**CI (ölçüldü):** ilk koşu `46053755666` **KIRMIZI** — iki Rust işi de
**tek** testte düştü: `parsing::tests::exact_candidates_cover_invisible_character_splits`
(855 passed · 1 failed; `arayüz` ve kalan altı iş yeşildi). Test T14ac'ın
T14y'den kalan «dört parça aday değil» beklentisini pinliyordu; T14ae o sınırı
bilinçli kaldırdı. Beklenti güncellendi (`a993132`): dengeli dört parça adayı
(`be|del|li|ni`) ifadede **bulunur**, 40 karakteri aşan belirteçte üçlü aday
**yok** (negatif kontrol korunur); üretim kodu değişmedi. Yeni koşu
**`46059520088` 10/10 YEŞİL** (ağaç: `a67441d` + `50328ee` + `a993132` kod,
`1113d3e` belge): `dim-storage` **856** iki OS'ta (`1 ignored` ölçüm testi):
macos-15 **725,16 s** / ubuntu-latest **1.099,19 s** (iş süresi 14 dk 33 s /
20 dk 39 s); `arayüz` 67 dosya / **1499** test, paket `index-BP1oZUhg.js`
733,32 kB / gzip 194,60 kB (değişmedi); masaüstü kabuk, windows güvenli depo,
SBOM, sözleşmeler, belge worker'ı, sürüm paketi manifesti, kaynak arşivi yeşil.

**Dürüst sınırlar:** (a) üç bölünme bütçesi **8**'dir — bütçe dolunca
dengeli olmayan bölünmeler aday olmaz (düz ifade korunur); dört+ bölünme
(beş+ parça) **aday değildir**, söz dizimi üstel olurdu; (b) üç bölünme
yalnız 4–40 karakterlik belirteçlerde aranır; (c) `Tam` da aday ifadesinde
bölünme alternatifi taşır ama doğrulayıcısı satır sonu tiresini birleştirmez
(noktalama duyarlılığı sızmaz); (d) eşleşme **metin eşleşmesi**, anlam değil;
konum kaynak aralığıdır; (e) maliyet debug derlemede ve 3.420 segmentlik
yerel korpusta ölçüldü; 100k (F15) ve Windows/Linux donanımı ayrı; (f) gerçek
Tauri penceresi + görsel QA **insan bekliyor**.

## F12-T14ad — alıntı doğrulamasında görünmez biçim karakteri katmanı (2026-11-28)

**Dilim (şema değişmedi — v68; okuma yolu + arayüz; kalıcı yazma yok):** T14ac
dürüst sınırı kapandı — görünmez biçim karakterleri **arama** eşleşmesinde yok
sayılıyordu, **alıntı doğrulaması** hâlâ harf harf karşılaştırıyordu. PDF/DOCX
metin katmanı ve panodan kopyalama kelimenin **içine** yumuşak tire (`U+00AD`),
ZWSP (`U+200B`), ZWNJ/ZWJ (`U+200C`/`U+200D`), kelime birleştirici (`U+2060`) ya
da BOM (`U+FEFF`) sokar; kullanıcı bu karakterleri göremez — kaynak
`kira bedel<ZWSP>ini` yazarken dilekçe `kira bedelini` yazar ve doğru alıntı üç
yolda da (metin içi alıntılar, emsal/karar alıntısı, kütüphane) `not_found`
düşüyordu (sessiz yanlış negatif).

Kural: görünmezler yazım değil **sunum** artefaktıdır. Katman sırası
`exact` → `whitespace` → **`invisible`** → `ligature` → `apostrophe` →
`turkish_fold` → `dehyphenated`; yeni katman yalnız bu aileyi ayıklar ve
boşlukları tekler, **harfleri korur** (`invisible_with_map`, kaynak indeksi
eşlemesi). Harf/ligatür/kesme işareti/tire katmanları da görünmezleri ayıklayarak
bileşim farkını kaçırmaz (ör. `bedel<ZWSP>lini` ↔ `bedel-\nlini` tire katmanında
bulunur). Alıntının kendisi de ayıklanır (`Tam` iğnesi). Konum **kaynak
aralığıdır** — görünmez karakter uzunluğa dahildir (alıntı 25, kaynak 26
karakter); `sourceText` görünmez karakteri gösterir. Eşleşme `exact` sayılmaz,
tek sayfalık anchor'a **bağlanmaz**; arayüz üç yolda "görünmez biçim karakteri"
etiketi ve bağlanamama nedenini gösterir. Negatif kontroller: gerçek boşluk
(`bedel ini`) ve aile dışı Cf (`U+061C`) yok sayılmaz; kaynakla **birebir aynı**
görünmez karakteri taşıyan alıntı yine `exact` (katman yalnız farkı kapatır).

**Testler (kırmızı-önce dürüst):** `dim-t14ad-red.log` eski kodla **3/10 KIRMIZI**
(`invisible_format_characters_inside_words_match_in_their_own_tier`,
`elided_quote_with_an_invisible_character_is_found_as_elided`,
`precedent_quote_paths_report_the_invisible_method`; 7 passed · 3 failed).
Yeni 10 Rust testi: uçtan uca metin içi alıntı (ZWSP, kaynak aralığı 26, etiket
`invisible`), negatif kontroller (gerçek boşluk + `U+061C`), birebir aynı
görünmezle `exact`, alıntı iğnesinin ayıklanması, ligatür/kesme/tire katmanlarıyla
bileşim, kısaltmalı (`…`) alıntı, emsal yolu etiketi, konumun kaynak indeksine
eşlenmesi. Arayüz: `MATCH_KIND_LABEL`/`bindHint`/emsal yöntem etiketi + dört
sözlük anahtarı (`intext.matchInvisible`, `precedentLib.quoteInvisible`,
`precedentLib.intextMethodInvisible`, `intext.bindInvisible`); değişen üç test
dosyası **102 passed** (`intext.test.ts` 15, `precedents.test.ts` 33,
`i18n-bindings.test.ts` 54; node 22.23.1, TZ=UTC).

**Yerel:** `rustfmt --check` iki dosyada temiz; `cargo clippy -p dim-storage
--all-targets -- -D warnings` temiz; tam paket (ağaçta başka ajanın commit'siz
v70 kodu dâhil) **868 passed · 1 ignored · 0 failed, 829,78 s**.

**Kapı (`scratch/dim-t14ad-gates.py`, log `dim-t14ad-gates-r2.log`):** taban 10
hedef test YEŞİL; **13/13 KANIT · YEŞİL 0 · ÖLÇÜLEMEDİ 0**, her satırda hedef test
adı; kaynak sha256 `b7d5a18d…` / `5a8b92fd…` / `566614dc…` koşu öncesi/sonrası
**birebir**. Mutantlar: aile `U+200B`'yi tanımaz; `Tam` iğnesi görünmezleri
ayıklamaz; katman listesinden `Invisible` çıkarılır; etiket `whitespace` yazar;
emsal katmanı ayıklamaz / emsal etiketi yanlış; harf katmanı görünmezleri korur;
konum çıktı indeksine eşlenir; harf/ligatür/kesme/tire katmanları ayıklamaz;
gerçek boşluk da görünmez sayılır (gevşetme) — hepsi KIRMIZI.

**CI (ölçüldü):** `46070499374` **10/10 YEŞİL** — `dim-storage` **866** iki OS'ta
(`1 ignored` ölçüm testi): macos-15 **687,13 s** / ubuntu-latest **679,43 s**
(iş süresi 13 dk 26 s / 13 dk 18 s; 856 → 866 = bu dilimin 10 testi); `arayüz`
67 dosya / **1501** test (1499 → +2), paket `index-7Bx5JZ3N.js` **734,06 kB** /
gzip **194,76 kB** (+0,74 kB); masaüstü kabuk, windows güvenli depo, SBOM,
sözleşmeler, belge worker'ı, sürüm paketi manifesti, kaynak arşivi yeşil.

**Dürüst sınırlar:** (a) ayıklanan aile `U+00AD`/`U+200B`/`U+200C`/`U+200D`/
`U+2060`/`U+FEFF` ile sınırlıdır — diğer Cf'ler (`U+061C`) ve gerçek boşluk fark
değildir (negatif kontrollerle pinli); (b) eşleşme `exact` sayılmaz ve anchor'a
bağlanmaz — görünmez karakter kaynakta **silinmiş değildir**, kaynağa gözle
bakılmalıdır; (c) konum kaynak aralığıdır, görünmez karakter uzunluğa dahildir;
(d) görünmez karakter **alıntıda da** varsa `exact` kalır; (e) eşleşme **metin
eşleşmesi**, anlam değil; rapor kalıcı değil; (f) gerçek Tauri penceresi + görsel
QA **insan bekliyor**.

## F12-T14af — aramada ve alıntıda ayrışmış (NFD) Türkçe harf (2026-11-28)

**Dilim (şema değişmedi — v68; okuma yolu + arayüz; kalıcı yazma yok):**
LaTeX/Word kaynaklı PDF'ler ve bazı panolar Türkçe harfi **iki kod noktasıyla**
yazar: `ş` = `s` + `U+0327` (birleşen sedil), `ğ` = `g` + `U+0306` (breve),
`ö`/`ü` = taban + `U+0308` (iki nokta), `İ` = `I` + `U+0307` (üst nokta),
`â`/`î`/`û` = taban + `U+0302` (şapka). Kullanıcı tek harf görür — bu bir
**sunum** artefaktıdır, yazım farkı değil. Ölçülen kusur iki yolu birlikte
vuruyordu:

- **Arama:** FTS (`unicode61 remove_diacritics 2`) iki yazımı aynı belirteç
  saydığı için **aday üretiliyordu**, ama doğrulayıcı harf harf karşılaştırdığı
  ve belirteç ayırıcısı birleşen işareti gördüğü için `Tam`/`İfade` kiplerinde
  sessiz **0 sonuç** vardı; `Esnek` harf sadeleştirmesiyle kısmen kurtarıyordu.
- **Alıntı:** ayrışmış harf katmanı yoktu; kaynak `s`+sedil yazarken alıntı `ş`
  yazınca metin içi alıntı, emsal ve kütüphane yolları `not_found` düşüyordu.
  Zayıf `turkish_fold` bile kurtarmıyordu: birleşen işaret sadeleştirmeden
  geçmeden kaldığı için normalize metinde `s`+işaret olarak duruyordu.

Kural: **tek tablo** `dim_evidence::compose_turkish` (+ `is_composable_mark`);
kapalıdır — yalnız bu beş işaret ve Türkçe tabanlar birleşir (`s` + `U+0301`
gibi aksanlar Türkçe harf değildir). Katman sırası `exact → whitespace →
invisible → **decomposed** → ligature → apostrophe → turkish_fold →
dehyphenated`; `decomposed` görünmezleri de yok sayar, harfleri korur ve harf
sadeleştiren `turkish_fold`dan **güçlüdür** (harf kimliği korunur — `ü` ile `ö`
eşleşmez). Daha zayıf katmanlar da birleştirir (bileşim farkı kaçmaz:
`bedel<ZWSP>s` + sedil + `art` → `bedelşart`). Konum **kaynak aralığıdır** —
birleşen işaret uzunluğa dahildir (alıntı 9 / kaynak 10; metin içi alıntıda
32/34). Eşleşme `exact` sayılmaz ve anchor'a **bağlanmaz**; arayüzde “ayrışmış
harf (Unicode)” etiketi ve bağlanamama nedeni görünür. Arama tarafında `fold_ws`
(`Tam` iğnesi + samanlığı), belirteç üretimi (`İfade`/`Esnek`), belirteç sınırı
(`token_spans` — işaret belirteci bölmez) ve `dim_evidence::normalize` aynı
tabloyu okur; konumlayıcı (`locate_in_text`) ve kütüphane katmanları da
birleştirir — ikinci bir eşleme yok. Ön kapı `may_compose`: metinde birleşen
işaret yoksa ek dizge/tarama yapılmaz. Dilim öncesi satırlar **yeniden
ayrıştırma istemez** (ham metin okunur).

**Testler (kırmızı-önce dürüst):** yeni testler eski kodla **5/6 KIRMIZI**
(`file_search_matches_decomposed_turkish_letters_against_composed_queries`,
`decomposed_turkish_letters_match_in_their_own_tier`,
`decomposed_tier_does_not_close_distinct_letters`,
`elided_quote_with_decomposed_letters_is_found_as_elided`,
`precedent_in_text_check_reports_the_decomposed_tier`); yalnız «aynı ayrışmış
yazım birebir kalır» kontrolü önce de yeşildi (negatif kontrol). Yeni **7**
Rust testi: dosya araması (üç kip + konum 8/10 + `ü`/`ğ` + ASCII negatifi +
`Esnek` harf sadeleştirmesi pinlenir), uçtan uca metin içi alıntı (etiket,
kaynak aralığı 32/34, kaynak metin sedili gösterir), negatifler (ASCII `s` yalnız
zayıf `turkish_fold`da; ters yön; `ü` ↔ `ö` hiçbir katmanda), birebir kontrol,
kısaltılmış (`…`) alıntı, emsal yolu, birim (tablo kapalı + kaynak indeksi).
Arayüz: `MATCH_KIND_LABEL`/`bindHint`/emsal yöntem etiketi + dört sözlük
anahtarı; `intext.test.ts` + `precedents.test.ts` + `i18n-bindings.test.ts`
**104 passed**, `tsc --noEmit` temiz.

**Yerel:** `rustfmt` (yalnız `dim-storage` + `dim-evidence`) ve
`cargo clippy -p dim-storage -p dim-evidence --all-targets -- -D warnings`
temiz; tam paket **875 passed · 1 ignored · 0 failed, 856,44 s**
(`dim-t14af-libtest.log`; ağaçta başka ajanın commit'siz v70/F15 dosyaları
dâhil — CI 873 = 866 + 7 ölçüldü).

**Kapı (`scratch/dim-t14af-gates.py`, log `dim-t14af-gates.log`):** taban üç
komut YEŞİL (hedef Rust filtresi 7 passed; iki arayüz dosyası); **15/15 KANIT ·
KIRMIZI 0 · ÖLÇÜLEMEDİ 0**, her satırda geri yazım **birebir**. Mutantlar:
tablodan `ş` çıkarılır; `u`+`U+0308` yanlış harfe (`o`) eşlenir; `ComposedChars`
işareti tüketmez (çift harf kalır); belirteçler birleştirilmez (`tokens_with`);
birleşen işaret belirteci böler (`token_spans`); belirteç karşılaştırması
birleştirmez (`token_equals`); `Tam` katlaması birleştirmez (`fold_ws_into`);
`decomposed` katmanı birleştirmez; katman sırasından `decomposed` çıkarılır
(yerine yinelenen `invisible`); konum katmanı birleştirmez (`fold_ws_with_map`);
harf katmanı birleştirmez (`normalize_with_map_impl`);
`dim_evidence::normalize` birleştirmez; arayüz etiketi / bağlanamama nedeni /
emsal yöntem etiketi `decomposed` için yok. Dürüst iki düzeltme: M4 ilk koşuda
**KIRMIZI** kaldı (mutant yalnız NFC girdiyle eşdeğerdi) → simetri testleri
eklendi; M9 derleme hatası veriyordu → anlamsal mutantla değiştirildi (yinelenen
`invisible`); ikisi de yeniden ölçüldü.

**CI (ölçüldü):** kod `a55342b` (10 dosya, **+618/−31**) → run **`46082633551`
10/10 YEŞİL** — `dim-storage` **873** iki OS'ta (`1 ignored` ölçüm testi):
macos-15 **770,76 s** / ubuntu-latest **1.312,67 s** (866 → 873 = bu dilimin 7
testi); `arayüz` 67 dosya / **1503** test (1501 → +2), paket
`index-DIpL4GfO.js` **734,84 kB** / gzip **194,93 kB** (+0,78 kB); masaüstü
kabuk, windows güvenli depo, SBOM, sözleşmeler, belge worker'ı, sürüm paketi
manifesti, kaynak arşivi yeşil.

**F15 maliyeti (üç koşu):** aday ifadesi **değişmedi** (`itirazın reddine`
3.761 B, `bedellini` 2.186 B — T14ae ile birebir; ayrışmış harf aday ifadesine
girmez, katman doğrulama tarafındadır). Sayfa p50 `Esnek` **23,25–24,94 ms**,
`İfade` **45,47–47,18 ms**, `Tam` **58,62–58,81 ms** (T14ae: 21,80 / 41,68 /
52,04). Fark koşular arası salınım ile sabit birleştirme maliyeti olarak
**ayrıştırılmadı** — iddia değil, ölçüm.

**Dürüst sınırlar:** (a) tablo kapalıdır — `s` + `U+0301` gibi Türkçe olmayan
aksanlar birleşmez; (b) `i`/`ı` + `U+0307` → `i` (görsel özdeşlik); `İ` yalnız
`I` + üst noktadır; (c) eşleşme `exact` sayılmaz ve anchor'a **bağlanmaz** —
kaynak harfi iki kod noktasıyla yazmıştır, gözle doğrulanmalıdır; (d) konum
**kaynak aralığıdır**; alıntının son harfi metnin en sonundaysa aralık son
işareti kaçırabilir (±1); (e) kısaltılmış (`…`) alıntıda ayrışmış fark `elided`
etiketiyle raporlanır; (f) eşleşme **metin eşleşmesi**, anlam değil; rapor
kalıcı değil; (g) gerçek Tauri penceresi + görsel QA **insan bekliyor**.

## F12-T14ag — ayrışmış harfte kaynak aralığı birleşen işareti kapsar (2026-11-28)

**Dilim (şema değişmedi — v68; okuma yolu; arayüz değişmedi; kalıcı yazma yok):**
T14af ayrışmış (NFD) Türkçe harfi **eşleştirmeyi** öğretti, ama **konum** hesabı
geride kaldı: `MappedText` yalnız `map` (her çıktı karakterinin kaynak **taban**
indeksi) taşıyordu ve bitiş `map[last] + 1` diye hesaplanıyordu. Ayrışmış harf
iki kod noktası olduğu için (`ş` = `s` + `U+0327`) eşleşme metnin/iğnenin
**son** karakteriyle bittiğinde raporlanan kaynak aralığı birleşen işareti
kaçırıyor, alıntı konumu bir karakter eksik çıkıyordu — T14af'ın dürüst sınırı
(d): `“kira bedelş”` alıntısı 12 karakterlik kaynakta **11** gösteriliyordu.

Kural: her çıktı karakterinin **kaynak kümesi bitişi** (hariç) tek vektörde
(`MappedText::ends`) tutulur; küme kuralı **tek** tablodan gelir
(`dim_evidence::compose_turkish`) — ikinci bir eşleme yoktur. Sekiz
`*_with_map` üreticisi `MappedText`i artık tek yardımcıyla (`mapped_text`)
kurar; kaynak karakterler **bir kez** toplanır, `input.chars().skip(start)`
her çıktı karakteri için çağrılmaz (4M karakterlik kütüphane bütçesi testi
bunu ölçer: **3,40 s**). Üç konum üreticisi bitişi `ends`den okur:
`intext_quotes::source_span` (alıntı konumu), `precedents::locate_token_sequence`
(belirteç köprüsü) ve `precedents::mapped_span` (eşleşme metnin sonundaysa
`citation_context` dilimi). Negatif kontroller: birleşik (NFC) harfte fazladan
uzunluk yok; sondaki satır sonu aralığa girmez; köprü bitişi bir ileri kaymaz.

**Testler/yerel:** İki yeni test (kırmızı-önce **2/2 KIRMIZI**:
`left Some((6, 6))` / `right Some((6, 7))` ve `11` / `12` —
`scratch/dim-t14ag-red.log`): `decomposed_final_letter_of_a_quote_counts_the_mark_in_the_source_span`
(alıntı konumu) ve `decomposed_final_letter_keeps_the_combining_mark_in_the_source_span`
(dört konum: metin sonu, NFC negatifi, satır sonu, belirteç köprüsü). Modül
filtreleri: `precedents` **68 passed**, `intext_quotes` **115 passed**;
`clippy -p dim-storage --all-targets -- -D warnings` ve iki manifest
`cargo fmt --check` temiz; kütüphane bütçesi testi **1 passed · 3,40 s**
(maliyet regresyonu yok).

**Kapı (devralınan ölçüm, sha256 birebir doğrulandı):**
`scratch/dim-t14ag-gates.log` — **10/10 KANIT · YEŞİL 0 · ÖLÇÜLEMEDİ 0 ·
EŞLEŞMEDİ 0**; taban YEŞİL; her mutantta hedef test adı logda; geri yazım
`precedents.rs 92327217…` / `intext_quotes.rs 09d76373…` **birebir** — bu
turda iki dosyanın sha256'sı logla **aynı** ölçüldü. Kapı betiği scratch'te
kalmamış; bu turda üç değişiklik noktası için hedefli mutasyon doğrulaması
yeniden koşuldu (aşağıda) — devralınan 10/10'un yerine değil, yanına.

**Hedefli mutasyon (bu turda yeniden koşuldu):** üç nokta tek tek eski
aritmetiğe (`map[last] + 1`) döndürüldü — (a) `source_span`, (b)
`locate_token_sequence`, (c) `mapped_text` (`ends = start + 1`) — her birinde
hedef test **KIRMIZI**, geri yazım sha256 **birebir**. SONUÇ: **3/3 KANIT**.

**Dürüst not (devralma):** dilim 2026-11-28 05:09 koşusunda yazılmış, tam
paket koşarken tur kesilmiş; kod + testler + kapı logu ağaçta kaldı. Bu turda
önce sha256'lar kapı loguyla karşılaştırıldı, hedef testler yeşil ölçüldü,
tam paket yeniden koşuldu; commit bu turda atıldı.

**CI (ölçüldü):** kod `42683fb` (2 dosya, **+116/−25**) → run **`46159797701` 10/10
YEŞİL** — `dim-storage` **875** iki OS'ta (`1 ignored` ölçüm testi): macos-15
**886,73 s** / ubuntu-latest **666,34 s** (873 → 875 = bu dilimin 2 testi);
`arayüz` 67 dosya / **1503** test, paket `index-DIpL4GfO.js` **734,84 kB** /
gzip **194,93 kB** (değişmedi — arayüz kodu değişmedi); masaüstü kabuk, windows
güvenli depo, SBOM, sözleşmeler, belge worker'ı, sürüm paketi manifesti, kaynak
arşivi yeşil.

**Dürüst sınırlar:** (a) düzeltme **aralık uzunluğudur** — eşleşme `exact`
sayılmaz ve anchor'a **bağlanmaz** (T14af kararı aynen); (b) `ends` yalnız
`compose_turkish` tablosunun kapalı kümesini bilir — Türkçe olmayan aksanlar
(`s` + `U+0301`) birleşmez, aralık yine ±1 eksik kalabilir; (c) ardışık iki
birleşen işaret (`ş` + ek) tek kümede kapanmaz — tablo tek işaret tanır;
(d) konum **kaynak aralığıdır**, sorgu dizesinden uzun olabilir; (e) arayüz
değişmedi — vurgu zaten `matchStart`/`matchLength`den çizilir, etiketler
T14af'taki gibi kalır; (f) eşleşme **metin eşleşmesi**, anlam değil; rapor
kalıcı değil; (g) gerçek Tauri penceresi + görsel QA **insan bekliyor**.

## F12-T14ah — birleşen işaret ailesi Türkçeyle sınırlı değil; konum küme bitişinden okunur (2026-11-28)

**Kapanan sınırlar (T14ag dürüst sınırları b–c).** T14ag `MappedText.ends`i yalnız
`compose_turkish` tablosundan üretiyordu: beş işaret (`U+0327`, `U+0306`, `U+0308`,
`U+0307`, `U+0302`) ve Türkçe tabanlar. Ölçülen üç kusur:

1. **Türkçe olmayan aksan:** kaynak `Karar bedels` + `U+0301` iken `bedels` eşleşmesi
   **6** karakter gösteriyordu (doğrusu 7); `locate_in_text`in **birebir** katmanı
   uzunluğu iğnenin karakter sayısından alıyor, `ends`e hiç bakmıyordu
   (kırmızı-önce: `left: Some((6, 6))`, beklenen `Some((6, 7))`).
2. **Ardışık ikinci işaret:** `s`+`U+0327` (→`ş`) + `U+0301` tek kümede kapanmıyordu —
   `bedelş` alıntısı 14 karakterlik kaynakta **13** (7 yerine 8) gösteriyordu.
3. **Aynı sınıfın dördüncü kopyası:** alıntı yolunun birebir katmanı konumu
   `char_end = start + alıntı.chars().count()` diye kuruyordu (`scan_quote_tier` ve
   sayfa sınırı `scan_page_break_tier`); T14ag'ın `ends` kuralı bu iki yere hiç
   ulaşmamıştı (kırmızı-önce: `left: 11`, beklenen 12).

**Kural (tek aile, tek yardımcı).** `dim_evidence::is_combining_mark` — **kapalı blok
ailesi**: `U+0300–036F`, `U+1AB0–1AFF`, `U+1DC0–1DFF`, `U+20D0–20F0`, `U+FE20–FE2F`,
Kiril uzantısı `U+0483–0489`, İbrani/Arap/Süryani/Thaana/NKo ve Devanagari **Mn**
aralıkları. **Mc** (boşluklu, görünür) işaretler, biçim karakterleri (`U+200B`,
`U+00AD`) ve listede olmayan bloklar küme sayılmaz — negatif kontrol testle pinli.
`MappedText::ends` her çıktı karakteri için tabanın ardından gelen bütün birleşen
işaretleri kapsar (küme kısa; ek tarama sınırlı). `mapped_span` eşleşme metnin
ortasında bittiğinde `max(sonraki çıktı karakterinin başlangıcı, küme sonu)` okur —
böylece T14ad'ın «araya giren görünmez karakter aralıkta kalır» kuralı bozulmadan
işaret de kaçmaz. `extend_over_cluster(text, start, length)` tek yardımcısı birebir
katmanların (arama `locate_in_text_plain` + alıntı `scan_quote_tier` /
`scan_page_break_tier`) bitişini kümeye genişletir; **idempotenttir**.

**Testler/yerel:** Üç yeni test — `dim_evidence::tests::
combining_mark_family_is_closed_and_excludes_spacing_marks` (13 pozitif + 10 negatif
kod noktası), `precedents::tests::
combining_marks_outside_the_turkish_table_extend_the_source_span` (5 assert: aksan,
ikinci işaret, virgül negatifi, katlanmış eşleşme, NFC negatifi),
`intext_quotes::tests::
exact_quote_ending_at_a_base_letter_covers_a_trailing_combining_mark` (uçtan uca
alıntı, `exact` hükmü + 12). Kırmızı-önce **2/2 KIRMIZI**
(`scratch/dim-t14ah-red.log`: `Some((6,6))`, `11`). Modül filtreleri: `precedents`
**68 → 69**, `intext_quotes` **115 → 116**, `dim-evidence` **8 → 9**.
`clippy -p dim-storage -p dim-evidence --all-targets -- -D warnings` ve iki manifest
`cargo fmt --check` temiz; biçim yalnız kendi üç dosyama uygulandı (ağaçtaki başka
ajanın dört `.rs` dosyası md5 ile **değişmedi**).

**Kapı (`scratch/dim-t14ah-gate.py`, log `dim-t14ah-gate.log`):** taban üç test
YEŞİL; **5/5 KANIT** — M1 işaret ailesi daralır, M2 `mapped_text` küme genişletmesi
kalkar, M3 `extend_over_cluster` uzunluğu değiştirmez, M4 `mapped_span` küme sonunu
okumaz, M5 alıntı birebir katmanı genişletmeyi atlar; her satırda hedef test adı
logda, geri yazım sha256 **birebir**.

**Tam paket:** **879 passed · 1 ignored · 872,26 s** (`scratch/dim-t14ah-libtest.log`;
ağaçta başka ajanın commit'siz 2 testi → CI **877**, aşağıda ölçüldü)

**CI (ölçüldü):** kod `d1277ac` (3 dosya, **+206/−14**) → run **`46171842206` 10/10
YEŞİL** — `dim-storage` **877** iki OS'ta (`1 ignored` ölçüm testi): macos-15
**739,19 s** / ubuntu-latest **1.277,83 s** (yerel 879 farkı: ağaçtaki başka ajanın
commit'siz 2 testi; 875 → 877 = bu dilimin 2 testi); `arayüz` 67 dosya / **1503**
test, paket `index-DIpL4GfO.js` **734,84 kB** / gzip **194,93 kB** (değişmedi —
arayüz kodu değişmedi); masaüstü kabuk, windows güvenli depo, SBOM, sözleşmeler,
belge worker'ı, sürüm paketi manifesti, kaynak arşivi yeşil.

**Dürüst sınırlar:** (a) aile **kapalıdır** — **Mc** işaretler, emoji ZWJ/bölgesel
gösterge ve listede olmayan bloklar küme sayılmaz (aralık yine eksik kalabilir);
(b) bu bir **metin aralığı** kuralıdır, Unicode grapheme-cluster segmentation
değildir; (c) **eşleşme** değişmedi — Türkçe olmayan NFD harf (`e`+`U+0301`) NFC
sorgusuyla hâlâ **eşleşmez** (`compose_turkish` kapalı Türkçe tablosudur); bu dilim
yalnız *aralık* doğruluğunu kapatır; (d) hükümler değişmedi (`exact`/`normalized`
aynı), yalnız `charEnd` uzar; (e) `source_text` artık kaynak kümeden dilimlenir
(işaret dahil); (f) eşleşme **metin eşleşmesi**, anlam değil; rapor kalıcı değil;
(g) gerçek Tauri penceresi + görsel QA **insan bekliyor**.

## F12-T14ai — kalan iki konum katmanı kaynak aralığından okur (2026-11-28)

**Kapanan sınır (T14ah sonrası kalan iki kopya).** T14ah kapandığında
`locate_in_text_plain` içinde uzunluğu hâlâ **sadeleştirilmiş** koordinatta
üreten iki katman kalmıştı:

1. **Boşluk katlama** (`collapse_ws_with_map`): uzunluk
   `extend_over_cluster(&haystack.text, at_chars, wanted_chars)` ile katlanmış
   metinden alınıyordu. Kaynakta `\n` + boşluk gibi **iki** karakter tek
   boşluğa katlanınca aralık kısa kalıyordu — `Karar kira\n bedelini ödedi.`
   metninde `kira bedelini` eşleşmesi 14 yerine **13** gösteriliyor, son harf
   (`i`) vurgudan düşüyordu (kırmızı-önce: `left: Some((6, 13))`, beklenen
   `Some((6, 14))`).
2. **Harf katlama** (`turkish_fold_with_map`): uzunluk
   `wanted.text.chars().count()` — iğnenin **sadeleştirilmiş** karakter
   sayısıydı. `I`→`i` harf katlaması katlanmış boşlukla birleşince
   (`KARAR\n  KIRA bedeli` ↔ `karar kira`) kaynak 12 yerine **10** gösteriliyor,
   ayrışmış (NFD) son harfte birleşen işaret aralıktan düşüyordu
   (`KIRA bedels`+`U+0327` ↔ `kira bedels`: 12 yerine **11**).

**Kural.** İki katman da uzunluğu **kaynak aralığından** okur:
`mapped_span(&haystack, at, wanted.text.len())`. `map` eşleşmenin kaynak
başlangıcını, `ends` son çıktı karakterinin **kaynak küme bitişini** verir;
T14ad'ın görünmez-dahil, T14ag/T14ah'ın birleşen-işaret kuralları aynı yerden
gelir — ikinci eşleme yok. Bununla `locate_in_text_plain` içinde kaynak dışı
uzunluk üreten kopya kalmadı; kullanılmayan `mapped_start` yardımcısı silindi
(ölü kod yok). Kipler, eşleşme kümeleri ve hükümler değişmedi; yalnız
`matchStart`/`matchLength` ve snippet penceresi doğru kaynak aralığını görür.

**Testler/yerel:** Yeni test `precedents::tests::
folded_position_layers_report_the_source_span` (4 assert: katlanmış boşluk
14, harf katlama + katlanmış boşluk 12, harf katlama + NFD son harf 12, tek
boşluklu negatif kontrol 13). Kırmızı-önce **1/1 KIRMIZI**
(`scratch/dim-t14ai-red.log`). Modül filtreleri: `precedents` **73**,
`intext_quotes` **116**, `parsing` **67 passed · 1 ignored**.
`clippy -p dim-storage -p dim-evidence --all-targets -- -D warnings` ve iki
manifest `cargo fmt --check` temiz; biçim yalnız kendi dosyama uygulandı.

**Kapı (`scratch/dim-t14ai-gate.py`, log `dim-t14ai-gate.log`):** taban YEŞİL;
**3/3 KANIT · YEŞİL 0** — M1 boşluk katlama katmanı sadeleştirilmiş uzunluğa
döner, M2 harf katlama katmanı iğne uzunluğuna döner, M3 `mapped_span` bitişi
bir karakter taşırır (gevşetme negatifi); hedef test adı ve assert mesajı her
satırda logda, geri yazım sha256 **birebir** (`c44efd29…`).

**Tam paket:** **880 passed · 1 ignored · 932,04 s**
(`scratch/dim-t14ai-libtest.log`; lib 880 + entegrasyon binleri ayrıca yeşil,
toplam 900 passed · 15 ignored · 0 failed; ağaçta başka ajanın commit'siz 2 testi
→ CI **878** beklenir).

**CI (ölçüldü):** kod `05df5b1` (1 dosya, **+56/−21**) → run **`46181874815`
10/10 YEŞİL** — `dim-storage` **878** iki OS'ta (`1 ignored`): macos-15
**546,17 s** / ubuntu-latest **1.295,80 s** (877 → 878 = bu dilimin 1 testi;
yerel 880 farkı: ağaçtaki başka ajanın commit'siz 2 testi); `arayüz` 67 dosya /
**1503** test, paket `index-DIpL4GfO.js` **734,84 kB** / gzip **194,93 kB**
(değişmedi — arayüz kodu değişmedi); masaüstü kabuk, windows güvenli depo 30,
SBOM, sözleşmeler, belge worker'ı, sürüm paketi manifesti, kaynak arşivi yeşil.

**Dürüst sınırlar:** (a) düzeltme **aralık** doğruluğudur — eşleşme kümeleri,
kipler ve hükümler değişmedi, yalnız `charEnd`/`matchLength` kaynağı doğru
gösterir; (b) boşluk katlama runu `map` üzerinden bütünüyle kapsanır, ama
katlanmış **tek** boşluğun kaynakta kaç karakter olduğu ayrı bir alan olarak
raporlanmaz (aralık doğrudur); (c) bu bir **metin aralığı** kuralıdır, Unicode
grapheme-cluster segmentation değildir; (d) kapsam yalnız konumlayıcının iki
katmanı — tire/ligatür/kesme işareti katmanları zaten `mapped_span` okuyordu
(T14u/T14ab/T14r), değişmedi; (e) eşleşme **metin eşleşmesi**, anlam değil;
rapor kalıcı değil; (f) gerçek Tauri penceresi + görsel QA **insan bekliyor**.

## F12-T06 genişletmesi — künye listesi: noktalı virgül (Türkçe Excel) ve Windows-1254 (2026-11-29)

**Ölçülen kusur (aynı kullanıcı yolunda iki katman).** Türkçe Windows'ta Excel'in
"CSV (Comma delimited)" çıktısı hem **noktalı virgülle** ayırır (bölgesel liste
ayırıcısı `;`) hem de **Windows-1254** kodlar (ANSI). `parse_manifest` yalnız
virgül biliyordu: başlığın tamamı tek hücre oluyor, içe alma `E_MANIFEST`
"bilinmeyen sütun" ile düşüyordu. Ayrıca Tauri komutu dosyayı `read_to_string`
ile okuyordu — geçerli UTF-8 olmayan liste "Künye listesi UTF-8 okunamadı." ile
reddediliyordu. Yani avukatın Excel'den kaydettiği künye listesi **hiç
kullanılamıyordu** (ölçüm: `scratch/dim-t14an-red1.log`, `dim-t14an-red2.log`).

**Kural.**

- **Ayırıcı başlık kaydından** seçilir, yalnız **tırnak dışında**: virgül,
  noktalı virgül veya sekme. Hiç aday yoksa virgül (tek sütunlu liste de
  geçerlidir). Birden çok aday varsa hangisinin kastedildiği **tahmin
  edilmez** — yanlış ayırıcı sessiz veri kayması üretirdi; açık `E_MANIFEST`
  döner. Ayırıcı tırnak içindeki alanı bölmez; virgül, noktalı virgül
  ayırıcılı dosyada düz karakterdir.
- **Kodlama:** önce UTF-8; geçerli değilse **Windows-1254** (tek bayt tablosu
  0x80–0xFF). Tanımsız bayt (0x81, 0x8D, 0x8E, 0x8F, 0x90, 0x9D, 0x9E)
  sessizce değiştirilmez: `E_MANIFEST` + bayt ve konum yazılır. Geçerli UTF-8
  yeniden yorumlanmaz (Windows-1254 yalnız yedektir).
- `Manifest.hash` çözülmüş metinden hesaplanır: aynı metin aynı hash'i verir.
- Çözüm ve ayrıştırma **tek yerde** (`parse_manifest_bytes` → `decode_manifest_text`
  → `parse_manifest`); Tauri komutu artık bayt okur, kendi kodlama kuralı yok.

**Testler/yerel.** Yeni **7** test (`precedent_import` 12 → **19**): noktalı
virgüllü Türkçe Excel listesi (BOM + tırnak içinde `;` ve `,`), sekmeli liste,
karışık ayırıcı reddi (mesaj ayırıcıyı adlandırır), tek sütunlu listenin virgül
varsayılanı (regresyon), Windows-1254 baytlarıyla çözüm (ı/ş/Ö/ç/ü), UTF-8'in
yeniden yorumlanmaması, tanımsız baytın konumuyla reddi. Kırmızı-önce **5/5
KIRMIZI** (3 ayırıcı + 2 kodlama; 2 negatif kontrol yeşil):
`scratch/dim-t14an-red1.log`, `dim-t14an-red2.log`; düzeltmeden sonra
**19/19** (`dim-t14an-green3.log`). Tam paket: **887 passed · 1 ignored ·
918,74 s** (`scratch/dim-t14an-libtest.log`; ağaçta başka ajanın commit'siz
2 testi → CI **885** ölçüldü).

**Kapı (`scratch/dim-t14an-gate.py`, log `dim-t14an-gate-v3.log`):** taban
19 test YEŞİL; **8/8 KANIT · EŞLEŞMEDİ 0** — M1 ayırıcı hep virgül, M2 karışık
ayırıcıda tahmin, M3 ayırıcı tırnak içinde de böler, M4 Windows-1254 yedeği
kapalı, M5 tanımsız bayt sessizce değiştirilir, M6 UTF-8 de tek bayt gibi
çözülür, M7 sekme aday değil, M8 ayırıcısız başlık reddedilir; her satırda
hedef test adı, geri yazım sha256 `a42f9080…` **birebir**. Dürüst olay: ilk
kapı koşusu karşılaştırma hatası yüzünden **0/8** verdi (hedefler gerçekten
kırılıyordu, betik satırları birebir eşleştiriyordu) → betik düzeltilip kapı
**baştan** koşuldu; ilk koşunun hükümleri kanıt sayılmadı. İkinci koşu (v2)
kod aynıyken yapıldı; yorum satırları eklendikten sonra kapı **v3** ile son
sha üzerinde yeniden ölçüldü — 8/8 yine KANIT.

**CI (ölçüldü):** kod `bc37926` → run **`46273672640` 10/10 YEŞİL** — `dim-storage`
**885** iki OS'ta (`1 ignored`): macos-15 768,63 s / ubuntu-latest 1.125,01 s; `arayüz` **67 dosya / 1512 test**, paket
`index-CbamUktf.js` 735,31 kB / gzip 195,07 kB (değişmedi — arayüz kodu değişmedi); kalan sekiz iş yeşil.

**Dürüst sınırlar:** (a) ayırıcı ailesi **kapalı**: virgül, noktalı virgül,
sekme; başka ayırıcı (ör. `|`) desteklenmez, açık hatayla düşer; (b) Excel'in
`sep=;` sihirli ilk satırı ve UTF-16 "Unicode Text" çıktısı kapsam dışı — bu
dosyalar sessizce yorumlanmaz, tanınmayan başlıkla reddedilir; (c) Windows-1254
bir **varsayımdır**: UTF-8 olmayan her dosya cp1254 sayılır; ISO-8859-9 Türkçe
harflerde aynı baytları kullandığı için çalışır, 0x80–0x9F noktalama farkı
görünebilir; UTF-8'in tek baytı bozulursa cp1254 çözümü mojibake üretebilir —
başlık tanınmazsa hata verir, sessiz içe alma olmaz; (d) `Manifest.hash`
çözülmüş metindendir, ham baytların hash'i değildir; (e) yalnız künye listesi —
belge metinleri ayrı yoldan gelir; (f) **gerçek Excel/Windows dosyasıyla uçtan
uca denenmedi** (birim testleri gerçek cp1254 baytlarıyla; gerçek Excel çıktısı
ve Windows **insan bekliyor**); (g) görsel QA **insan bekliyor**. Ölçülen
sonraki aday (`ManifestRow::matches` yalnız ASCII harf duyarsız) **F12-T06
genişletmesi 2'de kapandı** — aşağıdaki bölüm.

## F12-T06 genişletmesi 2 — künye listesi: dosya adı eşleşmesi Türkçe harf duyarsız (2026-11-29)

**Ölçülen kusur.** Künye listesindeki satır, diskteki dosyayla ada göre
eşleştirilir (`ManifestRow::matches`); eşleşme `eq_ignore_ascii_case` ile
**yalnız ASCII** harf duyarsızdı. `İ` (U+0130) ASCII olmadığı için avukatın
diskinde `İHTAR.pdf` dururken listede `ihtar.pdf` yazan satır **bulunmuyordu**;
`row_for` `None` dönüyor ve içe alma sessizce **varsayılan künyeyi** (mahkeme,
esas, tarih) kullanıyordu — yanlış künyeyle kayıt riski. Ters yön de aynıydı.
Üstüne macOS/HFS ayrışmış (NFD) yazımda `İ` = `I` + U+0307 olduğundan ham
karakter karşılaştırması birleşik biçimle hiç eşleşmez. Önceki turun ölçüm
probu (`scratch/dim-t14an-probe.log`) kusuru kaydetmişti; bu turda kırmızı-önce
**4/4 KIRMIZI** ile yeniden ölçüldü (`scratch/dim-t07-red.log`).

**Kural.**

- Karşılaştırma **tek anahtardan** yapılır (`name_key`): önce ayrışmış Türkçe
  harf birleştirilir (`compose_turkish_owned`; tablo tek yerde,
  `dim_evidence::compose_turkish`), sonra **Türkçe küçük harf** uygulanır
  (`turkish_lower`: `İ`→`i`, `I`→`ı`). İki yardımcı da `parsing`de durur;
  ikinci bir harf tablosu/kopya yok.
- Tam ad (`İHTAR.pdf`) ya da **uzantısız gövde** (`İHTAR`) eşleşir; katlama
  iki tarafa da uygulanır (T06 kuralı korunur).
- `ı` ile `i` **ayrı harf** kalır: `IHTAR.pdf` `ihtar.pdf` ile bilinçli olarak
  eşleşmez — yanlış satıra bağlanmak sessiz yanlış künyeden daha kötüdür.
  ASCII adlar (`KARAR.PDF` ↔ `karar.pdf`) eskisi gibi duyarsızdır.
- Çift kayıt kapısı aynı anahtarı kullanır: `ihtar.pdf` + `İHTAR.PDF` artık
  “listede iki kez geçiyor” `E_MANIFEST` hatasıdır (tahmin yok).
- Aile **kapalı**: Türkçe olmayan ayrışmış harf (`é` = `e` + U+0301)
  birleştirilmez; eşleşmez — sessiz yanlış eşleşme üretilmez.

**Testler/yerel.** Yeni **4** test (`precedent_import` 19 → **23**): Türkçe
katlama (İ→i iki yön, uzantısız gövde, `I`/`ı` negatifi, ASCII regresyonu),
NFD birleştirme (büyük ve küçük ayrışmış `ŞİŞLİ İHTAR`, `é` negatifi), çift
kayıt reddi, `row_for` uçtan uca. Kırmızı-önce **4/4 KIRMIZI** (2 eski manifest
testi yeşil kaldı): `scratch/dim-t07-red.log`; düzeltmeden sonra modül **23/23**
(`scratch/dim-t07-green.log`). Tam paket: **891 passed · 1 ignored · 872,70 s**
(`scratch/dim-t07-libtest.log`; ağaçta başka ajanın commit'siz 2 testi → CI
**889**).

**Kapı (`scratch/dim-t07-gate.py`, log `dim-t07-gate.log`):** taban 6 test
YEŞİL; **7/7 KANIT · EŞLEŞMEDİ 0** — M1 katlama tümden kalkar (ham
karşılaştırma), M2 yalnız ASCII katlama (eski davranış), M3 `ı` ile `i`
birleştirilir (yanlış eşleşme), M4 ayrışmış harf birleştirilmez, M5 üst nokta
(U+0307) birleştirilmez, M6 uzantısız gövde eşleşmesi kalkar, M7 çift kayıt
ham ad karşılaştırmasına döner; her satırda hedef test adı, geri yazım sha256
`b4b9c9d6…` / `759cb6ce…` **birebir**.

**CI (ölçüldü):** kod `da6e092` → run **`46284204519` 10/10 YEŞİL** — `dim-storage`
**889** iki OS'ta (`1 ignored`): macos-15 **646,88 s** / ubuntu-latest **1.765,00 s**; `arayüz` 67
dosya / **1512** test, paket `index-CbamUktf.js` 735,31 kB / gzip 195,07 kB
(değişmedi — arayüz kodu değişmedi); kalan sekiz iş yeşil.

**Dürüst sınırlar:** (a) Türkçe kural gereği noktasız `I` küçük harfte `ı`
olur; yanlış klavyeyle `IHTAR.pdf` yazılmış dosya `ihtar.pdf` satırıyla
eşleşmez ve varsayılan künyeye düşer (sessiz — ayrı iş: eşleşmeyen dosya
uyarısı); (b) birleştirme ailesi **kapalı**: yalnız `compose_turkish` tablosu
(ç, ş, ğ, ö, ü, â, î, û, İ, i/ı + U+0307); `é`/`ñ` gibi ayrışmış harfler NFC
biçimiyle eşleşmez; (c) tam Unicode NFC normalizasyonu değildir — genel
normalizasyon için `unicode-normalization` bağımlılığı **eklenmedi**; (d)
katlama dosya **adı** içindir, `ManifestRow.file` yol değildir (yol verilirse
eşleşmez — sözleşme); (e) kasa içi emsal kimliği (`find_precedent_by_identity`)
SQL `lower()` kullanır — ayrı yol, bu dilimde değişmedi; (f) **gerçek
Excel/Windows dosyası ve gerçek Tauri içe alma penceresiyle uçtan uca
denenmedi** — birim testleri gerçek baytlarla, pencere **insan bekliyor**;
(g) görsel QA **insan bekliyor**.

## F12-T06 genişletmesi 3 — künye listesi: eşleşmeyen dosya ve kullanılmayan satır görünür (2026-11-29)

**Dilim (F12-T06 genişletmesi 3; şema değişmedi; API yanıtına alan ekler; yazma
davranışı aynı):** genişletme 2 eşleşmeyi Türkçe harf duyarsız yaptı ama
**eşleşmeyen dosya yine sessizdi**: `row_for` `None` dönünce içe alma
varsayılan künyeyle yazıyor, raporda bunun görünür bir izi olmuyordu (yanlış
mahkeme/esas riski kullanıcıya söylenmiyordu). Ters yön de sessizdi: listede
olup seçilen dosyaların hiçbiriyle eşleşmeyen satır (dosya adı yazım hatası)
hiçbir yere yazılmıyordu. Artık rapor iki yönü de gösterir:

- `BulkImportItemView.manifestMatched: Option<bool>` — künye listesi
  verildiyse `Some(true/false)`; `false` = bu dosya için listede satır yok,
  varsayılan künye kullanıldı. `None` = liste verilmedi ya da dosya
  eşleştirme aşamasına gelmeden düştü (hata zaten `code`/`message` ile
  raporlanır) — sayı şişirilmez.
- `BulkImportReport.manifestUnmatched` — `Some(false)` sayısı; tek üretici
  `manifest_unmatched_count` (arayüz ikinci kez saymaz).
- `BulkImportReport.manifestUnusedRows` — listede olup seçilen dosyalarla
  eşleşmeyen satırların `dosya` değerleri. Eşleşme kuralı `row_for` ile
  **aynı**: `Manifest::unused_rows` çekirdekte, `ManifestRow::matches`
  yeniden kullanılır (Türkçe harf duyarsız + uzantısız gövde; ikinci
  karşılaştırma yazılmadı). Sıra listenin sırasıdır.
- Arayüz: eşleşmeyen dosyanın yanında “künye listesinde bu dosya için satır
  yok · varsayılan künye kullanıldı”; rapor üstünde eşleşmeyen dosya sayısı
  ve uygulanmayan satır **adları** (virgülle). Metinler sözlükte
  (`precedents.bulkManifestDefault|Unmatched|Unused`), TSX'te gömülü metin
  yok (yerelleştirme kapısı yeşil).

**Kanıt.** Çekirdek `precedent_import` **24/24** (23 → 24; yeni test Türkçe
harf farkı, uzantısız gövde ve sıra korunumunu pinler). Masaüstü komut
testleri **59** (57 → 59; `manifest_unmatched_count` yalnız `Some(false)`
sayar, `None` sayılmaz; `selected_file_name` yol değil ad üretir); masaüstü
test kapısı **yeşil · 54 koştu · 0 düştü · 5 yoksayıldı (kaynak 59 test)**.
Arayüz `Precedents.test.tsx` **67** (66 → 67) ve tam paket **67 dosya / 1516
test yeşil** (ağaçta başka ajanın 3 testi → CI 1513), `tsc --noEmit` temiz.
Tam lib paketi **892 passed · 1 ignored · 883,15 s** (`dim-t08-libtest.log`;
önceki turdaki 891'e +1; koşu sırasında post-commit `disk-guard` `target`ı
temizledi — ikili yüklü olduğu için koşu etkilenmedi, EXIT=0).
**Kırmızı-önce (arayüz, ölçüldü):** eski `Precedents.tsx` ile yeni test
**1/1 KIRMIZI** (`bulkManifestUnmatched` metni bulunamadı); Rust testleri
yeni API'ye bağlı olduğu için eski kodla **derlenmezdi** — kırmızı-önce
yerine mutasyon kapısı koşuldu.

**Kapı (`scratch/dim-t08-gate.py`, log `dim-t08-gate.log`):** taban dört
hedef YEŞİL; **8/8 KANIT · EŞLEŞMEDİ 0 — ilk koşuda**. M1 `unused_rows` boş
liste döner, M2 eşleşme ham ad karşılaştırmasına döner (Türkçe katlama
kaybolur), M3 yalnız ilk dosya dikkate alınır, M4 sayı “satır var”ı sayar,
M5 `None` da sayılır, M6 rapor adı yol olur, M7 dosya yanındaki varsayılan
künye notu kalkar, M8 eşleşmeyen dosya sayısı satırı kalkar. Geri yazım
sha256 `5cfc8323…` / `751de757…` / `6211a8be…` **birebir**.

**CI (ölçüldü, iş iş).** İlk kod koşusu **`46297129704` KIRMIZI**: `masaüstü
kabuk (clippy + test)` işi `E_BASELINE: 54 test koştu, taban 52 — bilinçli
değişiklikse BASELINE_PASSED güncellenmeli`; kusur üretimde değil, iki yeni
komut testinin tabanı aşmasındaydı. Taban bilinçli **52 → 54** güncellendi
(`5b2975e`; kapı gevşetilmedi, yalnız sayım güncellendi; öz test 9/9 yeşil)
→ yeni koşu **`46299029859` 10/10 YEŞİL**: `dim-storage` **890** iki OS'ta
(`1 ignored`): macos-15 **753,18 s** / ubuntu-latest **1.350,74 s**;
`arayüz` 67 dosya / **1513** test, paket `index-BT76KzAK.js` **736,08 kB** /
gzip **195,24 kB** (önce 735,31/195,07); `masaüstü kabuk` **54 koştu · 0
düştü · 5 yoksayıldı (kaynak 59)**; kalan yedi iş yeşil.

**Dürüst sınırlar:** (a) eşleştirme yine **dosya adı** üzerindendir; satıra
yol yazılırsa eşleşmez (T06 sözleşmesi, değişmedi); (b) aynı ada sahip iki
dosya farklı klasörlerden seçilirse ikisi de aynı satırı kullanır — bu dilim
bunu engellemez (kimlik ayrımı metin+künye üzerinden ayrıca çalışır);
(c) `manifestMatched=None` olan dosya (hata ile düştü) sayıya katılmaz,
hatası `code` ile görünür; (d) rapor **engellemez**: eşleşmeyen dosya yine
varsayılan künyeyle yazılır — dilim görünürlük ekler, yazma kararını
değiştirmez; (e) uygulama tek dilli (Türkçe) — yeni metinler tek sözlükte;
(f) **gerçek Excel/Windows dosyası ve gerçek Tauri içe alma penceresiyle
uçtan uca denenmedi** (birim + jsdom ölçüldü) — insan bekliyor; (g) görsel QA
**insan bekliyor**.

**Not (genişletme 4, 2026-11-29):** (a) sınırı **kapandı** — satıra yol
yazılırsa eşleşme artık **son parçadan** (dosya adından) yapılır; (b) sınırı
aynen sürüyor: aynı ada sahip iki dosya farklı klasörlerden seçilirse ikisi
de aynı satırı kullanır (kimlik ayrımı ayrı iş).

## F12-T06 genişletmesi 4 — künye listesinde dosya **yolu** (2026-11-29)

**Dilim (F12-T06 genişletmesi 4; şema değişmedi; API yanıtı ve arayüz
değişmedi; yazma davranışı aynı):** genişletme 3 eşleşmeyen satırı görünür
yaptı ama **yol yazılmış satır hâlâ kayıptı**: `dosya` sütununa Excel'e yol
yapıştıran kullanıcının satırı (`C:\Davalar\2024\İHTAR.pdf`) hiçbir dosyayla
eşleşmiyor, içe alma sessizce **varsayılan künyeyle** yazıyordu (yanlış
mahkeme/esas riski; genişletme 3 bunu yalnız *raporluyordu*, satırı
kullanmıyordu). Kural:

- `dosya` değeri **yol** olarak yazılabilir; eşleşme **son parçanın** (dosya
  adının) üzerinden yapılır — Windows `\`, POSIX `/`, karışık yazım dahil
  (`C:\Davalar\2024\İHTAR.pdf`, `/Users/av/Davalar/kira.pdf`,
  `C:/Davalar/fazla.pdf`, `2024/karar.pdf`). Ayırıcı yoksa değer dosya adı
  sayılır (T06 sözleşmesi aynen).
- Sonu ayırıcıyla biten değer **klasör yoludur**: hiçbir dosyayla eşleşmez
  (tahmin yok) ve `unused_rows` ile raporda **adıyla** görünür.
- Uzantısız gövde kuralı son parçada da geçerlidir (`C:\a\ihtar` ↔
  `ihtar.pdf`); farklı uzantı ayırt eder (`C:\a\kira.txt` ↛ `kira.pdf`).
- Çift kayıt kapısı **aynı** kuralı kullanır: `C:\Davalar\ihtar.pdf` +
  `ihtar.pdf`, ya da iki farklı klasörde aynı ad → `E_MANIFEST` “iki kez”;
  hangi satırın geçerli olduğu tahmin edilmez.
- Tek karşılaştırma: yeni `listed_file_name` (son parça) + mevcut `name_key`
  (Türkçe birleştirme + küçük harf) + `ManifestRow::matches`; `row_for`,
  `unused_rows` ve çift kayıt kapısı **aynı** yolu kullanır — ikinci
  karşılaştırma yok.

**Kanıt.** Kırmızı-önce **2/2 KIRMIZI** (`dim-t16a-red.log`: Windows yolu
`row_for` ile eşleşmiyor; `C:\Davalar\ihtar.pdf` + `ihtar.pdf` çift kayıt
olarak görülmüyor — ikinci testte liste **kabul edildi**, iki satır da
yazıldı). Düzeltmeden sonra çekirdek `precedent_import` **26/26** (24 → 26;
iki yeni test: yol aileleri + klasör/uzantı negatifleri ve çift kayıt
ailesi); `cargo clippy -p dim-storage --all-targets -- -D warnings` ve
`rustfmt --check` temiz. Yerel tam lib paketi **894 passed · 1 ignored ·
904,77 s** (`dim-t16a-libtest.log`; ağaçta başka ajanın commit'siz 2 testi →
CI 892).

**Kapı (`scratch/dim-t16a-gate.py`, log `dim-t16a-gate-v2.log`):** taban dört
hedef YEŞİL; **7/7 KANIT · EŞLEŞMEDİ 0 — ilk koşuda**. M1 yol ayrıştırması
kalkar (ham değer), M2 yalnız `/` ayırıcısı, M3 yalnız `\` ayırıcısı, M4 çift
kayıt kapısı ham değerle karşılaştırır, M5 uzantı iki taraftan da atılır
(gevşetme: farklı uzantı yanlış satıra bağlanır), M6 kullanılmayan satır
raporu ham ad karşılaştırır, M7 klasör yolu bütün dosyalara uygulanır
(tahmin). Her satırda hedef test adı; geri yazım sha256 `0285f0b3…`
**birebir**. Dürüst ara adım: ilk kapı koşusu `ba0e8034…` sha'sında **7/7**
vermişti, ardından clippy `manual_pattern_char_comparison` uyarısı için
`rsplit` deseni `['/', '\\']` oldu → kapı **son kaynakta yeniden koşuldu**
(M2/M3 desenleri yeni biçime göre güncellendi); ilk koşunun hükümleri son
kaynak için kanıt sayılmadı.

**CI (ölçüldü, iş iş):** kod `6eb0213` (tek dosya, **+108/−7**) → run
**`46309335135` 10/10 YEŞİL**: `dim-storage` **892** iki OS'ta (`1 ignored`):
macos-15 **578,53 s** / ubuntu-latest **1.095,94 s** (890 → 892 = bu dilimin
iki testi); `arayüz` 67 dosya / **1513** test, paket `index-BT76KzAK.js`
**736,08 kB** / gzip **195,24 kB** (değişmedi — arayüz kodu değişmedi);
`masaüstü kabuk` **54 koştu · 0 düştü · 5 yoksayıldı (kaynak 59)**, gerçek
worker testleri 5/5 yeşil; kalan yedi iş yeşil.

**Dürüst sınırlar:** (a) eşleştirme **son parça** üzerinden: aynı adlı iki
dosya farklı klasörden seçilirse ikisi de aynı satırı kullanır (kimlik
ayrımı bu dilimin dışında); (b) `\` ya da `/` içeren **her** değer yol
sayılır — `dosya` sütununa eğik çizgili bir numara (`2024/9`) yazılırsa son
parça (`9`) aranır, eşleşmez ve raporda görünür (sessiz yanlış eşleşme yok);
(c) hücrenin **içindeki** literal tırnak (`"C:\a\ihtar.pdf"`) yol sayılmaz —
CSV tırnakları ayrıştırıcıda çözülür, hücrede kalan tırnak dosya adının
parçası olur ve eşleşmez; (d) UNC / `\\?\` uzun yol önekleri ayrıca test
edilmedi (son parça kuralı gereği eşleşmesi beklenir — **ölçülmedi**);
(e) klasör yolu satırı içe almayı **engellemez**, yalnız kullanılmayan satır
olarak raporlanır; (f) **gerçek Excel/Windows dosyası ve gerçek Tauri içe
alma penceresiyle uçtan uca denenmedi** — birim testleri gerçek CSV
metniyle, pencere **insan bekliyor**; (g) görsel QA **insan bekliyor**.

> **Not (2026-11-30):** Dürüst sınır (a) **kapandı** — aşağıdaki *genişletme 5*: yol kimliktir, aynı adlı dosyalar klasörle ayrışır; ad satırı belirsizse uygulanmaz.

## F12-T06 genişletmesi 5 — aynı adlı dosyalar farklı klasörden: yol kimliği (2026-11-30)

Genişletme 4 künye listesindeki `dosya` değerinin **yol** olarak yazılmasını
kabul ediyordu ama eşleşme yine **son parça** (dosya adı) üzerinden yapılıyordu.
Ölçülen kusur: avukat iki ayrı klasördeki aynı adlı kararları
(`2024\ihtar.pdf`, `2023\ihtar.pdf`) aynı turda içe alırsa **iki dosya da
listenin ilk `ihtar.pdf` satırını** alıyordu — bir dosyaya yanlış mahkeme/esas
yazılıyordu ve bu sessizdi. Ters yön de yanlıştı: liste farklı klasörler için
iki kez `ihtar.pdf` yazdığında liste `E_MANIFEST “iki kez”` ile tümden
reddediliyordu.

Kural (F12-T06 genişletmesi 5):

- **Yol kimliktir.** Satırda klasör bileşeni varsa (`C:\Davalar\2024\ihtar.pdf`,
  `2024/ihtar.pdf`) eşleşme, seçilen dosyanın **mutlak yolu** aynı bileşenlerle
  bitiyorsa yapılır. `\` ve `/` eşdeğerdir; bileşenler Türkçe harf duyarsızdır
  (ayrışmış NFD biçim birleşir) ve uzantısız gövde kuralı son bileşende
  geçerlidir (`2024/ihtar` ↔ `/x/2024/ihtar.pdf`). Yanlış klasör → eşleşme yok;
  satır **kullanılmayan satır** olarak adıyla raporlanır (tahmin yok).
- **Ad satırı kimlik taşımaz.** `ihtar.pdf` gibi tek bileşenli satır seçilen
  dosyalardan **birden çok** aynı ada uyuyorsa hiçbirine uygulanmaz: satır
  `manifestAmbiguousRows`ta, dosyalar `manifestAmbiguous=true` ile görünür;
  künye varsayılandan gelir ve arayüz nedeni yazar (“aynı adlı birden çok dosya
  var · künye satırı hangisine ait olduğu bilinmiyor”). Tek dosya seçilirse satır
  eskisi gibi uygulanır.
- **Çift kayıt kapısı kimliğe göre.** İki satır aynı dosyayı hedefleyebiliyorsa
  (bileşen listelerinden biri diğerinin soneki: `ihtar.pdf` ↔
  `C:\Davalar\ihtar.pdf`, `2024\ihtar.pdf` ↔ `Davalar\2024\ihtar.pdf`) liste
  yine reddedilir. Farklı klasörlerdeki aynı ad (`C:\a\ihtar.pdf` ↔
  `D:\b\ihtar.pdf`) artık **ayrı** dosyadır → liste geçerlidir.
- **Tek karşılaştırma:** `Manifest::resolve` satırları seçilen dosyalara tek
  turda çözer; `row_for` yalnız ad satırları için ince sarmalayıcıdır;
  `unused_rows`, komut raporu ve `manifest_matched` aynı yolu kullanır. Klasör
  yolu (sonu ayırıcı) hiçbir dosyayla eşleşmez; `Davalar\` gibi tek bileşenli
  klasör değeri de `Davalar.pdf` gövdesine dönüşmez.

**Kırmızı-önce (dürüst):** yeni testler `resolve` API'sine bağlı olduğu için eski
kodla derlenmezdi; kural eklenmeden bırakılan ilk uygulamada yol satırı
eşleşmeyince **ada düşen** gevşetme kalmıştı → ilk koşu **2/30 KIRMIZI**
(`manifest_path_row_does_not_match_another_folder`,
`manifest_row_with_full_path_matches_the_selected_path`). Düzeltmeden sonra
modül **30/30**. Ek olarak **mutasyon kapısı** (`scratch/dim-t17-gate.py`):
ilk koşu **8/9** — M5 (klasör kapısı kalkar) **YEŞİL KALDI** çünkü yalnız çok
bileşenli klasör değeri test ediliyordu ve o değer `matches_path`te ayrıca
kapılı; test tek bileşenli `Davalar\` değeriyle genişletildi ve kapı **baştan**
koşuldu: **9/9 KANIT · EŞLEŞMEDİ 0** (log `dim-t17-gate-v2.log`), her satırda
hedef test adı, geri yazım sha256 `f7a66d3d…` birebir. M1 yol kimliği kapalı,
M2 dizin bileşenleri atlanır, M3 belirsiz satır ilk dosyaya uygulanır, M4 çift
kayıt kapısı yalnız son bileşene bakar, M5 klasör kapısı kalkar, M6 dizin
karşılaştırması Türkçe katlamasız, M7 yol satırı eşleşmezse ada düşer, M8 gövde
kuralı kalkar, M9 uygulanan satır da “kullanılmamış” sayılır. İlk koşunun 8/9
hükmü kanıt sayılmadı.

**Kanıt:** çekirdek `precedent_import` **30/30** (26 → 30; genişletme 4'ün iki
testi sözleşme değişikliğiyle yeniden yazıldı); `clippy -p dim-storage
--all-targets -- -D warnings` + iki manifest `rustfmt --check` temiz; masaüstü
test kapısı **yeşil · 54 koştu · 0 düştü · 5 yoksayıldı (kaynak 59)**; tam lib
**898 passed · 1 ignored · 949,28 s** (`dim-t17-libtest.log`; ağaçta başka ajanın v69 migration'ı ve testleri var → CI sayısı ayrı ölçülür); arayüz `Precedents.test.tsx` **68** (67 → 68), tam paket **67 dosya /
1517 test yeşil** (ağaçta başka ajanın 3 testi → CI 1514), `tsc --noEmit` temiz.

**CI (ölçüldü, iş iş):** kod `c46a552` (8 dosya, **+588/−100**) → run **`46321983644` 10/10 YEŞİL** — `dim-storage` **896** iki OS'ta (`1 ignored`): macos-15 **596,41 s** / ubuntu-latest **1.327,78 s** (892 → 896 = bu dilimin 4 testi); `arayüz` 67 dosya / **1514** test (1513 → 1514), paket `index-CmXiKRxt.js` **736,70 kB** / gzip **195,36 kB** (önce 736,08/195,24); `masaüstü kabuk` **54 koştu · 0 düştü · 5 yoksayıldı (kaynak 59)**; kalan yedi iş yeşil.

**Dürüst sınırlar:** (a) yol eşleşmesi **bileşen soneki** üzerindendir: manifest
tam yol taşıyorsa seçilen dosyanın yolu da o bileşenlerle bitmelidir; başka bir
makinede/işletim sisteminde üretilmiş liste (ör. Windows `C:\…` yolu macOS'ta)
eşleşmez, satır kullanılmamış olarak görünür — yerel yola çevirmek gerekir
(bilinçli: yol kimliktir); (b) aynı adlı iki dosya **aynı** yolu paylaşıyorsa
(aynı dosya iki kez seçilirse) satır belirsiz sayılır; (c) sürücü harfi, UNC ve
`\\?\` önekleri birebir bileşen olarak karşılaştırılır, özel eşleme yok — UNC
yolu **ölçülmedi**; (d) hücrede kalan literal tırnak yol sayılmaz (CSV tırnakları
ayrıştırıcıda çözülür); (e) belirsiz satır içe almayı **engellemez**: dosyalar
varsayılan künyeyle yazılır, dilim yalnız görünürlük ve yanlış künye yazmayı
engelleme getirir; (f) **gerçek Excel/Windows dosyası ve gerçek Tauri penceresi
denenmedi** — birim testleri gerçek yol dizgeleriyle, pencere **insan bekliyor**;
(g) görsel QA **insan bekliyor**.

## F12-T14ao — görünmez satır kırma işareti: ZWSP kelimeyi birleştirir, konum korunur (2026-12-01)

**Ölçülen kusur (iki yol + konum, aynı sınıf).** PDF/HTML metin katmanı bir
kelimeyi satır sonunda **görünmez** bir işaretle bölebilir. Yumuşak tire
(`U+00AD`) T14u'dan beri birleştiriliyordu; **sıfır genişlikli boşluk**
(`U+200B`) ise kırılma işareti sayılmıyordu:

1. **Metin içi alıntı:** `… bedel<ZWSP>\nini …` sayfasında
   `“kira bedelini ödemediğini”` alıntısı üç yolda `not_found` oluyordu
   (kullanıcı görünmez farkı göremez).
2. **Dosya araması:** `bedelini` sorgusu aynı sayfayı `İfade`/`Esnek`
   kiplerinde **hiç bulamıyordu** (0 sonuç; `Tam` zaten boşluk duyarlı).
3. **Konum:** tire ile satır sonu **arasına** (`bedel-<ZWSP>\nini`) ya da
   satır **başına** (`bedel-\n<ZWSP>ini`) giren görünmez bir karakter
   birleştirmeyi sessizce engelliyordu. Bağımsız olarak: `locate_in_text`
   görünmezleri **ön temizlikte** sildiği için **yumuşak tire + satır sonu**
   birleşmesi doğrulanabiliyor ama **konum (vurgu) hiç üretilmiyordu**
   (`match_length=None`; T14u'dan beri sessiz sınır — bu dilimde ölçüldü).

**Kural (tek çekirdek, `parsing`).**

- `is_invisible_break_marker` = `U+00AD` ve `U+200B`: ikisi de görünmez satır
  kırma noktasıdır. **ZWNJ/ZWJ, kelime birleştirici (`U+2060`) ve BOM
  (`U+FEFF`) kırılma işareti değildir** — yalnız yok sayılır; ZWNJ yazımın
  parçasıdır (Farsça/Arapça hizalaması) ve satır sonuyla birleştirilmez.
- `dehyphenated_chars`: ZWSP de tire ailesi gibi satır sonunda birleştirir;
  satır sonunda değilse akışta kalır (zayıf katmanlar görünmez olarak ayıklar
  — T14ac/T14ad kuralı aynı).
- `continuation_after_line_hyphen`: tire ile satır sonu arasındaki ve satır
  sonundan sonraki **görünmez biçim karakterleri** devam harfini gizlemez;
  birleşme yine **tek** satır sonu + harf/rakam kapısından geçer (iki satır
  sonu paragraf/sayfa ayrımıdır; gerçek tire korunur).
- `may_dehyphenate` (ön kapı) aynı sınıfı bilir. Ön kapı **kaba**dır: ilk
  satır sonunu görünce açar; hükmü çekirdek verir (paragrafta birleştirme
  yok — birim testi pinler).
- `strip_invisible_for_location`: konum temizliği `U+00AD`/`U+200B`
  işaretlerini **korur**, diğer görünmezleri eskisi gibi atar. Böylece
  dehyphenate katmanı çalışır ve kaynak aralığı görünmez + satır sonunu
  **kapsar**; hüküm (`exact`/`normalized`/katman etiketi) değişmez.
- Kapsam dışı (bilinçli): `Tam` kipi satır kırılmasını birleştirmez
  (noktalama/boşluk duyarlılığı, F15 #35/#36); en/em tire, ZWNJ ve paragraf
  ayrımı birleşmez.

**Kırmızı-önce (ölçüldü).** Sonda (düzeltme öncesi): `bedel<ZWSP>\nini`
alıntısı `not_found`; `hyphen_nl_zwsp` ve `soft_nl_zwsp` `not_found`; arama
`bedel<ZWSP>\nlini` sayfasında üç kipte **0 sonuç**; yumuşak tire + satır
sonu aramasında `match_length=None`. Düzeltmeden sonra hedefli testler yeşil.
Mutasyon kapısı (`scratch/dim-t14ao-gate.py`) her parçayı tek tek geri alır
(M1 ZWSP kırılma işareti değil, M2 tire çevresindeki görünmez yok sayılmaz,
M3 ön kapı ZWSP'yi bilmez, M4 konum temizliği işareti siler, M5 **gevşetme**
ZWNJ de kırılma sayılır) ve her mutantta hedef test(ler)in kırmızı olduğunu
doğrular.

**Testler/yerel.** Yeni **3** test: `parsing::invisible_line_break_markers_join_words_in_the_single_core`
(8 pozitif/negatif çekirdek iddiası + ön kapı), 
`parsing::file_search_joins_words_split_by_an_invisible_line_break`
(`İfade`/`Esnek`: 4 sayfa bulunur; kaynak aralıkları 11/12; paragraf/ZWNJ/ayrı
kelime eşleşmez; kopyalanmış sorgu düz belgeleri bulur; `Tam` yalnız düz
yazım), `intext_quotes::quotes_match_words_split_by_an_invisible_line_break`
(üç kırılma biçimi `dehyphenated` + kaynak aralığı; paragraf/ZWNJ negatif;
alıntının kendisi kırılmalıysa düz kaynakta bulunur). Modül filtreleri:
`precedents` **70**, `intext_quotes` **117**, `parsing` **69 passed · 1 ignored**
yeşil. `clippy -p dim-storage --all-targets -- -D warnings` ve üç dosyada
`rustfmt --check` temiz.

**Dürüst sınırlar:** (a) birleştirme **tek** satır sonuyla sınırlıdır ve
devam harfi/rakam olmalıdır; paragraf ayrımı (iki satır sonu) ve boşlukla
başlayan devam birleşmez; (b) kırılma işareti ailesi **kapalı**: yalnız
`U+00AD`/`U+200B`; ZWNJ/ZWJ/WJ/BOM yalnız yok sayılır; (c) ön kapı kabadır —
paragrafta katmanı açar, hükmü çekirdek verir (yalnız gereksiz tarama);
(d) `Tam` satır kırılmasını birleştirmez (bilinçli); (e) konum temizliği
kırılma işaretlerini korur — diğer görünmezlerin konumu değişmedi;
(f) sonda ayrıca **bidi denetimleri** (`U+200E`/`U+200F`/`U+061C`), varyasyon
seçicisi (`U+FE0F`), `U+2061` ve Türkçe olmayan NFD harf (`é`) sınıflarını
ölçtü: bunlar **hâlâ eşleşmiyor** — aile bilinçli kapalı, ayrı ürün kararı;
(g) gerçek PDF/HTML korpusu ölçülmedi (dizge düzeyinde ölçüldü); gerçek Tauri
penceresi + görsel QA **insan bekliyor**.

**CI (ölçüldü, iş iş).** Kod `5852fe1` (4 dosya, **+354/−17**) → `ci.yml` run
**`46630458163` 10/10 YEŞİL**: `dim-storage` **899** iki OS'ta (`1 ignored`):
macos-15 **677,88 s** / ubuntu-latest **1.744,96 s** (yerel 901: ağaçtaki başka
ajanın commit'siz 2 testi); `arayüz` 67 dosya / **1514** test, paket
`index-CmXiKRxt.js` **736,70 kB** / gzip **195,36 kB** (değişmedi — dilim
çekirdek); `masaüstü kabuk` **54 koştu · 0 düştü · 5 yoksayıldı (kaynak 59)**,
gerçek worker testleri 5/5; `windows güvenli depo` **30 passed**; kalan beş iş
yeşil. Yerel tam lib paketi **901 passed · 1 ignored · 0 failed · 869,30 s**
(`dim-t14ao-libtest-v3.log`, EXIT=0). Mutasyon kapısı
(`scratch/dim-t14ao-gate.py`, log `dim-t14ao-gate.log`) **5/5 KANIT** — M1–M4
daraltma, M5 ZWNJ gevşetmesi; her mutantta hedef test(ler) kırmızı, geri yazım
sha256 `491c0c32…` **birebir**. `clippy -p dim-storage --all-targets -- -D
warnings` + üç dosyada `rustfmt --check` temiz.

## F12-T14ap — bidi yön işaretleri (LRM/RLM/ALM) görünmez sunum artefaktıdır (2026-12-01)

**Ölçülen kusur (iki yol, aynı sınıf).** Word ve PDF metin katmanı karışık
yönlü satırlarda **bidi yön işaretleri** bırakır: `U+200E` (LRM, soldan sağa),
`U+200F` (RLM, sağdan sola) ve `U+061C` (ALM, Arapça harf işareti). Üçü de
**harf taşımaz**; yalnız görsel yönü bildirir, kullanıcı göremez. T14ac'ın
görünmez ailesi bu üçünü kapsamıyordu (T14ao'da ölçülüp «ayrı ürün kararı»
notuyla açık bırakılmıştı):

1. **Metin içi alıntı:** kaynak `… kira bedel<RLM>ini …` yazarken dilekçe
   `“kira bedelini ödemediğini”` der → `not_found` (kırmızı-önce ölçüldü:
   `not_found=1`, beklenen 0).
2. **Dosya araması:** `bedelini` sorgusu aynı sayfayı hiç bulamıyordu —
   `Tam` kipinde 2 sayfadan **1**'i bulundu (sessiz yanlış negatif).

**Kural (tek yüklem, `parsing`).** `is_bidi_direction_mark` =
`U+200E` | `U+200F` | `U+061C`; `is_invisible_format` bu aileyi de kapsar —
arama belirteçleri (`tokens_with`/`fold_ws`), alıntı katmanları
(`invisible_with_map`) ve konum temizliği (`strip_invisible_for_location`)
aynı yüklemi okur; ikinci liste yok. Aile **kapalıdır**: bidi
**override/embedding** denetimleri (`U+202A–202E`, `U+2066–2069`) yok
sayılmaz — onlar metni görsel olarak **yeniden sıralar** (gizleme/sahteleme
aracı); sessizce yok saymak kanıt bütünlüğünü zayıflatırdı. Negatif kontrol
bunu pinler (`U+202E` RLO, `U+2067` RLI): belirteci böler, alıntı `not_found`
kalır.

Yön işareti **satır kırma noktası değildir** (`is_invisible_break_marker`
yalnız `U+00AD`/`U+200B`): tek başına satır sonuyla birleştirmez; tire ile
satır sonu **arasındaysa** birleştirmeyi engellemez (görünmez olduğu için
atlanır). Eşleşme `exact` sayılmaz, anchor'a bağlanmaz; konum **kaynak
aralığıdır** (işaret uzunluğa dahil: alıntı 25, kaynak 26).

**Kırmızı-önce (ölçüldü).** Düzeltme öncesi: `fold_ws("bedel<LRM>lini")`
katlanmadı (`"bedel<LRM>lini"`); dosya araması `Tam` kipinde `Some(1)`
(beklenen 2); alıntı `not_found=1` (beklenen 0). Düzeltmeden sonra dört hedef
test yeşil.

**Testler/yerel.** Yeni **3** test + bir negatif test genişletildi:
`parsing::bidi_direction_marks_are_invisible_presentation_artifacts`
(üç işaret × `Tam` katlaması + iki kip belirteçleri; negatif: `U+202E`/`U+2067`
belirteci böler, gerçek boşluk birleşmez; yön işareti satır kırma noktası
sayılmaz, tire arasındaysa birleştirmeyi engellemez),
`parsing::file_search_ignores_bidi_direction_marks_inside_words`
(üç kipte RLM'li + düz sayfa bulunur; konum 12 / kaynak uzunluğu **9**;
snippet kaynağı gösterir; kopyalanmış yön işaretli sorgu iki yönlü; `U+202E`
sayfası **hiç** eşleşmez), `intext_quotes::bidi_direction_marks_match_in_the_invisible_tier`
(üç işaret `invisible` katmanı, `char_start` 7, kaynak aralığı **26**, kaynak
metin işareti gösterir; `exact` 0),
`intext_quotes::invisible_tier_does_not_close_real_spaces_or_bidi_override_controls`
(gerçek boşluk, RLO ve RLI eşleşmez — eski `U+061C` negatif kontrolü bilinçli
olarak override denetimlerine taşındı). Yerel: `parsing` **71 passed · 1 ignored**,
`intext_quotes` **118 passed**; tam lib paketi **904 passed · 1 ignored ·
0 failed · 825,78 s** (`dim-t14ap-libtest-v2.log`, EXIT=0); `clippy -p
dim-storage --all-targets -- -D warnings` **EXIT=0**; iki manifestte
`cargo fmt --check` temiz. Mutasyon kapısı (`scratch/dim-t14ap-gate.py`, log
`dim-t14ap-gate.log`) **5/5 KANIT** — M1 kapı kaldırılır, M2 `U+202E` aileye
eklenir (gevşetme), M3 `U+2067` eklenir (gevşetme), M4 yön işareti kırılma
noktası sayılır (gevşetme), M5 aile yalnız `U+200F`ye daraltılır; her mutantta
hedef test(ler) kırmızı, geri yazım sha256 `c2cbe824…` **birebir**.

**CI (ölçüldü, iş iş).** Kod `0e1a121` (2 dosya, **+186/−7**) → `ci.yml` run
**`46712727627` 10/10 YEŞİL**: `dim-storage` **902** iki OS'ta
(`1 ignored`): macos-15 **589,23 s** / ubuntu-latest **1.134,74 s**;
`arayüz` 67 dosya / **1514** test, paket `index-CmXiKRxt.js 736,70 kB / gzip 195,36 kB` — değişmedi (dilim çekirdek); `masaüstü kabuk` **54 koştu · 0 düştü · 5 yoksayıldı (kaynak 59)**, gerçek worker testleri
5/5; kalan işler yeşil.

**Dürüst sınırlar:** (a) aile **kapalı**: yalnız üç yön işareti; bidi
override/embedding denetimleri (`U+202A–202E`, `U+2066–2069`) bilinçli olarak
**yok sayılmaz** (görsel yeniden sıralama = gizleme aracı; ayrı güvenlik
dilimi); (b) yön işareti satır kırma noktası değildir — satır sonuyla
birleştirmez (ZWSP'den farkı); (c) eşleşme `exact` sayılmaz ve anchor'a
bağlanmaz — kaynak gözle doğrulanmalı (T14ad kuralı aynı); (d) `normalized_text`
sütununun tanımı değişmedi: dilim öncesi satırlarda işaret sütunda kalır ve
FTS belirteci böler; aday ifadesi bölünmeyi zaten kapsadığı için **yeniden
ayrıştırma gerekmez** (uçtan uca test üretim normalizasyon yolunu kullanır);
(e) varyasyon seçicisi (`U+FE0F`), `U+2061` ve Türkçe olmayan NFD harf (`é`)
**hâlâ eşleşmiyor** — ayrı ürün kararı olarak açık; (f) gerçek Word/PDF
korpusu ve gerçek Tauri penceresi + görsel QA **insan bekliyor** (dizge
düzeyinde ölçüldü).

## F12-T14aq — ayrışmış (NFD) Türkçe olmayan Latin harfi arama ve alıntıda birleşir (2026-12-01)

**Ölçülen kusur (iki yol, aynı sınıf).** Word/LaTeX/InDesign kaynaklı PDF'ler
ve macOS panosu Avrupa Latin harflerini **ayrışmış (NFD)** yazabilir: `é` iki
kod noktasıdır (`e` + `U+0301`). T14af tablosu yalnız **Türkçe** harflerini
birleştiriyordu; bu yüzden:

1. **Metin içi alıntı:** kaynak `… Société Générale …` yazarken (ayrışmış)
   avukatın `é` yazan alıntısı `not_found` düşüyordu (kırmızı-önce ölçüldü:
   `not_found=1`, beklenen 0). Kullanıcı iki kod noktasını tek harf görür.
2. **Dosya araması:** `Générale` sorgusu ayrışmış sayfayı **hiç bulamıyordu** —
   `Tam` kipinde 2 sayfadan **1**'i (sessiz yanlış negatif).

**Kural (tek tablo, kapalı aile).** `dim_evidence::compose_turkish` →
`compose_precomposed` olarak **adlandırıldı ve genişletildi**: tablo artık
**Latin-1 Supplement + Latin Extended-A** kanonik (NFC) çiftlerini kapsar —
Unicode verisinden üretilen **161 çift**, **13 işaret** (`U+0300`, `U+0301`,
`U+0302`, `U+0303`, `U+0304`, `U+0306`, `U+0307`, `U+0308`, `U+030A`,
`U+030B`, `U+030C`, `U+0327`, `U+0328`). `is_composable_mark` (ön kapı)
aynı 13 işareti bilir; `ComposedChars` (alıntı katmanları), `tokens_with`
(arama), `mapped_text` (konum kümesi) ve `normalize` **aynı** tabloyu okur —
ikinci liste yok. Türkçe kanonik çiftler (`ş`, `ğ`, `ü`, `â`, `İ`…) ve
kanonik olmayan iki ek çift (`i`/`ı` + `U+0307` → `i`, T14af kuralı) aynen
korunur.

**Aksan harf kimliğidir.** Birleştirme yalnız **yazım biçimi** farkını
kapatır: `é` ≠ `e` ve `é` ≠ `è` (negatif testler). Düz `cafe` sorgusu
`café` sayfasını eşleştirmez; farklı aksanlı alıntı `not_found` kalır.

**Aile kapalıdır.** Latin Extended-B (Romanian `ș`/`ț` = `s`+`U+0326`),
Latin Extended Additional (Vietnamese `ế`…), dot below (`U+0323`), hook above
(`U+0309`) ve Latin dışı yazı sistemleri birleştirilmez — ayrı ürün kararı.
Çoklu işaret (taban + iki işaret) tek çiftte kapanır; üçlü küme tam NFC
değildir.

**Yan fayda (ölçüldü):** künye listesi dosya adı eşleşmesi aynı anahtarı
kullanır (`name_key`) — macOS/HFS'in ayrışmış yazdığı `cafe\u{0301}.pdf`
birleşik `café.pdf` satırıyla **eşleşir** (T14af'ta pinlenen negatif tersine
döndü; Ext-B `ș` negatifi eklendi).

**Kırmızı-önce (ölçüldü).** Düzeltme öncesi: alıntı `not_found=1` (beklenen 0);
dosya araması `Tam` `Some(1)` (beklenen 2). Düzeltmeden sonra iki uçtan uca
test yeşil.

**Testler/yerel.** Yeni **3** test: `dim-evidence::precomposed_table_covers_european_latin_and_stays_closed`
(tablo + kapı + negatif aileler + `normalize`), `intext_quotes::decomposed_latin_letters_outside_the_turkish_table_match_in_their_own_tier`
(ayrışmış kaynak ↔ birleşik alıntı, simetri, konum **39/35**, negatif `Genele`
ve `Génèrale`), `parsing::file_search_matches_decomposed_latin_letters_outside_the_turkish_table`
(üç kipte 2/2 sayfa, konum 19/uzunluk 10 ve NFC 17/8, negatif `Generale` ve
`Genérale`). Güncellenen pinler: `precedent_import` ayrışmış `é` artık
**eşleşir** + Ext-B negatifi; `precedents` birim/aralık testleri birleşik
iğneyle (`ś`) — aralık kuralı değişmedi. Modül sayıları: `dim-evidence`
**10**, `intext_quotes` **119**, `parsing` **72** (1 ignored), `precedent_import`
**30**, `precedents` **70**. Tam lib paketi **906 passed · 1 ignored ·
0 failed · 922,55 s** (`dim-t14aq-libtest.log`, EXIT=0; önceki 904 + bu dilimin
2 testi). `clippy -p dim-storage -p dim-evidence --all-targets -- -D warnings`
**EXIT=0**; iki manifestte `cargo fmt --check` temiz.

**Mutasyon kapısı** (`scratch/dim-t14aq-gate.py`, log `dim-t14aq-gate.log`):
taban dört hedef YEŞİL; **6/6 KANIT · geri yazım sha256 birebir** — M1 `é`
(e+akut) tablodan çıkar, M2 kapı (`is_composable_mark`) akutu tanımaz, M3
yanlış eşleme (`è`→`é`), M4 Türkçe ek çift (`i`+üst nokta) kaldırılır, M5
alıntı `decomposed` katmanı birleştirmeyi atlar, M6 künye adı anahtarı
birleştirmeyi atlar; her mutantta hedef test kırmızı.

**CI (ölçüldü, iş iş).** Kod `ed63846` (5 dosya, **+489/−75**) → `ci.yml` run
**`46733547077` 10/10 YEŞİL**: `dim-storage` **904** iki OS'ta (`1 ignored`):
macos-15 **571,70 s** / ubuntu-latest **1.739,51 s**; `arayüz` 67 dosya /
**1514** test, paket `index-CmXiKRxt.js 736,70 kB / gzip 195,36 kB` (değişmedi — dilim çekirdek); `masaüstü kabuk`
**54 koştu · 0 düştü · 5 yoksayıldı (kaynak 59)**, gerçek worker testleri
5/5; kalan işler yeşil.

**Dürüst sınırlar:** (a) tablo **kapalı**: Latin-1 + Latin Extended-A;
Ext-B/Additional/Latin dışı birleşmez; (b) çoklu işaret üçlü küme tam NFC
değildir (taban + tek işaret çifti birleşir); (c) aksan harf kimliğidir —
aksansız sorgu aksanlıyı bulmaz (bilinçli; `Esnek` de aksanı silmez);
(d) `normalized_text` sütununun tanımı değişmedi: eski satırlarda ayrışmış
işaret sütunda kalır, aday ifadesi bölünmeyi zaten kapsar — yeniden ayrıştırma
gerekmez; (e) birleştirme metin eşleşmesidir, anlam değil; `exact` sayılmaz,
anchor'a bağlanmaz; (f) künye adı eşleşmesi birim düzeyinde ölçüldü — gerçek
macOS dosya sistemi + gerçek Tauri penceresi ve gerçek Word/PDF korpusu
**insan bekliyor**; görsel QA **insan bekliyor**.

## F12-T06 genişletmesi 6 — künye başlığı: büyük harf (`İ`) ve ayrışmış yazım (2026-12-02)

**Ölçülen kusur.** Avukat Excel'de künye başlıklarını **büyük harfle** yazar:
`DOSYA;MAHKEME;DAİRE;ESAS;KARAR;TARİH;BAŞLIK;ETİKETLER`. `header_key`
başlığı yalnız Unicode küçük harfe indiriyordu; `İ` küçük harfte **iki kod
noktası** üretir (`i` + `U+0307`) ve hiçbir sütunla eşleşmez. Kırmızı-önce
ölçüldü (`scratch/dim-t06g6-red.log`, 2/2 KIRMIZI): içe alma `E_MANIFEST` —
“bilinmeyen sütun “dai̇re”” / “başlik” (görünen ada değil kod noktalarına
bakılınca `dai`+`U+0307`+`re`; `bas`+`U+0327`+`lik`). Yani avukatın başlığı
**gözle doğru**, program için tanınmıyordu. İki yan vaka aynı sınıf:
macOS panosundan yapıştırılan ayrışmış (NFD) başlık (`S`+`U+0327` → `Ş`) ve
Türkçe `BAŞLIK`ın noktasız `ı`sı (`to_lowercase` ASCII `I`yı `i` yapar,
sütun adı `başlık`tır).

**Kural (tek tablo).** `header_key` = BOM/boşluk kırp → **Unicode küçük
harf** → `compose_precomposed_owned` (T14aq'nın tek tablosu; ikinci eşleme
yok). Böylece `DAİRE`/`TARİH`/`ETİKETLER` `daire`/`tarih`/`etiketler`e iner,
ayrışmış `Ş` birleşir. Başlık **etiket**tir, dosya adı gibi **kimlik değil**:
`name_key`nin Türkçe `I`→`ı` kuralı buraya uygulanmaz — İngilizce `ISSUE`
korunur. Türkçe `BAŞLIK` bu yüzden `başlik`e iner; `column_for` **iki
yazımı** da tanır (`başlık` | `başlik` | `baslik` | `title`). Çift sütun
kapısı anahtar dizgesini değil **sütun kimliğini** karşılaştırır (değişmedi):
`BAŞLIK;başlık` yine “sütun iki kez tanımlı”. Tanınmayan başlık (`OKUL`)
hâlâ açık `E_MANIFEST` — tahmin yok.

**Yerel kanıt (ölçüldü).** Kırmızı-önce **2/2 KIRMIZI**
(`scratch/dim-t06g6-red.log`: `dai̇re`, `başlik`); düzeltmeden sonra
`precedent_import` **32/32** (`scratch/dim-t06g6-green2.log`; 30 → 32). Tam
lib paketi **908 passed · 1 ignored · 0 failed · 867,31 s**
(`scratch/dim-t06g6-libtest.log`, EXIT=0; `CARGO_PROFILE_TEST_DEBUG=0` —
yalnız hata ayıklama bilgisi kapalı, disk için; test semantiği aynı).
`clippy -p dim-storage --all-targets -- -D warnings` **EXIT=0**
(`scratch/dim-t06g6-clippy.log`); `rustfmt --edition 2021 --check` temiz.

**Mutasyon kapısı** (`scratch/dim-t06g6-gate.py`, log
`scratch/dim-t06g6-gate.log`): taban üç hedef YEŞİL; **6/6 KANIT · geri
yazım sha256 `898fd136…` birebir** — M1 birleştirme kalkar, M2 Unicode
küçük harf yerine `turkish_lower` (İngilizce `ISSUE` kırılır), M3 `başlik`
ikinci yazımı silinir, M4 tanınmayan başlık sessizce `konu` sayılır (`OKUL`
kabul — gevşetme), M5 BOM kırpma kalkar (mevcut BOM'lu test kırmızı), M6
küçük harfe inme kalkar; her mutantta hedef test kırmızı.

**CI (ölçüldü, iş iş).** Kod `f85c3a0` (1 dosya, **+68/−3**) → `ci.yml` run
**`46758556230` 10/10 YEŞİL**: `dim-storage` **906** iki OS'ta
(`1 ignored`): macos-15 **668,51 s** / ubuntu-latest **1.729,01 s** (904 → 906
= bu dilimin 2 testi); `arayüz` 67 dosya / **1514** test, paket
`index-CmXiKRxt.js` 736,70 kB / gzip 195,36 kB (değişmedi — dilim çekirdek);
`masaüstü kabuk` **54 koştu · 0 düştü · 5 yoksayıldı (kaynak 59)**, gerçek
worker testleri 5/5; `windows güvenli depo`, SBOM, sözleşmeler, belge
worker'ı, sürüm paketi manifesti ve kaynak arşivi yeşil.

**Dürüst sınırlar:** (a) katlama yalnız `I`/`İ` belirsizliğini çözer; diğer
harflerde büyük/küçük farkı Unicode küçük harfle zaten kapanır; (b) ayrışmış
başlık yalnız `compose_precomposed` tablosunun ailesinde birleşir (Latin-1 +
Latin Extended-A) — Ext-B harfli başlık eşleşmez; (c) sütun adları **kapalı**
liste + `başlık`ın iki i yazımı; eşanlamlı başlık eklenmez, tanınmayan başlık
açık hatadır; (d) `BAŞLIK` ↔ `başlik` bilinçli: başlık etiket, dosya adı
kimliği değil (o kural T07'de aynen duruyor); (e) gerçek Excel çıktısı ve
gerçek içe alma penceresiyle uçtan uca **denenmedi** — birim testleri gerçek
dizgelerle, Windows/Excel ve pencere **insan bekliyor**; (f) görsel QA
**insan bekliyor**.

## F12-T06 genişletmesi 7 — künye listesinde yardımcı sütun (`SIRA`) yok sayılır (2026-12-02)

**Ölçülen kusur.** Avukatın Excel listesi sık sık ilk sütunda **sıra numarası**
taşır: `SIRA;DOSYA;MAHKEME;ESAS;KARAR;TARİH;BAŞLIK;ETİKETLER`. `sıra` bir künye
alanı değildir; tanınmayan sütun kapısı listeyi tümden `E_MANIFEST` —
“bilinmeyen sütun “sira”” ile düşürüyordu: kullanıcı yalnız gereksiz bir sütun
yüzünden içe alamıyordu (kırmızı-önce `scratch/dim-t06g7-red.log`,
**1/1 KIRMIZI**).

**Kural (kapalı yardımcı liste).** `is_auxiliary_header` yalnız şu başlıkları
tanır: `sıra`, `sira`, `sıra no`, `sira no`, `sıra numarası`, `sira numarasi`,
`s. no`, `s.no`, `satır`, `satir`, `row`, `index`, `#`. Karşılaştırma
`header_key` üzerinden yapılır (genişletme 6'nın Unicode küçük harf +
`compose_precomposed` katlaması): `SIRA`, `Sıra No` ve ayrışmış yazım da
tanınır. Sütun **hiçbir alana yazılmaz**; `Manifest.warnings`e görünür uyarı
düşer (““SIRA” sütunu künye alanı değil; yok sayıldı”) ve rapor
`manifestWarnings` alanıyla ekranda listelenir. Çıplak `NO` **belirsizdir**
(sıra mı, karar no mu?) — tahmin edilmez, açık `E_MANIFEST`. Tanınmayan `OKUL`
hâlâ açık hatadır; `dosya` sütunu yoksa liste yine reddedilir — kapı gevşemedi.

**Devralma (dürüst).** Dilim 03:0x–03:39 koşusunda yazılmış, tam lib testi
kesilmişti (logda `test result` satırı yok). Kaynak sha256 `ee680d5d…`
devralınan kapı loguyla **birebir** eşleşti; yine de (a) tam lib paketi yeniden
koşuldu — **909 passed · 1 ignored · 0 failed · 819,17 s, EXIT=0**
(`scratch/dim-t06g7-libtest-v2.log`); (b) mutasyon kapısı, betiği bırakılmadığı
için aynı beş mutantla **yeniden** koşuldu (`scratch/dim-t06g7-gate2.py`, log
`scratch/dim-t06g7-gate-v2.log`): taban YEŞİL, **5/5 KANIT · geri yazım sha256
`ee680d5d…` birebir**.

**Yerel kanıt.** Kırmızı-önce **1/1 KIRMIZI**; düzeltmeden sonra
`precedent_import` **33/33** (32 → 33); `clippy -p dim-storage --all-targets --
-D warnings` **EXIT=0** (`scratch/dim-t06g7-clippy2.log`); `rustfmt --edition
2021 --check` temiz. Kapı mutantları: M1 yardımcı liste kalkar (her başlık
bilinmeyen), M2 ASCII `sira` listeden çıkar (`SIRA` eşleşmez), M3 uyarı kalkar
(sessiz), M4 her bilinmeyen sütun yok sayılır (`OKUL` kabul — gevşetme), M5
yardımcı sütun `dosya` sütunu sayılır (kimlik şaşar); her mutantta hedef test
kırmızı.

**CI (ölçüldü, iş iş).** Kod `6b38959` (1 dosya, **+81/−1**) → `ci.yml` run
**`46872510731` 10/10 YEŞİL**: `dim-storage` **907** iki OS'ta (`1 ignored`):
macos-15 **645,36 s** / ubuntu-latest **739,46 s** (906 → 907 = bu dilimin 1
testi); `arayüz` 67 dosya / **1514** test, paket `index-CmXiKRxt.js` 736,70 kB
/ gzip 195,36 kB (değişmedi — dilim çekirdek); `masaüstü kabuk` **54 koştu · 0
düştü · 5 yoksayıldı (kaynak 59)**, gerçek worker testleri 5/5; `windows güvenli
depo`, SBOM, sözleşmeler, belge worker'ı, sürüm paketi manifesti ve kaynak
arşivi yeşil.

**Dürüst sınırlar:** (a) yardımcı liste **kapalı** — burada olmayan başlık
(`NO`, `Sıralama`, `ID`) açık `E_MANIFEST`; (b) sütun **içeriği** hiç okunmaz:
sıra numarası doğrulanmaz (boş, çift ya da atlamalı olabilir); (c) uyarı
bilgilendirir, içe almayı engellemez; (d) `dosya` sütunu yoksa liste yine
reddedilir — yardımcı sütun zorunlu sütun yerine geçmez; (e) gerçek Excel
çıktısı ve gerçek içe alma penceresiyle uçtan uca **denenmedi** — birim
testleri gerçek dizgelerle, Windows/Excel ve pencere **insan bekliyor**;
(f) görsel QA **insan bekliyor**.

## F12-T06 genişletmesi 8 — künye başlığı: `ESAS NO.` tanınır, hücre içi boşluk katlanır (2026-12-02)

**Ölçülen kusur.** Avukat Excel başlığını kısaltmayla ve **sonda nokta/iki
nokta** ile yazar: `SIRA;DOSYA;MAHKEME;ESAS NO.;KARAR NO.;KARAR TARİHİ:`,
hücreye **Alt+Enter** ile satır sonu ya da Word'den **NBSP** bırakır
(`"ESAS\nNO"`, `ESAS\u00A0NO`). `header_key` yalnız baş/son boşluğu kırpıyordu;
`esas no.` tanınmıyor ve liste tümden `E_MANIFEST` — “bilinmeyen sütun “esas
no.”” ile düşüyordu (kırmızı-önce `scratch/dim-t06g8-red.log`, **1/1 KIRMIZI**,
`precedent_import.rs:1226`: `Manifest("bilinmeyen sütun “esas no.”…")`). Yani
kullanıcı yalnız başlıktaki bir nokta yüzünden içe alamıyordu.

**Kural (kapalı).** Başlık bir **etiket**tir; sütun kimliğini sözcük belirler,
yazım artefaktı belirlemez. `header_key` sırası: BOM/baş-son boşluk kırp →
Unicode küçük harf → `compose_precomposed_owned` (genişletme 6'nın tek
tablosu) → **iç boşluk koşusu tek ASCII boşluğa katlanır** (`char::is_whitespace`:
satır sonu, sekme, ikili boşluk, NBSP) → **sondaki `.`/`:` koşusu atılır**
(`ESAS NO.` → `esas no`, `KARAR NO.:` → `karar no`). Katlama yalnız **başlığa**
uygulanır; değer hücreleri olduğu gibi alınır. Kural **kapalıdır** ve kapı
gevşemedi: yalnız nokta/iki nokta atılır — `ESAS NO-` açık `E_MANIFEST`,
tanınmayan `OKUL.` açık `E_MANIFEST`, çıplak `NO.` yine **belirsiz** (açık
hata). Yalnız nokta/iki noktadan oluşan başlık sessizce yutulmaz (boş anahtar
döner → `E_MANIFEST`); normalize edilmiş iki başlık aynı sütunu gösterirse
**çift sütun kapısı** yine düşer (`ESAS` + `ESAS.` → “sütun iki kez tanımlı:
esas”).

**Yerel kanıt.** Kırmızı-önce **1/1 KIRMIZI** (`scratch/dim-t06g8-red.log`);
düzeltmeden sonra `precedent_import` **34/34** (33 → 34,
`scratch/dim-t06g8-green.log`); tam lib **910 passed · 1 ignored · 0 failed · 824,10 s** (EXIT=0,
`scratch/dim-t06g8-libtest.log`); `clippy -p dim-storage --all-targets -- -D
warnings` **EXIT=0** (`scratch/dim-t06g8-clippy.log`); `rustfmt --edition 2021
--check` temiz. Mutasyon kapısı (`scratch/dim-t06g8-gate.py`, log
`scratch/dim-t06g8-gate.log`): taban YEŞİL (17 test), **5/5 KANIT · geri yazım
sha256 `b9f2b3f6…` birebir** — M1 iç boşluk katlaması kalkar, M2 sondaki
nokta/iki nokta atılmaz, M3 yalnız nokta başlık sessizce yutulur, M4 her
sondaki noktalama atılır (gevşetme: `ESAS NO-` kabul edilir), M5 iki nokta üst
üste atılmaz; her mutantta hedef test kırmızı.

**CI (ölçüldü, iş iş).** Kod `00f4d6a` (1 dosya, **+99/−1**) → `ci.yml` run
**`46890785877` 10/10 YEŞİL**: `dim-storage` **908** iki OS'ta (`1 ignored`):
macos-15 **715,55 s** / ubuntu-latest **1.740,35 s** (907 → 908 = bu dilimin 1
testi; yerel 910 farkı: ağaçtaki başka ajanın commit'siz 2 testi); `arayüz` 67
dosya / **1514** test, paket `index-CmXiKRxt.js` 736,70 kB / gzip 195,36 kB
(değişmedi — dilim çekirdek); `masaüstü kabuk` **54 koştu · 0 düştü · 5
yoksayıldı (kaynak 59)**, gerçek worker 5/5; `windows güvenli depo`, SBOM,
sözleşmeler, belge worker'ı, sürüm paketi manifesti ve kaynak arşivi yeşil.

**Dürüst sınırlar:** (a) kural **kapalı** — yalnız boşluk koşusu ve `.`/`:`
soneki; başka noktalama (`ESAS NO-`, `[ESAS]`) ve görünmez biçim karakteri
(ZWSP) hâlâ tanınmaz; (b) tanınmayan sözcük noktalı yazımıyla da açık hatadır
(`OKUL.`) — kapı gevşemedi; (c) **değer** hücreleri katlanmaz: `Karar No`
hücresindeki satır sonu/boşluk olduğu gibi saklanır; (d) `Manifest.hash` ham
metinden alınır, başlık katlaması hash'i değiştirmez; (e) gerçek Excel/Windows
çıktısı ve gerçek içe alma penceresiyle uçtan uca **denenmedi** — birim
testleri gerçek dizgelerle, Windows/Excel ve pencere **insan bekliyor**;
(f) görsel QA **insan bekliyor**.

## F12-T14ar — kompozisyon ailesi Latin Extended-B + Latin Extended Additional, kanonik zincir (2026-12-02)

**Ölçülen kusur.** T14aq tablosu yalnız Latin-1 Supplement + Latin
Extended-A'yı kapsıyordu. Türkçe hukuk dosyalarında yabancı taraf adları geçer
(Romanian `Ștefan`, Vietnamese `Nguyễn`); kaynak PDF/Word bu harfleri ayrışmış
(NFD) yazabilir — `s`+`U+0326` (virgül altı), `e`+`U+0302`+`U+0303` (şapka +
tilde: **üç kod noktası**, iki işaret). Kullanıcı tek harf görür. Aile bu
blokları bilmediği için dosya araması `Tam`/`İfade`/`Esnek` kiplerinde 2
sayfadan **1**'ini buluyor (sessiz yanlış negatif), metin içi alıntı
`not_found` düşüyordu (kırmızı-önce `scratch/dim-t14ar-red.log`: evidence
0/1, arama `Some(1)` / beklenen `Some(2)`, alıntı `not_found=1`).

**Kural (kapalı, Unicode verisinden üretilir).** `compose_precomposed` =
Unicode kanonik verisinden üretilen **497 çift / 25 işaret** (Latin-1
Supplement + Latin Extended-A/B + Latin Extended Additional); iki Türkçe
**ek** çift (kanonik değil, T14af kuralı) korunur. Üretim betiği
`scratch/dim-t14ar-gen.py`; bağımsız doğrulama `scratch/dim-t14ar-tablecheck.py`
(tablo = Unicode 15.1 blok çiftleri **birebir**, fazla yalnız iki Türkçe ek
çift; 0 uyuşmazlık). Aile **kapalıdır**: Latin Extended-C/D/E ve Latin dışı
yazı sistemleri (Yunan, Kiril, Arap) birleşmez. **Kanonik zincir** çağıran
döngüde kurulur: birleşik harf yeni taban olur, sonraki işaret onun üstüne
biner (`e`+`U+0302`+`U+0301` → `ế`, `e`+`U+0323`+`U+0302` → `ệ`); dört yol
(`normalize`, `ComposedChars`, `compose_precomposed_owned`, `token_equals`)
aynı tabloyu ve aynı zincir kuralını okur — ikinci eşleme yok. Aksan **harf
kimliğidir**: `Stefan` ↛ `Ștefan`, `ş` ≠ `ș`, `Nguyen` ↛ `Nguyễn` (negatif
testler). Kaynak aralığı tüm kod noktalarını kapsar (`ễ` = 3, `ș` = 2);
eşleşme `exact` sayılmaz, anchor'a bağlanmaz. NFD çıktısı kanonik sıralıdır;
kanonik olmayan işaret sırası tam NFC değildir (dürüst sınır:
`e`+akut+şapka → `é`+şapka). Bu genişleme bilinçli bir **ürün kararıdır**:
yabancı taraf adları Türkçe dosyalarda gerçek veridir; aksan kimliği
korunduğu için yanlış eşleşme üretmez — yalnız göremediğin kod noktası
farkını kapatır.

**Yerel kanıt.** Kırmızı-önce **3 KIRMIZI + 2 güncellenen pin** (evidence,
arama, alıntı, `decomposed_with_map`, manifest); düzeltmeden sonra
`dim-evidence` **11/11**, `precedent_import` **34/34**, `parsing` **73**
(1 ignored), `precedents` **70**, `intext_quotes` **120** (+1 ignored);
tam lib **912 passed · 1 ignored · 0 failed · 829,63 s** (EXIT=0); `clippy
-p dim-evidence -p dim-storage --all-targets -- -D warnings` **EXIT=0**;
beş dosyada `rustfmt --edition 2021 --check` temiz. Mutasyon kapısı
(`scratch/dim-t14ar-gate.py`, log `scratch/dim-t14ar-gate.log`): taban
**3/3 YEŞİL**, **7/7 KANIT · geri yazım sha256 birebir** — M1 Ext-B çifti
kalkar, M2 `normalize` zinciri kalkar, M3 `ComposedChars` zinciri kalkar
(alıntı/konum), M4 kapı gevşemesi (`U+1DC0` kabul), M5 yanlış eşleme
(`ș`→`ş`), M6 `token_equals` zinciri kalkar (arama), M7 kapıdan `U+0326`
düşer; her mutantta hedef test kırmızı.

**CI (ölçüldü, iş iş).** Kod `47e3619` (5 dosya, **+653/−86**) → `ci.yml` run
**`46964009171` 10/10 YEŞİL**: `dim-storage` **910** iki OS'ta (`1 ignored`):
macos-15 **590,10 s** / ubuntu-latest **1.117,03 s**; `arayüz` 67 dosya /
**1514** test, paket ``index-CmXiKRxt.js` 736,70 kB / gzip 195,36 kB` (değişmedi — dilim çekirdek); diğer işler yeşil.

**Dürüst sınırlar:** (a) aile **kapalı** — yalnız dört Latin bloğunun kanonik
çiftleri; Ext-C/D/E (U+2C60–2C7F, U+A720–A7FF, U+AB30–AB6F) ve Latin dışı
yazı sistemleri birleşmez; (b) zincir **en çok iki işaret** (kanonik);
üç ve daha fazla işaretli kümeler ve kanonik olmayan işaret sırası tam NFC
değildir; (c) aksan kimliği korunur — aksansız sorgu aksanlıyı bulmaz
(`Esnek` de aksanı silmez); (d) eşleşme metin eşleşmesi, anlam değil;
`exact` sayılmaz, anchor'a bağlanmaz; konum kaynak aralığıdır; (e) tablo
Unicode 15.1 verisinden üretildi, `python3 unicodedata` sürümüne bağlıdır —
yeniden üretim ve doğrulama betikleri arşivde (`scratch/dim-t14ar-gen.py`,
`scratch/dim-t14ar-tablecheck.py`); (f) gerçek Excel/Word/PDF korpusu, gerçek
Tauri penceresi ve görsel QA **insan bekliyor**.

## F12-T14as — kanonik işaret sırası (ccc): kanonik olmayan yazım tek harfe iner (2026-12-03)

**Ölçülen kusur.** T14ar zinciri işaretleri yalnız **yazıldıkları sırayla**
deniyordu. PDF/Word metin katmanı işaretleri ters sırada bırakabilir:
Vietnamese `phở`yi `p h o`+`U+0309` (kanca, ccc 230)+`U+031B` (boynuz, ccc 216),
`ợ`yi `o`+`U+0323` (alt nokta, ccc 220)+`U+031B` yazar; kullanıcı tek harf
görür. Ölçülen sonuç (kırmızı-önce, `scratch/dim-t14as-red-storage.log`):
`normalize("pho\u{309}\u{31b}")` = `"phỏ\u{31b}"` (beklenen `phở`); dosya
araması üç kipte 2 sayfadan **1**'ini buluyordu (`Some(1)` / beklenen
`Some(2)`); metin içi alıntı `not_found=1` (beklenen 0);
`decomposed_with_map("Alacaklı o\u{323}\u{31b}")` metni `"Alacaklı ọ"+boynuz`
(beklenen `ợ`).

**Kural (kapalı aile).** `dim_evidence::combining_class` ailenin 25 işaretinin
**kanonik sıralama sınıfını** (Unicode 15.1) taşır: sedil/ogonek 202, boynuz
216, alt işaretler 220, üst işaretler 230; aile dışı `0`. `compose_canonical_run`
ardışık `is_composable_mark` koşusunu **kararlı** sıralar (eşit ccc'de giriş
sırası korunur — eşit sınıflı işaretlerin sırası anlamlıdır: `e`+akut+şapka →
`é`+şapka, `e`+şapka+akut → `ế`) ve UAX #15 **bloklama** kuralıyla birleştirir
(bir işaret, kendisinden önce gelen ve ccc'si kendisininkinden küçük olmayan
bir işaret varsa bloklanır: `n`+diaeresis+tilde birleşmez; `z`+sedil+akut →
`ź`+sedil). Dört yol aynı çekirdeği okur: `normalize`, `ComposedChars`,
`compose_precomposed_owned`, `token_equals` — ikinci sıralama kodu yok. Aile
**kapalıdır**: aile dışı işaret (`U+0305` vb.) koşuyu böler, ne sıralanır ne
birleşir. Aksan **harf kimliği** korunur (`ở` ≠ `ợ`, `o` ↛ `ợ`). Konum kaynak
aralığıdır (`ợ` = 3, `phở` = 5 kod noktası); eşit ccc'de artık işaret kendi
kaynak indeksini korur (`map [0,2]`, `ends [3,3]`). Eşleşme `exact` sayılmaz,
anchor'a bağlanmaz.

**Yerel kanıt.** Kırmızı-önce **4 KIRMIZI** (evidence normalize, arama
`Some(1)`/`Some(2)`, alıntı `not_found=1`, harita metni) → düzeltmeden sonra
`dim-evidence` **13/13**, `parsing` **75** (1 ignored), `intext_quotes` **121**,
`precedents` **71**, `precedent_import` **34/34**; tam lib **916 passed · 1 ignored · 0 failed · 907,58 s (EXIT=0, `dim-t14as-libtest.log`; ağaçta başka ajanın 2 testi → CI 914)**; clippy
`-p dim-evidence -p dim-storage --all-targets -- -D warnings` **EXIT=0**; dört
dosyada `rustfmt --edition 2021 --check` temiz. Mutasyon kapısı
(`scratch/dim-t14as-gate.py`, log `dim-t14as-gate-v2.log`): **9/9 KANIT ·
0 KANITSIZ · geri yazım sha256 birebir** — M1 kanonik sıralama kalkar, M2 boynuz
ccc 230 olur, M3 bloklama kalkar, M4 sıralama ters (azalan), M5 aile kapısı
gevşer (`U+0305` kabul), M6 `normalize` birleştirmez, M7 `ComposedChars`
birleştirmez (konum yolu), M8 `token_equals` birleşik harfi görmez, M9
`compose_precomposed_owned` birleştirmez; her mutantta hedef test kırmızı.
Dürüst ara adım: ilk kapı koşusunda M9 **KANITSIZ** kaldı (hedef arama testi
bu yolu tek başına kapsamıyordu) → doğrudan birim testi eklendi, kapı **baştan**
koşuldu; ilk hüküm kanıt sayılmadı.

**CI (ölçüldü, iş iş).** Kod `674b13f`+`a87d54d` (4 dosya, **+400/−71**; fmt düzeltmesi 4/−1) → `ci.yml` run **`46989126870` 10/10 YEŞİL (ölçüldü, iş iş)**: `dim-storage` **914** iki OS'ta (`1 ignored`): macos-15 **737,35 s** / ubuntu-latest **706,59 s** (910 → 914 = bu dilimin 4 testi); `arayüz` 67 dosya / **1514** test, paket `index-CmXiKRxt.js` 736,70 kB / gzip 195,36 kB (değişmedi — dilim çekirdek); `masaüstü kabuk` **54 koştu · 0 düştü · 5 yoksayıldı (kaynak 59)**, gerçek worker 5/5; kalan işler yeşil. Dürüst olay: ilk koşu **`46988052809` KIRMIZI** — iki Rust işi de daha test başlamadan `cargo fmt --all -- --check`te düştü (yeni birim testinde tek uzun `assert_eq!` satırı); düzeltme `a87d54d`, yeni koşu 10/10.

**Dürüst sınırlar:** (a) aile **kapalı** — yalnız 25 işaretin ccc'si; aile dışı
işaret koşuyu böler ve sıralamaya girmez; (b) sıralama **kararlı**dır: eşit
ccc'li işaretlerin giriş sırası korunur (tam NFC kuralı), ancak tablo dışı
işaret içeren kümelerde sıra tam NFC olmayabilir; (c) `normalized_text` sütunu
yeniden üretilmedi — dilim öncesi indekslenmiş satırlarda eski sıra kalır ve
FTS adayı eşleşmeyebilir; yeniden ayrıştırma ayrı iştir; (d) aksan kimliği
korunur — aksansız sorgu aksanlıyı bulmaz; (e) eşleşme metin eşleşmesi, anlam
değil; `exact` sayılmaz, anchor'a bağlanmaz; konum kaynak aralığıdır;
(f) gerçek Excel/Word/PDF korpusu, gerçek Tauri penceresi ve görsel QA
**insan bekliyor**.

## F12-T06 genişletmesi 9 — künye listesi: klasik Mac `CR` satır sonu (2026-12-03)

**Ölçülen kusur.** Excel for Mac'in **"CSV (Macintosh)"** çıktısı (ve bazı
hukuk yazılımları) satırları **yalnız `\r` (CR)** ile bitirir. Ayrıştırıcı
dışarıdaki `\r`yi yalnız CRLF'in yarısı sanıp atıyor, **satır sonu
saymıyordu**: tüm dosya tek kayıt oluyor, başlık son satırın değeriyle
birleşiyor ve içe alma `E_MANIFEST` — “bilinmeyen sütun “karar
tarihikarar.pdf”” ile düşüyordu (kırmızı-önce `scratch/dim-t14at-red.log`,
**1/1 KIRMIZI**). Kullanıcı listeyi Excel'de kaydettiği hâlde içe alamıyordu.

**Kural (kapalı).** Dışarıdaki **LF, CRLF ve yalnız CR** satır sonudur; CRLF
**tek** satır sonu sayılır (LF tüketilir), satır numarası her satır sonunda
bir artar. **Tırnak içindeki CR alan içeriğidir** — kaydı bölmez (alan içi
satır sonu kuralı aynen). Ayırıcı seçimi (`detect_delimiter`) artık CR'de de
başlık kaydını bitirir: gövdedeki virgül/sekme (tırnaklı ya da düz) başlık
taramasına girmez; karışık ayırıcı hatası yalnız **başlıkta** iki aday
görülürse düşer. Bunun dışında hiçbir şey değişmedi: kaçırılmış tırnak, alan
içi LF, boş satır atlama, BOM, cp1254 çözümü ve `Manifest.hash` (ham metin)
aynı.

**Yerel kanıt.** Kırmızı-önce **1/1 KIRMIZI** (`scratch/dim-t14at-red.log`);
düzeltmeden sonra `precedent_import` **35/35** (34 → 35,
`scratch/dim-t14at-green.log`); tam lib **917 passed · 1 ignored · 0 failed · 805,47 s (EXIT=0, `scratch/dim-t14at-libtest.log`; ağaçta başka ajanın 2 testi → CI 915)**; `clippy -p dim-storage
--all-targets -- -D warnings` **EXIT=0**; `cargo fmt --all -- --check`
temiz. Mutasyon kapısı (`scratch/dim-t14at-gate.py`, log
`scratch/dim-t14at-gate.log`): taban YEŞİL, **5/5 KANIT · geri yazım sha256
birebir** — M1 CR satır sonu sayılmaz (eski atma), M2 ayırıcı taraması CR'de
durmaz (gövde virgülü karışık ayırıcı sanılır), M3 tırnak içindeki CR kaydı
böler, M4 satır numarası CR'de ilerlemez, M5 son alan satır sonunda
boşaltılmaz (değerler sonraki kayda taşar); her mutantta hedef test kırmızı.

**CI (ölçüldü, iş iş).** `ci.yml` run **`47135168598` 10/10 YEŞİL (ölçüldü, iş iş)**: `dim-storage` **915** iki OS'ta (`1 ignored`): macos-15 **632,75 s** / ubuntu-latest **1.732,70 s** (914 → 915 = bu dilimin 1 testi); `arayüz` 67 dosya / **1514** test, paket `index-CmXiKRxt.js` 736,70 kB / gzip 195,36 kB (değişmedi — dilim çekirdek); `masaüstü kabuk` **54 koştu · 0 düştü · 5 yoksayıldı (kaynak 59)**, gerçek worker 5/5; `windows güvenli depo` **30 passed**; SBOM, sözleşmeler, belge worker'ı, sürüm paketi manifesti ve kaynak arşivi yeşil.

**Dürüst sınırlar:** (a) satır sonu ailesi **kapalı** — LF, CRLF, CR;
`U+2028`/`U+2029` (LS/PS) satır sonu sayılmaz; (b) CR tanıma **kayıt
düzeyindedir**, dosyanın tamamı aynı stilde olmak zorunda değildir (karışık
LF/CR dosyası her ikisini de kabul eder; gerçek CSV'de beklenmez);
(c) tırnak içi CRLF alan içeriğinde `\r\n` olarak **korunur** (kırpılmaz,
dönüştürülmez); (d) `Manifest.hash` ham metinden alınır, satır sonu
normalizasyonu hash'i değiştirmez; (e) gerçek Excel for Mac çıktısı ve
gerçek içe alma penceresiyle uçtan uca **denenmedi** — birim testleri gerçek
dizgelerle, Excel for Mac ve pencere **insan bekliyor**; (f) görsel QA
**insan bekliyor**.


## F12-T06 genişletmesi 10 — künye listesi: Excel “Unicode Text” (UTF-16 + BOM) (2026-12-04)

**Ölçülen kusur.** Excel'in **“Unicode Text (*.txt)”** çıktısı (Türkçe
Windows'ta da) **UTF-16LE + BOM (`FF FE`)** ve sekmeyle ayrılmıştır; avukatın
Türkçe karakterleri bozmadan liste kaydetmesinin standart yoludur. Çözücü
yalnız UTF-8 ve Windows-1254 bildiği için ilk bayt `0xFF` “tanımsız” sayılıyor
ve liste `E_MANIFEST` — “ne UTF-8 ne Windows-1254: 0xFF tanımsız (1. bayt)” ile
reddediliyordu (kırmızı-önce `scratch/dim-t06g10-red.log`, **4 KIRMIZI**).

**Kural (kapalı).** Çözüm sırası: (1) **UTF-16 BOM** — `FF FE` LE, `FE FF` BE;
BOM kodlamayı **belirler**, gövde çift bayt birimlerle çözülür; (2) UTF-8;
(3) Windows-1254. **BOM'suz çift baytlı içerik tahmin edilmez** — NUL oranı vb.
sezgi yoktur; içerik UTF-8/1254 yolunda açık hataya düşer. Eksik bayt (tek
sayı) ve **eşleşmemiş vekil** sessizce kırpılmaz / `U+FFFD`ye dönmez — hangi
kod birimi olduğu yazılarak reddedilir. BOM metne girmez; UTF-8 BOM'u eskisi
gibi metinde kalır (başlık anahtarı kırpar). Ayırıcı, tırnak, CR/LF/CRLF ve
`Manifest.hash` (çözülmüş ham metin) kuralları değişmedi; yeni bağımlılık
eklenmedi (`char::decode_utf16`, std).

**Yerel kanıt.** Kırmızı-önce **4 KIRMIZI** (LE, BE, eksik bayt, yalnız vekil;
BOM'suz negatif zaten yeşildi) → düzeltmeden sonra beş UTF-16 testi **5/5**,
`precedent_import` **40/40** (35 → 40); tam lib **922 passed · 1 ignored · 0 failed · 921,96 s (EXIT=0, `scratch/dim-t06g10-libtest.log`; ağaçta başka ajanın 2 testi → CI 920)**; `clippy -p dim-storage
--all-targets -- -D warnings` **EXIT=0** (`scratch/dim-t06g10-clippy.log`);
`cargo fmt --all -- --check` iki manifestte temiz. Mutasyon kapısı
(`scratch/dim-t06g10-gate.py`, log `~/.hermes/cache/scratch/dim-t06g10-gate.log`):
taban 5 test YEŞİL, **5/5 KANIT · geri yazım sha256 birebir** — M1 LE BOM
algılaması kalkar, M2 BE yanlış bayt sırasıyla çözülür, M3 tek bayt sessizce
kırpılır, M4 eşleşmemiş vekil sessizce `U+FFFD` olur, M5 gevşetme (BOM'suz
içerik NUL oranıyla UTF-16 sanılır); her mutantta hedef test kırmızı. Dürüst
ara adım: ilk kapı koşusu **4/5** — M5'in ilk mutantı (her tek indeks baytı
sıfır) Türkçe `ı`nın yüksek baytı yüzünden etkisizdi (sezgi hiç
tetiklenmiyordu); mutant NUL-oranı sezgisine çevrilip kapı **baştan** koşuldu,
ilk M5 hükmü kanıt sayılmadı.

**CI (ölçüldü, iş iş).** `ci.yml` run **`47253614352` 10/10 YEŞİL (ölçüldü, iş iş)**: `dim-storage` **920** iki OS'ta (`1 ignored`): macos-15 **687,22 s** / ubuntu-latest **1.773,88 s** (915 → 920 = bu dilimin 5 testi); `arayüz` 67 dosya / **1514** test, paket `index-CmXiKRxt.js` 736,70 kB / gzip 195,36 kB (değişmedi — dilim çekirdek); `masaüstü kabuk` **54 koştu · 0 düştü · 5 yoksayıldı (kaynak 59)**, gerçek worker 5/5; `windows güvenli depo` **30 passed**; SBOM, sözleşmeler, belge worker'ı, sürüm paketi manifesti ve kaynak arşivi yeşil.

**Dürüst sınırlar:** (a) kodlama ailesi **kapalı** — yalnız BOM'lu UTF-16 LE/BE,
UTF-8 ve Windows-1254; BOM'suz UTF-16/UTF-32 tahmin edilmez (UTF-32LE/BE
BOM'u genişletme 12'de **açıkça reddedilir**, sessiz yorum yok);
(b) `sep=;` sihirli satırı ve UTF-16 dışındaki “Unicode Text” varyantları
kapsam dışı; (c) Windows-1254 yolunda tanımsız bayt hatası eskisi gibi açık;
(d) `Manifest.hash` çözülmüş metinden — kodlama aynı metnin hash'ini
değiştirmez; (e) gerçek Excel (Windows ve Mac) çıktısı ve gerçek içe alma
penceresiyle uçtan uca **denenmedi** — birim testleri gerçek baytlarla, Excel ve
pencere **insan bekliyor**; (f) görsel QA **insan bekliyor**.

## F12-T06 genişletmesi 11 — künye listesi: `sep=` ayırıcı yönergesi (2026-12-04)

**Ölçülen kusur.** Excel ve LibreOffice, CSV'yi kaydederken ayırıcıyı bildirmek
için ilk satıra **`sep=;`** (ya da `sep=,`, `sep=<sekme>`) sihirli satırını
yazabilir. Ayrıştırıcı bu satırı başlık sanıyordu: `sep=;` → “bilinmeyen sütun
“sep=”” ve liste tümden `E_MANIFEST` ile düşüyordu (kırmızı-önce bu turda M1 —
yönerge tanınmaz = eski davranış — ile **yeniden ölçüldü**: 5 hedeften **4
KIRMIZI**, 1 yeşil — gövdedeki `sep=` negatifi eski davranışta da doğruydu;
özgün red logu kayıp olduğu için hüküm sayılmadı). Avukatın Excel'den kaydettiği
liste hiç kullanılamıyordu.

**Kural (kapalı).** Yönerge yalnızca **ilk satırdır** (başındaki UTF-8 BOM ve
boşluklar kırpılır; `sep=` büyük/küçük harf duyarsızdır) ve yalnız üç bilinen
ayırıcıyı bildirebilir: `;`, `,`, sekme. Satır **veri sayılmaz**; boş satırla
değiştirilir — uyarı ve kapanmamış-tırnak hatası dosyadaki gerçek satır
numarasını gösterir (yönerge 1, başlık 2, ilk veri 3) — ve görünür uyarı
bırakır. Desteklenmeyen ayırıcı (`sep=|`) ve boş ayırıcı (`sep=`) sessizce
yorumlanmaz — açık `E_MANIFEST`. Gövdedeki `sep=` satırı **veridir** (yalnız
ilk satır yönergedir). `Manifest.hash` çözülmüş **tam** metinden alınır;
yönerge satırı hash'e dâhildir. `detect_delimiter`, `parse_records`, tırnak ve
CR/LF/CRLF kuralları değişmedi; yeni bağımlılık yok.

**Yerel kanıt.** Kırmızı-önce yeniden ölçümü **4 KIRMIZI** (M1; yukarıda) →
düzeltmeden sonra beş yönerge testi **5/5**, `precedent_import` **45/45**
(40 → 45); tam lib **927 passed · 1 ignored · 0 failed · 832,45 s** (EXIT=0,
`dim-t06g11-libtest-v3.log`; ağaçta başka ajanın 2 testi → CI 925); `clippy -p dim-storage --all-targets -- -D warnings` **EXIT=0**;
iki manifestte `cargo fmt --check` temiz. Mutasyon kapısı
(`scratch/dim-t06g11-gate.py`, log `~/.hermes/cache/scratch/dim-t06g11-gate.log`):
taban 5 test YEŞİL, **7/7 KANIT · geri yazım sha256 `57fecdc8…` birebir** —
M1 yönerge tanınmaz, M2 `sep=;` ayırıcısı virgül olur, M3 satır numarası için
boş satır korunmaz, M4 desteklenmeyen ayırıcı sessizce virgül olur, M5 `SEP=`
büyük harf tanınmaz, M6 yönerge uyarısı kalkar (sessiz), M7 BOM kırpma kalkar;
her mutantta hedef test kırmızı. Dürüst ara adım: ilk M2 tasarımı (“ayırıcıyı
yönerge belirlemez, başlıktan sezgi”) **davranışsızdı** — `detect_delimiter`
ilk satırda yönerge karakterinin kendisini görüyor ve aynı ayırıcıyı seçiyordu;
mutant ayırıcı eşlemesini bozan sürümle değiştirildi ve kapı **baştan**
koşuldu, ilk M2 hükmü kanıt sayılmadı.

**CI (ölçüldü, iş iş).** Kod `246ec52` (1 dosya, **+193/−4**) → `ci.yml` run
**`47354703136` 10/10 YEŞİL**: `dim-storage` **925** iki OS'ta (`1 ignored`):
macos-15 **689,81 s** / ubuntu-latest **682,39 s** (920 → 925 = bu dilimin 5
testi); `arayüz` 67 dosya / **1514** test, paket `index-CmXiKRxt.js`
**736,70 kB** / gzip **195,36 kB** (değişmedi — dilim çekirdek); `masaüstü
kabuk` **54 koştu · 0 düştü · 5 yoksayıldı**, gerçek worker 5/5; kalan işler
yeşil.

**Dürüst sınırlar:** (a) yönerge ailesi **kapalı** — yalnız `;`, `,`, sekme;
`sep=|` vb. açık hatadır, sessiz yorum yok; (b) yönerge yalnız **ilk satırdır**
— gövdedeki `sep=` satırı veri sayılır (dosya adı “sep=” olarak görünür;
eşleşmezse kullanılmayan satır raporunda çıkar); (c) yönerge satırı
`Manifest.hash`e dâhildir — aynı liste yönergeyle ve yönerge olmadan **farklı**
hash verir; (d) yönerge ile başlık arasına boş satır girerse satır numarası
kayması önceden var olan kayıt-sayısı yaklaşımıdır (bu dilim yalnız yönerge
satırını telafi eder); (e) gerçek Excel/LibreOffice çıktısı ve gerçek içe alma
penceresiyle uçtan uca **denenmedi** — birim testleri gerçek dizelerle, Excel
ve pencere **insan bekliyor**; (f) görsel QA **insan bekliyor**.

## F12-T06 genişletmesi 12 — künye listesi: UTF-32 BOM'u açık ret (2026-12-05)

**Ölçülen kusur.** Bir araç künye listesini **UTF-32 BOM'uyla** yazarsa çözücü
UTF-32LE BOM'unu (`FF FE 00 00`) **UTF-16LE BOM'u** sanıyordu — ilk iki bayt
aynı olduğu için liste NUL serpiştirilmiş metne dönüşüyordu
(`"\0d\0o\0s\0y\0a\0"`); UTF-32BE BOM'u (`00 00 FE FF`) ise Windows-1254
yolunda `\0\0şÿ` çöpüne dönüşüyordu. Liste `E_MANIFEST` "bilinmeyen sütun" ile
düşüyor ama hata **yanlış şeyi suçluyordu** (kırmızı-önce bu turda ölçüldü:
3 KIRMIZI). Avukatın elindeki liste hangi araçtan çıktıysa çıksın, hata
kodlamayı adlandırmalı.

**Kural (kapalı).** `decode_manifest_text` sırası: **UTF-32LE/BE BOM'u önce
açıkça reddedilir** ("desteklenmiyor; liste UTF-8, Windows-1254 ya da UTF-16
BOM'lu olmalı"), sonra UTF-16 BOM, UTF-8, Windows-1254. Kontrol **tam dört
baytlık BOM** iledir: BOM'dan sonra `00 00` gelmeyen UTF-16LE liste eskisi gibi
çözülür (negatif kontrol). UTF-32 desteği **yoktur**; BOM'suz UTF-32 tahmin
edilmez. `Manifest.hash`, `detect_delimiter`, `parse_records`, `sep=`
yönergesi ve diğer kurallar değişmedi; yeni bağımlılık yok.

**Yerel kanıt.** Kırmızı-önce **3 KIRMIZI** (`dim-t06g12-red.log`: UTF-32LE →
`"\0d\0o\0s\0y\0a\0"`, UTF-32BE → `\0\0şÿ`, yalnız BOM → `"\0"`; negatif
kontrol yeşil) → düzeltmeden sonra `precedent_import` **49/49** (45 → 49); tam
lib **931 passed · 1 ignored · 0 failed · 868,85 s** (EXIT=0,
`dim-t06g12-libtest.log`; ağaçta başka ajanın 2 testi → CI 929); `clippy -p
dim-storage --all-targets -- -D warnings` **EXIT=0**; iki manifestte `cargo
fmt --check` temiz. Mutasyon kapısı (`scratch/dim-t06g12-gate.py`, log
`~/.hermes/cache/scratch/dim-t06g12-gate.log`): taban YEŞİL, **4/4 KANIT ·
geri yazım sha256 `34bba7fa…` birebir** — M1 UTF-32LE kontrolü kalkar (utf32le
yalnız-BOM kırmızı), M2 UTF-32BE kontrolü kalkar, M3 kontrol sırası ters
(UTF-16 önce; LE testleri kırmızı), M4 LE koşulu genişler (tüm UTF-16LE UTF-32
sanılır; negatif kontrol + iki UTF-16 testi kırmızı). Dürüst ara adım: ilk kapı
koşusu **3/4** — M3 betikte etkisizdi (ikinci değiştirme ilk eklenen bloğu
siliyordu), mutant düzeltilip kapı **baştan** koşuldu; ilk M3 hükmü kanıt
sayılmadı.

**CI (ölçüldü, iş iş).** Kod `50b6c87` (1 dosya, **+93/−3**) → `ci.yml` run
**`47456286694` 10/10 YEŞİL**: `dim-storage` **929** iki OS'ta (`1 ignored`):
macos-15 **792,66 s** / ubuntu-latest **1.035,23 s** (925 → 929 = bu dilimin 4
testi); `arayüz` 67 dosya / **1514** test, paket `index-CmXiKRxt.js`
**736,70 kB** / gzip **195,36 kB** (değişmedi — dilim çekirdek); `masaüstü
kabuk` **54 koştu · 0 düştü · 5 yoksayıldı**, gerçek worker 5/5; kalan işler
yeşil.

**Dürüst sınırlar:** (a) UTF-32 desteği **yok** — yalnız BOM'lu UTF-32 açık
hatayla reddedilir, BOM'suz UTF-32 tahmin edilmez (UTF-8/Windows-1254 yolunda
hata); (b) red yalnız **BOM**'a bakar — BOM'suz UTF-32 gövdesi eskisi gibi
"bilinmeyen sütun" hatası verir; (c) `FF FE 00 00` ile başlayan gerçek bir
UTF-16LE listenin ilk karakteri `U+0000` ise UTF-32LE sanılır (bilinçli; NUL
başlıkta anlamsız) — aynı sınıf UTF-32BE için `U+0000`la başlayan Windows-1254
listesinde de geçerlidir; (d) gerçek Excel/araç çıktısı ve gerçek içe alma
penceresiyle uçtan uca **denenmedi** — birim testleri gerçek baytlarla,
pencere **insan bekliyor**; (e) görsel QA **insan bekliyor**.

## F12-T06 genişletmesi 13 — künye kimliği: Türkçe büyük harf ve ayrışmış yazım (2026-12-06)

**Ölçülen kusur.** `find_precedent_by_identity` kimlik karşılaştırmasını SQLite'ın
`lower()`ına bırakıyordu; SQLite yalnız ASCII küçültür. Mahkeme adı `İstanbul`
(ya da `ÇANKAYA`) yazıldığında saklanan değer `İstanbul` kalırken Rust tarafı
sorgu parametresini `to_lowercase()` ile `i` + `U+0307`ye indiriyordu — **aynı
künye bile eşleşmiyordu**; aynı karar ikinci kez içe alınınca `duplicate` /
`conflict` yerine yeni emsal (`created`) yazılıyordu (sessiz çift kayıt).
macOS/HFS ve panodan gelen ayrışmış yazım (`I` + `U+0307` + `stanbul`) da
birleşik `İstanbul` ile aynı kimlik sayılmıyordu.

**Kural (kapalı).** Tek normalizasyon `norm` = `name_key` =
`compose_precomposed_owned` + `turkish_lower` (T07/T14aq ile **aynı** iki
yardımcı; ikinci tablo yok). SQL tarafında `dim_norm(x)` skalar fonksiyonu
bağlantıya kaydedilir ve **her iki tarafa** aynı `norm` uygulanır:
`dim_norm(court)=?1 AND dim_norm(chamber)=?2 AND dim_norm(docket_no)=?3 AND
dim_norm(decision_no)=?4 AND dim_norm(application_no)=?5`. Daire koşulu
korunur (aynı numaralı farklı daire ayrı emsaldir); en az bir numara dolu
olmalıdır kapısı değişmedi; şema değişmedi (v68), yeni bağımlılık yok.

**Yerel kanıt.** Kırmızı-önce **2 KIRMIZI** (`dim-t06g13-red.log`: `duplicate`
beklenirken `created`, `conflict` beklenirken `created`) → düzeltmeden sonra
`precedent_import` **53/53** (49 → 53; dört yeni test: Türkçe büyük harf
duplicate, büyük harf conflict, ayrışmış yazım, farklı daire ayrımı); tam lib
**935 passed · 1 ignored · 0 failed · 895,53 s** (EXIT=0; ağaçta başka ajanın
2 testi → CI 933); `clippy -p dim-storage --all-targets -- -D warnings` **EXIT=0**; iki
manifestte `cargo fmt --check` temiz. Mutasyon kapısı
(`~/.hermes/cache/scratch/dim-t06g13-gate2.py`, log `dim-t06g13-gate2.log`):
taban YEŞİL, **5/5 KANIT · geri yazım sha256 `2159490ee18b…` birebir** — M1 SQL
`lower()` geri gelir, M2 daire koşulu düşer (`?2 IS NOT NULL`), M3 `dim_norm`
kaydı kalkar, M4 kimlik ASCII küçültmeye iner, M5 ayrışmış harf birleştirme
kalkar; her mutantta hedef test kırmızı.

**Dürüst ara adım.** Dilim 18:47–18:51 koşusunda yazılmış ve dört testi yeşil
ölçülmüş, ancak 19:02 koşusu kesilirken daire koşulu `?2 IS NOT NULL`a bozulmuş
kalmıştı; bu turda kırmızı ölçüldü (`different_chamber_same_numbers_keeps_identity_separate`:
`conflict` ≠ `created`), koşul `dim_norm(chamber)=?2` olarak onarıldı ve kapı
mutasyonu M2 bu kusuru ayrıca kanıtladı.

**Dürüst sınırlar:** (a) normalizasyon **metin** düzeyindedir — bu düzeltmeden
önce yazılmış yinelenen emsaller birleştirilmez (geriye dönük birleştirme yok,
şema/migrasyon yok); (b) Türkçe kural korunur: ASCII büyük `I` `ı`ya iner —
`ISTANBUL` ile `İstanbul` **eşleşmez** (bilinçli; T07 kuralı kimliğe de
uygulanır); (c) aile kapalı: `compose_precomposed` yalnız Latin-1 + Latin
Extended-A ayrışmış harfleri birleştirir; (d) `dim_norm` ifadesi indekslenemez —
sorgu emsaller tablosunu tarar (mevcut `lower()` sorgusu da tarıyordu; tablo
küçük); (e) gerçek Excel/araç çıktısı ve gerçek Tauri içe alma penceresiyle
uçtan uca **denenmedi** — birim testleri gerçek dizelerle, pencere **insan
bekliyor**; (f) görsel QA **insan bekliyor**.

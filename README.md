# Rattle

英語原文存於 [README.en.md](README.en.md)。下文為其文言譯，技術主張與原文同。

研究預覽。不復維護，亦不收貢獻。

> [!WARNING]
> Rattle 未經安全審計。勿以之部署，亦勿以之驗證不可信或惡意之程式。

Rattle 者，類 Rust 而具依賴型之語言也。其志有三。

- **正確**。通用程式自源碼下至目標處理器所行之位元組，皆可端至端而驗。默保記憶體安全，又可上及大系統之功能正確。其於環境之假設，皆明書之。
- **速編譯**。除錯建置欲速十倍於 Rust，增量建置亦疾。增量之際，自一改至得二進位，不及一百毫秒。
- **二進位亦速**。表現與 Rust 相埒，宜為底層系統之語言，自作業系統內核、驅動、語言運行時，以至分散式系統。其 O3 後端以 Rattle 自寫，證明完備，可與 LLVM 之 O3 相競。

建 Rattle 者，欲令高效能而通用之程式，有強正確之保證，可信基又相對小。其設計欲隨程式規模與模型智力並長。模型愈明，愈能助人將益複雜之實現，化為機械可檢之證明。大語言模型既撰程式之大多，則程式之形式驗證，乃正確與安全開發之關鍵技術。

本庫所載之大者有三。

| 目錄 | 所載 |
|---|---|
| [`rattle/`](rattle/README.md) | Rattle 語言。編譯器、程式邏輯、標準庫與諸例 |
| [`antt/`](antt/README.md) | AnTT。依賴型論與證明助理。契約與證明書於此 |
| [`x86-model/`](x86-model/README.md) | x86 處理器與 Linux 行程之形式模型。Lean 與 AnTT 並具 |

## 概覽

Rattle 之函，繫以 `requires` 與 `ensures` 之契約，其辭皆 AnTT。下為 [`Vec`](rattle/tests/programs/vec/vec/src/lib.rt) 之取元。函內不檢界，蓋凡呼之者，已證其次在界內。

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle 於編譯器中間表示 MIR，有完全定義之形式語義。函之契約，升為 MIR 上之證明義務。編譯器復經已驗證之後端，降 MIR 為 x86 上 Linux 之可執行檔。後端各須自證，其所出保存原程式之語義。表面語言今尚無已定義之語義，故前端自 Rattle 源碼至 MIR 之編譯，在所信之列，不在已證之列。

編譯器自身乃 [直接自 AnTT 自舉](rattle/README.md#bootstrapping)。詳見 [威脅模型](rattle/docs/THREAT_MODEL.md)。

## 演示

### Rattle

- [已驗證之編譯器](rattle/examples/exprc/README.md)。自一小品表達式語言，編譯至 x86 可執行檔。其規格即一解釋器。其定理僅一行。Linux 載入並運行其所出之位元組時，所印者與解釋器之返值同。
- [已驗證之 zlib](rattle/examples/zlib/README.md)。解壓全檔，其速約為 libdeflate 之三與二。libdeflate 者，初測之中最快之未驗證庫也。三實現同赴一約五百行之規格。雖內嵌之 AVX-512 匯編，亦在證中。
- [已驗證之光線追蹤](rattle/examples/ray_tracer/README.md)。自實數上之物理，證至浮點、SIMD 與緒。其規格已證收斂於繪製方程。實現於數百萬形上，足與工業所用者相競（初測）。

### AnTT

- [Lean Mathlib 之幾乎全部](antt/mathlib/README.md)，以為 AnTT 之庫。定理逾二十三萬，既譯且檢。
- [廣義黎曼猜想之一現成 Lean 證明](antt/mathlib/README.md)。本於 Levent Alpöge 與 Claude 之證，譯為 1.4 GB 之 AnTT 證明項而檢之。驗 Rattle 程式之同一檢查器，可及研究數學。此證尚未經同儕審閱。

### x86 處理器之形式模型

- [Linux 起於模型之上](x86-model/x86-examples/README.md)。自復位至四處理器上之命令殼。又能於虛擬機中再起一 Linux。模型可於 Lean 中執行，其備足行一真實內核。
- [完整之使用者空間應用](x86-model/x86-examples/README.md)。GCC、Python、帶即時編譯之 Java、nginx、Doom，皆能運行。Lean 亦行於模型之上。其行於模型之時，檢一證，而該證所言即此模型。
- [Lean 中小品表達式語言之已驗證編譯器](x86-model/x86-demo/README.md)。乃 Rattle 彼編譯器之對偶，示如何對模型而證程式。

## 入門

- 欲書 Rattle 程式，[自源建編譯器](rattle/README.md#building-from-source)，並讀 [指南](rattle/docs/GUIDE.md)。
- 欲學 AnTT，讀 [入門](antt/docs/primer.md)。
- 欲令人工智慧模型協作，授以 [此二技能](skills)。其式從 Agent Skills，可抄入所用工具之技能目錄。
- 欲於 x86 處理器模型上運行二進位，從 [其建置說明](x86-model/README.md#building)，並觀 [演示應用](x86-model/x86-examples/README.md)。

## 安全

[威脅模型](rattle/docs/THREAT_MODEL.md) 列可信基，並記已知之闕。[AnTT 之 README](antt/README.md#trusted-base) 述證明檢查器之可信基。

- AnTT 與 Rattle 皆有已知之闕，或尚有未見者。二者皆勿用於生產。
- Rattle 工具鏈之自舉，倚於 AnTT。AnTT 今未驗證，其下又用 Rust 工具鏈。關於 Rattle 編譯器之定理，不必嚴格及於 `rattle` 此可執行檔，蓋其靜態連結 AnTT 與 musl。
- 諸證止於 x86 與 Linux 之模型。模型與實機之合，經測試，未經證明。模型於其環境有所假設，運行時無物檢之。例如假設處理器與內核無疵，無除錯器附著，且無人，含程式自身，經 `/proc` 寫其記憶體。見 [威脅模型摘要](rattle/docs/THREAT_MODEL.md#the-machine)，以及 [Linux](x86-model/x86-user/docs/CLAIM.md) 與 [處理器](x86-model/x86/docs/CLAIM.md) 假設之全表。
- 一次檢查，不能禦敵意之建置檔，亦不能禦偽造之快取。AnTT 或 Bazel 之快取，勿與所不信之人或役所共享。
- 凡建置而無證明者，Rattle 不為之保證。
- `tools` 與 `tests` 下之腳本，僅供所信之輸入。

## 未決之問

- **效應**。契約能言一函作何系統呼叫，亦能言其可否恐慌（panic），可否不終止。然各陳述自有機制。能以表面語言之效應系統統之乎。
- **契約之可讀**。不諳 AnTT 之人，如何得讀契約。形式方法之成功之坑，又當如何鑿，使人墮之而自然成功。其一議見 [《議以文言文為可選表面》](WENYAN.md)。該文乃貢獻者之議，非本庫作者之言。
- **證無因棧溢、堆溢而中止**。Rattle 之語義已模型棧溢與堆溢，今尚無機制以排除之。資源之上界，當於契約中作何形，又如何傳於最佳化後端。
- **活性與常數時間**。終止可證。活性不可證。時序與側信道之安全性質，亦不可證。
- **外部函式之證**。凡呼 C，以其所示之契約為公理。所得可執行檔，無定理覆之。跨語言而組合定理，有易行之道乎。
- **以 Rattle 開發內核**。Rattle 宜於高保證之內核。然需無宿主之目標、硬體之模型，以及不合呼叫慣例之匯編樁。
- **更多目標**。庫 crate 當如何跨多種目標架構與作業系統而證。今惟 x86-64 之 Linux，且不用 glibc。
- **驗證之規模**。Rattle 今驗證單一使用者空間之 Linux 行程。如何上及大分散式系統之定理。
- **次第採用**。既有之 Rust crate 圖，以及 JavaScript、JVM、.NET 諸生態，如何得以次第納入 Rattle。
- **工具鏈與套件**。Rattle 今假設類單庫之 Bazel 佈置，不設套件註冊處。

## 鳴謝

Rattle 立於程式語言社群數十年之工作。所負於人者，最深如下。

- **Rust**。Rattle 之語法、型系統、MIR 與標準庫，皆從 Rust。借用檢查從 Polonius。釘住（pinning）之設計，來自 withoutboats 諸文，尤以 Pinned Places（withoutboats，2024）為要。
- **RustBelt 及其後**。程式邏輯建於 Iris（Jung 等，JFP 2018）、RustBelt（Jung 等，POPL 2018）、RustBelt Meets Relaxed Memory（Dang 等，POPL 2020）、RustHornBelt（Matsushita 等，PLDI 2022）、RefinedRust（Gäher 等，PLDI 2024）及其續篇（Gäher 等，OOPSLA 2026）、Nola（Matsushita 等，PLDI 2025）。
- **語義**。MIR 之語義取資於 MiniRust、Miri（Jung 等，POPL 2026）、Interaction Trees（Xia 等，POPL 2020）、Choice Trees（Chappe 等，POPL 2023）、VIP（Lepigre 等，POPL 2022）。
- **終止與無死結**。從 Deadlock-Free Channels and Locks（Leino 等，ESOP 2010）、Modular Termination Verification（Jacobs 等，ECOOP 2015）、Ghost Signals（Reinhard 等，CAV 2021）。
- **已驗證之編譯**。後端之證從 CompCert（Leroy，CACM 2009）、Concurrent CompCert（Cuellar 等，Princeton TR 2020）諸文，並 Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency（Cho 等，PLDI 2022）。
- **編譯器與運行時**。泛型之途取自 Swift。諸多最佳化取自 LLVM。編譯器面向資料之設計取自 Zig。分配器之設計取自 Mimalloc（Leijen 等，APLAS 2019）。
- **型論**。AnTT 實現笛卡爾立方型論（Angiuli 等，MSCS 2021），並高階歸納型（Cavallo 等，POPL 2019）。取資於 cooltt、redtt、Agda，以及 András Kovács 之 cctt 與 smalltt。其庫從 Lean 與 Mathlib。
- **處理器與記憶體模型**。所實現者，乃一標準之非確定操作語義，以述 x86 處理器。指令語義本於 Intel 與 AMD 手冊，亦本於對觀察所得實驗數據之綜合，近於 Stratified Synthesis（Heule 等，PLDI 2016）。記憶體模型為 x86-TSO（Sewell 等，CACM 2010）。

全目見 [Rattle 相關工作](rattle/RELATED_WORK.md)、[AnTT 來源](antt/docs/sources.md) 與 [聲明](NOTICE)。

## 授權

著作權 2026 Anthropic PBC

程式碼依 [Apache 授權第二版](LICENSE)。若某目錄之 `NOTICE` 或授權檔另有所言，從其言。[`NOTICE`](NOTICE) 列他人工作之聲明。

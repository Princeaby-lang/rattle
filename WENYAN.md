# 議以文言文為 Rattle 之可選表面

貢獻者之議。非本庫作者之言。本庫 README 言明，研究預覽，不收貢獻。此文只陳一議，不改編譯器。

英語提要，便於檢閱。正文在後，為文言。

Rattle 今日之表面關鍵字皆 ASCII，識詞在 `rattle/compiler/syntax/src/keyword.rt`。彼處 `KEYWORDS` 長五十六，以首三字節與長度取模，作完美雜湊。其證明繫於此雜湊。漢字一字即 UTF-8 三字節，不可塞入該表。

本議所求者，一可選之文言表面而已。詞法上以最長匹配，將一組雙字虛詞譯為既有之 `TokenKind`，再入今日之剖析器。ASCII 路徑、完美雜湊、MIR、已驗證之後端，皆不動。既有英文程式，剖析結果不變。文言表面在證明完成以前，不得稱為已驗證。前端自源碼至 MIR，今日已在可信基內。文言路徑若只作其前之脫糖，則新可信面僅在此脫糖，不以之擴大 MIR 以後之可信基。

## 一、所議

請增一可選表面。其關鍵字為繁體文言，以雙字為主。最長匹配，切分為今日已有之詞。識別字、字面、AnTT 辭，皆原樣通過。

不另立一語言。不改 MIR 之語義。不改已驗證之後端。不要求既有程式改寫。英文表面仍為規範表面。文言表面為其別名，直到有翻譯定理，證明二者入 MIR 之前所得抽象語法相同。

`#[total]` 之 `total` 不在五十六關鍵字之中，乃屬性之名。第一刀不為之造虛詞。屬性仍書 `#[total]`。

## 二、何以雙字，不以單字

若以單字為關鍵字，則須、保、若、有、公、危皆成保留字。文言文之骨幹，正是此等高頻字。名亦欲用文言時，處處相犯。

故第一刀只用雙字虛詞，偶用三字以融合二詞。單字不保留。名可用須、保、若、有、己。詞法則取最長匹配。

掃描至漢字時，先以文言保留表試最長匹配，表中最長不過三字。中則發出對應之既有 `TokenKind`。融合詞則連發二詞。不中，則連續漢字成一識別字。ASCII 之掃描與 `word_kind` 仍舊。

故 `公函` 發 `pub` 與 `fn` 二詞。`必先` 發 `requires`。程式仍可有識別字 `須`，因 `須` 自身不在表中。

## 三、與 wenyan-lang 之別

黃令東 wenyan-lang（二〇一九）以文言編程，脫糖至 JavaScript、Python 等。其詞如吾有、今有、曰、若、乃得、是謂、云云。彼為趣味語言，無型，無借用，無契約，無至機器碼之證明。

本議借其雙字虛詞之法，不借其語法，亦不以其為目標。脫糖所至，是今日之 Rattle 表面，其 MIR 已有形式語義。wenyan-lang 之目標無此語義。二者不可混為一語言。

## 四、詞表

下表為第一刀。所譯者，`keyword.rt` 中已有 `TokenKind`、且並非 Reserved 之詞。async、await、dyn 與下劃線暫不譯，理由見表後。右欄為所擬虛詞。Reserved 之 ASCII 詞不設文言別名，以免為尚未用之詞硬造古語。

| TokenKind | 今詞 | 擬詞 | 注 |
|---|---|---|---|
| As | as | 視為 | |
| Break | break | 乃止 | |
| Continue | continue | 乃繼 | |
| Else | else | 否則 | |
| Ensures | ensures | 必後 | 其後必須成立 |
| False | false | 為偽 | |
| Fn | fn | 為函 | 常與公諸融為公函 |
| If | if | 若其 | |
| Let | let | 今有 | |
| Loop | loop | 環行 | |
| Mut | mut | 可變 | |
| Pub | pub | 公諸 | 常與為函融為公函 |
| Requires | requires | 必先 | 其先必須成立 |
| Return | return | 乃返 | 返值之箭 `->` 不改 |
| True | true | 為真 | |
| Use | use | 用及 | |
| While | while | 當其 | |
| SelfType | Self | 己型 | |
| Const | const | 為常 | |
| Crate | crate | 此匣 | |
| Do | do | 乃行 | |
| Enum | enum | 列類 | |
| Extern | extern | 外來 | |
| Final | final | 為終 | |
| For | for | 遍歷 | |
| Ghost | ghost | 虛設 | |
| Impl | impl | 施於 | |
| In | in | 之於 | |
| Match | match | 辨其 | |
| Mod | mod | 為部 | |
| Move | move | 移之 | |
| Ref | ref | 所引 | |
| SelfValue | self | 於己 | |
| Static | static | 常駐 | |
| Struct | struct | 為體 | |
| Super | super | 其上 | |
| Trait | trait | 為品 | |
| TypeKeyword | type | 為型 | |
| Unsafe | unsafe | 涉危 | |
| Where | where | 凡其 | |

融合詞，只此數則，皆為有限表，非一般規則。

| 擬詞 | 連發 |
|---|---|
| 公函 | Pub，Fn |

`mut self` 不融合。仍作 `可變 於己` 二詞，中間可有空白。`&mut self` 則 `&` 保持不變。

下列三詞在 `KEYWORDS` 中並非 Reserved，各有自己之 `TokenKind`，而第一刀仍不造別名。async 為 Async，await 為 Await，dyn 為 Dyn。其語義在文言中尚無穩妥之虛詞，寧缺毋造。下劃線 `_` 亦保持原樣。

在 `KEYWORDS` 中標為 Reserved 者，不設別名。其目如下。abstract、become、box、gen、macro、override、priv、try、typeof、unsized、virtual、yield。

標點之第一刀。全形括號、逗號、冒號，視為半形。間隔號 `·` 視為句點 `.`。全形數字不納。

## 五、示例

今日之取元，見 [`Vec`](rattle/tests/programs/vec/vec/src/lib.rt)。

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

第一刀只換關鍵字。名、屬性、AnTT 辭仍拉丁。二者應發同一詞流，僅源位置之字節不同。

```rattle
#[total]
公函 at(&於己, index: usize) -> &T
    必先 { index < length 於己.now }
    必後 { specs.IsAt 於己.now index result.now }
{
    涉危 { &*於己.buffer.as_ptr().add(index) }
}
```

名亦用文言者，可讀性較高，然非此刀之規範。識別字如何對譯，當由庫自定，不入關鍵字表。下式只示人讀之形，剖析器不必直接受之。

```text
#[total]
公函 於(&於己, 次: usize) -> &T
    必先 { 次 < 長 於己·今 }
    必後 { 規格·在位 於己·今 次 果·今 }
{
    涉危 { &*於己·緩衝·為指().加(次) }
}
```

## 六、可信基

`keyword.rt` 自言，新關鍵字須改 `SLOTS`，雜湊因子若相犯亦須改，證明不合則編譯不過。本議不往該表加詞，故不觸此證明。

文言詞之識別在其前。實作可為一預處理，吐出今日之 ASCII 表面，再入既證之詞法。預處理不在該證明之內。

表面語言本來無獨立語義。README 已言，前端至 MIR 為所信。故本議不聲稱文言程式得其證。所可稱者只此。同一脫糖若真吐出與英文源相同之詞流，則其後之證明義務與英文源相同。此「若真」本身要測，要證，今日皆無。

若他日欲將文言表面逐出可信基，所需者是一翻譯定理。凡按此表書寫之程式，其抽象語法與脫糖後之英文程式相同。定理未立之前，文件不得寫「文言表面已驗證」。

## 七、欲納此議時，最少之工

本 PR 不實作下列諸項。

- 一張與第四節同長之保留表，附融合詞。
- 最長匹配之掃描。不改 `word_kind` 之雜湊。
- 測試。表中每詞，文言與 ASCII 所得 `TokenKind` 列相同。既有英文測試全部仍過。
- 一頁指南。寫明規範表面仍是英文，文言是可選別名，證明未立。
- 技能目錄可另增一文，教模型只輸出第一刀之雙字詞，不自造單字關鍵字。此非本議所必需。

## 八、未決

- AnTT 之表面是否亦設文言別名。本議只及 Rattle 之五十六詞這一層。證明項仍 AnTT。
- 雙字詞是否與庫中已有之漢字識別字相犯。須以實庫掃一遭。本議未掃。
- `->`、`&`、`mut` 之位置與全形標點交錯時，恢復錯誤是否仍可讀。
- 成功之坑是否因此更近。此為假設，非測量。契約可讀是 README 已列之未決問。本議只是對該問之一答，不聲稱已解。

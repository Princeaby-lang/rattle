# AnTT

> English: [README.md](README.md)

研究预览。本项目不维护，也不接受贡献。

Copyright 2026 Anthropic PBC

AnTT[^1] 是一个实现谓词化 [Cartesian cubical type theory](https://www.cambridge.org/core/journals/mathematical-structures-in-computer-science/article/syntax-and-models-of-cartesian-cubical-type-theory/01B9E98DF997F0861E4BA13A34B72A7D) 的证明助手。它最直接的灵感来自（Cubical）[Agda](https://agda.readthedocs.io/en/latest/getting-started/what-is-agda.html) 与 [cooltt](https://github.com/RedPRL/cooltt)。我们用 AnTT 作为 [Rattle](../rattle/README.zh.md) 的契约与证明层。

AnTT 面向主要由 agent 撰写代码的大规模验证项目而设计。这体现在隐式参数与实例求解器的设计中，我们偏好更可预测的算法，代价是用户有时需要提供额外标注。[^2]

特性：

- **富有表达力的类型**：AnTT 支持索引归纳类型与高阶归纳类型，以及带计算内容的 univalence。经典公理（如 LEM）可以按项目选择启用。
- **良好性质**：设计上，类型与定义相等在替换与转换下稳定。策略（如 `rw`、`simp`，或 AnTT 的线性算术求解器 `omega`）实现的是双向类型检查意义上的检查或综合规则。策略可以依赖期望类型与上下文，但重要的是，与 Lean 不同，没有可变的目标状态。不透明性/可规约性通过 Gratzer 等人的[受控展开](https://doi.org/10.1017/S0960129525100327)处理，比 Lean 的 `opaque` 声明或 Lean 模块更灵活，也不像 Lean 的 `@[irreducible]` 那样只是 elaborator 提示。
- **规模**：类型检查是并行且按声明级缓存的，并考虑被调者是否被展开。定义默认不透明，因此不会被意外地展开以至于抑制缓存。在冷启动下，AnTT 在 16 核上约六分钟检查完 [Mathlib 的几乎全部翻译](mathlib/README.md)（初步）。
- **小内核**：与（Cubical）Agda 不同，但像许多其他证明助手一样，AnTT 有一个最小内核，会重新检查 elaborator 产生的每一项。
- **嵌入**：AnTT 打包为 Rust 库。宿主可以把自己的模块、语法或策略作为插件加入，或调用 AnTT 的解析器、elaborator 或内核等组件。注意：宿主应以 `overflow-checks = true` 构建 AnTT，以免回绕算术产生 `⊥` 的证明。

## 示例

下面展示 AnTT 中「无序有限自然数集合」类型以及对其求和的函数的代码：

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/example-dark.svg">
  <img src="docs/images/example-light.svg" alt="定义高阶归纳类型 `Bag` 与函数 `sum : Bag → ℕ` 的 AnTT 代码">
</picture>

<details>
<summary>复制为文本</summary>

```
from std.Nat use add_left_comm, zero, ℕ, ◌+◌
from std.Path use refl, ◌≡◌

infixr 5 ◌∷◌
data Bag : Type 0 where
  [] : Bag
  ◌∷◌ : ℕ → Bag → Bag
  -- 建立 `Bag` 无序性的路径构造器
  swap : (x y : ℕ) (xs : Bag) → x ∷ y ∷ xs ≡ y ∷ x ∷ xs

sum : Bag → ℕ
sum [] = zero
sum (x ∷ xs) = x + sum xs
-- 目标               : sum (x ∷ y ∷ xs) ≡ sum (y ∷ x ∷ xs)
-- 目标（范式）       : x + (y + sum xs) ≡ y + (x + sum xs)
-- add_left_comm      : (n m k : ℕ) → n + (m + k) ≡ m + (n + k)
sum (swap x y xs i) = add_left_comm x y (sum xs) i

total : sum (7 ∷ 8 ∷ 9 ∷ []) ≡ 24
-- `sum` 对规范化器默认不透明，除非我们要求展开
unfolding sum
total = refl
```

</details>

## 入门

你需要 [rustup](https://rustup.rs/)，它会拉取 `rust-toolchain.toml` 中固定的 Rust 1.99 nightly[^4]，以及用于构建 `mimalloc` 的 C 编译器。我们只在 x86-64 Linux 上对 AnTT 做了充分测试，无法保证在其他目标上可编译。构建约需 15 分钟与 9 GiB 内存。

```sh
cargo build --release -p antt -p antt-core
```

从[入门教程](docs/primer.md)开始。其余文档见[索引](docs/README.md)。[标准库](lib/README.md)在 `lib/`，`editors/` 有 AnTT 的语法，`antt lsp` 提供语言服务器。移植自其他项目的文件在 `third_party/` 下，并符号链接到正确位置，因此复制 `lib/` 这类文件夹时用 `cp -rL`。

## 可信基座

本仓库包含一个快速 AnTT 内核与一个慢速 AnTT 内核，后者通过 [Aeneas](https://github.com/AeneasVerif/aeneas)[^5] 验证（一个有趣的项目是把它自举——用 Rattle 编写快速 AnTT 内核）。`antt check` 信任快速内核、把证明项交给它的序列化器与其他代码、以往运行的任何缓存、任何启用的原生扩展、第三方 crate `libc`、`num-bigint` 与 `mimalloc`，以及 Rust 工具链。它还信任 elaborator 与任何插件把你的源码转换为预期的语句。作为对重要定理的最终检查，你可以用全新缓存与慢速内核重新检查：

```sh
export ANTT_CACHE_DIR=$(mktemp -d)
antt check src
antt-core --show NAME $ANTT_CACHE_DIR
```

这里 `NAME` 是一个定义的完全限定名，例如 `std.Nat.add_comm`。`antt-core` 用慢速内核（默认）重新检查 `antt check` 写入的核心证明项，并打印 `NAME` 类型传递闭包的 elaborator 形式，以便你与预期语句核对。注意：
- `antt-core` 不读取项目文件，因此项目使用的任何原生扩展与公理都必须通过 `--allow-native-ext` 与 `--allow-axioms` 传给它。见[参考](docs/core-checker.md)。
- 我们有意不向 `antt` 传 `--interfaces` 或 `--recheck-links`，因为那样会引入所谓的 interface 文件（Rattle 的 Bazel 集成所用），它们充当另一种缓存。

可信基座与与其他证明助手的比较，见[总览](docs/overview.md)。

[^1]: 读作 "ant"。
[^2]: 也就是说，AnTT 确实支持通过洞（hole）进行交互式编辑，正如 Agda 所预期的那样。
[^3]: 为简单起见，这里的 `Bag` 未做集合截断，因此它并不完全是人们所期望的有限多重集类型。
[^4]: stable 可能也行，因为我们没用到任何 nightly 特性，但我们在 nightly 上测试了 AnTT。
[^5]: 对于慢速内核，我们已证明：其规则接受的、无公理的定义（翻译到 Lean 后）有一个模型，因此其中不包含对 false 的证明。该证明不覆盖这些规则周围的代码。精确陈述见[此页](docs/kernel/proved.md)。我们尚未发表证明本身。

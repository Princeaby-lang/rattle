# Rattle 指南

> English: [GUIDE.md](GUIDE.md)

如果你熟悉 Rust，Rattle 会显得很亲切。每个值只有一个所有者，它可以用 `&` 借给多个读者，或用 `&mut` 借给一个写者；语言里有 struct、enum、模式匹配、泛型、trait、闭包和 `async`。

主要区别在于：凡是类型系统无法证明代码安全的地方，Rattle 都要求一个证明。然后你可以用同一套机制证明代码的正确性。契约与证明用 AnTT 书写——一个类似 Agda 或 Lean 的证明助手，本文会在行文间解释它的语法。本文覆盖基础，[参考手册](REFERENCE.md) 给出详细规则与边界情况。

## 建立 crate

一个 crate 把代码、规约与证明放在不同的文件夹里。要了解一个 crate 承诺了什么，只需读它的契约、它的 `specs/`、契约导入的定义，以及它的 Bazel 文件——因为 AnTT 会替你检查证明。

| 路径 | 内容 |
|---|---|
| `src/` | 代码及其契约，位于 `.rt` 文件。没有契约的代码也可以用 `.rs` 文件。 |
| `specs/` | 契约使用的定义，用 AnTT 书写 |
| `proofs/` | 证明，同样用 AnTT 书写 |
| `lemmas/` | 供其他 crate 导入的证明 |
| `BUILD.bazel` | 一条 `rattle_library` 或 `rattle_binary` 规则 |

```
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "program",
    deps = ["@rattle//library/std"],
)
```

crate 的名字定义在它的 Bazel 文件里，根是 `src/main.rt` 或 `src/lib.rt`。如何在你自己的 Bazel 模块里使用 Rattle，见 [`tests/outside`](../tests/outside)。如果 crate 用了 `thread_local!`，或有会调用库的常量/静态量（如 `AtomicUsize::new(0)`），在规则里加 `const_eval = True`。

构建一个 crate 同时会验证它，包括它的 [`#[test]` 函数](../tests/runner/README.md)；除非 Bazel 文件里列为 unproved 的模块，否则任何证明不通过都会让构建失败。通过的构建除了公理之外不会打印任何关于证明的信息；二进制规则里的 `o3 = True` 会给你优化过的可执行文件。每次编辑后构建都会重新验证整个 crate，所以我们提供几种更快的迭代方式。

- **增量检查**：`bazel run //PACKAGE:NAME.dev` 只重新检查改动过的部分，加 `-- --only PREFIX` 可以缩小到特定函数。要验证整个程序仍然需要一次普通构建。
- **跳过证明**：规则里的 `proved = False` 会跳过它及其依赖的证明，且已验证的 crate 不能依赖它。`rattle build --unproved` 也跳过证明，不依赖 Bazel，并支持 `--incremental` 与 `--watch`。Rattle 对这类构建不作任何保证，即使对安全代码也一样。

## 从没有证明开始

最容易的入门方式是 Rust 方言，用 `#![dialect(Rust)]` 或 `.rs` 文件启用。在这个方言里，溢出与越界索引会 panic，浮点可以是 NaN，你声明的每个类型都可以被 drop。例如，Rattle 无需任何契约或手写证明就能证明[这个函数](../tests/first_programs/word_frequency/src/main.rt)安全。

```rattle
fn normalize(word: &str) -> String {
    word.chars()
        .filter(|c| c.is_alphabetic())
        .collect::<String>()
        .to_lowercase()
}
```

这只说明程序是安全的，所以它仍可能 panic、永远运行或打印错误答案。两种方言可以互相调用，[方言的 README](../tests/dialect/README.md) 描述了它与 Rust 的差异。本文其余部分讲普通 Rattle。

## 契约

契约陈述一个函数假设什么、保证什么。

```rattle
#[total]
pub fn max(x: u8, y: u8) -> u8
    ensures { result ≡ specs.larger x y }
{
    if x < y { y } else { x }
}
```

子句花括号里的文本是一个 AnTT 命题，它从不运行。AnTT 调用函数不加括号，所以 `specs.larger x y` 相当于 `specs::larger(x, y)`，这个子句读作「返回值等于 `x` 与 `y` 中较大的那个」。编译器为每个子句注入以下名字：

- **参数**：函数的每个参数都以自己的名字可用。
- **返回值**：`ensures` 子句称它为 `result`。
- **你的规约**：`specs` 是 crate 自己的 AnTT 库，来自它的 `specs/` 文件夹。子句不能调用 Rattle 函数，所以契约的词汇在这里定义。
- **你的类型与常量**：`types` 有编译器为它们生成的 AnTT 定义，例如 `types.LIMIT`。
- **一个 prelude**：[常用定义](../compiler/proving/statements/README.md#the-prelude) 对数字、列表与逻辑始终可用，[`ghost { from .. use .. };`](REFERENCE.md#imports) 可以导入更多。

子句处理数学值，所以 `u8` 是自然数，`Vec` 是列表。我们用 `≡` 表示相等，`×` 表示「与」，`⊎` 表示「或」，`→` 表示「蕴含」。有符号整数类型是 `ℤ`，有自己的运算符，如 `x <ℤ pos 100`。

下面是 crate 里 [`specs/Lib.antt`](../tests/programs/separate/a/specs/Lib.antt) 中的 `larger`。

```antt
from Prim.Native.Nat use ℕ
from native.Bool use ltb
from std.Bool use cond

abbrev pub larger : ℕ → ℕ → ℕ
larger x y = cond (ltb x y) y x
```

导入之后，第一行说 `larger` 接受两个自然数（`ℕ`）并返回一个，第二行把它定义为 `if x < y { y } else { x }`。`abbrev` 让证明能看穿这个名字到它的定义。更多内容见 AnTT 的 `docs/primer.md`。

一个函数的契约由以下子句与属性组成。

| 语法 | 含义 |
|---|---|
| 没有契约 | 函数没有未定义行为，除通过参数或静态量外不做 IO，但可能 panic 或永不返回。 |
| `requires { P }` | 每个已验证的调用者必须证明 `P`。运行时没有任何东西检查它。 |
| `ensures { Q }` | 函数返回时 `Q` 成立。 |
| `#[never_panics]` | 函数不会 panic。 |
| `#[total]` | 函数不会 panic，且在没有线程被饿死时终止。系统调用可能阻塞，所以 total 代码不做 IO。 |
| `#[unconfined]` | 函数可以退出并做任何 IO，例如 `println!`。 |

你可以用 `#![total]` 或 `#![never_panics]` 为整个 crate 设默认值，`#[partial]` 让某个函数退出 `#![total]`。Rust 方言的 crate 通常默认 `#[unconfined]`，因此可以在任何地方做 IO。使用 `println!` 的 `main` 必须是 unconfined，所以它不能是 total，也不能有 `ensures`。

引用需要一种谈论变化的方式。对 `&`，`x.now` 是它指向的值。对 `&mut`，`x.old` 是调用前的值，`x.new` 是借用结束时的值。所以这个契约说新向量是旧向量追加了 `value`。

```rattle
pub fn push(&mut self, value: T)
    ensures { self.new ≡ self.old ++ [ value ] }
```

契约永远不会排除栈耗尽，只有[一个特殊限制](../compiler/proving/statements/README.md#what-a-call-may-do)能排除堆耗尽。泛型函数的契约假设它调用的 trait 方法也遵守契约。[参考手册](REFERENCE.md#contracts) 给出其他限制，包括线程、`async` 与 IO。

契约也可以描述 [IO](../tests/programs/cat/src/main.rt)、[锁](../tests/programs/counter/src/main.rt) 与[取消](../tests/programs/cancel/src/main.rt)。如何阅读这些见[记号表](../library/core/README.md#reading-a-contract)，其他子句见[契约参考](../compiler/proving/statements/README.md)。

### 不变量与模型

类型也可以有契约。不变量是已验证代码对类型的每个值都保持为真的事实，模型是它在契约中代表的数学值。

```rattle
use std::marker::Model;

#[derive(Drop)]
pub struct Even {
    n: u8,
    ghost even: { n % 2 ≡ 0 },
}

impl Model for Even {
    ghost Value = { ℕ };
    ghost Even = { λ n. n };
}

impl Even {
    #[total]
    pub fn new() -> Even
        ensures { result ≡ 0 }
    {
        Even { n: 0 }
    }
}
```

- **不变量**：`even` 是一个 `ghost` 字段，所以它只存在于证明中。创建或修改 `Even` 的代码必须证明它，任何拥有 `Even` 的代码都可以假设它。
- **模型**：`Value` 说契约把一个 `Even` 看作自然数，下一行说如何从它的字段计算这个数（`λ n. n` 相当于 `|n| n`）。这就是 `new` 可以直接说 `result ≡ 0` 的原因。

这个例子留下两个目标，下一节讲默认策略如何证明它们。

trait 也可以有 ghost 成员，见[参考手册](REFERENCE.md#invariants-and-models)。

## 证明

对大多数安全代码，编译器处理关于内存的推理，留给你一份目标清单——它需要你证明的事实。构建会打印每个未完成的目标以及代码中那一点的已知事实。我们的 `max` 函数有一个目标：返回值满足 `ensures`，这是[它的证明](../tests/programs/separate/a/proofs/Lib.antt)。

```antt
from RattleGenerated.Prelude use ThisTarget
mod proofs ⦃this_target : ThisTarget⦄ where

use Rattle.a.crate.needs as needs
from std.Logic use inl, inr

pub max {𝓁} : needs.max-needs {𝓁}
max = record { returns = λ known. elim known.if-x-y.branch [ inl way ↦ grind_qf | inr way ↦ grind_qf ] }
```

- **目标**：编译器生成一个记录类型 `needs.max-needs`，每个目标一个字段。证明是这个类型的值，所以证明一个函数就像填一个 struct。
- **已知事实**：`λ known. ..` 是一个闭包，它的参数保存你可以使用的事实。这里 `known.if-x-y.branch` 说明 `if` 走了哪一边。
- **证明**：`elim` 类似 `match`，`if` 的每个分支一个分支项。每个分支调用 `grind_qf`——一个用等式与算术搜索证明的策略。
- **样板**：这样的证明文件都以相同的前两行开始，每个证明都传递 `{𝓁}`。`mod` 后的名字在 `Lib.antt` 里是 `proofs`，在别处通常是文件自己的名字。`Rattle.a.crate.needs` 里的 `a` 是 crate 的名字。

证明中任何没写完的部分都可以写 `?`，构建会打印那里需要什么。你也可以在 `proofs/Lib.antt` 里设置[默认策略](../compiler/proving/derivation/README.md#answers)，它会尝试每个你自己没证明的目标。

```antt
pub from Rattle.core.specs.Lemmas.Auto use auto as default_tactic
```

如果几个目标需要同一个事实，用函数体里的 `prove!` 陈述一次。

```rattle
let (left, right) = (a / 2, b / 2);
prove! { left + right < 256 };
left + right
```

这会增加一个名为 `prove` 的目标，后面的目标可以用 `known.prove` 使用它。它从不运行，也不是函数契约的一部分。

要证明关于循环的某个性质，给它一个不变量——每次迭代都成立的事实。要证明循环或递归函数终止，给它一个度量——一个总是减小的数。两者都放在 [`proofs/Invariants.antt`](../tests/programs/vec/app/proofs/Invariants.antt) 里，参考手册有[完整例子](REFERENCE.md#a-loop)。

使用裸指针的代码需要[手写证明](BY_HAND.md)（分离逻辑），工作量要大得多。目前[一些安全代码](../compiler/proving/derivation/README.md#when-you-prove-by-hand)也是如此。

### 公理

公理是不加证明就假设的事实，证明默认不能使用任何公理。如果你需要经典数学，可以在 crate 的 Bazel 文件里允许排中律与选择公理。

```
rattle_library(name = "shapes", axioms = ["Prim.Axiom.lem", "Prim.Axiom.ac"])
```

每个依赖这个 crate 的 crate 都必须列出同样的公理。验证程序会打印每个公理的名字与类型，[威胁模型](THREAT_MODEL.md) 描述公理如何影响你的信任。crate 不能声明自己的公理，但可以使用 AnTT 库里的公理，如[这个例子](../tests/prover/axioms/classical/BUILD.bazel)。

## 语言

### 运算符需要证明

Rattle 不在运行时检查溢出或越界索引。相反，每个这样的运算符都会产生一个证明义务。

| 你写 | 你证明 |
|---|---|
| `a + b`、`a - b`、`a * b`、`-a` | 不会溢出。 |
| `a / b`、`a % b` | `b` 不为零且商不溢出。 |
| `a << n`、`a >> n` | `n` 不为负且小于 `a` 的位数。 |
| `a[i]` | `i` 在界内。 |
| `&a[i..j]` | 范围在界内，对字符串还落在字符边界上。 |
| `n as u8` | 这个数放得下。`usize` 可能是 32 位，除非 crate 有 `#![targets("x86_64-linux")]`。 |
| `f32` 或 `f64` 上的算术 | 结果不是 NaN。 |

想要回绕就用 `wrapping_add` 之类的方法，想允许 NaN 就用 `std::num::MaybeNan<f64>`。只有运算符和 `f64::sqrt` 会排除 NaN，所以 `mul_add`、`hypot` 之类的方法在已验证程序里仍可能产生 NaN。

### 类型默认是线性的，除非实现 `Drop`

Rattle 有三类类型，区别在于值离开作用域时发生什么。

- **线性（默认）**：值必须恰好被消费一次，所以让它离开作用域是错误。
- `Drop`：这些类型是仿射的，像大多数 Rust 类型，值可以离开作用域。编译器随后 drop 它，可以选择运行你自己的析构函数。
- `Copy`：值也可以离开作用域，并且可以用 `memcpy` 自由复制。这些类型没有析构函数。

类型参数默认也是线性的，所以 drop 一个 `T` 的泛型代码需要 `T: Drop` 约束。对你自己的类型，派生 `Drop` 就得到 Rust 的通常行为。

```rattle
#[derive(Drop)]
struct Pause {
    is_over: bool,
}
```

你可以用一个命名所有字段的模式消费线性值。线性并不排除泄漏，因为安全代码仍可以把值留在静态量或 `Rc` 循环里。

要加析构函数，实现 `fn drop(&mut self) { .. }`。编译器在析构函数运行后 drop 每个字段，所以有线性字段的类型不能实现 `Drop`。

### panic 会中止

没有展开（unwinding），所以 panic 会以 `SIGILL` 杀死进程，不运行任何析构函数。库的大多数 panic 会向标准错误打印消息，但 `panic!` 与 `assert!` 通常只在 Rust 方言的 crate 里这样做。栈溢出会以 `SIGTRAP` 静默杀死进程。

### 单态化是可选的

编译器可以只编译一次泛型函数，在运行时传入它类型的大小与方法，类似于 Swift。它也可以像 Rust 那样为特定类型特化，所以单态化只是一种优化。无论哪种方式，函数对每个满足其约束的类型只验证一次。

由于泛型代码可能在运行时布局它的类型，如果类型太大、包含自身或嵌套过深，它可能中止。默认深度限制是 128，可以用 `--//bazel:max_type_depth` 修改。

### 每个类型都有大小

`str`、`[T]` 与 `dyn Trait` 在 Rattle 里不是类型。相反，`&[T]`、`Box<dyn Trait>` 这样的指针是双字的库结构体，泛型条目只有在显式支持时才接受这些参数。你可以为[自己的指针类型](../tests/programs/owner/pointer/src/lib.rt)添加 `dyn` 支持。

### 线程

普通的 `Mutex` 不需要任何证明，但它可能死锁。要排除死锁，用 `Mutex<T, Leveled>`，它给每把锁一个数字层级。然后你证明代码从最高层级到最低层级取锁，并释放每个 guard。Rattle 只有在 `main` 是 `#[total]` 时才证明程序无死锁，也就是说它不能读写。与 Rust 不同，`lock()` 与 `join()` 不需要 `unwrap()`。

drop 一个 `JoinHandle` 会分离它的线程，`Relaxed` 原子量表现得像 acquire 或 release。

### Pinning 与 async

Pinning 是语言的一部分，所以 future 通过 `&pin mut` 引用被轮询，被 pin 的值的字段如果标记了 `pin` 也会被 pin。`Pin<&mut T>` 与 `Pin<Box<T>>` 是 `&pin mut T` 与 `PinBox<T>` 的别名。

`async` 块可以有与 `async fn` [相同的子句](../tests/programs/blocks/src/main.rt)。`async` 闭包限制更多，因为它们还不能有子句或借出捕获。

### SIMD

`Simd<T, N>` 是一个有 `N` 个 lane 的向量，`N` 是 2 的幂，最大 64。它的运算符不需要证明：整数 lane 回绕，浮点 lane 可能变成 NaN，整数除以零会 panic。契约把向量看作它 lane 的列表，每个运算规定[单个 lane 里发生什么](../library/core/specs/Numbers/Simd.antt)。

### 其他特性

- **trait 定律**：手写的 `PartialEq` 或 `Ord` 实现必须证明它是合法的，例如它的序是传递的。它的规约放在 `specs/Impls.antt`，证明放在 `proofs/Impls.antt`。
- **具名实现**：一个类型可以用多种方式实现一个 trait，因为任何 crate 都可以添加[具名实现](../tests/programs/orders/README.md)，如 `impl Ord for Point as ByX`。
- **闭包契约**：闭包也有契约，所以调用一个 `F: Fn(u8)` 意味着证明它的 `requires`。加一个 `F: Unconditional` 约束只接受总能被调用的闭包。
- **unsafe 代码**：`unsafe` 标记借用检查器不够的地方，所以我们在逻辑里证明安全性。
- **内联汇编**：[`asm fn`](../logic/assembly/README.md) 包含根据契约验证过的机器码。
- **借用检查**：[借用检查器](../compiler/borrowck/README.md) 沿每条路径分别跟踪借用，所以在一个分支里返回借用不会阻塞其他分支。

标准库见 [`core`](../library/core/README.md) 与 [`std`](../library/std/README.md) 的 README。

## 尚缺什么

- **语言特性**：没有 `static mut`、`union`、`repr(packed)`、enum 上的 `repr(C)`、`asm!`、`core::arch` 或 `include_bytes!`。也没有过程宏、构建脚本或包管理器。
- **完整的标准库**：库有大多数常见类型，但缺少它们较罕见的方法，也不能启动进程。`os::linux` 只有一些系统调用，没有 `mmap` 或 `io_uring`。
- **库的契约**：库除少数模块外都已证明安全，但大多数还没有功能契约。例如，你无法证明依赖某些迭代器产出内容的任何东西。
- **经过验证的 FFI**：调用[外部函数](../compiler/backend/abi/ffi/README.md#with-a-verdict)把它的契约当作公理，没有任何定理覆盖由此产生的可执行文件。被外部代码调用的程序需要 `proved = False`。
- **完整的证明生成**：编译器无法为[一些安全代码](../compiler/proving/proof-terms/README.md#what-is-unsupported)生成证明，对某些合法函数生成的证明也不通过检查。非常大的函数与 crate 也可能超出 AnTT 的步数限制。
- **泛型类型的编译期检查**：太大、嵌套过深或包含自身的类型可能编译通过，然后在运行时中止，即使是在已验证程序里。
- **调试信息**：可执行文件有函数名，但没有行号或展开表，被内联的函数在性能分析器与调试器里显示在调用者名下。

[参考手册](REFERENCE.md#other-rules) 列出了更小的限制。

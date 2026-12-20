
[![powered by dsh](https://img.shields.io/badge/powered_by-dsh-4D6BFE?style=flat-square&logo=deepseek&logoColor=white)](https://github.com/deepseek-ai/deepseek-harness)

# Rattle

> English: [README.md](README.md)

研究预览。

> [!WARNING]
> Rattle 尚未经过安全审计，因此不应用于部署，也不应用于验证不可信或恶意代码。

Rattle 是一门类 Rust 的依赖类型语言，目标如下：

- **正确性**：Rattle 支持对通用程序做端到端验证，一直验证到可执行文件在目标处理器上运行的字节。它默认包含内存安全，并可扩展到对大型系统做功能正确性证明，同时清晰地声明它对环境的假设。
- **快速编译**：Rattle 的目标是 debug 构建比 Rust 快 10 倍，增量构建快，增量模式下从编辑到二进制少于 100 毫秒。
- **快速二进制**：Rattle 与 Rust 一样富有表达力，适合底层系统编程——从操作系统内核、驱动到语言运行时、分布式系统。它有一个完全经过验证、自举的 O3 后端，性能可与 LLVM O3 竞争。

我们构建 Rattle，是为了让高性能通用程序在拥有强正确性保证的同时，保持一个相对小的可信代码库。Rattle 的设计旨在扩展到大型代码库，并随着模型智能的提升而扩展——更聪明的模型可以帮助为越来越复杂的实现机械化证明。我们相信，当 LLM 写出大部分代码时，程序的形式化验证是 Enable 正确、安全软件开发的关键技术。

本仓库包含几个主要产物：

| 目录 | 内容 |
|---|---|
| [`rattle/`](rattle/README.zh.md) | Rattle 语言：编译器、程序逻辑、标准库与示例 |
| [`antt/`](antt/README.zh.md) | AnTT：书写契约与证明的依赖类型理论与证明助手 |
| [`x86-model/`](x86-model/README.zh.md) | x86 处理器与 Linux 进程的形式化模型（Lean 与 AnTT 两版） |

## 概览

Rattle 函数带有 `requires` 和 `ensures` 契约，契约用 AnTT 书写。例如，[一个 `Vec`](rattle/tests/programs/vec/vec/src/lib.rt) 的这个访问器没有边界检查，因为每个调用者都证明了索引在界内：

```rattle
#[total]
pub fn at(&self, index: usize) -> &T
    requires { index < length self.now }
    ensures { specs.IsAt self.now index result.now }
{
    unsafe { &*self.buffer.as_ptr().add(index) }
}
```

Rattle 在其 MIR（编译器的中间表示）上有完全定义的形式化语义，函数的契约被提升为关于其 MIR 的证明义务。编译器随后通过其经过验证的后端把 MIR 降级为 x86 Linux 可执行文件，每个后端都必须证明它保持了原程序的语义。由于表面语言目前尚未定义语义，前端从 Rattle 源码到 MIR 的编译是被信任的。

编译器本身[直接从 AnTT 自举](rattle/README.zh.md#从源码构建)。更多细节见[威胁模型](rattle/docs/THREAT_MODEL.md)。

## 演示

### Rattle

- [一个经过验证的编译器](rattle/examples/exprc/README.md)：从一个小表达式语言到 x86 可执行文件。它的规约只是一个解释器，定理只有一行——当 Linux 加载并运行它输出的字节时，它们打印出解释器返回的结果。
- [一个经过验证的 zlib](rattle/examples/zlib/README.md)：解压整个文件的速度约为 libdeflate 的 1.5 倍（libdeflate 是我们初步基准测试中最快的未验证库）。三份实现满足同一份 500 行的规约，连内联的 AVX-512 汇编都被证明。
- [一个经过验证的光线追踪器](rattle/examples/ray_tracer/README.md)：从实数物理一直证明到浮点、SIMD 与线程。它的规约被证明收敛到渲染方程，实现在数百万图元上与工业光线追踪器相当（初步）。

### AnTT

- [几乎整个 Lean Mathlib](antt/mathlib/README.md) 作为 AnTT 库：超过 23 万条定理，已翻译并检查。
- [一份已有的 Lean 广义黎曼猜想证明](antt/mathlib/README.md)：基于 Levent Alpöge 与 Claude 合作的证明，翻译成 1.4 GB 的 AnTT 证明项并已检查。同一个验证你的 Rattle 程序的检查器，可以扩展到研究数学。注意这份证明尚未经过同行评审。

### x86 处理器形式化模型

- [Linux 在模型上启动](x86-model/x86-examples/README.md)：从复位到四处理器上的 shell。它还可以在虚拟机里启动第二个 Linux。该模型是可执行的（Lean 实现），完整到足以运行真实内核。
- [完整的用户态程序](x86-model/x86-examples/README.md)：例如 GCC、Python、带 JIT 的 Java、nginx 与 Doom 都能运行。连 Lean 都在模型上运行，在模型上运行的同时检查一个关于模型自身的证明。
- [在 Lean 中用模型验证的小表达式语言编译器](x86-model/x86-demo/README.md)：Rattle 那个编译器的对应版本，展示如何针对模型证明程序。

## 快速开始

- 要编写 Rattle 程序，[从源码构建编译器](rattle/README.zh.md#从源码构建)，然后阅读[指南](rattle/docs/GUIDE.md)。
- 要学习 AnTT，阅读[入门教程](antt/docs/primer.md)。
- 要与 AI 模型协作，给它[这两个技能](skills)。它们遵循 Agent Skills 格式，你可以把它们复制到你的工具的技能目录。
- 要在 x86 处理器模型上运行二进制，按[其构建说明](x86-model/README.zh.md)操作，并查看[演示程序](x86-model/x86-examples/README.md)。

## DeepSeek Harness 插件

[`dsh-plugin/`](dsh-plugin/README.zh.md) 是本仓库的 DeepSeek Harness 插件包：注册 `rattle` 与 `antt` 两个 Agent 技能，提供驱动 Bazel、AnTT 与编译器的 `rattle` 工具，并带一个显示工具链实时状态的设置页。用 `dsh plugin add ./dsh-plugin` 从本地目录安装，或作为 `@xiaohuangbo/dsh-rattle` 发布。

## 安全考虑

[威胁模型](rattle/docs/THREAT_MODEL.md)列出了可信基座，并列出已知漏洞。[AnTT 的 README](antt/README.md#可信基座)描述了证明检查器的可信基座。

- AnTT 与 Rattle 都有已知漏洞，也可能还有更多。请不要把二者用于生产场景。
- Rattle 工具链的自举依赖 AnTT，而 AnTT 目前未经验证，它还使用 Rust 工具链。关于 Rattle 编译器的定理并不能严格地传递到 `rattle` 可执行文件，因为它静态链接了 AnTT 与 musl。
- 我们的证明终止于 x86 与 Linux 的模型，该模型与真实硬件/内核的一致性是被测试的，而非被证明的。它对运行环境做出假设，且运行时没有任何东西检查这些假设。例如，它假设处理器与内核没有 bug、没有附加调试器、也没有人（包括程序自身）通过 `/proc` 写入它的内存。见[威胁模型摘要](rattle/docs/THREAT_MODEL.md#the-machine)以及 [Linux](x86-model/x86-user/docs/CLAIM.md) 与[处理器](x86-model/x86/docs/CLAIM.md)的完整假设清单。
- 检查不能抵御恶意的构建文件或伪造的缓存。不要与你不信任的人或任务共享 AnTT 或 Bazel 的缓存。
- 对于没有证明就构建的程序，Rattle 不作任何保证。
- `tools` 与 `tests` 文件夹下的脚本只用于可信输入。

## 开放问题

- **效果（Effects）**：契约可以说一个函数做了哪些系统调用、是否可能 panic 或无法终止，但每条语句各有各的机制。能否用表面语言的效果系统统一它们？
- **契约的可读性**：如何让不熟悉 AnTT 的人类读者也能读懂契约？如何设计采用形式化方法的「成功之路（pit of success）」？
- **用栈与堆溢出证明 abort-freedom**：Rattle 的语义建模了栈与堆溢出，但目前没有机制排除它们。资源界限在契约里应该长什么样，又如何传给优化后端？
- **证明活性与常数时间**：我们能证明终止，却无法证明活性或时序/侧信道等安全性质。
- **证明 FFI**：对 C 的调用把其声明的契约当作公理，没有任何定理覆盖由此产生的可执行文件。有没有办法跨语言组合定理？
- **用于内核开发的 Rattle**：Rattle 非常适合高保证内核开发，但需要 freestanding 目标、硬件模型，以及不遵循调用约定的汇编桩。
- **更多目标平台**：库 crate 的证明应如何跨多个目标架构与操作系统？目前只支持无 glibc 的 x86-64 Linux。
- **扩展验证**：Rattle 目前只验证单个用户态 Linux 进程。如何把它扩展到对大型分布式系统给出定理？
- **渐进采用**：如何让你能逐步把 Rattle 采用到已有的 Rust crate 图中，以及从其他语言生态（如 JavaScript、JVM、.NET）采用？
- **工具链与包管理**：Rattle 目前假设由 Bazel 驱动的类 monorepo 布局，且不提供任何包仓库。

## 致谢

Rattle 建立在编程语言社区数十年的工作之上。我们 deepest 的 indebtedness 归于：

- **Rust**：Rattle 的语法、类型系统、MIR 与标准库都遵循 Rust，借用检查器遵循 Polonius。关于 pinning 的设计来自 withoutboats 的文章，尤其是 Pinned Places（withoutboats, 2024）。
- **RustBelt 及其后继**：我们的程序逻辑建立在 Iris（Jung 等，JFP 2018）、RustBelt（Jung 等，POPL 2018）、RustBelt Meets Relaxed Memory（Dang 等，POPL 2020）、RustHornBelt（Matsushita 等，PLDI 2022）、RefinedRust（Gäher 等，PLDI 2024）及其后续（Gäher 等，OOPSLA 2026）、Nola（Matsushita 等，PLDI 2025）之上。
- **语义**：MIR 的语义借鉴 MiniRust、Miri（Jung 等，POPL 2026）、Interaction Trees（Xia 等，POPL 2020）、Choice Trees（Chappe 等，POPL 2023）与 VIP（Lepigre 等，POPL 2022）。
- **终止与无死锁**：我们遵循 Deadlock-Free Channels and Locks（Leino 等，ESOP 2010）、Modular Termination Verification（Jacobs 等，ECOOP 2015）与 Ghost Signals（Reinhard 等，CAV 2021）。
- **经过验证的编译**：我们后端的证明遵循 CompCert（Leroy，CACM 2009）与 Concurrent CompCert（Cuellar 等，Princeton TR 2020）的论文，以及 Sequential Reasoning for Optimizing Compilers under Weak Memory Concurrency（Cho 等，PLDI 2022）。
- **编译器与运行时**：泛型做法取自 Swift，许多优化取自 LLVM，编译器的数据导向设计取自 Zig，分配器设计取自 Mimalloc（Leijen 等，APLAS 2019）。
- **类型理论**：AnTT 实现 Cartesian cubical type theory（Angiuli 等，MSCS 2021）与高阶归纳类型（Cavallo 等，POPL 2019）。它借鉴 cooltt、redtt、Agda 与 András Kovács 的 cctt 与 smalltt，其库遵循 Lean 与 Mathlib。
- **处理器与内存建模**：我们实现标准的非确定性操作语义来描述 x86 处理器。指令语义基于 Intel 与 AMD 手册，以及对观测实验数据的综合，类似于 Stratified Synthesis（Heule 等，PLDI 2016）。我们实现 x86-TSO 内存模型（Sewell 等，CACM 2010）。

见 [Rattle 的相关工作](rattle/RELATED_WORK.md)、[AnTT 的来源](antt/docs/sources.md) 与[通告](NOTICE) 的完整清单。

## 许可证

Copyright (c) 2026 DeepSeek

代码采用 [MIT License](LICENSE)，除非某个文件夹的 `NOTICE` 或许可证文件另有说明。[`NOTICE`](NOTICE) 列出了他人工作的通告。

---

[![powered by dsh](https://img.shields.io/badge/powered_by-dsh-4D6BFE?style=flat-square&logo=deepseek&logoColor=white)](https://github.com/deepseek-ai/deepseek-harness)

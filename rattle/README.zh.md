# Rattle

> English: [README.md](README.md)

本文件夹包含 Rattle 语言：编译器、程序逻辑、标准库与示例。如果你是 Rattle 新手，请先按下方[构建编译器](#从源码构建)，然后阅读[指南](docs/GUIDE.zh.md)。

## 工作原理

- **契约**：函数声明用 AnTT 书写的 `requires` 和 `ensures` 契约。编译器把每个函数变成证明义务，从借用检查器那里自动消解常规部分，其余交给策略或[手写证明](docs/BY_HAND.md)。
- **经过验证的 unsafe 代码**：`unsafe` 块与其余代码一样被验证，因此一个没有外部代码的已验证程序不含未定义行为。
- **Rust 方言**：Rattle 支持一种 Rust 方言，类似于 Rust 处理 edition 的方式。你可以从[普通 Rust](tests/dialect/README.md) 起步，无需契约也能获得内存安全证明，通常无需手动证明。
- **经过验证的后端**：证明针对 MIR（编译器的中间表示），[后端的定理](compiler/backend/refinement/README.md)把它们一直带到可执行文件（对没有外部代码的程序）。前端把源码降级为 MIR，除调用 AnTT 之外已被证明内存安全，但我们信任它的正确性。
- **自举**：编译器用 Rattle 编写，并[从 AnTT 自举](#自举)。

## 自举

Rattle 编译器用 Rattle 编写，所以需要别的东西先编译它。我们用 AnTT 来做这件事，这意味着你可以[从源码构建整条工具链](#从源码构建)，而无需预编译的 Rattle 二进制。

1. **构建 AnTT**：Cargo 构建 AnTT，它既能检查证明也能运行程序。目前信任 AnTT 的 Rust 生产实现。
2. **构建第一个编译器**：AnTT 运行一个本身用 AnTT 编写的小型 Rattle 编译器，它带有参考前端和一个简单、经过验证的后端。它把真正编译器的源码编译成可执行文件。
3. **自举**：编译器随后多次重建自身，最后是两个必须逐字节匹配的 O3 构建。

最终的 `rattle` 可执行文件并未经过验证，因为它静态链接了 AnTT，而我们构建时不检查证明。为了不把验证自己后端的责任交给它，我们还[用单独的 AnTT 重新检查这些证明](bootstrap/recheck/README.md)。每个阶段信任什么见[自举的 README](bootstrap/README.md)。

## 限制

Rattle 只支持 x86-64 Linux。语言与标准库[尚不完整](docs/GUIDE.md#what-is-missing)。

一个已验证程序仍可能因耗尽栈或堆而 abort，后端的定理允许在任何调用处发生栈溢出。[威胁模型](docs/THREAT_MODEL.md)列出了可信基座与已知漏洞。

## 快速开始

你需要带 AVX2 的 x86-64 Linux、16 GiB 内存、约 10 GB 磁盘、网络访问、gcc，以及安装为 `bazel` 的 [Bazelisk](https://bazel.build/install/bazelisk)。[从源码构建编译器](#从源码构建)需要四到六小时，还需要 rustup 与 32 GiB 内存；然后在本文件夹运行：

```sh
echo hello | bazel run //tests/programs/cat   # 证明一个复制输入的程序，并运行它
bazel test //tests/runner/stack:stack_test    # 运行一个 crate 的 #[test] 函数
```

首次构建会检查逻辑与标准库，在 12 核上约需 5 分钟。如何在你自己的 Bazel 模块里使用 Rattle，见 [`tests/outside`](tests/outside)。

## 不检查证明的构建

`rattle build --unproved` 跳过所有证明，是最快的迭代方式。Rattle 对这类构建不作任何保证，即使是安全代码也可能破坏内存。

```sh
bazel build --output_groups=code //library/{core,os,access,heap,global,alloc,std}
build/rattle build --unproved --crate-name bank --output build/bank \
    --library-crates core,os,access,heap,global,alloc,std \
    $(for c in core os access heap global alloc std; do echo $c=bazel-bin/library/$c/$c.rti; done) \
    bank=tests/first_programs/bank/src/main.rt,core,std
build/bank
```

## 从源码构建

自举编译器在 12 核、32 GiB 内存下需要四到六小时。你需要 [rustup](https://rustup.rs)、网络访问、Bash 4.4 或更高、GNU 命令行工具（coreutils 8.31 或更高），以及 `../x86-model` 里的 x86 模型。然后运行：

```sh
(cd ../antt && rustup target add x86_64-unknown-linux-musl)
./bootstrap.sh
```

这会先用 Cargo 构建 AnTT，用 AnTT 构建第一个编译器，然后让编译器自己重建自身四次，并检查最后两次构建逐字节匹配。结果在 `build/rattle`。一次健康的运行可能沉默一小时，并会打印一条关于某些函数未被编译的无害提示。修改编译器或逻辑后，运行 `./bootstrap.sh build/rattle` 从已有编译器重建，约需 45 分钟。

## 测试

测试运行未验证的程序，因此建议在沙箱中运行。在 12 核上分别约需 90 与 45 分钟，应允许 32 GiB 内存与 100 GB 磁盘。

```sh
bazel test --define checked=off //...              # 测试，以及逻辑、库与示例的证明
bazel test //compiler:proved //compiler:verdicts   # 编译器自身的证明
```

`rattle` 可执行文件自己检查这些证明，但它并未经过验证（链接了 AnTT 与 musl）。你可以[用单独的 AnTT 重新检查后端的证明](bootstrap/recheck/README.md)。

## 目录布局

| 文件夹 | 内容 |
|---|---|
| `compiler/` | 编译器，作为普通 Rattle crate |
| `library/` | `core`、`alloc`、`std` 与各分配器，连同它们的证明 |
| `logic/` | MIR 的语义与程序逻辑，作为 AnTT 库 |
| `bootstrap/`、`reference/` | 用 AnTT 编写的后端与前端，用于自举编译器 |
| `examples/` | 更大的已验证程序，例如[一个编译器](examples/exprc/README.md)、[zlib](examples/zlib/README.md) 与[光线追踪器](examples/ray_tracer/README.md) |
| `tests/` | 编译器测试与[更小的已验证程序](tests/programs/README.md) |
| `docs/` | 指南、威胁模型，以及 [macros](docs/MACROS.md) 与手写证明的参考 |
| `tools/` | [格式化器](tools/format/README.md)、[追踪器](tools/tracer/README.md) 与其他工具 |
| `bazel/`、`antt/` | Bazel 规则与指向 AnTT 库的链接 |
| `third_party/` | 移植的代码，以及 Rattle 所基于项目的许可证 |

每个 crate 把规约放在 `specs/`，把证明放在 `proofs/`。Rattle 所基于的工作见 [RELATED_WORK.md](RELATED_WORK.md) 与 [NOTICE](NOTICE)。

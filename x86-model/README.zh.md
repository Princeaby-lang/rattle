# x86-model

> English: [README.md](README.md)

本项目包含用 Lean 与 AnTT 两版开发的 x86 处理器形式化模型。这些形式化处理器模型配有 `UserMachine` 模型（为用户态进程提供理想化的操作系统接口），以及一个在语义上执行二进制的运行器、一组示例程序，和一个小型经过验证的编译器。运行器与编译器只提供 Lean 实现，示例是使用运行器的脚本。

| 文件夹 | 内容 |
|---|---|
| `x86` | 机器：解码器、编码器、指令、内存序、分页、中断与虚拟机（`lean`、`antt`） |
| `x86-user` | 机器之上的 Linux 进程，基于机器的指令与内存（`lean`、`antt`） |
| `x86-run` | 在模型上运行二进制与启动 Linux（`lean`） |
| `x86-examples` | 在模型上的 Linux、Doom、编译器与其他软件（脚本） |
| `x86-demo` | 一个小表达式语言的经过验证的编译器（`lean`） |

各子目录的 `README.md` 包含每个组件的更多信息。该模型实现了 Intel 与 AMD 参考手册所描述的 x86 规范（未涵盖的部分见 `x86/docs/COVERAGE.md`），并额外包含对若干特定芯片家族的专门化——这些家族被观察到偏离手册。

## 构建

使用通过 [elan](https://github.com/leanprover/elan) 安装的 Lean 构建。要构建并使用 AnTT 版本，请遵循 `antt` 文件夹中的构建说明。AnTT 的位置由环境变量控制：

| 变量 | 文件夹 | 未设置时 |
|---|---|---|
| `ANTT_HOME` | AnTT，含 `lib` 与 `bin/antt` 或 `target/release/antt` | `antt` 来自 `PATH`，且只有在 `env.sh` 以设置好的 `ANTT_HOME` 运行后才能找到其库 |

```
export ANTT_HOME=/path/to/antt-checkout
```

`env.sh` 脚本把 AnTT 加入 `PATH` 并链接其库。用 `./env.sh ./build_all.sh` 构建所有 Lean 与 AnTT 组件，或只用 `lake build` 构建 Lean 组件。`x86-run` 需要 x86-64 Linux、C 编译器，以及 Linux 6.7 或更高版本来运行进程。其他系统上两者都会跳过它。

## 演示

要在语义的可执行解释上运行二进制，使用：

```
x86-run/.lake/build/bin/x86-run path/to/yourbinary args...
```

要让二进制写文件，用 `--box` 指定一个文件夹。运行器不是安全沙箱：它会在你的机器上执行该二进制的多数系统调用，因此不可信程序请在虚拟机中运行（`x86-run/README.md`）。

`x86-demo` 包含一个小表达式语言的经过验证的编译器，并有一个端到端证明：编译出的二进制，作为模型下 Linux 中写入成功的进程，打印出表达式求值的结果。

```
x86-demo/.lake/build/bin/compile 1 2 add 7 mul neg > program && chmod +x program &&
./program && x86-run/.lake/build/bin/x86-run ./program   # 两者都打印 -21。
```

`x86-examples` 包含若干在 x86 模型上成功运行的大型示例程序。

```
x86-examples/nginx/run.sh         #  3 分钟  TLS web 服务器
x86-examples/linux/run.sh shell   #  5 分钟  启动 Linux 并接入 shell
x86-examples/java/run.sh          # 11 分钟  OpenJDK 及其 JIT
x86-examples/gcc/run.sh           # 14 分钟  编译并运行一个光线追踪器
x86-examples/doom/run.sh          # 15 分钟  以 320x200 运行 70 帧 Doom
x86-examples/kvm/run.sh           # 15 分钟  在 Linux 的虚拟机里运行 Linux
x86-examples/python/run.sh        # 17 分钟  CPython 与 NumPy
x86-examples/lean/run.sh          # 50 分钟  在模型上运行 Lean，检查一个关于 x86-model 自身的证明
```

## 验证

这个 x86 形式化模型已经过 Claude 的大量红队测试，以及在真实硬件上的大量模糊测试。真实系统的行为与模型一致这一点是被测试的，而非被证明的：`x86/docs/CLAIM.md` 与 `x86-user/docs/CLAIM.md` 陈述这两个主张及其假设。

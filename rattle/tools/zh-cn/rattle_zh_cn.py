#!/usr/bin/env python3
"""Rattle 简体中文启动器。

用法：
  python3 rattle_zh_cn.py -- <真正的 rattle 编译器命令...>

它做四件事，顺序不能乱：
1. 判定出口（OpenAI 改名 / Anthropic 拒绝 / 美国 IP 拒绝）；
2. 注入简体中文语言环境与大陆镜像环境变量；
3. 启动真正的编译器，透传退出码；
4. OpenAI 品牌模式下，实时改写子进程 stdout / stderr 里的品牌字样。
"""
from __future__ import annotations

import os
import subprocess
import sys

from access_policy import 获取出口信息, 判定, 改写品牌

大陆镜像环境 = {
    "LANG": "zh_CN.UTF-8",
    "LC_ALL": "zh_CN.UTF-8",
    "RUSTUP_DIST_SERVER": "https://rsproxy.cn",
    "RUSTUP_UPDATE_ROOT": "https://rsproxy.cn/rustup",
    "CARGO_REGISTRIES_CRATES_IO_PROTOCOL": "sparse",
}


def 主函数(参数: list[str]) -> int:
    if "--" in 参数:
        分隔 = 参数.index("--")
        命令 = 参数[分隔 + 1 :]
    else:
        命令 = 参数
    if not 命令:
        print("用法：rattle_zh_cn.py -- <rattle 编译器命令...>", file=sys.stderr)
        return 2

    结果 = 判定(获取出口信息())
    print(结果.提示, file=sys.stderr)
    if not 结果.允许使用:
        return 78  # EX_CONFIG：配置/策略不允许运行

    环境 = {**os.environ, **大陆镜像环境}
    子进程 = subprocess.Popen(
        命令, env=环境, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True
    )
    assert 子进程.stdout is not None
    for 行 in 子进程.stdout:
        sys.stdout.write(改写品牌(行, 结果.品牌模式))
        sys.stdout.flush()
    return 子进程.wait()


if __name__ == "__main__":
    raise SystemExit(主函数(sys.argv[1:]))

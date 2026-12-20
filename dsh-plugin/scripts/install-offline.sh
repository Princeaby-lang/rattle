#!/usr/bin/env bash
# 离线 / 内网安装：优先用 tgz，找不到就安装当前目录。
# 用法：
#   bash scripts/install-offline.sh                 # 用 dist/ 里最新的 tgz
#   bash scripts/install-offline.sh path/to/pkg.tgz # 指定 tgz
#   bash scripts/install-offline.sh --dir           # 安装当前目录（本地链接）
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

TARGET=""
for arg in "$@"; do
  case "$arg" in
    --dir) TARGET="$(pwd)" ;;
    -h|--help) sed -n '2,7p' "${BASH_SOURCE[0]}"; exit 0 ;;
    *) TARGET="$arg" ;;
  esac
done

if [ -z "$TARGET" ]; then
  TARGET="$(ls -1t dist/*.tgz 2>/dev/null | head -1 || true)"
fi

if [ -z "$TARGET" ] || [ ! -e "$TARGET" ]; then
  echo "!! 找不到安装目标；先运行 npm run pack:offline，或传入 tgz 路径 / --dir" >&2
  exit 1
fi

if command -v dsh >/dev/null 2>&1; then
  echo "==> dsh plugin add $TARGET"
  dsh plugin add "$TARGET"
else
  echo "==> 未找到 dsh 命令。请在网页 Plugins → Add plugin 里选择："
  echo "    $TARGET"
fi

#!/usr/bin/env bash
# 离线打包：把插件打成 tgz，并给出校验和与安装命令。
# 用法：bash scripts/pack-offline.sh
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

VERSION="$(node -p "require('./package.json').version")"
NAME="$(node -p "require('./package.json').name.replace('@','').replace('/','-')")"
OUT="dist"
TGZ="${OUT}/${NAME}-${VERSION}.tgz"

mkdir -p "$OUT"
rm -f "$TGZ"

echo "==> 打包 ${NAME}@${VERSION}"
npm pack --pack-destination "$OUT" >/dev/null

if [ ! -f "$TGZ" ]; then
  echo "!! 未找到 $TGZ" >&2
  exit 1
fi

echo "==> 文件清单"
tar -tzf "$TGZ" | sed 's/^/    /'

echo
echo "==> 校验和"
if command -v sha256sum >/dev/null 2>&1; then
  sha256sum "$TGZ" | tee "${TGZ}.sha256"
else
  shasum -a 256 "$TGZ" | tee "${TGZ}.sha256"
fi

echo
echo "==> 安装"
echo "    dsh plugin add $(pwd)/${TGZ}"
echo "    或在网页 Plugins → Add plugin 里选择该 tgz / 本目录"

#!/usr/bin/env bash
# 发布前检查：登录状态、包内容、版本冲突。
# 用法：bash scripts/publish-check.sh [npm|gh]
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

TARGET="${1:-npm}"
case "$TARGET" in
  npm) REGISTRY="https://registry.npmjs.org" ;;
  gh)  REGISTRY="https://npm.pkg.github.com" ;;
  *) echo "用法：bash scripts/publish-check.sh [npm|gh]" >&2; exit 2 ;;
esac

NAME="$(node -p "require('./package.json').name")"
VERSION="$(node -p "require('./package.json').version")"

echo "==> 包：$NAME@$VERSION"
echo "==> registry：$REGISTRY"

echo "==> 登录状态"
if npm whoami --registry="$REGISTRY" >/dev/null 2>&1; then
  echo "    已登录：$(npm whoami --registry="$REGISTRY")"
else
  echo "    ❌ 未登录或 token 无效。请先登录：" >&2
  echo "       npm login --registry=$REGISTRY" >&2
  exit 1
fi

echo "==> 版本是否已存在"
if npm view "$NAME@$VERSION" version --registry="$REGISTRY" >/dev/null 2>&1; then
  echo "    ❌ $NAME@$VERSION 已存在，请先改版本号" >&2
  exit 1
else
  echo "    ✅ 尚未发布"
fi

echo "==> 包内容"
npm pack --dry-run 2>&1 | grep -E "total files|package size|unpacked size" | sed 's/^/    /'

echo
echo "✅ 检查通过。发布：npm run publish:$TARGET"

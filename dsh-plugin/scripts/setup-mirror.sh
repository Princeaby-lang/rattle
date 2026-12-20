#!/usr/bin/env bash
# 中国大陆镜像设置：把 npm registry 指向 npmmirror，或恢复官方源。
# 用法：
#   bash scripts/setup-mirror.sh          设置 npmmirror
#   bash scripts/setup-mirror.sh --reset  恢复 registry.npmjs.org
#   bash scripts/setup-mirror.sh --scope  同时把 @xiaohuangbo scope 指向 npmmirror
set -euo pipefail

MIRROR="https://registry.npmmirror.com"
OFFICIAL="https://registry.npmjs.org"
SCOPE="@xiaohuangbo"

mode="mirror"
for arg in "$@"; do
  case "$arg" in
    --reset) mode="reset" ;;
    --scope) mode="scope" ;;
    -h|--help)
      sed -n '2,8p' "${BASH_SOURCE[0]}"
      exit 0
      ;;
    *) echo "未知参数：$arg" >&2; exit 2 ;;
  esac
done

if [ "$mode" = "reset" ]; then
  npm config set registry "$OFFICIAL"
  npm config delete "${SCOPE}:registry" >/dev/null 2>&1 || true
  echo "已恢复官方 registry：$(npm config get registry)"
  exit 0
fi

npm config set registry "$MIRROR"
echo "已设置 registry：$(npm config get registry)"

if [ "$mode" = "scope" ]; then
  npm config set "${SCOPE}:registry" "$MIRROR"
  echo "已设置 ${SCOPE}:registry：$(npm config get "${SCOPE}:registry")"
fi

echo
echo "提示：npmmirror 是 npmjs 的镜像，发布仍应使用 npm run publish:npm。"

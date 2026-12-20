#!/bin/sh
# 中国大陆网络优化：只写当前用户配置，不改仓库文件，可重复执行。
set -eu

# Git：大仓库克隆优化（镜像地址由使用者按三网测速结果自行填入 RATTLE_GIT_MIRROR）
git config --global http.postBuffer 524288000
git config --global core.compression 0
if [ -n "${RATTLE_GIT_MIRROR:-}" ]; then
  git config --global url."$RATTLE_GIT_MIRROR".insteadOf "https://github.com/"
  echo "已设置 Git 镜像：$RATTLE_GIT_MIRROR"
else
  echo "未设置 RATTLE_GIT_MIRROR，跳过 Git 镜像改写（不擅自劫持 github.com）。"
fi

# Rust / Cargo 大陆镜像
mkdir -p "$HOME/.cargo"
if ! grep -q "rsproxy" "$HOME/.cargo/config.toml" 2>/dev/null; then
  cat >> "$HOME/.cargo/config.toml" << 'EOF'
[source.crates-io]
replace-with = "rsproxy-sparse"
[source.rsproxy-sparse]
registry = "sparse+https://rsproxy.cn/index/"
EOF
  echo "已写入 Cargo 大陆镜像配置。"
fi

echo "大陆网络优化完成。Bazel 依赖镜像请在 rattle/.bazelrc 中按三网测速结果配置，失败自动换源，不要写死单一境外源。"

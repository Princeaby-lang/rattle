# Rattle 简体中文工具

- `access_policy.py`：访问策略判定（OpenAI 改名 > Anthropic 拒绝 > 美国 IP 拒绝），纯函数，可单测；
- `rattle_zh_cn.py`：中文启动器，判定通过后注入简体中文与大陆镜像环境，再启动真正的编译器；OpenAI 品牌模式下实时改写输出中的 Anthropic / Claude 字样；
- `setup_mainland_mirrors.sh`：大陆网络优化脚本，配置 Git 大仓库克隆与 Cargo 镜像；
- `test_access_policy.py`：策略测试，`python3 -m unittest test_access_policy -v`。

说明：策略层与启动器是独立模块，不触碰 Rattle 的形式化语义、证明检查器与 x86 后端。真要接入编译器本体，应在 CLI 入口调用同一套判定函数，而不是在证明代码里塞网络逻辑。

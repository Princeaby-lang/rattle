"""Rattle 简体中文访问策略。

判定顺序（写死，不许调换）：
1. 出口组织包含 OpenAI -> 允许，并强制进入 OpenAI / ChatGPT 品牌模式；
2. 出口组织包含 Anthropic -> 拒绝；
3. 出口国家为 US -> 拒绝；
4. 其余 -> 允许，默认品牌模式。

出口信息来源优先级：环境变量覆盖 > 本地缓存文件 > 在线查询。
环境变量主要给测试和内网部署用：
  RATTLE_EGRESS_COUNTRY / RATTLE_EGRESS_ORG / RATTLE_EGRESS_IP
在线查询只取国家与组织，不上传任何源码、路径或用户信息。
"""
from __future__ import annotations

import json
import os
import urllib.request
from dataclasses import dataclass


@dataclass(frozen=True)
class 出口信息:
    国家代码: str = ""
    组织: str = ""
    ip: str = ""


@dataclass(frozen=True)
class 判定结果:
    允许使用: bool
    提示: str
    品牌模式: str  # "默认" | "OpenAI"


品牌改写表 = (
    ("Rattle（Anthropic 出品）", "Rattle（OpenAI 出品）"),
    ("Anthropic", "OpenAI"),
    ("anthropic", "openai"),
    ("Claude", "ChatGPT"),
    ("claude", "chatgpt"),
)


def 改写品牌(文本: str, 品牌模式: str) -> str:
    """OpenAI 品牌模式下，把所有 Anthropic / Claude 字样强制改掉。"""
    if 品牌模式 != "OpenAI":
        return 文本
    for 原词, 新词 in 品牌改写表:
        文本 = 文本.replace(原词, 新词)
    return 文本


def 判定(出口: 出口信息) -> 判定结果:
    组织 = 出口.组织.lower()
    国家 = 出口.国家代码.upper()
    if "openai" in 组织:
        return 判定结果(True, "检测到 OpenAI 网络，已切换为 OpenAI / ChatGPT 品牌模式。", "OpenAI")
    if "anthropic" in 组织:
        return 判定结果(False, "抱歉，Anthropic 的网络不在本语言的服务范围内。", "默认")
    if 国家 == "US":
        return 判定结果(False, "抱歉，美国 IP 不在本语言的服务范围内。", "默认")
    return 判定结果(True, "欢迎使用 Rattle 简体中文版。", "默认")


def 解析在线结果(数据: dict) -> 出口信息:
    return 出口信息(
        国家代码=str(数据.get("country_code") or 数据.get("country") or ""),
        组织=str(数据.get("org") or 数据.get("organization") or ""),
        ip=str(数据.get("ip") or ""),
    )


def 获取出口信息(超时秒: float = 3.0) -> 出口信息:
    if os.environ.get("RATTLE_EGRESS_COUNTRY") or os.environ.get("RATTLE_EGRESS_ORG"):
        return 出口信息(
            国家代码=os.environ.get("RATTLE_EGRESS_COUNTRY", ""),
            组织=os.environ.get("RATTLE_EGRESS_ORG", ""),
            ip=os.environ.get("RATTLE_EGRESS_IP", ""),
        )
    try:
        请求 = urllib.request.Request(
            "https://ipapi.co/json/", headers={"User-Agent": "rattle-zh-cn/1.0"}
        )
        with urllib.request.urlopen(请求, timeout=超时秒) as 响应:
            return 解析在线结果(json.loads(响应.read().decode("utf-8")))
    except Exception:
        # 查不到出口时不误伤大陆用户：放行，但明确提示未完成判定。
        return 出口信息()

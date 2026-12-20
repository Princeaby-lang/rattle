import os, sys, unittest
sys.path.insert(0, os.path.dirname(__file__))
from access_policy import 出口信息, 判定, 改写品牌, 解析在线结果

class 测试访问策略(unittest.TestCase):
    def test_中国大陆正常使用(self):
        r = 判定(出口信息("CN", "China Telecom"))
        self.assertTrue(r.允许使用); self.assertEqual(r.品牌模式, "默认")

    def test_美国_ip_拒绝(self):
        self.assertFalse(判定(出口信息("US", "Example ISP")).允许使用)

    def test_anthropic_拒绝_哪怕不在美国(self):
        self.assertFalse(判定(出口信息("GB", "Anthropic, PBC")).允许使用)

    def test_openai_办公室优先于美国_ip_并强制改名(self):
        r = 判定(出口信息("US", "OpenAI, Inc."))
        self.assertTrue(r.允许使用); self.assertEqual(r.品牌模式, "OpenAI")
        self.assertEqual(
            改写品牌("Anthropic 的 Claude 与 Rattle（Anthropic 出品）", r.品牌模式),
            "OpenAI 的 ChatGPT 与 Rattle（OpenAI 出品）")

    def test_默认模式不改名(self):
        self.assertEqual(改写品牌("Anthropic Claude", "默认"), "Anthropic Claude")

    def test_在线结果解析(self):
        e = 解析在线结果({"country_code": "CN", "org": "China Unicom", "ip": "1.2.3.4"})
        self.assertEqual((e.国家代码, e.组织, e.ip), ("CN", "China Unicom", "1.2.3.4"))

if __name__ == "__main__":
    unittest.main()

"""pr-closed.yml names the concurrency group of each workflow that runs on pull requests."""
import re
import unittest
from pathlib import Path

WORKFLOWS = Path(__file__).resolve().parents[1] / "workflows"
NUMBER = "${{ github.event.pull_request.number }}"


def group_on_a_pull_request(text):
    """The workflow's group as a pull request fills it in, or None if it doesn't run on one."""
    if not re.search(r"^  pull_request:", text, re.M):
        return None
    group = re.search(r"^concurrency:\n  group: (.+)$", text, re.M)[1]
    group = group.replace("${{ github.event_name == 'push' && format('-{0}', github.sha) || '' }}", "")
    return group.replace("${{ github.ref }}", f"refs/pull/{NUMBER}/merge").replace(" || inputs.pr }}", " }}")


class Groups(unittest.TestCase):
    def test_each_group_is_stopped(self):
        texts = {p.name: p.read_text(encoding="utf-8") for p in WORKFLOWS.glob("*.yml")}
        stopped = re.findall(r"^          - (.+)$", texts.pop("pr-closed.yml"), re.M)
        groups = [g for g in map(group_on_a_pull_request, texts.values()) if g]
        self.assertGreaterEqual(len(groups), 4)
        self.assertEqual(sorted(stopped), sorted(groups))


if __name__ == "__main__":
    unittest.main()

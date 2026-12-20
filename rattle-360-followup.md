# fix(git): Tibo said to merge input boxes. Who merged the kid’s parents?

In **Anthropic’s Rattle repo**, [PR #360](https://github.com/anthropics/rattle/pull/360) put its “single-ball invariant” to the test on Dario’s prediction.

```diff
- AI would soon write 90% of all code.
+ AI would son write 90% of all code.
```

Two balls (`oo`) became one (`o`). And just like that, the **One-Ball King** had a `son`. 👑

Meanwhile at **OpenAI**, [Tibo joked about merging every input box in the universe](https://x.com/thsottiaux/status/2133437198343274887). [Someone in the replies](https://x.com/SINWTIL/status/2133462032636854740) suggested merging Mom and Dad into a single-parent family.

Git already ships that feature. It’s called **Squash and merge**.

I tried both merge strategies locally on the same `soon` → `son` change.

| Merge strategy | File contents | Parents of the resulting commit |
| --- | --- | ---: |
| Create a merge commit | `son` | 2 |
| Squash and merge | `son` | 1 |

`git diff` says the two trees are identical.

> “Wrong tree. Check the *family* tree.” — `son`

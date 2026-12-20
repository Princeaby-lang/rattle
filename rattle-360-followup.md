# fix(git): #360 turned `soon` into `son`. Please don’t squash him.

In the [Development Efficiency section of #360](https://github.com/anthropics/rattle/pull/360), Dario’s prediction got a little ahead of schedule.

```diff
- AI would soon write 90% of all code.
+ AI would son write 90% of all code.
```

We lost an `o` and gained a `son`.

Tibo, hold off on **Squash and merge**. I tested both merge strategies locally.

| Merge strategy | File contents | Number of `o`s | Parents |
| --- | --- | ---: | ---: |
| Create a merge commit | `son` | 1 | 2 |
| Squash and merge | `son` | 1 | 1 |

`git diff` says the trees are identical.

The kid says to check the family tree.

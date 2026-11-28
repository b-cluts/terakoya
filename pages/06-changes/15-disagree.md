+++
title = "When you and a classmate disagree"
summary = "You both changed the same line. Fetching, the conflict that follows, and pushing what you settle on."
+++

The last page had a happy ending because you and Yuki wrote different
poems in different files. This page puts together everything since the
tenth: you have both changed **the same line of the same poem**, at the
same time, without knowing.

Nobody did anything wrong. Two people worked on one thing. It is the most
ordinary event in shared work, and you already have every tool for it:
fetch, rebase, read the markers, mend, push.

::: tehon
The pond poem is on the shelf, and on your desk. Yuki thinks its last line
is too plain. So do you.

Give it your own ending. Open `nano pond.txt`, change the last line to
something of yours, and then:

```text
jj describe -m "a louder ending"
jj bookmark move main --to @
jj git push
```

jj refuses, as it did on the last page: the shelf has moved. Fetch:

```text
jj git fetch
```

The picture shows a fork. On one side is your ending. On the other is a
change by Yuki, *a deeper ending*. Both stand on the pond poem, and both
changed its last line.
:::

<tera-term name="disagree"></tera-term>

::: copy
Do all that. Then set your change on top of hers, as before:

```text
jj rebase -s @ -o main@origin
```

This time jj reports a conflict. Read it:

```text
cat pond.txt
```

After `+++++++` is the line as Yuki left it. After `%%%%%%%` is what you
did: took away the old line and put yours.

Try to push it as it is:

```text
jj git push
```

jj will not: `Won't push bookmark main: commit ... has conflicts`. An
unsettled question does not leave your desk.

Settle it. Open `nano pond.txt`, delete every marker line, and leave one
last line. Then:

```text
jj st
jj git push
```

It goes. The shelf has the poem with the ending you chose, standing on
Yuki's change, with both your names in its history.
:::

::: vary
Which ending should win? That is not jj's question, and not really yours
alone. Press **Begin afresh** and do it again, and this time write a last
line that keeps something of both: hers was `a deep, slow sound`.

When a change has several conflicted files, this lists them:

```text
jj resolve --list
```

Run it once while the conflict is there, and once after you have mended
it.
:::

::: master
The machine could tell that you disagreed. It could not tell who was
right, and it did not pretend to. It kept both, showed you both, and
waited. When the same thing happens between you and a real classmate, talk
to them before you choose.
:::

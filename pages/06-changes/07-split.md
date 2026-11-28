+++
title = "Splitting a change"
summary = "One change that holds two things, made into two: jj split."
+++

The rule on the third page was one thing to a change. Sooner or later you
break it. You are writing, the work goes well, you forget `jj new`, and you
look up to find two poems in a single change.

`jj squash` folded two changes into one. `jj split` is the other way about:
it takes **one change and makes two**.

It needs to know which part goes where. The plain way to say so is to name
the files that belong in the **first** of the two. Everything else stays
behind in the second.

::: tehon
On this desk the change you are standing in is called *two poems at once*,
and it is. Ask jj:

```text
jj st
```

Two files were added: `crow.txt` and `snow.txt`. Split the crow poem out
into a change of its own, and name it in the same stroke:

```text
jj split crow.txt -m "the crow poem"
```

jj answers with two lines, one for each half:

```text
Selected changes : ... the crow poem
Remaining changes: ... two poems at once
```

Look at the picture. Where there was one change there are two. The lower
one holds the crow poem. You are standing in the upper one, which holds the
snow poem and still has the old name. Put that right:

```text
jj describe -m "the snow poem"
```
:::

<tera-term name="split"></tera-term>

::: copy
Do it: `jj st`, then the split, then the new description.

Check each half holds what it should. `jj diff` shows the change you stand
in, and `jj diff -r @-` the one below:

```text
jj diff
jj diff -r @-
```
:::

::: vary
Press **Begin afresh**, and split again without `-m`:

```text
jj split crow.txt
```

This time jj opens the editor and asks for **both** descriptions at once,
in one file. Each has a line above it beginning `JJ: describe`. The first
is for the part you picked out, the second for what remains. Both start as
*two poems at once*. Change each to say which poem it is, and leave every
line that begins with `JJ:` alone. Then Ctrl+O, Enter, Ctrl+X.

You can split a change you are not standing in, too, with `-r` and its
letters, exactly as on the other commands.

If you run `jj split` and name no file at all, jj opens a chooser that
fills the window, with a list of files to tick. It can split a single file
between two changes, line by line. That is for another day. Press **q** to
leave it, and nothing is changed.
:::

::: master
Splitting is tidying after the fact. It is better still to step on with
`jj new` when one thing is done. But nobody always remembers, and now it
does not matter when you forget.
:::

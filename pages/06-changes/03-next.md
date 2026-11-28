+++
title = "One change after another"
summary = "Finishing a change and stepping on to the next: jj new."
+++

A history is a row of changes. You have filled one. To make a row you need
to step on from a finished change to a fresh one, and the word for that is
`jj new`.

`jj new` makes a new, empty change **on top of** the one you are standing
in, and moves you into it. The change you left stays exactly as it was, and
from now on your work goes into the new one.

::: tehon
The rhythm of working with jj is three beats:

1. **Do the work.** Write the file.
2. **Say what it was.** `jj describe -m "..."`
3. **Step on.** `jj new`

Then the same again. Each time round leaves one finished, named change
behind you.
:::

<tera-term name="next"></tera-term>

::: copy
The desk holds one poem, `pond.txt`, in a change of its own. You are
standing in an empty change above it.

Write a second poem. Open a new file:

```text
nano crow.txt
```

and type these three lines (or three of your own), then Ctrl+O, Enter,
Ctrl+X:

```text
on a bare branch
a crow has settled
autumn evening
```

Say what the change is, and step on:

```text
jj describe -m "the crow poem"
jj new
```

Look at the picture. *The crow poem* is no longer where you are standing.
You are in a new empty change above it.
:::

::: vary
Go round once more with a third poem in a file called `snow.txt`, and
describe that change too.

This time try the beats in another order. You may name a change **before**
you fill it:

```text
jj new -m "the snow poem"
```

makes the new change and describes it in one stroke. Then write the file.
Some people like to say what they are about to do, and then do it.
:::

::: master
One poem to a change. When a change holds one thing, its description can
say what that thing is, and later you can find it, look at it, or take it
out, by itself.
:::

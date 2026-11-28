+++
title = "When two changes disagree"
summary = "A conflict: two changes to the same line. jj records it and lets you mend it in your own time."
+++

Two changes, on two sides of a fork, have each altered **the same line**.
Now you rebase one onto the other. Which version of the line is right?

jj cannot know. That is a **conflict**. It is not an error, and nothing is
broken. It is jj saying: here is a question only you can answer.

What jj does about it is unusual, and kind. It does not stop and refuse to
go on. It **records the conflict in the change** and carries on. The change
is marked, and it waits there until you settle the matter.

::: tehon
On this desk the pond poem has two endings. On the main row, a change
called *a quieter ending* made the last line `a small sound`. On a side
line, *a louder ending* made it `SPLASH`. You are standing in the louder
one.

Set it on top of the quieter one:

```text
jj rebase -s @ -o xx
```

with the quieter ending's letters. jj does it, and tells you that a
conflict has appeared. In `jj log` your change now has the word
`(conflict)` beside it, and the picture labels it too.

Look at the file:

```text
cat pond.txt
```

The first two lines are as they were. Where the last line should be, jj
has written both sides, between marker lines:

```text
<<<<<<< conflict 1 of 1
+++++++ ... "a quieter ending" (rebase destination)
a small sound
%%%%%%% diff from: ... "the pond poem" ...
\\\\\\\        to: ... "a louder ending" (rebased revision)
-the sound of water
+SPLASH
>>>>>>> conflict 1 of 1 ends
```

Read it as two statements. After `+++++++`: the change you landed on says
the line is `a small sound`. After `%%%%%%%`: your change took away `the
sound of water` and put `SPLASH`.
:::

<tera-term name="conflict"></tera-term>

::: copy
Do the rebase and read the file.

Now settle it. Open `nano pond.txt` and make the file say what the poem
should say. Delete **every** marker line, from `<<<<<<<` to `>>>>>>>`, and
leave one last line of your choosing: the quiet one, the loud one, or a
line that is both.

Then let jj see:

```text
jj st
```

The warning is gone, and so is the word `(conflict)`. There was no special command to
declare the conflict mended. The file no longer has the markers in it, so
there is no longer a conflict.
:::

::: vary
Press **Begin afresh** and do it again, but this time do **not** mend it at
once. After the rebase, run `jj new` and write another poem in a new file,
describe it, and look at the picture.

You could carry on working above a conflict. The change below you now has
`×` for its mark in `jj log`, and the one you stand in is marked as
conflicted too, since it stands on an unsettled line. Now go
back and settle it: `jj edit` the *louder ending* change, mend `pond.txt`
there, and `jj st`. Every mark above clears at once.
:::

::: master
A conflict is the machine asking, not the machine angry. Read both sides
calmly, decide what the line should be, and write that.
:::

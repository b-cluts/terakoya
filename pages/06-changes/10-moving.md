+++
title = "Moving a change"
summary = "Taking a change from one place in the history and setting it on another: jj rebase."
+++

On the fifth page the row forked: two changes standing on the same one,
side by side. That is the right shape while two pieces of work are going
on. When one of them is done, you want a single row again.

`jj rebase` picks a change up and sets it down on top of another. *Base* is
the word for what a change stands on, so to re-base is to give it a new
footing.

It needs to be told two things:

- **what to move**, after `-s` (for *source*): a change, and with it
  everything that stands on top of it;
- **where to put it**, after `-o` (for *onto*).

::: tehon
The desk has a main row of three poems, pond, crow and snow. Off to one
side, standing on the pond poem, is a fourth: the moon poem. You are
standing in it.

Read the picture, or `jj log`, until you can see the fork.

Move the change you are standing in onto the top of the main row, which is
the snow poem's change:

```text
jj rebase -s @ -o sq
```

with the snow poem's letters. The fork closes. There is one row, and the
moon poem is at the top of it.
:::

<tera-term name="moving"></tera-term>

::: copy
Do it. Then run `ls`.

Before the move there were two poems in your folder, the pond and the moon,
because the moon poem's change stood on the pond poem's alone. Now there are
four. You are standing on all of them.
:::

::: vary
`jj undo` puts the fork back. Do that, and then move the moon poem
somewhere else: onto the **crow** poem's change, in the middle.

Look at the picture. The fork is still there, but it has moved up a step:
the moon and the snow now both stand on the crow.

Then `jj undo` once more and close the fork properly, as in the copy.
:::

::: master
These four poems are in four different files, so they could be set in any
order without trouble. The next page is about what happens when two changes
have altered the same line.
:::

+++
title = "Tidying"
summary = "Folding one change into another with jj squash, and throwing one away with jj abandon."
+++

A history is something other people read, and you yourself, later. It is
worth leaving in good order. Two commands do most of the tidying.

## Folding in

You finish a change, step on, and then spot a small thing you got wrong in
it. You mend it, and now the mending sits in a change of its own, with
nothing to say for itself.

`jj squash` takes what is in the change you are standing in and **folds it
into the change below**. The two become one, and you are left standing in
an empty change again.

## Throwing away

`jj abandon` removes a change from the history. Whatever stood on top of it
is set on what was below it. The files that change added are gone from
everything above.

::: tehon
On this desk the crow poem's change has a slip in it: `setled`. The change
you are standing in holds the mending, and nothing else. Ask jj:

```text
jj diff
```

It shows the one word put right. That belongs with the poem, not in a
change of its own:

```text
jj squash
```

Look at the picture. The change you stand in is empty again, and the crow
poem's change now has the word spelled rightly.
:::

<tera-term name="tidy"></tera-term>

::: copy
Run `jj diff` to see the mending, then `jj squash` to fold it in.

Check it took. `@-` is the crow poem's change:

```text
jj file show -r @- crow.txt
```
:::

::: vary
Lower in the row is a change called *scribbles*. It added a file,
`junk.txt`, that is no poem at all. Run `ls` and you will see it.

Throw the change away, using its coloured letters:

```text
jj abandon kk
```

Run `ls` again. `junk.txt` is gone, though you never deleted it: the change
that brought it is no longer part of the history you are standing on.
:::

::: master
Fold in what belongs together. Throw away what should never have been kept.
What is left reads as a list of things done, one to a line.
:::

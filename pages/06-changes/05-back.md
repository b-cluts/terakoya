+++
title = "Going back"
summary = "Mending an old change with jj edit, and starting a second line of work."
+++

You find a mistake in something you finished three changes ago. In many
tools that is a nuisance. In jj you walk back to the change, mend it there,
and walk forward again.

`jj edit` moves you **into** an existing change. While you stand in it,
whatever you do to the files becomes part of *that* change, as if you had
never left.

::: tehon
The first poem on this desk has a slip in it: `a frog jmups in`. It is in
the oldest change, and two more poems have been written since.

Step into the old change, using its coloured letters:

```text
jj edit qp
```

Look at the picture: `@` has moved down the row. Now mend the line in
`nano pond.txt`, and let jj see it:

```text
jj st
```

Among what jj answers is this line:

```text
Rebased 2 descendant commits onto updated working copy.
```

The two later changes stood on top of the one you mended. jj has quietly
set them on top of the mended one instead. Nothing above was lost, and the
slip is gone from all of them.
:::

<tera-term name="back"></tera-term>

::: copy
Do it: `jj edit` the pond poem's change, mend `jmups` to `jumps` in nano,
then `jj st`.

Now come back up. Do not `jj edit` the top change, or your next work would
go into the snow poem. Start a new change on top of it:

```text
jj new sq
```

with the snow poem's letters. `jj new` followed by a change means "a new
change on top of **that** one", wherever you happen to be standing.
:::

::: vary
A row need not stay a single row. Start a new change on top of the **crow**
poem, which is in the middle:

```text
jj new yo
```

Look at the picture, and at `jj log`. The line has forked. The snow poem is
on one side and your new change on the other, and both stand on the crow
poem. Nothing is wrong: this is how two pieces of work that do not depend
on each other are kept apart. Later pages bring such lines back together.
:::

::: master
You never told jj to "save" the mended line, and you never moved the later
changes yourself. You stood in the change, did the work, and jj kept
everything above it in step.
:::

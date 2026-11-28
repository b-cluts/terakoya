+++
title = "Bookmarks, and sending your work"
summary = "Putting a name on a change, and sending the history to another place: jj git push."
+++

So far the whole history has lived in one folder. Real work is kept in a
second place as well: somewhere others can fetch it from, and where it is
safe if your own machine is lost. Sending it there is called **pushing**.

## A bookmark

You do not push "everything". You push **up to a named point**. The name is
a **bookmark**: a label you put on one change, as you would put a slip of
paper in a book.

A change's id is jj's name for it. A bookmark is **your** name for it, and
unlike an id you can move it: when the work goes on, you slide the bookmark
up to the newest finished change.

By long custom the bookmark for the main line of work is called `main`.

## Where it goes

The place you push to is a **remote**. This desk has one already set up,
called `origin`: a shelf in your own room that stands in for the school's.
The pushing goes through a program called **git**, an older version-control
tool whose way of storing history jj shares. That is why the command begins
`jj git`.

::: tehon
The desk holds two poems, and you stand in an empty change above them. Put
the bookmark on the crow poem's change, which is `@-`:

```text
jj bookmark create main -r @-
```

The picture shows the label. Now send everything up to it:

```text
jj git push --bookmark main
```

jj lists what it is sending and adds the bookmark at the far end.

Look at the picture once more. The two poems' marks have changed from `○`
to `◆`. A change that has been pushed is **fixed**: others may have it now,
so jj will no longer let you alter it by accident.
:::

<tera-term name="sending"></tera-term>

::: copy
Create the bookmark on `@-` and push it, as above.
:::

::: vary
Carry the work on, and push again. In the change you are standing in, write
a third poem in `snow.txt` and describe it. Then slide the bookmark up to
it and push:

```text
jj bookmark move main --to @
jj git push
```

Two things to notice.

jj would have **refused** to push a change with no description. Nothing
unnamed leaves your desk.

And after the push you are standing in a fresh empty change. The one you
were in has just been fixed, so jj stepped you on, ready for what comes
next.
:::

::: master
A bookmark does not move by itself. When you make new changes above it, it
stays where you put it until you move it. So the habit is: finish, move the
bookmark, push.
:::

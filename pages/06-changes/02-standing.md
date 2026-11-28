+++
title = "The change you are standing in"
summary = "With jj you are always inside a change. Seeing it, adding to it, and saying what it is."
+++

On the last page you read a history that someone else had made. Now you
make one.

The terminal on this page is the same real one. If it gets into a muddle,
**Begin afresh** sets the desk out again as it was.

## You are always in a change

Here is the one idea to hold on to. With jj, **you are always standing in a
change**. There is no moment when your work is "not saved yet". Whatever you
do to the files becomes part of the change you are standing in.

::: tehon
The desk below has been set out with a poem that someone began. Open the
terminal and ask jj where you are:

```text
jj log
```

jj draws the changes with the newest at the top. Read it from the bottom:

- `◆` is the **root**, the empty beginning that every history has.
- `○` above it is a change someone made. It says *the first two lines*.
- `@` at the top is **where you are standing**. It says *(empty)*, because
  nothing has been done in it yet, and *(no description set)*, because
  nobody has said what it is for.

The picture beside the terminal shows the same three, and it follows along
as you work.
:::

<tera-term name="standing"></tera-term>

::: copy
The poem wants its last line. Open it in the editor:

```text
nano poem.txt
```

Move down below the second line and type `the sound of water`. Then press
**Ctrl+O** and **Enter** to write the file, and **Ctrl+X** to leave. (The
bottom of nano's screen lists these. `^O` is its way of writing Ctrl+O.)

Now ask jj what it sees:

```text
jj st
```

It answers that `poem.txt` was modified, in the change you are standing in.
You did not have to tell jj to notice. It looks each time you speak to it.

Last, say what this change is:

```text
jj describe -m "the last line"
```

Run `jj log` once more. The change at the top is no longer empty, and it has
a name.
:::

::: vary
Run `jj describe` again with different words between the quotes. Then look
at `jj log`. The description changed, and nothing else did: describing a
change again replaces what was said before. A description is never final.

Then try `jj describe` with no `-m` at all. jj opens the editor for you to
write the description there. Write it, then Ctrl+O, Enter, Ctrl+X as before.
:::

::: master
Notice what you did not do. You did not "save" anything into jj, and you did
not have to remember to. You changed a file, and the change you were standing
in simply had it.
:::

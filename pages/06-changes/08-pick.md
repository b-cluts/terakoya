+++
title = "Splitting a file, line by line"
summary = "When two pieces of work are in the same file: the chooser, where you tick the lines that go together."
+++

On the last page the two poems were in two files, so you could split the
change by naming a file. Often it is not so neat. You mend a spelling near
the top of a file, write something new at the bottom, and both are in one
change **in the same file**.

`jj split` with no file named opens a **chooser**. It fills the window,
lists everything the change did, and lets you tick the parts that belong in
the first of the two changes. What you leave unticked stays for the second.

## Finding your way in the chooser

The chooser is a little program of its own, and it listens to single keys:

| Key | What it does |
|---|---|
| **f** | unfold the file, to show the pieces inside it |
| **↓** and **↑** | move down and up |
| **Space** | tick, or untick, what you are on |
| **c** | confirm: make the split |
| **q** | leave without changing anything |

The round brackets `( )` show where you are. A piece that is ticked shows
`●`.

Do **not** press `?`. It should bring up help, but in a window this size
this version of jj falls over instead. Nothing is harmed, and you are back
at the prompt, but the chooser is gone and you must start it again.

::: tehon
On this desk one file, `poems.txt`, holds two poems. The change you stand
in did two things to it: mended `jmups` to `jumps` in the first poem, and
added a third poem at the end. See both:

```text
jj diff
```

Now open the chooser:

```text
jj split
```

At first there is a single line, `poems.txt`. Press **f**. The file unfolds
into two **sections**, one for each place the change touched it: Section
1/2 is the mended word, Section 2/2 is the new poem.

Press **↓** once, to move onto Section 1/2, and **Space** to tick it. Its
lines show `●`. Leave Section 2/2 alone.

Press **c**. The chooser closes, and the editor opens to ask for the two
descriptions, as on the last page. Leave it with Ctrl+X for now.
:::

<tera-term name="pick"></tera-term>

::: copy
Do it: `jj diff`, then `jj split`, **f**, **↓**, **Space**, **c**, and
Ctrl+X to leave the editor.

Look at the picture: two changes where there was one, both still called
*two things at once*. Name them. You can describe a change you are not
standing in with `-r`:

```text
jj describe -r @- -m "mend the spelling"
jj describe -m "a third poem"
```

Check each half with `jj diff -r @-` and `jj diff`.
:::

::: vary
Press **Begin afresh**. Open the chooser again and look closer before you
tick anything. With the file unfolded, keep pressing **↓**: you can move
onto a single line inside a section, and tick just that line. Tick only
some lines of the new poem, press **c**, and see with `jj diff -r @-` what
landed in the first change.

Then `jj undo`, and it never happened.

The same chooser opens for `jj squash -i`, to fold only part of a change
into the one below.
:::

::: master
You are not expected to work so tidily that this is never needed. You are
expected to notice afterwards, and to know that the tool can take your work
apart along any line you choose.
:::

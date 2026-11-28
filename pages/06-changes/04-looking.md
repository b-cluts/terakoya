+++
title = "Looking back"
summary = "Reading old changes: jj show, jj diff, and a file as it once was."
+++

The reason to keep history is to look at it. This page changes nothing. It
is three ways of looking.

## Naming a change

To look at a change you must say which one. There are two ways.

**By its id.** Each change has an id of jumbled letters. In `jj log`, and in
the picture beside the terminal, the first letter or two are in colour.
Those are enough: if a change's id begins with a coloured `qp`, you may call
it `qp`.

**By where it stands.** `@` is the change you are standing in. `@-` is the
one below it, its **parent**. `@--` is the one below that.

::: tehon
The desk holds three poems in three changes, and you are standing in an
empty change above them.

**A change, whole.** `jj show` prints who made a change, when, what they
said about it, and what it did to the files:

```text
jj show @-
```

**Only what it did.** `jj diff -r` leaves out the heading and prints what
the change did to the files, line by line. Each line has its number in
front, and what was added is in green:

```text
jj diff -r @--
```

**A file, as it was then.** `jj file show -r` prints one file as it stood
in a change, however much it has altered since:

```text
jj file show -r @- snow.txt
```
:::

<tera-term name="looking"></tera-term>

::: copy
Run each of the three. Use `@-` and `@--` as above the first time.

If what jj prints is longer than the window, it stops at the bottom of the
screen and waits. Press **Space** for more, and **q** to leave.
:::

::: vary
Now do the same by id. Run `jj log`, pick the change that says *the pond
poem*, and show it using its coloured letters in place of `@-`:

```text
jj show qp
```

(with your letters, not `qp`). Then try `jj show` with nothing after it. It
shows the change you are standing in, which is empty, so there is little to
see.
:::

::: master
`r` in `-r` is for *revision*, an older word for a change. You will meet
`-r` on many commands. It always means "this one, not the one I am standing
in".
:::

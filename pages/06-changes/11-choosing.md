+++
title = "Saying which changes"
summary = "A small language for picking out changes: by where they stand, what they say, what they touch, and who made them."
+++

So far you have named one change at a time: by its letters, by `@` and
`@-`, or by a bookmark such as `main`. Every command that takes `-r` will
also take a **description of a set** of changes, written in a small
language of its own. jj calls such a description a *revset*.

It is worth a page, because the same words work on every command. Here they
are tried on `jj log -r`, which only looks.

## Why `jj log` does not show everything

Plain `jj log` shows your own unfinished work and what it stands on. Older
changes that have been pushed are left out, and a `~` marks where the row
goes on unseen. To see everything there is:

```text
jj log -r 'all()'
```

Put the description in **single quotes**. It often has brackets and marks
in it that the shell would otherwise take for its own.

## The words

**By where they stand.** Two dots joined to a name mean "and onward":

| You write | It means |
|---|---|
| `::main` | `main` and everything that led up to it |
| `main::` | `main` and everything built on it |
| `main..@` | what you have that `main` does not |

**By what they are.**

| You write | It means |
|---|---|
| `description(substring:"poem")` | changes whose description has *poem* in it |
| `files("crow.txt")` | changes that touched that file |
| `author(substring:"Yuki")` | changes made by Yuki |
| `mine()` | changes made by you |
| `heads(all())` | the tips: changes with nothing built on them |

**Joined together.** `&` is *and*, `|` is *or*, `~` is *not*:

| You write | It means |
|---|---|
| `mine() & files("pond.txt")` | yours, **and** touching that file |
| `files("moon.txt") \| files("snow.txt")` | touching either one |
| `main:: & ~mine()` | built on `main`, and **not** yours |

::: tehon
This desk has more on it than any before: two poems already pushed to the
shelf, a poem by your classmate Yuki with one of yours on top of it, and a
draft off to one side. Read the picture first.

Then ask for the pushed work, which plain `jj log` cuts short:

```text
jj log -r '::main'
```

and for the one change that touched a certain file:

```text
jj log -r 'files("crow.txt")'
```
:::

<tera-term name="choosing"></tera-term>

::: copy
Run those two. Then find the change that is not yours:

```text
jj log -r 'author(substring:"Yuki")'
```

Each time, compare what jj lists with the picture, which always shows
everything.
:::

::: vary
Join two questions. Which changes built on `main` do **not** have the word
*poem* in their description?

```text
jj log -r 'main:: & ~description(substring:"poem")'
```

It finds the draft, and the empty change you are standing in.

Now make up two of your own from the tables above. Try `heads(all())`. Try
`mine() & description(substring:"poem")`. If jj does not understand, it
says where in the line it lost the thread, and nothing is harmed: these
commands only look.
:::

::: master
You have met `-r` on `jj show`, `jj diff`, `jj describe`, `jj split` and
`jj rebase`. Every one of them takes these same words. `jj abandon` does
too, and it will abandon every change you describe, so look with `jj log
-r` first.
:::

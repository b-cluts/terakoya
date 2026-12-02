+++
title = "The tools that work on text"
summary = "cut, sort, uniq and tr, and the line of pipes that counts things and ranks them."
+++

At the practice desk you joined two programs with a pipe. This page gives
you four more small tools and joins them into a line that people who work
at terminals type, in one form or another, every week: *count how often
each thing appears, and put the commonest first*.

A program that reads text, changes it a little, and writes text is called
a **filter**. Each of these is one.

| Command | What it writes |
|:--|:--|
| `cut -d' ' -f2` | only the second word of each line |
| `sort` | the lines, in order |
| `uniq` | the lines, with repeats that stand together written once |
| `uniq -c` | the same, with a count in front of each |
| `tr a-z A-Z` | the same text, with each small letter made a capital |

The desk holds one file, `visits.txt`. It is the school's door book for a
week: a line for each visit, the day and then the name.

```text
mon hana
mon ken
mon yuki
tue hana
```

and so on, fifteen lines in all.

::: tehon
Begin with the names alone. `cut` takes a piece out of every line. Here
the pieces are parted by a space, and we want the second:

```text
cut -d' ' -f2 visits.txt
```

`-d' '` says what parts the pieces (the `d` is for *delimiter*, the thing
that marks the edges; the quotes are there because it is a space). `-f2`
says which piece (the `f` is for *field*).

Fifteen names come out, in the order of the book, with many repeats.
:::

<tera-term name="shell-filters"></tera-term>

## One piece at a time

The master's note at the practice desk said to build a line of pipes a
piece at a time, and to look at what comes out before adding the next.
Do that now.

::: copy
Start with the model's line, and try to be rid of the repeats:

```text
cut -d' ' -f2 visits.txt | uniq
```

Nothing changed. `uniq` only notices a repeat when it comes **straight
after** the line it repeats, and in the door book the same name never
comes twice running. So bring the repeats together first:

```text
cut -d' ' -f2 visits.txt | sort
cut -d' ' -f2 visits.txt | sort | uniq
```

Five names, each once. Keep that in a file:

```text
cut -d' ' -f2 visits.txt | sort | uniq > names.txt
```

Now ask `uniq` to count as it goes:

```text
cut -d' ' -f2 visits.txt | sort | uniq -c
```

Each name has its number of visits in front of it. They are in the order
of the names. To have them in the order of the numbers, sort once more:
`-n` to sort as numbers, as you met before, and `-r` for the largest
first. The two can be written together.

```text
cut -d' ' -f2 visits.txt | sort | uniq -c | sort -rn
```

And if only the first three are wanted:

```text
cut -d' ' -f2 visits.txt | sort | uniq -c | sort -rn | head -n 3
```

Send that into a file called `top.txt`, and read it with `cat`.
:::

Read the finished line once more as a sentence: take the names, bring like
together, count each, put the largest first, keep three. Five small
programs, none of which knows anything about a door book.

The middle of it, `sort | uniq -c | sort -rn`, is worth knowing by heart.
It answers "which is the commonest?" about anything that can be written
one to a line.

::: vary
Which day was the busiest? Change the line so that it counts days where it
counted names, keep only the first line of the answer, and send that into
`busiest.txt`.

<details>
<summary>Print the five names in capitals.</summary>

`cut -d' ' -f2 visits.txt | sort | uniq | tr a-z A-Z`

`tr` changes one character for another. It is handed two lists, and each
character of the first becomes the character at the same place in the
second. `a-z` is short for the whole alphabet. `tr` reads only its input,
and takes no file name, so it is always found after a pipe or a `<`.

</details>

<details>
<summary><code>sort</code> has a letter that does the work of <code>sort | uniq</code> by itself. Ask it.</summary>

`sort --help` lists `-u`, for *unique*. So `sort -u` gives each line once.
It cannot count, though: for the counts you still want `uniq -c`.

</details>
:::

::: master
When a line of pipes gives a strange answer, take pieces off the end until
the answer makes sense again. The fault is in the last piece you took off.
This is the same habit as building a piece at a time, run backwards.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- A **filter** reads text and writes text. Filters are made to be joined.
- `cut -d' ' -f2` takes the second piece of each line.
- `uniq` only sees repeats that stand together, so `sort` comes before it.
- `sort | uniq -c | sort -rn` counts each different line and puts the
  commonest first.
- `tr` changes characters for others. It reads only its input.
- Build a line a piece at a time, and look at each piece's answer.

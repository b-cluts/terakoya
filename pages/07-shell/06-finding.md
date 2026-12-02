+++
title = "Finding files"
summary = "find looks through folders for names. grep -r looks through them for what the files say."
+++

A desk with three files on it needs no searching. A real one has folders
inside folders, and the file you want is somewhere in them. Two tools go
looking for you. One looks at **names**, and the other looks **inside**.

## find

`find` is handed a folder to start from. It walks down through that folder
and every folder inside it, and writes out the path of everything it
meets.

::: tehon
The desk holds two folders. `ls` shows only them. Ask `find` to walk the
whole desk, starting from here, which is written `.`:

```text
find .
```

Every folder and every file is listed, each with the path that leads to
it. This is the whole tree you met at the practice desk, written a line
at a time.

That is too much to be useful, so `find` takes tests, and writes out only
what passes them. The commonest test is the name:

```text
find . -name '*.txt'
```

Only the paths ending in `.txt` are written.
:::

<tera-term name="shell-finding"></tera-term>

## Why the quotes

You have met the star twice now. In a file name the **shell** replaces
`*.txt` with every name that fits, before the program starts. But the
shell only looks in the folder you are standing in, and here we want
`find` to do the matching, in every folder it walks through. So the star
has to reach `find` untouched, and quotes are how. It is the same reason
patterns for `grep` are quoted.

`find` understands the star the way the shell does: "any characters".
This is not the pattern language of `grep`.

::: copy
List every `.txt` file, as the model did:

```text
find . -name '*.txt'
```

A second test asks what kind of thing each is: `-type d` passes folders
(the `d` is for *directory*, the older word for a folder) and `-type f`
passes files.

```text
find . -type d
```

You need not start from here. Give `find` another folder and it walks
only that one:

```text
find poems -name 'c*'
```

Somewhere on the desk is a file called `treasure.txt`. Find it, and then
read it with `cat` and the path `find` gave you.
:::

## Looking inside: grep -r

`find` never opens a file. It reads names. To search what files **say**,
give `grep` the letter `-r` and a folder in place of a file. It will open
every file in that folder and in the folders below it. (The `r` is for
*recursive*, the word you met on the shelves: doing the same thing again
one level down.)

```text
grep -r frog .
```

Each line that fits is written with the path of its file in front, so you
can tell where it was found.

::: vary
Which poems mention the pond? Search inside every file on the desk for
`pond`.

<details>
<summary>How many <code>.txt</code> files are there on the desk? Do not count by eye.</summary>

`find . -name '*.txt' | wc -l`. `find` writes one path to a line, which
makes it the beginning of a pipe like any other.

</details>

<details>
<summary><code>grep -rl moon poems</code> names two files. Why two, when only one poem is about the moon?</summary>

The `-l` asks for only the names of the files that have a line that fits.
One is the moon poem. The other is the cuckoo poem, which has the word
*moonlight*, and `grep` looks for characters, not words.

</details>

<details>
<summary>The paths come out in no order you can rely on. Put them in order.</summary>

`find . -type f | sort`. `find` writes paths in whatever order the folder
happens to keep them, which can differ from one machine to the next. When
the order matters, sort.

</details>
:::

::: master
Look before you act. `find` and `grep -r` change nothing, so they cost
nothing to run. Before you move, rename or remove a great many files, run
the `find` that picks them out and read its answer. If the list is not
what you expected, you have learned it while nothing is yet lost.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- `find folder` walks down from a folder and writes the path of everything
  in it. `.` is the folder you are standing in.
- `-name '*.txt'` passes only names that fit. Quote the star, so that it
  reaches `find`.
- `-type d` passes folders, and `-type f` files.
- `find` reads names. `grep -r word folder` reads what the files say.
- Both only look. Run them first, and read the answer, before changing
  many files at once.

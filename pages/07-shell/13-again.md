+++
title = "Again"
summary = "Doing the same thing to each of many: for over words and files, and while read over the lines of a file."
+++

You know loops from the strokes: lines that run again and again, once for
each thing in a row. The shell's loop goes over what the shell deals in,
which is **words**.

```text
for name in hana ken yuki; do
    echo "Good morning, $name."
done
```

`for` takes the words after `in`, one at a time. Each time round it puts
the word under the name you chose, and runs the lines between `do` and
`done`.

::: tehon
A loop can be typed at the prompt on one line, with `;` where the line
ends would be:

```text
for name in hana ken yuki; do echo "Good morning, $name."; done
```

Three greetings. Now recall what the shell does with a star: it writes
the file names that fit in its place, each as a word of its own. So a
star after `in` gives a loop over files:

```text
for f in *.txt; do echo "$f"; done
```

The loop goes round once for each `.txt` file on the desk.
:::

<tera-term name="shell-again"></tera-term>

## Each file in turn

::: copy
Write a script called `sizes.sh`:

```text
#!/bin/bash
for f in *.txt; do
    echo "$f: $(wc -l < "$f") lines"
done
```

Give it leave to run, and run it. Each file's name is printed with its
number of lines.

Look at the line for `my poem.txt`. It is right, and it is right because
of the quotes round `"$f"`. The star handed over each name as one whole
word, and the quotes kept it whole when it was used.
:::

## Each line in turn

The other row of things you will want to go through is the **lines of a
file**. That is written with `while` and a command named `read`.

`read` takes one line from its input and puts it under a name. It leaves
`0` when it got a line, and something else when the lines have run out.
`while` is `if` done over and over: it runs a command, and for as long
as the command works, it runs the lines inside and comes back to ask
again.

The file `roll` has three names in it, one to a line.

```text
while read -r name; do
    echo "Good morning, $name."
done < roll
```

The `< roll` after `done` brings the file in as the input of the whole
loop, so that each `read` takes the next line of it. The `-r` tells
`read` to take the line exactly as it is written. Use it always.

Try that loop at the prompt, on one line or on several. If you press
Enter before the loop is finished, the shell shows `>` and waits for the
rest.

::: vary
Write `backup.sh`: a script that copies each `.txt` file on the desk to
a file of the same name with `.bak` on the end, so that `pond.txt` gains
a copy called `pond.txt.bak`. Run it, and check with `ls` that
`my poem.txt.bak` is among them.

<details>
<summary>A hint</summary>

Inside the loop, `"$f.bak"` is the name with `.bak` after it. So the
line that does the work is `cp "$f" "$f.bak"`.

</details>

<details>
<summary>People often write <code>for f in $(ls *.txt)</code>. Try <code>for f in $(ls *.txt); do echo "[$f]"; done</code> and see what goes wrong.</summary>

`[my]` and `[poem.txt]` come out as two. `$( )` writes what `ls` printed
into the line as plain text, and the shell then cuts that text into words
at every space. The names were whole when the star made them, and passing
them through `ls` broke them.

`ls` is for people to read. To go through files in a script, use the
star itself.

</details>

<details>
<summary>What does <code>for f in *.pdf; do echo "[$f]"; done</code> print, when there are no such files?</summary>

`[*.pdf]`. When nothing fits a star, the shell leaves the word as it was
typed, star and all, and the loop goes round once with that. A script
that then tried to copy a file called `*.pdf` would fail in a puzzling
way. The dojo teaches what to do about a star that matches nothing. For
now, know that it happens.

</details>
:::

::: master
Before you write a loop, ask whether a filter already does the work.
`wc -l *.txt` counts the lines of every file with no loop at all, and the
whole of the door-book ranking was done without one. A loop is for doing
something **to** each thing: copying it, renaming it, greeting it. When
the work is reading text and writing text, a pipe of filters is shorter,
quicker, and easier to get right. In the dojo, a loop written where a
filter was the lesson is marked down.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- `for name in words; do ...; done` goes round once for each word.
- `for f in *.txt` goes round once for each file that fits. Use `"$f"`,
  in quotes, inside.
- `while read -r line; do ...; done < file` goes round once for each line
  of the file.
- Do not loop over what `ls` prints. Use the star.
- A star that fits nothing is left as it was typed.
- When a filter does the work, use the filter.

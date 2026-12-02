+++
title = "Commands of your own making"
summary = "A function gives a name to some lines inside a script, and is used like any other command."
+++

On the first path you gave a name to a few lines, called them a function,
and used the name wherever the lines were wanted. The shell has functions
too, and by now you can guess their manners: a function in the shell is
one more **command**. It is handed words, and it leaves an exit status.

```text
greet() {
    echo "Good morning, $1."
}
```

The name, a pair of empty round brackets, and the lines between braces.
The brackets are always empty. They are only the sign that a function is
being made. What the function is handed arrives the way a script's
arguments do: as `$1`, `$2`, `$#` and `"$@"`.

::: tehon
A function can be made at the prompt. On one line it wants a `;` before
the closing brace:

```text
greet() { echo "Good morning, $1."; }
```

Nothing is printed. The shell has only learned a new word. Use it:

```text
greet hana
greet ken
```

And ask the shell what kind of thing it is, as you did on the first page
of this path:

```text
type greet
```

`greet is a function`, and the shell shows you its lines. That makes
three kinds of command you have met: programs kept in files, things the
shell does itself, and functions. All three are used the same way.
:::

<tera-term name="shell-functions"></tera-term>

## In a script

A function made at the prompt is gone when the terminal closes. Their
home is in scripts, where they save you from writing the same lines
twice, and give a name to a piece of the work.

::: copy
Write a script called `poems.sh`:

```text
#!/bin/bash
show() {
    echo "== $1 =="
    cat "$1"
    echo
}

show pond.txt
show crow.txt
```

Give it leave to run, and run it. Each poem is printed under its name,
with an empty line after it (`echo` with nothing to print gives an empty
line).

Read the script from the top as the shell does. The first six lines
print nothing: they teach the shell the word `show`. The last two use
it.

Inside the function, `$1` is the word the **function** was handed, here
`pond.txt` and then `crow.txt`. It is not the script's own first
argument. For as long as a function runs, `$1` and its fellows belong to
the function.
:::

## Before it is used

The shell reads a script from the top, a line at a time, and knows a
function only after it has read it. So a function must stand **above**
the first line that uses it. Scripts are written with their functions at
the top and the work at the bottom.

::: vary
Change `poems.sh` so that it shows **every** `.txt` file on the desk,
whatever they are called. You need a loop from the last page, with the
function used inside it. Make sure `my poem.txt` is shown rightly.

<details>
<summary>A hint</summary>

```text
for f in *.txt; do
    show "$f"
done
```

The quotes round `"$f"` matter here exactly as they do for any command.
Without them `show` would be handed `my` and `poem.txt` as two words,
and would look at only the first.

</details>

<details>
<summary>What happens if the lines that use a function stand above it? Move <code>show pond.txt</code> to the second line of the script, and run it.</summary>

*show: command not found.* When the shell reached that line it had not
yet read the function, and so it went looking for a program called
`show`, as it would for any word it does not know. Put the line back.

</details>

<details>
<summary>A function leaves an exit status, like any command: the status of the last command inside it. What does that let you write?</summary>

Questions of your own, for `if`:

```text
there() {
    [ -f "$1" ]
}

if there pond.txt; then
    echo yes
fi
```

`there` leaves whatever `[` left, so it can stand after `if`. To leave a
particular number from the middle of a function, write `return 1`. Do
not write `exit` there unless you mean it: `exit` ends the whole script,
and `return` ends only the function.

</details>
:::

::: master
A name given a value inside a function is the same name everywhere in
the script. If the script already keeps something under `name`, and a
function sets `name` for its own use, the script's value is gone. The
shell does not keep them apart as Python and Rust do.

To keep a name to the function, say `local` when you give it:

```text
show() {
    local title="== $1 =="
    echo "$title"
}
```

Make that a habit for every name a function uses for itself.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- `name() { ... }` makes a function. It is used like any command, by its
  name, with words after it.
- Inside it, `$1`, `$#` and `"$@"` are what the **function** was handed.
- A function must be read before it is used: functions at the top of the
  script, the work below.
- Its exit status is that of its last command. `return n` leaves early
  with a number. `exit` would end the whole script.
- Names set in a function are shared with the whole script unless you
  say `local`.

+++
title = "If"
summary = "Choosing in the shell: if runs a command and asks whether it worked. Tests with [ ], and a script that answers with a number."
+++

You have written `if` in Python or in Rust: a question, and lines that
run only when the answer is yes. The shell has `if` too, and its question
is of an unusual kind. The shell's `if` **runs a command**, and asks
whether it worked.

You know how a command says that. It leaves an exit status, and `0` means
it worked.

::: tehon
The desk holds three poems. Type this on one line:

```text
if grep -q frog pond.txt; then echo there is a frog; fi
```

The shell ran `grep -q frog pond.txt`. It left `0`, so the shell ran what
stands between `then` and `fi`. (`fi` is `if` backwards, and closes it.)

With an `else`, for when the command fails:

```text
if grep -q toad pond.txt; then echo a toad; else echo no toad; fi
```

Any command may stand after `if`. There is no separate kind of thing
called a condition. There are only commands, and the numbers they leave.
:::

<tera-term name="shell-choosing"></tera-term>

## A command for asking questions

Often the question is not "did this command work?" but something plainer:
is there such a file? Are these two words the same? Is this number
larger? There is a command whose whole work is to answer such questions
with its exit status. Its name is `[`.

That is not a misprint. Ask the shell:

```text
type [
```

`[` is a command, and what follows it are its arguments. The last
argument must be `]`, for the look of the thing.

| Test | Works (leaves 0) when |
|:--|:--|
| `[ -f name ]` | there is a file of that name |
| `[ -d name ]` | there is a folder of that name |
| `[ -z "$word" ]` | the word is empty |
| `[ "$a" = "$b" ]` | the two words are the same |
| `[ "$n" -eq 3 ]` | the number is 3 |
| `[ "$n" -gt 3 ]` | the number is greater than 3 (`-lt` for less) |

::: copy
Ask a few questions, and look at the number each time:

```text
[ -f pond.txt ]; echo $?
[ -f nothing.txt ]; echo $?
[ -d notes ]; echo $?
[ 3 -gt 2 ]; echo $?
```

Because `[` is a command, the spaces matter. Leave one out:

```text
[ -f pond.txt]; echo $?
```

The shell cut the line into words as it always does, and the last word
was `pond.txt]`. The command `[` looked for its closing `]` and did not
find one. A space after `[` and a space before `]`, every time.
:::

## In a script

In a script, an `if` is set out over several lines, with the lines inside
it pushed in so the eye can find them:

```text
#!/bin/bash
if [ -f "$1" ]; then
    echo "$1 has $(wc -l < "$1") lines"
else
    echo "check.sh: $1 is not here" >&2
    exit 1
fi
```

Two things in it are new.

`>&2` at the end of an `echo` sends what it prints out by the **second**
way, the one for complaints. A script's complaints belong there for the
same reason any program's do: so they are never taken for the answer.

`exit 1` ends the script at once, and the number is the script's own
exit status. A script that reaches its last line without an `exit` leaves
the status of the last command it ran. Your scripts have been leaving
numbers behind all along.

::: vary
Write that script as `check.sh` and give it leave to run. Try it on a
poem, and on a name that is not there, and look at `$?` after each.

Then make it answer in three ways, as `grep` does:

- given a file that is there: say how many lines it has, and leave `0`
- given a name that is not there: complain, and leave `1`
- given **nothing at all**: print `usage: check.sh FILE` by the second
  way out, and leave `2`

For the third you need a test from the table, and something you met on
the last page.

<details>
<summary>A hint for the third</summary>

`$#` is how many words the script was handed. Put this before the other
`if`:

```text
if [ $# -eq 0 ]; then
    echo "usage: check.sh FILE" >&2
    exit 2
fi
```

A line beginning *usage:* that shows how a command is meant to be typed
is what every tool prints when it is used wrongly. You have read many of
them. Now your tool has one.

</details>

<details>
<summary>Use your script in a line with <code>&amp;&amp;</code>: <code>./check.sh pond.txt &amp;&amp; echo all is well</code>. Then with a name that is not there.</summary>

With `pond.txt` both lines print. With a missing name, only the complaint
does. Your script leaves a status, so the shell can decide by it, as it
does with `grep`. Whoever uses your script in a line or in a script of
their own will rely on that number being honest.

</details>
:::

::: master
Decide what the numbers mean before you write the script, and keep the
answer and the failures apart: `0` for "here is your answer", one number
for "I looked, and the answer is no", another for "I was not used
rightly, or could not look". In the dojo the exit status is called the
script's contract, and it is checked before anything else is read.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- `if command; then ...; fi` runs the command, and runs the lines inside
  when it leaves `0`. `else` is for when it does not.
- `[` is a command that answers questions with its exit status. It needs
  a space after `[` and before `]`.
- `-f` a file is there. `-d` a folder. `-z` empty. `=` the same words.
  `-eq`, `-gt`, `-lt` for numbers.
- `echo "..." >&2` sends a complaint out by the second way.
- `exit n` ends a script with that status. Make the number mean something.

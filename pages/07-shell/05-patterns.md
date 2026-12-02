+++
title = "Patterns"
summary = "grep can look for more than a word: lines that begin so, end so, or have this shape."
+++

You have used `grep` to keep the lines that contain a word. What `grep` is
handed is not a word, though. It is a **pattern**: a short description of
what a line must look like to be kept. A plain word is the simplest
pattern there is. This page is about the others.

First, a few letters `grep` understands. All of these keep to plain words.

| Command | What it writes |
|:--|:--|
| `grep -i the file` | lines with `the`, `The` or `THE`: capitals do not matter |
| `grep -n the file` | the lines, each with its line number in front |
| `grep -c the file` | only how many lines there were |
| `grep -v the file` | the lines that do **not** have it |

::: tehon
The desk holds two poems and a list of words. Look for `the` in the snow
poem:

```text
grep the snow.txt
```

Two lines come back, and one may surprise you: `bending together` has no
word *the* in it. It has the three letters `the`, inside *together*.
`grep` knows nothing about words. It looks for those characters, in that
order, anywhere in the line.

And the first line of the poem, `The first snow`, was left out, because a
capital `T` is a different character. Ask for capitals not to matter:

```text
grep -i the snow.txt
```
:::

<tera-term name="shell-patterns"></tera-term>

## Signs that mean something

In a pattern, a few characters are not looked for as themselves. They are
signs.

| Sign | What it means |
|:--|:--|
| `^` | the beginning of the line |
| `$` | the end of the line |
| `.` | any one character |
| `[abc]` | any one of the characters between the brackets |

So `^s` means "an `s` at the very beginning", and `m$` means "an `m` at
the very end".

::: copy
`words.txt` has one word to a line. Find the words that begin with `s`:

```text
grep '^s' words.txt
```

Send that into `s.txt`. Then find the words that **end** in `m`, and send
them into `m.txt`.

Now the dot. Look for a `c`, then any one character, then a `t`:

```text
grep 'c.t' words.txt
```

*coat* is not there, because it has two characters between the `c` and
the `t`, and a dot stands for exactly one.

On a list of longer words that pattern would also keep *cotton* and
*scatter*, because the pattern may sit anywhere in the line. To say "the
whole line is this and nothing else", fasten it at both ends:

```text
grep '^c.t$' words.txt
```

Send that into `cat.txt`.
:::

## Always in single quotes

Every pattern above was written inside single quotes, and that is a habit
to keep. `$`, `*` and `[` mean something to the shell as well. The shell
reads your line first, and if it finds a sign it knows, it will act on it
before `grep` ever sees the pattern. Single quotes tell the shell to leave
everything inside alone, so the pattern reaches `grep` as you wrote it.

The star is the one to watch. To the shell, `*` in a file name means "any
characters". In a pattern it means something else: "the thing just before
me, any number of times, or not at all". The same sign, read by two
different programs, with two different meanings.

::: vary
Write the words that have **no** `o` anywhere in them into `no-o.txt`.
One of the letters in the first table does it.

<details>
<summary>Find the words that end in a vowel.</summary>

`grep '[aeiou]$' words.txt`. The brackets stand for one character, which
may be any of those inside. The `$` fastens it to the end.

</details>

<details>
<summary>Find the words of exactly five letters.</summary>

`grep '^.....$' words.txt`: the beginning, five of anything, the end.

</details>

<details>
<summary>Find the words that begin with <code>s</code> <strong>or</strong> with <code>c</code>. There are two ways.</summary>

`grep '^[sc]' words.txt` uses the brackets.

`grep -E '^(s|c)' words.txt` uses "or", which is written `|` inside round
brackets. `grep` only understands these when given `-E`, which turns on a
larger set of signs. The larger set also has `+`, "one or more of the thing
before me", so `grep -E 'o+k' words.txt` finds *brook*.

</details>
:::

::: master
Patterns of this kind are called **regular expressions**, and you will
meet them far from `grep`: in `sed` and `awk` on a later page, in editors,
and in Python and Rust. The signs on this page mean the same thing in all
of them. The larger sets differ from tool to tool, so when a pattern
grows past these few signs, ask the tool in front of you what it
understands.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- `grep` keeps the lines that fit a **pattern**. It looks for characters,
  and knows nothing about words.
- `-i` capitals do not matter. `-n` number the lines. `-c` count them.
  `-v` keep the lines that do not fit.
- `^` is the beginning of the line and `$` the end. `.` is any one
  character. `[abc]` is any one of those.
- A pattern may sit anywhere in the line unless `^` and `$` fasten it.
- Write patterns in **single quotes**, so that the shell leaves them alone.

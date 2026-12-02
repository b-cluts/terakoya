+++
title = "Two ways out"
summary = "A program has one way out for its answer and another for its complaints, and you can send each where you like."
+++

At the practice desk you learned that a program's output goes to the
screen unless you say otherwise, and that `>` sends it into a file. That
was true, and it was half of the story. A program has **two** ways out.

- The first is for its **answer**: the thing you asked it for. This is the
  one you have met. Its old name is *standard output*.
- The second is for its **complaints**: what went wrong, and anything else
  meant for the person at the keyboard. Its old name is *standard error*.

Both go to the screen, so they look the same. They are not the same, and
the shell can part them.

::: tehon
The desk holds `pond.txt`. Ask `ls` about that file and about one that is
not there:

```text
ls pond.txt nothing.txt
```

Two lines come back. One is an answer, `pond.txt`. The other is a
complaint that `nothing.txt` cannot be found. On the screen there is no
telling which way out each one took.

Now send the output into a file, as you did at the practice desk:

```text
ls pond.txt nothing.txt > found.txt
```

The complaint **still comes to the screen**. Only the answer went into the
file. `>` catches the first way out and leaves the second alone.
:::

<tera-term name="shell-streams"></tera-term>

## Sending each one somewhere

The ways out are numbered. The answer is `1` and the complaints are `2`.
A plain `>` means `1>`. To catch the complaints, say `2>`.

::: copy
Do what the model did, and look at what the file holds:

```text
ls pond.txt nothing.txt > found.txt
cat found.txt
```

Now catch the complaint and let the answer through:

```text
ls pond.txt nothing.txt 2> errors.txt
cat errors.txt
```

To put both into one file, send the first way out to the file, and then
say that the second goes *wherever the first is going*. That is written
`2>&1`:

```text
ls pond.txt nothing.txt > all.txt 2>&1
cat all.txt
```

Nothing came to the screen, and the file holds both lines.

Sometimes you do not want the complaints at all. There is a file made for
that, `/dev/null`. Whatever is written into it is gone.

```text
ls pond.txt nothing.txt 2> /dev/null
```
:::

## Why there are two

Think about a pipe. `a | b` hands what `a` writes to `b`. If `a` has
something to complain about, the complaint should reach **you**. It should
not be fed to `b` as if it were part of the answer.

That is why there are two ways out, and why a pipe carries only the first.

```text
ls pond.txt nothing.txt | wc -l
```

`wc` counts one line, the answer. The complaint went round the pipe,
straight to the screen, where you can read it.

::: vary
<details>
<summary>How would you make <code>wc -l</code> count the complaint as well? You have met the piece you need.</summary>

`ls pond.txt nothing.txt 2>&1 | wc -l` counts two. The `2>&1` sends the
complaints wherever the answer is going, and the answer is going into the
pipe.

</details>

<details>
<summary>Try the two parts the other way round: <code>ls pond.txt nothing.txt 2>&1 > order.txt</code>. What is in the file, and what came to the screen?</summary>

The complaint came to the screen, and only the answer is in the file.

The shell reads these from left to right. `2>&1` says: send the complaints
where the answer is going **at this moment**, and at that moment the answer
was still going to the screen. Then `> order.txt` moved the answer, and the
complaints stayed where they had been put.

So the order matters: first say where the answer goes, then `2>&1`.

</details>
:::

::: master
When you write programs and scripts of your own, keep to the same manners.
The answer goes out by the first way, and it should be nothing but the
answer, so that the next program in a pipe can use it. Everything said to
the person, complaints above all, goes out by the second.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- A program has two ways out: one for its **answer** (standard output,
  number 1) and one for its **complaints** (standard error, number 2).
- `>` catches only the answer. `2>` catches the complaints.
- `> file 2>&1` sends both to one file. The order matters.
- `2> /dev/null` throws the complaints away.
- A pipe carries only the answer. Complaints go round it, to the screen.

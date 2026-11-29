+++
title = "Programs that read and write"
summary = "Where a program's output goes, and how to hand it to another program."
+++

Every command you have typed is a program. `echo` is a program. So are `ls`
and `cat`. Each is small, and each does one thing.

This page is about the idea that made the terminal last fifty years: small
programs can be **joined**, so that what one writes, the next one reads.

## Out, and in

Every program at a terminal has a way out and a way in.

- What it **writes** is called its **output**. Unless you say otherwise, the
  output goes to the screen.
- What it **reads** is called its **input**. Unless you say otherwise, the
  input comes from the keyboard.

"Unless you say otherwise" is the point. You can send the output somewhere
else, and you can bring the input from somewhere else, and the program
neither knows nor cares.

<tera-desk name="pipes"></tera-desk>

This desk has three files: a poem, a list of marks, and a list of words. Look
at each with `cat` before going on.

## Sending output to a file

Put `>` and a file name after a command, and its output goes into that file
and not to the screen.

```text
echo an old pond > mine.txt
```

Nothing is printed. Silence means it worked, and the words went into the
file. Check:

```text
cat mine.txt
```

Read `>` as "into". It makes the file if it is not there.

If the file **is** there, `>` empties it first. Whatever it held is replaced,
without a question asked. This is the second way to lose work at a terminal,
after `rm`.

To add to the end of a file and keep what is there, use `>>`.

```text
echo a frog jumps in >> mine.txt
cat mine.txt
```

## A few programs that read

Here are five small programs worth knowing. Each reads some text and writes
some text.

| Command | What it writes |
|:--|:--|
| `wc -l file` | the number of lines in the file |
| `sort file` | the lines of the file, in order |
| `head -n 3 file` | the first 3 lines |
| `tail -n 3 file` | the last 3 lines |
| `grep word file` | only the lines that contain the word |

Try each of them on `words.txt`.

The `-l` after `wc` and the `-n 3` after `head` are arguments like any
other. An argument beginning with a dash is called an **option**. It does not
name something to work on. It changes how the program does its work. `wc`
alone counts lines, words and bytes; `wc -l` counts only lines.

Now try `sort marks.txt`, and look closely at the answer.

The 100 came out before the 42. `sort` was not told these were numbers, so it
sorted them as text, a character at a time, and the character `1` comes
before `4`. You have seen this before. It is `"7" + "7"` again: the same
bytes, read as text or read as a number, give different answers. To have them
sorted as numbers, say so:

```text
sort -n marks.txt
```

## The pipe

Now the idea itself. Put `|` between two commands, and the output of the
first becomes the input of the second.

```text
sort -n marks.txt | tail -n 1
```

`sort` puts the marks in order and writes them out. They do not reach the
screen. They go straight into `tail`, which keeps the last line. The highest
mark is printed.

The `|` sign is called a **pipe**, because the text flows through it from
one program to the next. On most keyboards it is on the key above Enter, or
beside the left Shift.

Notice that `tail` was given no file name this time. When a program of this
kind is not told what file to read, it reads its **input**, and the pipe is
what supplies it.

You can join as many as you like.

```text
grep bead words.txt | wc -l
```

`grep` writes out only the lines containing `bead`. `wc -l` counts the lines
it is handed. The answer is how many times the word appears.

Neither program was written with the other in mind. Nobody ever wrote a
program for "count how many times a word appears in a file". There did not
need to be one.

## Why this matters

You have seen this shape before, at the end of strokes. A function takes
something in, hands something back, and can be used by another function
without that function knowing how it works inside. That page called it
composition.

A pipe is composition for whole programs. Each program takes text in and
hands text out, so any of them can be joined to any other. A handful of small
tools, each doing one thing well, can be put together to do thousands of
things that nobody planned for.

And the two meet. A program that **you** write, if it reads its input and
writes its output, becomes one more tool in the line. That is the last page.

::: copy
At the desk above:

1. Put a line of your own into a new file, with `echo` and `>`.
2. Add a second line to the same file, with `>>`.
3. Count the lines of `words.txt`.
4. Show `marks.txt` sorted as numbers.
5. Find the highest mark, with one line that has a `|` in it.
6. Count how many times `bead` appears in `words.txt`, with a pipe.
:::

::: vary
Work these out at the desk. There is more than one right line for each.

<details>
<summary>Find the <strong>lowest</strong> mark.</summary>

`sort -n marks.txt | head -n 1` takes the first line where the last was taken
before.

Or `sort -n -r marks.txt | tail -n 1`. The option `-r` sorts in reverse, so
the lowest comes last.

</details>

<details>
<summary>Put the sorted marks into a new file called <code>sorted.txt</code>.</summary>

`sort -n marks.txt > sorted.txt`. A pipe hands output to a program, and `>`
hands it to a file. They can be used in the same line, with the `>` at the
end.

</details>

<details>
<summary>What goes wrong with <code>sort marks.txt > marks.txt</code>? Try it, then look at the file.</summary>

The file ends up empty, and the marks are lost.

The desk prepares the `>` **before** running the command, and `>` begins by
emptying the file. By the time `sort` comes to read `marks.txt`, there is
nothing left in it.

Never send a command's output into the file it is reading. Write to a new
file, look at it, and then rename it with `mv`. Press **Start again** to get
the marks back. On a real desk you could not.

</details>
:::

::: master
Build a line of pipes one piece at a time. Run the first command alone and
look at what it prints. Add one `|` and the next command, and look again. A
long line written all at once and not working is hard to mend. A line grown a
piece at a time never goes far wrong.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- Every program has an **output**, which goes to the screen, and an
  **input**, which comes from the keyboard, unless you say otherwise.
- `command > file` sends the output **into** a file, replacing what was
  there. `>>` adds to the end.
- `a | b` is a **pipe**: the output of `a` becomes the input of `b`.
- `wc`, `sort`, `head`, `tail` and `grep` are small tools that read text and
  write text.
- An argument beginning with `-` is an **option**, which changes how a
  program works.
- Small programs that each do one thing can be joined to do almost anything.

Next, the last page of the school: your own program, at the desk.

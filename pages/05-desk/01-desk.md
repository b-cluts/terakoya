+++
title = "The writing desk"
summary = "The terminal: a place to give the machine instructions one line at a time."
+++

Until now you have written programs in boxes on these pages and pressed a
button to run them. That is a schoolroom arrangement. Out in the world, the
people who write programs spend much of their day somewhere else: at a
**terminal**.

A terminal is a window with nothing in it but text. You type a line, press
Enter, and the machine answers underneath. Then it waits for the next line.
That is all it does. It is the oldest way of talking to a computer that is
still in daily use, and nothing has replaced it, because for a great many
jobs nothing is quicker.

## Where it came from

On the page about letters there was a photograph of a Teletype: a keyboard
and a roll of paper. You typed a line, and the computer typed its answer on
the paper beneath. That was a terminal.

::: figure vt100
A terminal of 1978. The roll of paper has become a glass screen, and
otherwise nothing has changed: you type a line, and the machine answers
below it. The screen here is showing a list of files.
:::

Later the terminal stopped being a machine of its own and became a window on
the screen of an ordinary computer. It still behaves as the paper did. Lines
go up the screen as new ones arrive at the bottom, and what has scrolled away
stays as it was written.

The word *terminal* means "the end of the line". It was the end of the wire
that led to the computer.

## The practice desk

Below is a terminal for you to practise at.

It is a pretend one, and you should know exactly how. It lives in this page.
It has a small set of pretend files, which exist only while the page is open.
It understands a few dozen of the commonest commands and nothing else. Nothing
you type here can touch anything on a real computer, so there is nothing to
be careful of. When you want a clean start, press **Start again**.

A real terminal is given to you when you reach the dojos. Everything you
learn here works there in the same way.

<tera-desk name="first"></tera-desk>

Click on the dark screen, type `whoami`, and press Enter.

## The prompt

Before you typed anything, the desk had already written this:

```text
student@terakoya:~$
```

That is the **prompt**. It is the machine saying "ready, and waiting for
you". It also tells you three things.

| Part | Meaning |
|:--|:--|
| `student` | who you are, as far as this machine knows |
| `terakoya` | which machine you are talking to |
| `~` | where you are among the files, which is the next page |

The `$` marks the end of the prompt. Whatever comes after it, you typed.

When you see a line in a book or on a page that begins with `$`, the `$` is
the prompt. You are not meant to type it.

## A command

What you type at the prompt is a **command**. Try this one.

```text
echo good morning
```

A command is a line of words with spaces between them.

- The **first word** is the name of a program. `echo` is a small program
  that prints back whatever it is given.
- The **other words** are what you hand to that program. They are called
  **arguments**, and you have met the idea before: they are the values in the
  round brackets when you call a function.

So `echo good morning` runs the program `echo` and hands it two arguments,
`good` and `morning`.

A few more to try. Each is a program, and none of these needs an argument.

| Command | What it does |
|:--|:--|
| `whoami` | prints your name on this machine |
| `date` | prints the date and time |
| `clear` | wipes the screen |
| `help` | lists what this practice desk knows |

Notice what happens when a command has nothing to say. `clear` prints no
answer at all. The prompt simply comes back. At a terminal, **silence means
it worked**.

## When the desk does not understand

Type something that is not a command. Any word will do.

```text
hello
```

The desk answers `hello: command not found`.

You know how to take this by now. The machine is not angry. It looked for a
program called `hello`, did not find one, and has said so. Read the message
and try again. Nothing has been harmed, and at a terminal nothing ever is by
a word it does not know.

Three slips account for most of these.

- **A misspelling.** `ecoh` is not `echo`.
- **A capital letter.** `Echo` is not `echo`. Small and capital letters are
  different, here as everywhere.
- **A missing space.** `echohello` is one word, and there is no program of
  that name.

## Not typing it all again

Press the **up arrow** on your keyboard. The last line you typed comes back,
ready to be changed or sent again. Press it more to go further back, and the
down arrow to come forward.

People at terminals use this constantly. Nobody types a long line twice.

The command `history` prints everything you have typed so far.

::: copy
At the desk above:

1. Have the desk print your own name, using `echo`.
2. Ask it who you are.
3. Type a word that is not a command, on purpose, and read the reply.

The marks under the screen fill in as you go.
:::

::: vary
Find out the answers by trying.

<details>
<summary>What does <code>echo</code> print when you put several spaces between two words?</summary>

One space. The desk splits your line into words wherever there are spaces,
however many, and hands `echo` the words. `echo` never sees the spaces. It
prints the words with one space between each.

To keep the spaces, put the whole thing in quotation marks:

```text
echo "good      morning"
```

Inside quotation marks a space is part of the word, exactly as it was part
of a piece of text in a program.

</details>

<details>
<summary>What does <code>echo</code> print when you give it nothing at all?</summary>

An empty line. It printed everything it was handed, which was nothing, and
then ended the line as it always does.

</details>
:::

::: master
A terminal looks unfriendly because it offers you nothing. There are no
buttons to try and no menus to read. In return it does precisely what you
say, the same way every time, and what you said stays on the screen to be
read again. After a few weeks most people find they prefer it.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- A **terminal** is a window of text: you type a line, the machine answers
  below.
- The **prompt** means the machine is ready. It ends in `$`, and you do not
  type it.
- A **command** is the name of a program, then its **arguments**, with spaces
  between.
- **Silence means it worked.**
- `command not found` means there is no program of that name. Check the
  spelling, the capitals and the spaces.
- The **up arrow** brings back what you typed before.

The prompt said you were at a place called `~`. Next: where that is, and how
to move about.

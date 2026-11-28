+++
title = "Why keep history"
summary = "Work changes as it is made. Keeping every step, and the tool that keeps them: jj."
+++

When you write, you make mistakes, and you change your mind. A program that
worked on Tuesday is broken on Thursday, and you cannot remember what you
did on Wednesday. So people who write programs keep **every version** of
their work, not only the last one.

You could do this by hand: copy the whole folder each evening and name the
copies `poem-monday`, `poem-tuesday`, `poem-final`, `poem-final-2`. People
did, and it goes wrong in all the ways you would guess.

A tool that does the keeping for you is called **version control**. The one
this school teaches is called **jj** (the word is *jujutsu*, said in two
letters).

## A row of changes

jj keeps your work as a row of **changes**. A change is one step: "added the
second line", "mended the spelling". Each change remembers what the files
looked like when it was made. So you can always ask: what did this look
like three steps ago? What exactly did that step do?

## A real terminal

The earlier pages had a practice desk: a pretend terminal that lived in the
page. This subject has **a real one**. It runs on one of the school's
machines, in a small room that is yours alone, and jj is installed in it.
Nothing you type there can harm anything, yours or the school's.

It is started for you when you press **Open the terminal**, and the first
time takes a few seconds. **Begin afresh** sets the desk out again as it
was, as often as you like.

::: tehon
Someone has been writing a poem, one line at a time, and jj kept each step.
Open the terminal. First read the poem as it stands now:

```text
cat pond.txt
```

Then ask jj how it came to be:

```text
jj log
```

jj draws the changes as a line, **newest at the top**. Read it from the
bottom up and you read the poem being written: *the first line*, *the
second line*, *the last line*.

The picture beside the terminal shows the same row. It is drawn from what jj
knows, and it will follow along through all the pages to come.
:::

<tera-term name="history"></tera-term>

::: copy
Do those two things yourself: `cat pond.txt`, then `jj log`.

In what `jj log` prints, each change has a line of its own, with a short word
of jumbled letters at the start, such as `qpvuntsm`. That is the change's
**id**: its name, made up by jj. Yours will be different letters from
anyone else's. You will use these ids from the fourth page on.
:::

::: vary
The marks at the left of `jj log` mean something. Find one of each:

- `◆` at the very bottom is the **root**: the empty beginning that every
  history has.
- `○` is a change.
- `@` is the change **you are standing in**. The next page is about that
  one.
:::

::: master
You have not changed anything yet, and that is right. First see that the
history is there. Then make some.
:::

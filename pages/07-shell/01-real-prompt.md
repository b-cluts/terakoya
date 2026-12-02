+++
title = "A real prompt"
summary = "The shell is a program like any other. Asking it what a command is, and asking a command what it can do."
+++

On the first path you sat at a practice desk. It looked like a terminal, and
it was a pretend one: a small script in the page that knew a handful of
commands.

The terminal on this page is real. It is a machine of your own, started
when you ask for it, and what you type goes to the same program that people
who work at terminals type to all day. If it gets into a muddle, **Begin
afresh** sets the desk out again as it was.

## The shell

When you type a line and press Enter, something has to read that line and
decide what to do about it. That something is a program, and it is called
the **shell**. The one here is named **bash**, and it is the one you will
meet on most Linux machines.

The shell's work is simple to say:

1. It shows you the prompt, and waits.
2. It reads the line you type.
3. It works out which program the first word names, and starts it, handing
   it the rest of the words.
4. It waits for that program to finish, and shows the prompt again.

So when you type `ls notes`, it is the shell that reads it, and a program
called `ls` that lists the folder. They are two different programs. Most of
what you learn on this path is about one or the other: how the shell reads
your line, and what the programs it starts can do.

::: tehon
The desk below has a few files on it. Open the terminal and ask the shell
what kind of thing `ls` is:

```text
type ls
```

It answers `ls is /bin/ls`. That is a path, like the ones you met at the
practice desk: `ls` is a file, kept in the folder `/bin`, and the shell
starts it when you say its name.

Now ask the same about `cd`:

```text
type cd
```

This time the answer is `cd is a shell builtin`. There is no file called
`cd`. Moving from folder to folder is something the shell does itself,
because it is the shell that has to remember where you are.

Those are the two kinds of command you will meet most: programs kept in
files, and the few things the shell does itself.
:::

<tera-term name="shell-prompt"></tera-term>

## Asking what a command can do

Nobody remembers every letter that every command takes. People who have
worked at a terminal for twenty years still ask. What they know is *how* to
ask, and that is worth more than a memory full of letters.

::: copy
Ask the shell about `cd`, as the model did:

```text
type cd
```

Most programs will tell you about themselves if you give them the word
`--help`. Ask `ls`:

```text
ls --help
```

It prints a line saying how it is used, and then a long list: each letter
it understands, with a few words on what that letter does. It is far too
long for the screen. To read it a screenful at a time, hand it to `less`
with a pipe:

```text
ls --help | less
```

Space shows the next screenful, `b` goes back one, and `q` leaves. Near
the end of the list is `-1`, *list one file per line*.

Try what you just read:

```text
ls -1
```

The names come one to a line. You did not have to be told that `-1` does
this. The program told you.
:::

::: vary
Somewhere on this desk is a file that plain `ls` does not show, because its
name begins with a dot. Read through what `ls --help` says, find the
letter that includes such names, and use it. Then read the file with `cat`.

`cd` is not a program, so it has no `--help` of its own. The shell answers
for the things it does itself:

```text
help cd
```

And `help` by itself lists every one of them. There are more than you would
guess. Look for `type` in the list: you have been using a builtin to ask
about builtins.
:::

::: master
The `ls` on this desk is the one most Linux machines have, and it knows a
great many letters. Some machines carry a smaller one, to save room, and
a Mac's differs again. Each knows some letters the others do not.

That is the ordinary state of things, and it is why asking matters more
than remembering. The same command differs a little from one machine to
the next. `--help` always tells you about the one in front of you.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- The **shell** is the program that reads the line you type. Here it is
  **bash**.
- The first word of a line names a command. The shell finds it, starts it,
  and waits for it to finish.
- `type name` says what a command is: a program in a file, or a **builtin**,
  something the shell does itself.
- `name --help` asks a program what it can do. `help name` asks the shell
  about a builtin.
- The same command differs a little between machines. Ask the one in front
  of you.

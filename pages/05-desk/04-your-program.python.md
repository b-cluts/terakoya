+++
title = "Your own program, at the desk"
summary = "A program is a file. Running it, feeding it, and joining it to the others."
+++

Two halves of this school now meet. In one you learned to write programs. In
the other you learned to work at a terminal, where every command is a
program. This page puts a program of yours among them.

## A program is a file

The programs you wrote in the boxes on these pages vanished when you left
the page. To keep a program, you save it as a file. A Python program is a
file of plain text, and by custom its name ends in `.py`.

<tera-desk name="program.python"></tera-desk>

This desk has three programs on it. Look at the first.

```text
cat hello.py
```

One line of Python, which you could have written on your first day of names.
It is only text. `cat` can read it, and so could `wc` or `grep`.

## Running it

To run it, hand the file to the program called `python3`.

```text
python3 hello.py
```

`python3` is the program that understands Python. It reads the file from the
top, one line at a time, and does what each line says. Every box you pressed
**Run** on was doing this for you.

So the command has the shape you already know: the name of a program, and an
argument. The program is `python3`, and the argument is the name of the file
holding **your** program.

::: oku inside-a-program
What is actually inside a program's file?
:::

## A program that reads

Until now your programs have only written. Here is one that reads.

```text
cat greet.py
```

```python
print("What is your name?")
name = input()
print("Good morning, " + name)
```

`input()` is a function that reads one line of the program's **input** and
hands it back as text. Run the program, and when it asks, type your name and
press Enter.

```text
python3 greet.py
```

The program stopped at `input()` and waited for you. Its input came from the
keyboard, because nothing said otherwise.

## Feeding it through a pipe

Now say otherwise.

```text
echo Hana | python3 greet.py
```

This time it did not wait. The pipe supplied the line, and `input()` read it
from there. The program is the same in every letter. It asked for a line of
input and it got one. Where the line came from is not its business.

Look at `double.py`.

```python
number = int(input())
print(number * 2)
```

`input()` always hands back **text**, even when what was typed looks like a
number. That is the lesson of the kinds page: `"21"` is not `21`. So the
program uses `int(...)` to get the number.

```text
echo 21 | python3 double.py
```

And its output can go wherever any output can go: into a file with `>`, or
on down another pipe.

```text
echo 21 | python3 double.py > answer.txt
cat answer.txt
```

Your program is now a tool like `sort` and `wc`. It reads input, it writes
output, and it can be put anywhere in a line.

::: copy
At the desk above:

1. Run `hello.py`.
2. Run `greet.py`, and answer its question.
3. Pipe a number into `double.py`.
4. Send the output of `hello.py` into a file.
:::

## Writing one of your own

A real desk has programs for writing and changing files, called **editors**.
There are many, and people grow fond of their own. The dojos will introduce
you to one.

The practice desk has a very plain editor of its own, called `edit`. It is
not a real command, and you will not find it elsewhere.

```text
edit mine.py
```

A box opens under the screen. Write a program in it, press **Save**, and run
it with `python3 mine.py`.

<tera-desk name="own.python"></tera-desk>

::: vary
Write each of these with `edit`, and run it.

A program that asks for a name, then asks for an age, and prints one line
using both. Remember that `input()` hands back text, and remember what
happened on the page about kinds colliding when text met a number.

Then a program `triple.py` that reads a number and prints three times that
number. Use it with a pipe:

```text
echo 14 | python3 triple.py
```

Last, join two programs. `double.py` is on this desk too. What will this
print? Decide first, then try it.

```text
echo 7 | python3 double.py | python3 triple.py
```

<details>
<summary>The answer</summary>

42. `echo` writes 7. `double.py` reads 7 and writes 14. `triple.py` reads 14
and writes 42.

Each program reads what the one before it wrote. You have composed two
programs of your own, exactly as you once composed two functions.

</details>
:::

::: master
Write programs that read their input and write their output, and say nothing
else. A program that chats ("Please enter a number:") is pleasant for a
person and useless in a pipe. `greet.py` chats, and `double.py` does not.
Most of the tools you will come to rely on are like `double.py`.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- A program is a **file** of text. A Python program's name ends in `.py`.
- `python3 name.py` runs it.
- `input()` reads one line of the program's input, as **text**.
- The input comes from the keyboard, or from a pipe, or from a file. The
  program is the same either way.
- A program that reads input and writes output can be joined to any other.

## The end of the path

That is the last page of the last subject.

You began with one bead, up or down. You know now that bytes are beads, that
a type is a way of reading them, that a name stands for a place in memory,
and that a program is lines carried out in order, repeated, chosen between
and gathered under names. You know what the stack and the heap are for. You
can sit at a terminal without alarm, and you can read what the machine says
when something does not fit.

None of that is advanced. All of it is what the advanced things are made of.

The terakoya stands at the foot of the path. Further up are the dojos, where
people train in earnest: in the shell you have just met, in Python, in Rust,
and in the keeping of work with version control. They will ask more of you
than this school has. You are ready to be asked.

Go well.

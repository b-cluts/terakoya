+++
title = "Your own program, at the desk"
summary = "A program is a file. Compiling it, running it, and joining it to the others."
+++

Two halves of this school now meet. In one you learned to write programs. In
the other you learned to work at a terminal, where every command is a
program. This page puts a program of yours among them.

## A program is a file

The programs you wrote in the boxes on these pages vanished when you left
the page. To keep a program, you save it as a file. A Rust program is a file
of plain text, and by custom its name ends in `.rs`.

<tera-desk name="program.rust"></tera-desk>

This desk has two programs on it. Look at the first.

```text
cat hello.rs
```

Three lines of Rust, which you could have written on your first day of
names. It is only text. `cat` can read it, and so could `wc` or `grep`.

## Two steps

The machine cannot run that text. It is written for people. Before a Rust
program can run it must be turned into a form the machine carries out
directly. That is called **compiling**, and the program that does it is the
**compiler**, `rustc`.

```text
rustc hello.rs
```

If the program fits together, `rustc` says nothing. Now run `ls`.

There is a new file, called `hello`, with no ending to its name. `rustc` made
it. That is your program in the machine's own form. It is not text, and `cat`
will not show it to you.

To run it, type its name with `./` in front.

```text
./hello
```

The `.` means "the folder I am in", as `..` means the folder above. So
`./hello` is a path: "the file `hello`, here". The desk needs that, because
when you type a bare word it looks for the program among its own commands,
and not in your folder.

So there are two steps, and they are different things.

- **Compiling**, `rustc hello.rs`, happens once. This is when Rust reads the
  whole program and checks it. Every error message you met on these pages,
  the mismatched types and the moved values, comes from this step.
- **Running**, `./hello`, can then happen as often as you like, with no
  compiler needed.

Every box you pressed **Run** on did both steps for you, one after the
other. That is why Rust's messages always arrived before anything was
printed.

If you change `hello.rs`, the file `hello` does not change with it. You must
compile again.

::: oku inside-a-program
What is actually inside a program's file?
:::

## A program that reads

Until now your programs have only written. Here is one that reads.

```text
cat double.rs
```

```rust
fn main() {
    let mut line = String::new();
    std::io::stdin().read_line(&mut line).unwrap();
    let number: i32 = line.trim().parse().unwrap();
    println!("{}", number * 2);
}
```

That is more to take in than anything since the shelves, and you can read
nearly all of it. Take it a statement at a time.

`let mut line = String::new();` makes an empty `String`, on the heap, which
can grow. It is `mut` because something is about to be put into it.

`std::io::stdin().read_line(&mut line)` reads one line of the program's
**input** and puts it into `line`. Look at how `line` is handed over: as
`&mut line`, a loan with leave to change. The function fills in your `String`
and gives it back. This is exactly what the lending page was for.

`.unwrap()` deals with the chance that the reading failed. Reading can go
wrong in ways arithmetic cannot. So `read_line` does not hand back a plain
answer. It hands back something that is either a success or a failure, and
`unwrap` says: "if this failed, stop the program now; otherwise carry on".
There are better ways to treat a failure, and the Rust dojo teaches them. For
a small program, stopping is honest.

`line.trim()` gives the text without the Enter at its end. `.parse()` turns
that text into a number, and it knows which type of number from the `i32`
you wrote on the left. Text may not be a number at all, so `parse` can fail
too, and it also gets an `unwrap`.

The line that was read is **text**, even when what was typed looks like a
number. That is the lesson of the kinds page, and it is why `parse` is
needed.

## Feeding it through a pipe

```text
rustc double.rs
echo 21 | ./double
```

The pipe supplied the line, and `read_line` read it from there. Had you run
`./double` alone at a real terminal, it would have waited for you to type
the number. The program is the same in every letter. It asked for a line of
input and it got one. Where the line came from is not its business.

(The practice desk cannot wait for typing in the middle of a Rust program,
so here, always feed it through a pipe.)

Its output can go wherever any output can go: into a file with `>`, or on
down another pipe.

```text
echo 21 | ./double > answer.txt
cat answer.txt
```

Your program is now a tool like `sort` and `wc`. It reads input, it writes
output, and it can be put anywhere in a line.

::: copy
At the desk above:

1. Compile `hello.rs`.
2. Run the program it made.
3. Compile `double.rs`, and pipe a number into the program.
4. Send the output of `hello` into a file.
:::

## Writing one of your own

A real desk has programs for writing and changing files, called **editors**.
There are many, and people grow fond of their own. The dojos will introduce
you to one.

The practice desk has a very plain editor of its own, called `edit`. It is
not a real command, and you will not find it elsewhere.

```text
edit mine.rs
```

A box opens under the screen. Write a program in it, press **Save**, then
compile it with `rustc mine.rs` and run it with `./mine`.

<tera-desk name="own.rust"></tera-desk>

::: vary
Write each of these with `edit`, compile it, and run it.

First, any program of your own that prints three lines.

Then a program `triple.rs` that reads a number and prints three times that
number. Begin from what `double.rs` does. Use it with a pipe:

```text
echo 14 | ./triple
```

Then see what happens when the input is not a number at all:

```text
echo fourteen | ./triple
```

<details>
<summary>What happened?</summary>

The program stopped itself with a message beginning `thread 'main'
panicked`. You met a panic on the heap page. `parse` could not make a number
out of `fourteen`, it handed back a failure, and `unwrap` did what it
promised: it stopped the program.

The message names the line in your file where it happened. Find the word
`unwrap` on that line.

</details>

Last, join two programs. `double.rs` is on this desk too. Compile it, and
then: what does this print? Decide first.

```text
echo 7 | ./double | ./triple
```

<details>
<summary>The answer</summary>

42. `echo` writes 7. `double` reads 7 and writes 14. `triple` reads 14 and
writes 42.

Each program reads what the one before it wrote. You have composed two
programs of your own, exactly as you once composed two functions.

</details>
:::

::: master
Write programs that read their input and write their output, and say nothing
else. A program that chats ("Please enter a number:") is pleasant for a
person and useless in a pipe. Most of the tools you will come to rely on stay
silent until they have an answer.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- A program is a **file** of text. A Rust program's name ends in `.rs`.
- `rustc name.rs` **compiles** it, checking it and making a new file the
  machine can run. `./name` **runs** that file.
- Change the text, and you must compile again.
- `read_line(&mut line)` reads one line of the program's input into a
  `String`, as **text**. `.trim().parse()` makes a number of it.
- `.unwrap()` means "if that failed, stop here".
- The input comes from the keyboard, or from a pipe, or from a file. The
  program is the same either way.

## The end of the path

That is the last page of the last subject.

You began with one bead, up or down. You know now that bytes are beads, that
a type is a way of reading them, that a name stands for a place in memory,
and that a program is statements carried out in order, repeated, chosen
between and gathered under names. You know what the stack and the heap are
for, and who owns what is on them. You can sit at a terminal without alarm,
and you can read what the machine says when something does not fit.

None of that is advanced. All of it is what the advanced things are made of.

The terakoya stands at the foot of the path. Further up are the dojos, where
people train in earnest: in the shell you have just met, in Rust, in Python,
and in the keeping of work with version control. They will ask more of you
than this school has. You are ready to be asked.

Go well.

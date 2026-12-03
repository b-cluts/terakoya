+++
title = "The long message"
summary = "A panic names the line where it happened. A backtrace names every call that led there, and is read for the first line that is yours."
+++

A panic tells you the line where the trouble was noticed. You have
seen that this is often not where it was caused. The function that
panicked was handed something bad, by a function that was handed it
by another. To find where the bad thing came from, you need to know
who called whom.

The machine knows. It keeps a shelf on the stack for every call that
has not yet finished, and when a program panics, it can read those
shelves out for you. The list is called a **backtrace**.

From here on the path is at the real terminal, with cargo, as the end
of the sabi path was.

## A report that stops halfway

There is a project called `report` on your desk. Read its program
before you run it.

```text
cd report
cat src/main.rs
```

<tera-term name="mushi-backtrace"></tera-term>

Four functions. `main` goes through the roll and prints a line for
each student. `line_for` makes one line. It calls `parse` to take the
line of text apart, and `average` to work out the mark. Run it.

```text
cargo run
```

```text
hana: 81
ken: 67

thread 'main' (98) panicked at src/main.rs:12:5:
attempt to divide by zero
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

Two lines of the report, and then a panic. Read it as the earlier
page taught. The place is line 12 of `src/main.rs`, and the trouble
is a division by zero. Line 12 is the division in `average`.

But `average` is correct for every list that has marks in it. Somebody
handed it a list with none. The message does not say who, and its
last line tells you how to find out.

## Asking for it

`RUST_BACKTRACE=1` is a setting handed to one command: a name and a
value, written on the same line before it.

::: tehon
```text
RUST_BACKTRACE=1 cargo run
```

```text
thread 'main' (112) panicked at src/main.rs:12:5:
attempt to divide by zero
stack backtrace:
   0: __rustc::rust_begin_unwind
             at /rustc/.../library/std/src/panicking.rs:676:5
   1: core::panicking::panic_fmt
             at /rustc/.../library/core/src/panicking.rs:80:14
   2: core::panicking::panic_const::panic_const_div_by_zero
             at /rustc/.../library/core/src/panicking.rs:175:17
   3: report::average
             at ./src/main.rs:12:5
   4: report::line_for
             at ./src/main.rs:17:29
   5: report::main
             at ./src/main.rs:23:24
   6: <fn() as core::ops::function::FnOnce<()>>::call_once
             at /rustc/.../library/core/src/ops/function.rs:250:5
```

Each numbered entry is one call that had not finished when the
program stopped: the function's name, and under it the file and line
it had reached. The newest is at the top, as shelves are stacked.
Read downward and you go back in time, from the panic to the start
of the program.
:::

## Reading it

It looks like a great deal. Most of it is not yours, and the skill is
in passing over what is not.

- Entries 0, 1 and 2 are Rust's own machinery for panicking. Their
  names begin `core::` or `__rustc::`, and their files are under
  `/rustc/`. They are how the message got printed. Pass over them.
- **Entry 3 is the first that is yours.** Its name begins `report::`,
  the name of your project, and its file is `./src/main.rs`. It is
  `average`, at line 12: the place the short message already gave.
- **Entry 4 is who called it**: `line_for`, at line 17. That is the
  line holding `average(&marks)`.
- **Entry 5 is who called that**: `main`, at line 23, in the loop.
- Entry 6 is Rust's machinery again, for starting `main`.

So the story, read upward from the bottom: `main` was going through
the roll, and called `line_for`, which called `average`, which
divided by nothing.

The rule for reading any backtrace is: **go down from the top to the
first line that is yours, and start there.** Then go on down, one
call at a time, asking of each whether this is where the bad value
was made.

## What the backtrace cannot say

It names the functions and the lines. It does not name the values.
`main` was "in the loop", but on which student? `line_for` was handed
a line of text, but which?

You do not need a look for this one, because the program printed its
own evidence before it died. It got through `hana` and `ken`. The
next on the roll is `yuki`, and her line has a name and no marks.

Put the two together. `parse` handed back an empty list for yuki,
which is honest: she has no marks. `line_for` passed the empty list
to `average` without a thought. `average` divided by its length.

::: copy
Mend it so that the whole report is printed, and yuki's line says
`yuki: no marks`. You did this very mending in the page's boxes, a
few pages ago: have `average` hand back an `Option`, and have
`line_for` answer for both cases.

```text
hana: 81
ken: 67
yuki: no marks
sora: 90
```
:::

::: vary
<details>
<summary>Where was the fault: in <code>average</code>, in <code>line_for</code>, or in the roll?</summary>

There is a fair case for each, and deciding is part of debugging.

The roll is not at fault. A student with no marks yet is a real
thing, and a program for a school must expect one.

`average` was written as though every list has something in it, and
its first line promised an `i32` that it could not always give. And
`line_for` trusted it. The mending you were asked for puts the
honesty in `average`, where every caller, now and later, must meet
it. Mending it only in `line_for`, with a check before the call,
would leave the trap set for the next caller.

The backtrace showed you all three places. It could not choose among
them. That part is yours.

</details>

<details>
<summary>Try <code>RUST_BACKTRACE=full cargo run</code> on the broken program, if you kept a copy. When would you want it?</summary>

It shows every entry, including a good many of Rust's own that the
short form leaves out, with the address of each. It is the same
story with more of the machinery showing.

You will rarely need it. The short form is chosen to show your part
and a little either side. Reach for `full` when the short one seems
to be missing a step you know must be there.

</details>
:::

::: oku real-stack
A backtrace is the stack read aloud. What is really on it for each call?
:::

::: master
Do not be frightened by the length of a backtrace, and do not skip it
for that reason either. Nearly all of it can be passed over at a
glance, by the names alone. Train your eye to run down the left edge
looking for the name of your own project. With practice it takes a
second, and it tells you something no amount of thought can: not
where the program might have been, but where it was.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- A **backtrace** lists every call that had not finished when the
  program panicked, the newest first.
- `RUST_BACKTRACE=1 cargo run` asks for one.
- Go down to the first entry that is yours: its name begins with your
  project's name, and its file is under `src/`.
- Each entry below is the caller of the one above. Follow them down
  to where the bad value was made.
- A backtrace gives functions and lines, and not values. What the
  program printed before it stopped often supplies the rest.

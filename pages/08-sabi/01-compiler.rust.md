+++
title = "What the compiler says"
summary = "A compiler's message has a fixed shape. Learning to read every part of it."
+++

On the first path the compiler refused several of your programs, and each
time you read enough of its message to mend the fault. From here on you
will meet it far more often, so this page slows down and reads one message
properly. Every message has the same parts, in the same places.

In the Rust dojo there is a saying: *evidence before action*. The
compiler's message is the evidence. Students who change the program before
they have read it lose more time than the reading would have cost.

## The parts of a message

::: tehon
Run this. It will be refused.

```rust-cell
fn main() {
    let marks: i32 = "eighty";
    println!("{}", marks);
}
```

Now read what came back, a part at a time.

- **`error[E0308]: mismatched types`**. The first line says what kind of
  fault it is, in a few words. `E0308` is the fault's number. Each kind
  has its own, and people who write Rust come to know the common ones.
- **`--> main.rs:2:22`**. Where: the file, the line, and how many
  characters along the line.
- **The line itself**, copied out from your program, with marks beneath
  it. `^` marks sit under the very place the compiler means, and the
  words beside them say what is wrong with it: *expected `i32`, found
  `&str`*.
- **A second set of marks**, of `-`, under `i32`: *expected due to
  this*. The compiler is showing its reasoning. It expected a number
  **because** you wrote `i32` there.
:::

So a message answers three questions: what kind of fault, where, and why
the compiler thinks so. Often there is a fourth part.

## Help

```rust-cell
fn main() {
    let total = 70 + 85 + 90;
    println!("{}", totl);
}
```

The last part of this one begins **`help:`**. Where the compiler can
guess what you meant, it says so, and shows the line as it should be.
Here it has noticed a name that is nearly the one you typed.

The help is a guess, and usually a good one. Read it, decide whether it
is what you meant, and only then take it.

```rust-cell
fn main() {
    let count = 0;
    count += 1;
    println!("{}", count);
}
```

This one has help as well, and you met the reason on the first path: a
name cannot be given a second value unless it was made with `mut`.

## More than one

A program may have several faults, and the compiler reports as many as it
can find, one after another.

```rust-cell
fn main() {
    let name = "Hana";
    let marks = vec![70, 85, 90];
    let mut total = 0;
    for mark in marks {
        total += mrak;
    }
    println!("{} has {}", nme, total);
}
```

Always begin with the **first**. A fault early in a program can confuse
the compiler about what follows, so later messages are sometimes only
echoes of an earlier one. Mend the first, run it again, and see what is
left.

::: copy
This program should print `Hana: 245`. It has three faults. Mend them one
at a time, the first message first, running it after each.

<tera-want prints="Hana: 245" lacking="It runs, but it does not print Hana: 245 yet."></tera-want>

```rust-cell
fn main() {
    let name: String = "Hana";
    let marks = vec![70, 85, 90];
    let total = 0;
    for mark in &marks {
        total += mark;
    }
    println!("{}: {}", name, totl);
}
```
:::

::: vary
The same fault can be mended in more than one way, and the compiler's
help offers only one of them.

In the box above, one message suggested `.to_string()`, which makes a
`String` out of the text. There was another mending: the name on that
line never needed to be a `String` at all. What would you change to keep
it as a `&str`?

<details>
<summary>An answer</summary>

Change the type written after the name: `let name: &str = "Hana";`, or
leave the type out and let Rust work it out.

Both mendings make the program run. Which is right depends on what the
program needs. Here nothing ever grows or changes the name, so a `&str`
says what is true. The compiler can tell you where two things disagree.
It cannot tell you which of the two you meant.

</details>
:::

::: master
Read the whole message before touching the program, and read it from the
top. The kind of fault, the place, the marks, the help. Most of the time
that takes ten seconds and the mending takes five. The habit to avoid is
changing something that looks likely, running it, and changing something
else: that way you end with a program that runs and that you no longer
understand.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- A message begins with the **kind of fault** and its number, such as
  `E0308`.
- `-->` gives the **place**: file, line, and character.
- Your own line is shown with **marks** under the exact spot, and words
  saying what is wrong there. Marks of `-` show what led the compiler to
  expect otherwise.
- **`help:`** is the compiler's guess at the mending. Read it, then
  decide.
- Mend the **first** message first, and run again.
- Read before you change anything.

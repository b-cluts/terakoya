+++
title = "When kinds collide"
summary = "The first error message, read calmly."
+++

On the last page every value went into a name of the right type. This page is
about what happens when one does not, and about the most useful habit you
will learn in this school.

Run this.

```rust-cell
fn main() {
    let age: i32 = "12";
    println!("{}", age);
}
```

Nothing was printed, and Rust wrote several lines in red.

This is called an **error message**. Almost everyone's first feeling on
seeing one is that they have broken something, or been told off. Neither is
so.

**The machine is not angry. It is speaking.** Rust found something in your
program that does not fit together, and it has stopped to tell you, as
exactly as it can, where and why. Nothing is broken. Nothing has been lost.
An error message is the most helpful thing a machine ever says to you, and
people who write programs for a living read dozens of them a day.

Notice also that the program did not run at all. Rust reads the whole page
and checks it first. If anything is wrong, it does not start. Whatever is
wrong with a Rust program, you usually hear about it before the program has
done anything.

So let us read this message.

## Reading from the top

Here it is again.

```text
error[E0308]: mismatched types
 --> main.rs:2:20
  |
2 |     let age: i32 = "12";
  |              ---   ^^^^ expected `i32`, found `&str`
  |              |
  |              expected due to this

error: aborting due to 1 previous error

For more information about this error, try `rustc --explain E0308`.
```

**The first line is the summary.** `mismatched types`: two types were
supposed to be the same, and are not. The code in square brackets is a
catalogue number for this sort of error. You can ignore it.

**The second line is the place.** Your page is saved as a file called
`main.rs` before Rust reads it. `2:20` means line 2, and 20 characters along
it.

**Then comes a picture.** Rust prints the line itself and draws on it.

- The `^^^^` marks sit under the part that is wrong, which is `"12"`. Beside
  them: expected `i32`, found `&str`. Rust expected a whole number and found
  text.
- The `---` marks sit under the reason Rust expected a number: you wrote
  `i32` there yourself.

Now it makes sense. You promised that `age` would be an `i32`, and then
handed it text. The quotation marks made `"12"` text.

The last two lines are routine. *Aborting* only means Rust has stopped
checking. The final line offers a longer explanation, which you can leave for
now.

## Mending it

Rust has told you what does not fit. It cannot tell you what you **meant**,
because there are two sensible things you might have meant.

Perhaps you wanted a number. Then the quotation marks should go:

```rust-cell
fn main() {
    let age: i32 = 12;
    println!("{}", age);
}
```

Or perhaps you wanted text. Then the type should change:

```rust-cell
fn main() {
    let age: &str = "12";
    println!("{}", age);
}
```

Both run. Only you know which you wanted.

::: copy
This program is meant to print how old someone will be next year. It stops
with an error. Run it, read the message from the top, and mend it.

```rust-cell
fn main() {
    let name: &str = "Hana";
    let age: i32 = "12";
    let next_year: i32 = age + 1;
    println!("{}", name);
    println!("{}", next_year);
}
```
:::

## Three more you will meet

**Changing a name that was not made changeable.**

```rust-cell
fn main() {
    let age = 12;
    age = 13;
    println!("{}", age);
}
```

Read the first line of the message, then look further down for the word
`help`. Rust often suggests the mending itself, and here it shows you exactly
where to add `mut`. Read the suggestion before taking it, though. It is a
guess at what you meant.

**A number too big for its beads.**

```rust-cell
fn main() {
    let beads: u8 = 256;
    println!("{}", beads);
}
```

You know why this cannot work, because you have counted a byte on the
soroban. Rust knows too, and its note says so: the range of a `u8` is
`0..=255`, which is Rust's way of writing "0 up to and including 255".

**A name Rust has never heard of.**

```rust-cell
fn main() {
    let age = 12;
    println!("{}", agee);
}
```

There is no `agee`. Rust has looked for a name that is nearly the same and
offers it. It is nearly always a slip of the finger.

## The habit

When the red text appears:

1. **Read the first line.** What does Rust say is wrong?
2. **Find the place**: the line number, and the marks under the line.
3. **Look for `help`.** Rust may have suggested a mending.
4. **Change one thing**, and run it again.

Change one thing only. If you change three things at once and the message
changes, you will not know which of them did it.

If Rust reports several errors at once, mend the **first** and run again. The
later ones are often caused by the first and vanish with it.

::: vary
The best way to stop fearing error messages is to cause them on purpose.

Start from the program below, which runs. Break it so that Rust reports
mismatched types. Read the message. Then put it right and break it a
different way, and see how many different messages you can collect.

<tera-want fails="error" lacking="That ran without complaint. Break it on purpose, and read what Rust says."></tera-want>

```rust-cell
fn main() {
    let mut count: i32 = 3;
    let label: &str = "beads";
    count = count + 1;
    println!("{} {}", count, label);
}
```

Things to try: take away a semicolon, take away `mut`, put quotation marks
round the 3, or misspell `label` on the last line.
:::

::: master
You will see error messages every day for as long as you write programs.
What changes with practice is how long you spend alarmed before you start
reading. Bring that down to nothing.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- An **error message** is the machine telling you what does not fit. It is
  help, not blame.
- Rust checks the whole program **before** running it. If there is an error,
  nothing runs.
- Read the **first line** for what is wrong, then the **line number**, then
  the **marks** under the line.
- Look for **`help`**: Rust often suggests the mending.
- Mend the **first** error, change **one thing**, and run it again.

That is the end of names. You can tie a name to a value, say what type the
value is, and read what Rust says when the types do not fit. Next come the
strokes: programs that do more than one thing.

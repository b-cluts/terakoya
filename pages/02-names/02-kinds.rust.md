+++
title = "Kinds of values"
summary = "Number, text and truth. A kind is a way of reading beads."
+++

At the end of the beads you met an awkward fact: the byte `01000001` is 65,
and it is also the letter A, and the byte itself does not know which. What
decides is how it is read.

A program has to keep track of that for every value it holds. So every value
has a **kind**, which says how its beads are to be read. The proper word for
a kind is a **type**, and from here on we will use it.

Rust takes types more seriously than most languages. Every name has exactly
one type, it is settled before the program runs, and it never changes.

## Writing the type down

Until now you have let Rust work the type out for itself. You can also state
it, with a colon after the name:

::: tehon
```rust-cell
fn main() {
    let age: i32 = 12;
    let name: &str = "Hana";
    let ready: bool = true;
    println!("{} {} {}", age, name, ready);
}
```

Read `let age: i32 = 12;` as "let age, which is an i32, hold 12".

The last line has three gaps and three values. They are filled in order.
:::

Here are the types on this page:

| Type | What it is | Examples |
|:--|:--|:--|
| `i32` | a whole number | `12`, `0`, `-3` |
| `u8` | a whole number that fits in one byte | `0`, `65`, `255` |
| `char` | a single character | `'A'`, `'7'` |
| `&str` | text | `"Hana"`, `"12"` |
| `bool` | truth | `true`, `false` |

Two things about that table.

A single character goes in **single** quotation marks, and text goes in
**double** ones. `'A'` is a `char`. `"A"` is text that happens to be one
character long. Rust treats them as different types.

The `&` in `&str` has a meaning that belongs to a later subject, the shelves.
For now, read `&str` as "text".

## The numbers say how many beads

Look at the two number types. The digits in their names are counts of bits.

- `u8` is **8** bits: one byte. You know exactly what it can hold, because
  you have counted it on the soroban: 0 to 255.
- `i32` is **32** bits: four bytes. That is enough to count past two thousand
  million, in either direction.

The letter says whether the number may go below zero. `u` is for *unsigned*,
meaning no minus sign, so zero and upward only. `i` is for *integer*, which
may be negative.

Rust wants to know this because it sets aside exactly that many beads for the
value, and no more.

::: oku negatives
How can beads mean a number below zero?
:::

## Why the machine cares

Because the type decides how the beads are **read**.

::: tehon
Here is one byte, holding 65. It is printed twice: first as it is, and then
read as a character.

```rust-cell
fn main() {
    let beads: u8 = 65;
    println!("{}", beads);
    println!("{}", beads as char);
}
```

The word `as` asks for a value to be read as another type. The beads are the
ones you set by hand on the ASCII page.
:::

It works in the other direction too:

```rust-cell
fn main() {
    println!("{}", 'A' as u8);
    println!("{}", '7' as u8);
}
```

The second line is the trap from the ASCII chart. `'7'` is a character, and
its byte is 55. It is not the number seven.

::: copy
Find the numbers for the first letter of your name, as a capital and as a
small letter. They should be 32 apart. Then turn 0x4A back into a letter.
Rust understands the `0x` mark, so you can write `0x4A as char`.

```rust-cell
fn main() {

}
```
:::

## Truth

The type `bool` has only two values, `true` and `false`. It is named after
George Boole, who worked out the arithmetic of true and false in the 1840s.

You seldom write them out. Usually you get one as the answer to a question:

```rust-cell
fn main() {
    println!("{}", 12 > 5);
    println!("{}", 12 < 5);
    println!("{}", 3 + 4 == 7);
}
```

`>` asks "is it greater than?" and `<` asks "is it less than?". To ask "are
these equal?" you write **two** equals signs, `==`, because a single `=`
already means "let this name hold".

A value that is one of two ways should sound familiar. A `bool` is a bit,
with a type that says to read it as an answer and not as a number.

::: vary
Make four names, with the types `i32`, `char`, `&str` and `bool`. Write each
type down after a colon, and print all four.

<tera-want prints="\S" has=":\s*i32|||:\s*char|||:\s*&amp;str|||:\s*bool" lacking="It runs. This box asks for four names with their types written after a colon: i32, char, &amp;str and bool, and all four printed."></tera-want>

```rust-cell
fn main() {

}
```

Then predict what this prints before you run it. The chart from the letters
page will help.

```rust-cell
fn main() {
    let letter: u8 = 'a' as u8;
    let shifted: u8 = letter - 32;
    println!("{}", shifted as char);
}
```

<details>
<summary>What happened?</summary>

It printed `A`. The small `a` is byte 97. Taking away 32 gives 65, and 65 read
as a character is the capital `A`. You did this on the soroban by moving one
bead. Here the same thing is done with arithmetic.

</details>
:::

::: master
When a program does something odd with a value, the first question is always
the same: what type is it? In Rust you can always find out, because you can
write the type down yourself and see whether Rust agrees.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- Every value has a **type**, which says how its beads are to be read.
- In Rust a name has one type, fixed before the program runs.
- You can state it: `let age: i32 = 12;`
- `i32` and `u8` are whole numbers of 32 bits and 8 bits. `char` is one
  character, `&str` is text, `bool` is truth.
- `'A'` with single marks is a character. `"A"` with double marks is text.
- `as` reads a value as another type: `65 as char` is `'A'`.
- `=` means "let this name hold". `==` asks "are these equal?".

On the next page we put a value where a different type was expected, and read
what Rust says about it.

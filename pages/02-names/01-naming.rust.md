+++
title = "Naming a value"
summary = "Tying a name to a value, and changing what the name holds."
+++

In the last subject you set values on the beads by hand. From here on you
will tell the machine what to do in writing, and it will set the beads for
you.

A piece of writing that tells a machine what to do is called a **program**.
The programs on these pages are written in a language called **Rust**.

## The writing box

Below is a box with a small Rust program in it. Press **Run**.

```rust-cell
fn main() {
    println!("{}", 12);
}
```

It takes a moment. Rust reads your whole program and checks it before running
any of it. That checking is the heart of Rust, and you will come to rely on
it.

There are three things to see in this program.

**The frame.** Every Rust program has `fn main() {` at the top and `}` at the
bottom. For now, treat these as the frame around your writing. What goes
between them is the program. You will learn what the frame means when we come
to strokes.

**The line that does something.** `println!` asks the machine to show you a
value. Inside its brackets are two things: `"{}"`, which is a pair of curly
brackets marking a gap, and after the comma, the value that goes in the gap.

**The semicolon.** Each instruction ends with `;`, the way a sentence ends
with a full stop.

The box is yours to write in. Change the 12 to another number and run it
again. If you make a mess, **Put it back** restores what was there.

## A name for a value

A value that has only been shown is gone a moment later. To keep one, give it
a **name**.

::: tehon
```rust-cell
fn main() {
    let age = 12;
    println!("{}", age);
}
```

The line beginning `let` makes a name, `age`, and ties it to the value 12.
The next line asks to see whatever `age` holds.
:::

The `=` sign here does not mean what it means in arithmetic. It is not a
statement that two things are equal. It is an **instruction**: *let this name
hold this value*. Rust even spells it out: `let age = 12`.

Somewhere in the machine there are now beads set to 12. You do not need to
know where. The name is how you ask for them.

::: copy
This box has only the frame. Type the two lines yourself, with your own age,
and run them. Typing it is the point. Do not paste.

```rust-cell
fn main() {

}
```
:::

## Changing what a name holds

In Rust, a name keeps the value it was given. If you want a name whose value
can change, you must say so when you make it, by writing `mut` after `let`.
The word is short for *mutable*, which means changeable.

::: tehon
```rust-cell
fn main() {
    let mut age = 12;
    println!("{}", age);
    age = 13;
    println!("{}", age);
}
```

The machine works through a program from the top line to the bottom, one line
at a time. So this prints 12, and then 13.

Notice that `let` appears only once. `let` **makes** a name. The later line
`age = 13;` gives a new value to a name that already exists.
:::

A name holds **one value at a time**. After the line `age = 13;` the 12 is
gone.

Why does Rust make you ask? Because a value that changes when you did not
expect it to is one of the commonest causes of a broken program. In Rust,
nothing changes unless you said at the start that it might.

You can also use what a name holds to work out its next value:

```rust-cell
fn main() {
    let mut age = 12;
    age = age + 1;
    println!("{}", age);
}
```

As arithmetic, `age = age + 1` would be nonsense. As an instruction it is
plain. The machine does the right-hand side first: it looks up `age`, finds
12, and adds 1. Then it ties the name `age` to the answer.

## Text

Values are not only numbers. Text goes between double quotation marks:

```rust-cell
fn main() {
    let name = "Hana";
    println!("{}", name);
    println!("{}", "name");
}
```

Look at what the last two lines print. Without quotation marks, `name` is a
name, and the machine looks up what it holds. With them, `"name"` is simply
the four letters n, a, m, e.

The quotation marks are how you tell the machine "this is text, do not go
looking it up."

## Choosing names

You make names up, within a few rules:

- Letters, digits and the underscore `_` are allowed. Spaces are not.
- A name cannot begin with a digit.
- Capitals matter. `age` and `Age` are two different names.

Within those rules, choose names that say what is held. `age` is a good name.
`a` will have you guessing next week. Rust's custom is small letters only,
with an underscore between words: `first_name`. If you use capitals, Rust
will still run your program, but it will remark on it.

::: vary
Make three names of your own for three things about yourself, and print each
one. Use at least one number and at least one piece of text.

<tera-want prints="\S" has="(\blet\b[\s\S]*){3}|||\x22[^\x22{}]" lacking="It runs. This box asks for three names of your own, each printed, with at least one number and one piece of text."></tera-want>

```rust-cell
fn main() {

}
```

Then read this program **without running it**, and decide what it will print.

```rust-cell
fn main() {
    let mut a = 5;
    let b = a;
    a = 9;
    println!("{}", b);
}
```

<details>
<summary>What did it print, and why?</summary>

It prints 5.

The line `let b = a;` looks up what `a` holds at that moment, which is 5, and
ties `b` to that value. It does not tie `b` to `a`. When `a` is given 9 on the
next line, `b` is not disturbed.

</details>
:::

::: master
When a program surprises you, go through it one line at a time with a finger,
and say what each name holds after each line. That is not a beginner's trick.
Everybody who writes programs does it.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- A **program** is writing that tells the machine what to do, one line at a
  time, top to bottom.
- A Rust program sits inside the frame `fn main() { }`, and each instruction
  ends with `;`.
- `println!("{}", value);` shows a value.
- `let name = value;` makes a name and ties it to a value.
- A name's value cannot change unless it was made with `let mut`.
- Text goes in double quotation marks. Without them, the machine takes a word
  to be a name.

Numbers and text are different kinds of value. The next page is about kinds,
and why the machine cares.

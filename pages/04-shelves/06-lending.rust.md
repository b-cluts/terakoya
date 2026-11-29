+++
title = "Lending"
summary = "Letting a function use a value without giving it away. What the & means."
+++

On the last page, handing a `String` to a function gave it away for good.
Most of the time a function only needs to **use** a value for a moment. For
that, you lend it.

## The loan

::: tehon
```rust-cell
fn shout(text: &String) {
    println!("{}!", text);
}

fn main() {
    let name = String::from("Hana");
    shout(&name);
    println!("{}", name);
}
```

Two `&` marks have been added: one in the function's first line, and one
where it is called.
:::

Read `&` as "a loan of". `&name` is a loan of `name`. The parameter type
`&String` says "this function is lent a `String`, and does not own it".

Step through it to see what a loan is made of.

<tera-trace name="lend.rust"></tera-trace>

A loan is an address: a note of where the value is. It is the arrow again.
The function follows the note, uses what it finds, and when its shelf comes
off the note is thrown away. The value was never the function's to give
back.

Rust's own words for these are **reference**, for the note, and **borrow**,
for the lending. You met "borrow" in the last page's error message.

## Lending for a change

A plain loan lets the borrower look, and not touch. Try to change a borrowed
list:

```rust-cell
fn add_bonus(marks: &Vec<i32>) {
    marks.push(100);
}

fn main() {
    let mut marks = vec![70, 85];
    add_bonus(&marks);
    println!("{:?}", marks);
}
```

Rust refuses, and its `help` shows the mending. To lend something so that it
may be changed, write `&mut`, on both sides.

::: tehon
```rust-cell
fn add_bonus(marks: &mut Vec<i32>) {
    marks.push(100);
}

fn main() {
    let mut marks = vec![70, 85];
    add_bonus(&mut marks);
    println!("{:?}", marks);
}
```

`&mut marks` is "a loan of `marks`, with leave to change it".
:::

Look at what a reader of `main` can now tell at a glance. `shout(&name)`
cannot change `name`. `add_bonus(&mut marks)` may change `marks`. And a call
with no `&` at all gives the value away. In Rust, the line that calls a
function says what may happen to the value.

## The rule of loans

There is one rule, and Rust enforces it before the program runs.

**At any moment, a value may have any number of plain loans, or exactly one
`&mut` loan. Never both.**

Many may read together. One alone may write. Nobody reads while somebody
writes.

Here is a program that breaks it.

```rust-cell
fn main() {
    let mut marks = vec![70, 85];
    let first = &marks[0];
    marks.push(90);
    println!("{}", first);
}
```

Read the message. In Rust's messages a plain loan is an *immutable borrow*,
and a `&mut` loan is a *mutable borrow*.

`first` is a plain loan of part of the list, and it is still in use on the
last line. In between, `push` needs to change the list,
which takes a `&mut` loan. Both at once is refused.

This may look fussy. It is not, and you have the knowledge to see why. On the
heap page, the list grew. When a list outgrows its room, the heap gives it a
larger room somewhere else, moves the items across, and takes the old room
back. If that happened here, `first` would be left holding the address of
boxes that are no longer the list.

A note that leads to boxes which have been given back is called a **dangling
reference**. Using one is among the worst faults a program can have, because
nothing announces it. The program just reads whatever is there now. Rust
makes this impossible too.

The mending is to finish with the loan before changing the list. Move the
`println!` line up above the `push`, and run it again.

## What &str was all along

Since the kinds page you have been writing the type of text as `&str` and
reading the `&` as nothing in particular. Now it can be read properly.

A `&str` is **a loan of some text that lives somewhere else**. It is a note
of where the letters begin and how many there are. It owns nothing.

- Text written in a program, like `"Hana"`, is stored inside the program
  itself. A `&str` to it is a loan from the program, good for as long as the
  program runs.
- A `String` owns letters on the heap. A `&str` can be a loan of those
  letters too.

So a function that only needs to read text should ask for a `&str`. Then it
can be lent either sort.

```rust-cell
fn shout(text: &str) {
    println!("{}!", text);
}

fn main() {
    let name = String::from("Hana");
    shout(&name);
    shout("terakoya");
}
```

Take `String` when the function must own or grow the text. Take `&str` when
it only reads. Most functions only read.

::: copy
Write a function `total` that is lent a list of marks and hands back their
sum. `main` should still be able to print the list afterwards.

```rust-cell
fn main() {
    let marks = vec![70, 85, 90];

}
```

A `for` loop over a borrowed list hands you a loan of each item in turn. To
add up, you want the number itself, which is written `*mark`: "what this note
leads to". So the body of your loop will be something like `sum = sum +
*mark;`.

You should get 245.
:::

::: vary
For each of these, decide **before running it** whether Rust will accept it.

Two plain loans at once:

```rust-cell
fn main() {
    let name = String::from("Hana");
    let a = &name;
    let b = &name;
    println!("{} {}", a, b);
}
```

Two `&mut` loans at once:

```rust-cell
fn main() {
    let mut name = String::from("Hana");
    let a = &mut name;
    let b = &mut name;
    a.push_str("ko");
    b.push_str("ko");
    println!("{}", name);
}
```

<details>
<summary>The answers</summary>

The first is accepted. Any number may read together.

The second is refused: *cannot borrow `name` as mutable more than once at a
time*. Only one may write.

To mend it, use one loan and finish with it before making the next. If you
delete the line `let b = &mut name;` and change `b.push_str` to `a.push_str`,
it runs.

</details>
:::

::: master
Learners call this stage "fighting the borrow checker". It passes. Every
refusal is Rust pointing at a real way the program could have gone wrong,
which in another language you would have found weeks later, or never. Read
the message, find the two loans it names, and ask which of them should have
ended sooner.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- `&value` **lends** a value. The borrower gets a note of where it is, and
  owns nothing.
- A plain loan, `&`, may look. A `&mut` loan may change.
- **Any number of `&`, or exactly one `&mut`, never both at once.**
- A loan cannot outlast the value it leads to. Rust checks.
- `&str` is a loan of text that lives elsewhere: in the program, or in a
  `String`.
- The line that calls a function shows what may happen: `f(x)` gives away,
  `f(&x)` lends, `f(&mut x)` lends for a change.

That is the end of the shelves. You know what memory is, what the stack does
on every call, what the heap is for, and who owns what is on it. Ownership
and lending are what make Rust unlike other languages, and the Rust dojo
begins from exactly here.

One subject is left: the desk, where programs are kept, started, and joined
together.

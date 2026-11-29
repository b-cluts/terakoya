+++
title = "Lines in order"
summary = "A program is strokes made in order, and the order is part of the meaning."
+++

A written character is made of strokes, and the strokes are made in a set
order. A program is the same. Each line is one stroke, and the machine makes
them in the order you wrote them, from the top down.

You have been doing this for three pages already. This page looks at it
squarely, because everything else in this subject is built on it.

::: figure loom-cards
The cards of a Jacquard loom, first used in 1804. Each card is one row of the
cloth: a hole lets a thread lift, and no hole holds it down. The loom takes
the cards one at a time, in order. Lace them in a different order and you
weave a different cloth.
:::

Those cards are bits, a hole or no hole, and they are also a program: a
list of instructions carried out in order by a machine. The idea is more than
two hundred years old.

## One line, one thing

Each instruction in a program is called a **statement**. In Rust a statement
ends with a semicolon, and by custom each one has a line to itself.

::: tehon
```rust-cell
fn main() {
    let price = 120;
    let count = 3;
    let total = price * count;
    println!("{}", total);
}
```

Four statements. The star `*` means "multiplied by", because the keyboard has
no × sign.
:::

Now a first word about the frame. `main` is the name of the place where the
machine **begins**. It starts at the first statement after `fn main() {`,
works downward, and stops when it reaches the closing `}`. What `fn` and the
round brackets are for is the last page of this subject.

Here are the signs for arithmetic:

| Sign | Meaning | Example | Gives |
|:--|:--|:--|:--|
| `+` | add | `7 + 2` | `9` |
| `-` | take away | `7 - 2` | `5` |
| `*` | multiply | `7 * 2` | `14` |
| `/` | divide, and drop what is left over | `7 / 2` | `3` |

Look at the last row. Whole numbers divided give a whole number, and whatever
is left over is dropped. An `i32` has no beads for a half. Numbers with a
decimal point are a different type, and can wait.

::: oku floating-point
Why is 0.1 + 0.2 not quite 0.3?
:::

## Following with a finger

On the first page of names, the master said to go through a program one line
at a time and say what each name holds. Here is that done properly, for the
program above.

| After the statement | `price` | `count` | `total` |
|:--|:--|:--|:--|
| `let price = 120;` | 120 | | |
| `let count = 3;` | 120 | 3 | |
| `let total = price * count;` | 120 | 3 | 360 |
| `println!("{}", total);` | 120 | 3 | 360 |

A blank means the name does not exist yet. A table like this is called a
**trace**. When a program does something you did not expect, drawing its
trace is the surest way to find out why.

## The order is part of the meaning

Here are the same four statements, with the third moved to the top. Before
you run it, look at the trace above and decide what will go wrong.

```rust-cell
fn main() {
    let total = price * count;
    let price = 120;
    let count = 3;
    println!("{}", total);
}
```

You have met this sort of message before, and this time there are two of
them. On the first line of the program neither `price` nor `count` exists
yet, and Rust reports each one.

Rust read your whole program before saying so, and it can see perfectly well
that `price` is made on the next line. That does not help. A name can only be
used **after** the statement that makes it, because when the program runs,
that is the order things happen in.

That mistake at least announces itself. This one does not:

```rust-cell
fn main() {
    let mut price = 120;
    let total = price * 3;
    price = 150;
    println!("{} {}", price, total);
}
```

The price went up to 150, and the total still says 360. No error, because
nothing here is against the rules. The total was worked out in the second
statement, from the price as it stood **at that moment**. Changing the price
afterwards does not reach back and change it.

## Notes to the reader

A program is read by people as well as by the machine, and one of those
people is you, next month. You can leave notes.

```rust-cell
fn main() {
    // Work out the cost of three brushes.
    let price = 120; // in yen
    let count = 3;
    let total = price * count;
    println!("total: {}", total);
}
```

Rust ignores everything from `//` to the end of the line. Such a note is
called a **comment**.

A good comment says **why**, or says what a number means. It does not repeat
the line. `let count = 3; // make count 3` tells nobody anything.

Notice the last statement as well. The text inside `println!` may hold words
of its own around the gap. Only the `{}` is replaced.

::: copy
A day has 24 hours, an hour has 60 minutes, and a minute has 60 seconds.
Write a program that works out how many seconds there are in a day and prints
the answer. Give each of the three numbers a name, and work out the answer
from the names.

```rust-cell
fn main() {

}
```

You should get 86400.
:::

::: vary
The statements of this program have been shuffled. It is meant to print the
change from a 500 yen coin after buying three brushes. Put them in an order
that works, and run it.

<tera-want prints="change: 140" lacking="Not yet. In the right order it prints the change from 500 yen: 140."></tera-want>

```rust-cell
fn main() {
    println!("change: {}", change);
    let paid = 500;
    let change = paid - cost;
    let cost = 120 * 3;
}
```

There is more than one order that works. Find a second one. Which two
statements can change places without harm, and why those two?

Then add to your seconds program so that it also prints the seconds in a
week.
:::

::: master
Before you run a program, say what you expect it to print. If you are right,
you have understood it. If you are wrong, you have found the exact thing you
did not understand, which is worth more.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- One instruction is called a **statement**, and ends with `;`.
- The machine begins at the top of `main` and carries out statements **in
  order**.
- A name must be made **before** the statement that uses it.
- A value worked out from a name is fixed at that moment. Changing the name
  later does not change it.
- A **trace** is a table of what each name holds after each statement.
- `//` begins a **comment**, a note for people that Rust ignores.

So far the machine makes every stroke exactly once. On the next page it makes
the same stroke many times.

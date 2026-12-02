+++
title = "The same stroke, many times"
summary = "Repetition. Telling the machine to do something again, and when to stop."
+++

Suppose you want the numbers 0 to 4 printed. You could write five statements.
For 0 to 99 you could, with patience, write a hundred. Nobody does, because
doing the same thing again and again without tiring or slipping is exactly
what a machine is for.

## For each one

::: tehon
```rust-cell
fn main() {
    for count in 0..5 {
        println!("{}", count);
    }
}
```

Three lines inside the frame, five numbers.
:::

Read the first of them as "for each `count` in the range 0 up to 5, do this".
There are three things to see.

**`0..5`** is a **range**. It hands over the numbers one at a time: 0, 1, 2,
3, 4. It begins at the first number and stops **before** the second, so the 5
itself never appears. That makes five numbers, starting from zero, as the
soroban does, where the first pattern is the empty frame.

**`count`** is a name, and you choose it. Each time round, Rust ties it to
the next number. There is no `let`, because the `for` makes the name.

**The curly brackets** hold the statements to be repeated. They are called
the **body**. The whole arrangement is called a **loop**, because the machine
goes round it.

You have seen curly brackets doing this job from the start. The frame, `fn
main() { }`, is a pair of them around your whole program. Now there is a pair
inside a pair, and the custom is to push each inner layer four spaces further
to the right. Rust does not need the spaces. You do, to see at a glance what
is inside what.

## Inside the loop and after it

```rust-cell
fn main() {
    for count in 0..3 {
        println!("stroke");
        println!("{}", count);
    }
    println!("done");
}
```

The two statements between the loop's brackets are the body, and they happen
three times. The last statement comes after the loop's closing `}`, so it
happens once, when the loop has finished.

Move `println!("done");` up one line, inside the bracket, and run it again.
Then put it back.

When you want the range to include its last number, write `..=`:

```rust-cell
fn main() {
    for count in 1..=5 {
        println!("{}", count);
    }
}
```

You have seen this before. When you tried to put 256 into a `u8`, Rust told
you that the range of a `u8` is `0..=255`.

## Keeping a running total

A loop becomes useful when something is carried from one turn to the next.

::: tehon
```rust-cell
fn main() {
    let mut total = 0;
    for number in 1..=10 {
        total += number;
    }
    println!("{}", total);
}
```

This adds up the numbers 1 to 10.
:::

`total += number` is new, and it is only a shorter way of writing something
you know. On the naming page you wrote `age = age + 1`: work out the right
hand side, and tie the name to the answer. Adding to a name is done so
often that Rust has a short form for it. `total += number` means exactly
`total = total + number`.

There is one for each kind of sum: `+=`, `-=`, `*=` and `/=`. From here on
these pages use them, as people who write Rust do.

The name `total` is made **before** the loop, holding 0, and it is made with
`mut` because the loop is going to change it. Each time round, one more
number is added. Here is the trace of the first four turns:

| Turn | `number` | `total` afterwards |
|:--|:--|:--|
| before the loop | | 0 |
| 1 | 1 | 1 |
| 2 | 2 | 3 |
| 3 | 3 | 6 |
| 4 | 4 | 10 |

The thing carried along need not be a sum. Here is one you will recognise:

```rust-cell
fn main() {
    let mut value = 1;
    for bead in 0..8 {
        println!("{}", value);
        value *= 2;
    }
}
```

Those are the eight beads of a byte, each worth double the one before.

::: copy
Print the seven times table, from 7 × 1 up to 7 × 12. Twelve lines of
output, from a loop with one statement in its body.

```rust-cell
fn main() {

}
```

The last number printed should be 84.
:::

## As long as

`for` is the loop to use when you know how many turns you want. Sometimes you
do not know. You only know when to stop.

::: tehon
```rust-cell
fn main() {
    let mut value = 1;
    while value < 1000 {
        value = value * 2;
    }
    println!("{}", value);
}
```

Keep doubling as long as the value is under 1000.
:::

`while` is followed by a question, of the kind that gave `true` or `false` on
the kinds page. Before each turn the machine asks it. If the answer is
`true`, it does the body and comes back to ask again. When the answer is
`false`, it goes on to whatever follows the loop.

That is why this prints 1024 and not 512. At 512 the answer was still `true`,
so the body ran once more.

::: oku jumps
The machine has no `while`. So what is a loop made of?
:::

## A loop with no end

Something in the body of a `while` must, sooner or later, change the answer
to its question. If nothing does, the loop goes round for ever.

Everyone writes one of these by accident. Write your first on purpose, so
that you know what it looks like. In this program the statement that would
increase `count` has been left out. Run it, and wait.

```rust-cell
fn main() {
    let mut count = 0;
    while count < 5 {
        println!("{}", count);
    }
}
```

`count` is 0, and stays 0, and 0 is always less than 5. Rust's checking did
not save you this time. Every statement here fits together perfectly well. A
program can be correct in every part and still not be the program you meant.

The writing box gives a program a few seconds and then stops it. Nothing is
harmed.

Now mend it: add one statement to the body so that it prints 0 to 4 and
stops.

::: vary
How many doublings does it take to pass 1000? Add a second name to the
`while` program above, starting at 0 and going up by 1 on each turn, and
print it at the end.

<tera-want prints="\b10\b" has="\bwhile\b" lacking="It runs, but it does not print the number of doublings yet. Count one for each turn of the while loop, and print the count at the end."></tera-want>

```rust-cell
fn main() {

}
```

Then read this before you run it. Inside a gap, `:04b` asks for the number to
be written as four binary digits. What will the whole program print?

```rust-cell
fn main() {
    for value in 0..16 {
        println!("{} {:04b}", value, value);
    }
}
```

<details>
<summary>What is it?</summary>

It is the counting you did by hand on the soroban, on the page about columns
of beads: every pattern of four beads, in order, from none up to all four.
You did it bead by bead. The machine does it in three lines.

Change the 16 to 256 and the `:04b` to `:08b` to see every pattern a byte can
hold.

</details>
:::

::: master
When a loop goes wrong, it is nearly always at one of its two ends: it starts
one too early or stops one too late. Trace the first turn and the last turn
by hand. The middle looks after itself.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- A **loop** repeats its **body**, the statements between its curly brackets.
- `for name in 0..n { }` goes round `n` times, with the name holding 0, then
  1, up to `n - 1`.
- `a..b` stops **before** `b`. `a..=b` includes it.
- To carry something from turn to turn, make the name **before** the loop,
  with `mut`.
- `while question { }` goes round as long as the answer is `true`. Something
  in the body must change the answer.
- Rust checks that a program fits together. It cannot check that the program
  ever stops.

A loop makes the same stroke every time. On the next page the machine learns
to make a stroke only when it should.

+++
title = "A function that calls itself"
summary = "Recursion: solving a problem by handing a smaller one to yourself."
side_path = true
+++

This page is a side path. Nothing later depends on it, and if it does not
come clear today you may go straight on to [the heap](heap.rust.html) and
come back another time. Many people need two visits.

On the last page a function called itself, to show that every call gets a
shelf of its own. That was a demonstration. This page is about doing it on
purpose, as a way of solving problems. The proper word is **recursion**.

## The idea

Some problems contain a smaller copy of themselves.

Take adding up the numbers from 1 to 3. That is 3, plus the sum of the
numbers from 1 to 2. And that sum is 2, plus the sum from 1 to 1. Each time,
the problem that is left over has the same shape and is a little smaller.

A recursive function says exactly that, in writing.

::: tehon
```rust-cell
fn total(n: i32) -> i32 {
    if n == 0 {
        return 0;
    }
    return n + total(n - 1);
}

fn main() {
    println!("{}", total(3));
    println!("{}", total(100));
}
```

`total(n)` is the sum of the whole numbers from 1 up to `n`.
:::

Read the function as two sentences.

- *The sum up to 0 is 0.*
- *The sum up to any other number is that number, plus the sum up to the
  number before it.*

Both sentences are true, and between them they cover every case. That is the
whole of the function.

## The two parts

Every recursive function has these two parts, and it is worth learning to
look for them.

**The case that stops.** At least one case must be answered at once, with no
further call. Here it is `n == 0`. It is called the **base case**.

**The step towards it.** Every other case must call the function with a
problem that is **nearer** to the case that stops. Here `n - 1` is nearer to
0 than `n` was.

Leave out the first, and the calls never end. You did that on the last page,
and overflowed the stack. Get the second wrong, so that the problem does not
get smaller, and the same thing happens.

## What the machine does

Step through `total(3)`. Watch the shelves pile up while nothing is yet
known, and then watch the answers come back.

<tera-trace name="total.rust"></tera-trace>

Nothing was added on the way up. Each call stopped part of the way through
its last statement and waited. All the adding happened on the way back down, as
each waiting call was handed its answer.

The stack did the remembering. Three calls were each holding on to an `n`
until it was wanted.

## Trusting the call

Following every shelf, as you just did, is the way to understand what the
machine does. It is not the way to **write** a recursive function. Past three
or four shelves nobody can hold it all in their head.

The way to write one is to trust it.

Suppose you are writing `total`, and someone promises you that `total` already
works for every number smaller than the one you have been handed. Then your
job is tiny. You are handed `n`. You ask for `total(n - 1)`, and by the
promise you get the right answer. You add `n` and hand that back.

That is all there is to check:

1. Is the case that stops answered correctly?
2. If the smaller call gives the right answer, does this call give the right
   answer?
3. Is the smaller call really smaller?

If all three are yes, the function is right for every number. You never have
to follow it down.

::: copy
Multiplying the numbers from 1 up to `n` together gives what is called the
factorial of `n`. The factorial of 4 is 4 × 3 × 2 × 1, which is 24.

Write `factorial` in the same shape as `total`. Decide the two sentences
first. What is the case that stops, and what should it hand back? (Not 0. Try
it and see why.)

```rust-cell
fn main() {

}
```

`factorial(5)` should give 120.
:::

## Where it earns its keep

`total` could as easily have been a loop, and you wrote that loop two
subjects ago. Here is a problem where recursion does something a simple loop
cannot.

To write a number in binary, you need its beads from left to right. But the
easy bead to find is the one on the **right**: it is `n % 2`, what is left
over after dividing by two. You met it as odd-or-even. The rest of the beads,
everything to the left of it, are the number `n / 2`.

So the beads come out in the wrong order, last one first.

::: tehon
```rust-cell
fn show_binary(n: i32) {
    if n > 1 {
        show_binary(n / 2);
    }
    print!("{}", n % 2);
}

fn main() {
    show_binary(13);
    println!();
}
```

`print!` is `println!` without the new line afterwards, so the beads are
printed side by side. The bare `println!()` at the end finishes the line.
:::

Read it as two sentences again.

- *To write a number: first write everything to the left of its last bead,
  if there is anything there. Then write the last bead.*

The case that stops is hiding in the `if`. When `n` is 0 or 1 there is
nothing to the left, no call is made, and the function simply prints its one
bead.

<tera-trace name="binary.rust"></tera-trace>

Each call worked out its own bead and then held on to it, waiting for the
beads to its left to be printed first. The stack turned the order round. No
list was needed to keep them in, and no counting.

Check the program against the soroban on the page about columns: 13 is
8 + 4 + 1.

## When to use a loop instead

Recursion is a tool for problems that contain smaller copies of themselves.
Later you will meet things that are built that way all through: folders that
hold folders, for one, which is the next subject.

For plain repetition, a loop is the better tool.

- **A loop is easier to read** when all you mean is "do this ten times".
- **Every call costs a shelf.** A loop uses the same few boxes however many
  times it goes round. `total(100)` used a hundred shelves.
- **The stack has a limit.** Change `total(100)` in the first box to
  `total(1000000)` and run it.

A good rule: reach for a loop first. Reach for recursion when you catch
yourself describing the problem in terms of a smaller one.

::: vary
Read this without running it. What does it print?

```rust-cell
fn mystery(n: i32) -> i32 {
    if n == 0 {
        return 0;
    }
    return 2 + mystery(n - 1);
}

fn main() {
    println!("{}", mystery(4));
}
```

<details>
<summary>What did it print, and why?</summary>

It prints 8. The function adds a 2 for every step down from `n` to 0, and
there are four steps. It doubles its number, by a long road.

If you worked that out by trusting the call, and not by following every
shelf, you have the idea: *`mystery(3)` is 6, so `mystery(4)` is 2 more.*

</details>

Now write a function `digits` that hands back how many digits a whole number
has when written in tens. `digits(7)` is 1, `digits(42)` is 2, and
`digits(86400)` is 5.

```rust-cell
fn main() {

}
```

A hint, in two sentences. *A number below 10 has one digit. Any other number
has one more digit than that number with its last digit taken off*, and
`n / 10` takes the last digit off.
:::

::: master
If a recursive function will not come right, say its two sentences aloud. If
you cannot say them, the trouble is not in the writing. You have not yet
decided what the function is.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- **Recursion** is a function calling itself on a smaller version of its own
  problem.
- It needs a **case that stops**, the base case, answered with no further
  call.
- Every other case must take a **step towards** the case that stops.
- To write one, **trust the call**: assume the smaller call is right, and
  check only this one.
- Waiting calls sit on the stack, and their answers are put together on the
  way back.
- For plain repetition use a loop. Every call costs a shelf, and the stack
  has a limit.

Next: the heap, for values that need more room than a shelf.

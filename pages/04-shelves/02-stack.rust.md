+++
title = "The stack"
summary = "A shelf for every call, put on top and taken off again."
+++

At the end of strokes there was a question left open. A name made inside a
function comes into being when the function is called and is gone when it
returns. Where is it in between, and where does it go?

It is on the stack.

## A shelf for each call

Each time a function is called, the machine sets aside a small run of boxes
for that one call. It holds the function's parameters and any names the
function makes. The proper word for it is a **frame**. Here it is drawn as a
shelf.

A new shelf always goes **on top** of the ones already there. When the
function returns, its shelf is taken off again, and everything on it goes.
That pile of shelves is **the stack**.

Step through this program and watch.

<tera-trace name="call.rust"></tera-trace>

The red mark shows the line the machine is on. Go through it twice. The
second time, say what the stack will look like before you press **Step**.

Here is the same program to run, should you want to change it.

```rust-cell
fn double(n: i32) -> i32 {
    let result = n * 2;
    return result;
}

fn main() {
    let answer = double(4);
    println!("{}", answer);
}
```

So that is where `result` was, and why `main` could not have used it. By the
time the machine got back to `main`, the shelf it stood on was gone.

This is also why Rust is so particular about types. To make a shelf, Rust
must know how many boxes each name on it needs, and it must know before the
program runs. An `i32` needs four, a `u8` one, a `bool` one. With the types
written down, the size of every shelf is settled in advance.

## Shelves on shelves

A function can call another function, as `to_capital` called `is_small`. Then
there are three shelves at once.

<tera-trace name="nested.rust"></tera-trace>

Three things to take from that.

**Only the top shelf is in use.** The machine works on whichever call is
newest. The shelves beneath are functions that are waiting, each one stopped
part of the way through a statement.

**The same name on two shelves is two names.** There was a `byte` belonging to
`to_capital` and a `byte` belonging to `is_small`. Neither can disturb the
other. This is why a function's names stay inside it.

**Last on, first off.** The shelf put on most recently is always the first to
come off. Nothing is ever taken from the middle.

::: oku real-stack
What is a shelf really made of, inside the machine?
:::

That last point is why the stack is so quick. The machine never has to search
for free boxes or remember which are in use. It keeps one number, the address
of the top of the stack, and moves it up for a call and down for a return.

::: copy
Before running this, write down the five lines it will print, in order. Then
run it and compare.

```rust-cell
fn inner() {
    println!("inner begins");
    println!("inner ends");
}

fn outer() {
    println!("outer begins");
    inner();
    println!("outer ends");
}

fn main() {
    outer();
    println!("back in main");
}
```

How many shelves were on the stack at the moment `inner begins` was printed?

<details>
<summary>The answer</summary>

Three: `main`, then `outer`, then `inner` on top.

`outer ends` is printed after `inner ends` because `outer` was waiting on its
second statement the whole time `inner` ran, and carried on from there when
`inner` returned.

</details>
:::

## A function that calls itself

Every call gets a new shelf, even a call to the function that is already
running. So a function may call **itself**.

::: tehon
```rust-cell
fn countdown(n: i32) {
    if n == 0 {
        println!("done");
        return;
    }
    println!("{}", n);
    countdown(n - 1);
}

fn main() {
    countdown(3);
}
```

When `done` is printed there are four shelves for `countdown` on the stack,
holding an `n` of 3, 2, 1 and 0. Then they come off one after another.
:::

A `return;` with nothing after it hands nothing back. It only ends the
function. Here it is what stops the calls going on for ever.

Take it away and they do go on for ever, or try to. The stack is given a
fixed amount of room when the program starts. Run this one, which has nothing
to stop it.

```rust-cell
fn down(n: i32) {
    down(n + 1);
}

fn main() {
    down(1);
}
```

Rust saw this coming. Its first remark is a **warning**: the function cannot
return without calling itself. A warning is not an error. Rust is saying
"this is allowed, but I doubt you meant it", and it runs the program all the
same.

Then the program ran, each call put on a shelf, no call ever returned, and
the pile reached the end of its room. The last lines say so: `main` *has
overflowed its stack*.

When a stack outgrows its room, it is called a **stack overflow**. You may
have heard the phrase. Now you know exactly what it means.

::: oku overflow
What stops the program when the stack runs out? And what is the other overflow?
:::

::: vary
In the program below, move one statement: put `println!("{}", n);` **after** the call
`countdown(n - 1);`, as the last statement of the function. Before you run it, write down
what it will print.

```rust-cell
fn countdown(n: i32) {
    if n == 0 {
        println!("done");
        return;
    }
    println!("{}", n);
    countdown(n - 1);
}

fn main() {
    countdown(3);
}
```

<details>
<summary>What did it print, and why?</summary>

It prints `done`, and then 1, 2, 3. The numbers have turned round.

Each call now makes its next call **first**, and prints its own number only
when that call has returned. So nothing is printed on the way up. At the top,
the call with `n` at 0 prints `done` and returns. Then the shelves come off
from the top down, and each one prints as it goes: the shelf holding 1 is
the last on, so it is the first off.

The stack remembered the numbers for you, and gave them back in the opposite
order.

</details>
:::

::: master
When a program is deep in calls and you have lost your place, write the stack
down: one line of paper for each call that has not yet returned, newest at
the top. People who have written programs for thirty years still do this.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- Each call to a function gets a **frame**: a shelf holding its parameters
  and its own names.
- A new frame goes on **top** of **the stack**. It is taken off when the
  function returns, and its names go with it.
- Only the top frame is in use. The ones beneath are waiting.
- **Last on, first off.**
- The same name in two frames is two separate names.
- Rust settles the size of every frame before the program runs, which is one
  reason every name must have a known type.
- The stack has a fixed amount of room. Calls that never return fill it: a
  **stack overflow**.

The stack is quick and tidy, and it has two limits. A shelf is a fixed size,
and it does not outlast its call. [The heap](heap.rust.html) is about
values that need more than that.

Before it there is a side path: a page on using a function that calls itself
to get real work done. It is worth walking, and nothing later depends on it.

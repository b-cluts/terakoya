+++
title = "Two things called overflow"
summary = "Where the stack's room really ends, and the other, older trouble that shares the name."
+++

The stack page ended with a program that called itself until the stack ran
out of room, and the machine said it had *overflowed its stack*. This room
is about what happened at that moment. It is also about a second thing
called an overflow, which is a different trouble altogether and a much more
dangerous one.

## Where the stack's room ends

When a program starts, the system gives its stack one stretch of memory of a
fixed size. On most desk machines that is eight million boxes or so. It
sounds a great deal, and for a program that behaves it is.

Just beyond the end of that stretch the system leaves some boxes the program
is **forbidden to touch**. Nothing is kept in them. They are there as a
fence.

Each call moves the top of the stack a little further along. Nobody checks
whether there is room: checking on every call would slow every program down.
So the program that never stops calling walks its stack right up to the
fence, and then one call writes into a forbidden box.

The processor notices that itself. It stops the program in the middle of the
instruction and tells the system, and the system ends the program. That is
the whole of a stack overflow: a write into the fence.

Here you can see how far a program gets. It reports every ten thousand
calls.

<!-- fails: 0000 calls deep[\s\S]*overflowed its stack -->
```rust-cell
fn down(n: u64) {
    if n % 10_000 == 0 {
        println!("{} calls deep", n);
    }
    if n < 100_000_000 {
        down(n + 1);
    }
}

fn main() {
    down(1);
}
```

The last number it printed is about how many shelves fitted. Divide the
stack's room by that number and you have the size of one shelf of `down`:
some dozens of boxes. Give `down` a second parameter and run it again, and
fewer will fit.

## Python stops sooner, on purpose

Python does not wait for the fence. Its interpreter counts the calls in
progress, and when the count passes a limit it stops the program itself,
with an error you can read.

<!-- prints: ^\d+\n\d+\n$ -->
```python-cell
import sys

def down(n):
    try:
        return down(n + 1)
    except RecursionError:
        return n

print(sys.getrecursionlimit())
print(down(1))
```

The first number is the limit and the second is how deep the calls got
before Python stepped in. The limit is far short of what the memory could
hold. Python's makers reasoned that a program a thousand calls deep has
almost always gone wrong, and that a clear message early is worth more than
the last of the room.

Notice what else that program did: it **carried on afterwards**. Python's
overflow is an ordinary error that a program can catch. In Rust the fence
has been hit and the program is over.

## The other overflow

Now the second meaning, which has nothing to do with calls.

Suppose a program has a row of four boxes, and is told to write into the
sixth. There is no sixth. But memory is one long row, and four boxes along
from the start of this value there is certainly *a* box. It belongs to
something else.

Both of this school's languages refuse.

<!-- fails: index out of bounds: the len is 4 but the index is 6 -->
```rust-cell
fn main() {
    let row = vec![10, 20, 30, 40];
    let place = row.len() + 2;
    println!("{}", row[place]);
}
```

<!-- fails: IndexError -->
```python-cell
row = [10, 20, 30, 40]
place = len(row) + 2
print(row[place])
```

Every time a program in Rust or Python reaches into a row, the place is
checked against the length first. It costs a moment each time, and both
languages think it well spent.

Some older languages do not check. C is the best known, and a great deal of
the world's software is written in it. There, the write goes ahead and lands
on whatever lies beyond the end. That is a **buffer overflow**: a value has
run over the end of its boxes into its neighbour's.

What the neighbour is decides how bad it will be.

- **On the heap** the neighbour is some other value, or the notes the heap
  keeps about which boxes are in use. This is a **heap overflow**. The
  program carries on with a value that has quietly changed, and fails
  somewhere else, later, for no reason anyone can see.
- **On the stack** the neighbour may be the most precious thing on a shelf:
  the way back, the address the function will jump to when it returns. Write
  over that, and the function returns to somewhere else.

Think about that second one. If the boxes were being filled with something
a stranger sent, a name typed into a form, say, then a stranger who sent
exactly the wrong name could choose where the program goes next. This is
not a tale. In 1988 a program copied itself from machine to machine across
the young internet, reaching thousands of them within a day: by the usual
estimate, about one in ten of all the machines then joined to it. One of
its ways in was this: a program that read a line of text into a fixed row
of boxes without checking its length.
For decades afterwards it was among the commonest ways machines were broken
into.

It is one of the reasons Rust exists. Rust was made to do the work C does,
without that door being open.

## The names, sorted out

| What is said | What happened | In Rust and Python |
|---|---|---|
| stack overflow | calls went so deep that the stack met its fence | the program is stopped |
| buffer overflow | a write ran past the end of a value into its neighbour | refused: the place is checked |
| heap overflow | a buffer overflow, where the value is on the heap | the same |
| out of memory | the heap was asked for more room than there is | the program is stopped |

One more thing shares the name. A number can grow too large for the beads
it is kept in, and that is called overflow too. It has a room of its own.

::: oku negatives
What happens when a number outgrows its beads?
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- A stack overflow is a write into a fence at the end of the stack's room.
  The processor catches it; nobody was counting.
- Python counts the calls instead and stops early, with an error a program
  can catch.
- A buffer overflow is a write past the end of a value. Rust and Python
  check every place and refuse. Languages that do not check have paid for it
  dearly.

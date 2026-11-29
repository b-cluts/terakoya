+++
title = "How big is a number?"
summary = "How many boxes each kind of value takes, how far each can count, and why Python's numbers take so many more."
+++

The page on the long row said that a whole number is commonly given four
boxes, or eight. This room is about who decides, what each choice can hold,
and what it costs.

## Doubling the beads

One more bead doubles what a row can count. So each step up in size does
far more than it sounds.

| beads | bytes | counts up to | which is enough for |
|---|---|---|---|
| 8 | 1 | 255 | a letter, or a shade of grey |
| 16 | 2 | 65,535 | the people of a small town |
| 32 | 4 | 4,294,967,295 | *not* the people of the world |
| 64 | 8 | 18,446,744,073,709,551,615 | the seconds in five hundred thousand million years |
| 128 | 16 | a number of 39 figures | very nearly anything |

Look at the third row. Four thousand million was once thought so large
that 32 beads were used for almost everything. There are now more people
than that. The internet's first way of numbering machines used 32 beads,
and it ran out of numbers.

From 32 to 64 is not twice as far. It is four thousand million times as
far. Nothing that is counted one at a time will reach the end of 64 beads.

## Ask the machine

If you have not written a program yet, the rest will keep until you have.

Rust will tell you how many boxes a type takes.

<!-- prints: ^1 2 4 8 16\n1 4 8\n$ -->
```rust-cell
use std::mem::size_of;

fn main() {
    println!(
        "{} {} {} {} {}",
        size_of::<u8>(),
        size_of::<u16>(),
        size_of::<u32>(),
        size_of::<u64>(),
        size_of::<u128>()
    );
    println!("{} {} {}", size_of::<bool>(), size_of::<char>(), size_of::<f64>());
}
```

The first line is the table above. The second has two surprises.

A `bool` is true or false, which is one bead. It takes a whole box. A box
is the smallest thing that has an address, so nothing can be given less.

A `char` takes four boxes, though the letters page put a letter in one.
Rust's `char` can be any character of any script, and four boxes is what
it takes to hold the largest of their numbers.

Each type will also tell you where it ends: `u32::MAX`, `i8::MIN`. Change
the program to print a few.

## Why not always the biggest?

Because programs seldom keep one number. They keep millions.

A photograph is a number for every dot of the picture: three numbers, in
truth, for red, green and blue. Each is a `u8`. A picture of twelve million
dots is thirty-six million boxes. Keep the same picture in `u64`s and it is
eight times the size, to hold shades that no eye could tell apart.

It is slower as well. A processor works fastest on what is close at hand,
and smaller values pack more closely.

So the habit is: `i32` when nothing says otherwise, something smaller when
there are a great many and they are known to be small, something larger
when 32 beads might not be enough. Rust makes you say which, and now you
know what you are choosing between.

## Python does not ask

In Python you never chose. A whole number is an `int` and there is one
kind. So how many boxes does Python give it?

<!-- prints: ^\d+\n\d+\n\d+\n\d+\n$ -->
```python-cell
import sys

print(sys.getsizeof(1))
print(sys.getsizeof(1_000_000_000_000))
print(sys.getsizeof(2 ** 100))
print(sys.getsizeof(2 ** 1000))
```

Look at the first answer. The number one, which fits in a single bead,
takes a couple of dozen boxes. And the answers grow as the numbers do.

Two things are going on. First, a Python number is never only its beads.
Along with them Python keeps a note of what type the value is and how many
names are using it, and that takes room before the number has any. Second,
the beads themselves are kept in pieces, as many as the number needs. When
a sum outgrows its pieces, Python adds one. That is how `2 ** 1000` works
at all, and why Python's numbers have no edge.

Rust's way is exact, quick and small, and it has an edge you must mind.
Python's way has no edge, and pays for it in room and in time on every
number, including the ones that would have fitted in a byte. This is one
of the plainest differences between the brushes, and now you have measured
it.

::: oku negatives
What happens at the edge, and how do numbers go below zero?
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- Each bead added doubles the count. 32 beads reach four thousand million,
  and 64 reach further than anything counted one at a time.
- Bigger types cost room and time when there are millions of values, so
  the size is chosen to fit.
- Rust has you choose a size. Python gives every number as much as it
  needs, at a price.

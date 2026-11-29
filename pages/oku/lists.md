+++
title = "How a list finds room to grow"
summary = "A list sits in a run of boxes with others on either side. Adding to it has to be made cheap somehow."
+++

The heap page showed a list getting longer. It is easy to say, and it hides
a real difficulty. A list is kept as a run of boxes, one item after
another, with no gaps. Other values lie on either side of it. So when one
more item is added, where does it go?

## The plain way, and why it will not do

The plain answer is: ask the heap for a new run of boxes, one item longer.
Copy every item across. Put the new one on the end. Give the old run back.

That works, and it is ruinous. To add the thousandth item, nine hundred and
ninety-nine are copied. To build a list of a thousand items by adding one at
a time, about half a million copies are made. For a million items it is
half a million million.

## Asking for more than is needed

So lists do something else, in both languages. When a list runs out of
room, it asks for **a good deal more than it needs**, and keeps the spare
boxes empty at its end. The next several items go into the spare boxes at
no cost at all. Only when those are used up does it ask again, for more
again.

A list therefore has two sizes: how many items are in it, and how many it
has room for. Rust will tell you both.

<!-- prints: ^ 1 numbers, room for  4, kept at 0x[0-9a-f]+\n 5 numbers, room for  8, kept at 0x[0-9a-f]+\n 9 numbers, room for 16, kept at 0x[0-9a-f]+\n17 numbers, room for 32, kept at 0x[0-9a-f]+\n33 numbers, room for 64, kept at 0x[0-9a-f]+\n$ -->
```rust-cell
fn main() {
    let mut row: Vec<i32> = Vec::new();
    let mut others: Vec<Vec<i32>> = Vec::new();
    let mut room = row.capacity();

    for n in 1..=40 {
        row.push(n);
        if row.capacity() != room {
            room = row.capacity();
            println!("{:2} numbers, room for {:2}, kept at {:p}", row.len(), room, row.as_ptr());
            others.push(vec![0; 4]);
        }
    }
}
```

Forty numbers were added, and the program speaks only when the room
changed. That happened five times, not forty. Each time the room
**doubled**.

Look at the addresses too. Each time, the list is somewhere else. It had
to move, because something else had been put just after it (that is what
the line about `others` is for: it stands in for the rest of a busy
program). The whole list was copied to a new place where there was room
for twice as many.

Doubling is the trick. Each move costs more than the last, but they come
half as often, and it works out that adding an item costs about the same
small amount on average, however long the list gets. A million items are
added with about a million copies in all, where the plain way took half a
million million.

Take the line about `others` out and run it again. With nothing in the
way, the heap can sometimes lengthen the list where it stands, and the
address stays the same.

Python does the same thing less greedily. It cannot show the room
directly, but it will say how many boxes a list takes, and you can watch
for the moments when that changes.

<!-- prints: ^\[1, 5, 9, 17, 25, 33, 41, 53, 65\]\n$ -->
```python-cell
import sys

row = []
size = sys.getsizeof(row)
grew = []

for n in range(1, 70):
    row.append(n)
    if sys.getsizeof(row) != size:
        size = sys.getsizeof(row)
        grew.append(n)

print(grew)
```

Those are the lengths at which the list had to ask for more. Sixty-nine
items were added, and it asked nine times. Python takes about an eighth
more than it needs each time, where Rust takes double: less spare room
lying empty, and rather more moves.

## The end is cheap. The front is not

All of that was about adding at the **end**, where the spare boxes are.

Adding at the front is another matter. There are no spare boxes at the
front, and there cannot be gaps. So every item already in the list must
shuffle along by one place to make room. Put a thousand items in at the
front one by one, and that is the half a million moves again.

Measure it. This puts the same twenty thousand numbers into two lists,
at the end of one and at the front of the other.

<!-- prints: ^at the end:   \d+\.\d+ seconds\nat the front: \d+\.\d+ seconds\n$ -->
```python-cell
import time

start = time.perf_counter()
row = []
for n in range(20000):
    row.append(n)
print(f"at the end:   {time.perf_counter() - start:.4f} seconds")

start = time.perf_counter()
row = []
for n in range(20000):
    row.insert(0, n)
print(f"at the front: {time.perf_counter() - start:.4f} seconds")
```

The times will be different every run and on every machine. What holds is
how they compare. Now make both loops twice as long and run it again. The
first time about doubles. The second does much worse than double, because
each item now has twice as many others to push along.

That is the useful thing to take from this room. Two lines that look alike,
`append(n)` and `insert(0, n)`, cost wildly different amounts, and nothing
on the page says so. You have to know how the list is kept.

When a program truly needs to add at both ends, there are other ways of
keeping a row that make both cheap, and both languages come with one. They
give up something else in exchange. Every way of keeping values is quick
at some things and slow at others, and choosing among them is a large part
of the craft.

## <span lang="ja">心得</span> kokoroe · to carry with you

- A list keeps spare room at its end, and asks for a lot more when it runs
  out, so that adding at the end is cheap on average.
- When it asks for more it may have to move, items and all.
- Adding at the front moves every item. It looks the same in the program
  and costs far more.

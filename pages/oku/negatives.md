+++
title = "Numbers below zero"
summary = "How beads that are only up or down can mean minus three, and what happens at the edge."
+++

Eight beads count from 0 to 255. Every pattern is used up, and none of them
means "less than nothing". Yet machines keep temperatures below freezing and
accounts in debt. This room is about how.

## One column is worth less than nothing

The trick is small. Take the eight columns you know: 128, 64, 32, 16, 8, 4,
2, 1. Now change one thing. Say that the leftmost column is worth **minus**
128.

Nothing else changes. To read a pattern you add up the raised columns, as
before.

| pattern | read the old way | read the new way |
|---|---|---|
| `0000 0011` | 3 | 3 |
| `0111 1111` | 127 | 127 |
| `1000 0000` | 128 | −128 |
| `1111 1101` | 253 | −128 + 125 = **−3** |
| `1111 1111` | 255 | −128 + 127 = **−1** |

So with the leftmost bead down a number is what it always was, and with it
up the number is below zero. Eight beads read this way run from −128 to 127.
It is the same 256 patterns, shared out differently.

The frame below still reads the old way, because a frame cannot know which
reading you mean. Make it show the pattern for **−3**. The table has it.
When you have, the frame will say 253, and you will know better.

<tera-soroban bits="8" show="places value" goal="11111101"></tera-soroban>

Then try −1, and −128, and say what the frame will show before you set it.

This way of keeping numbers has an awkward name, **two's complement**, and
nearly every machine made in the last sixty years uses it.

## Why this way and not a simpler one

A simpler idea comes to mind first: keep one bead for "minus" and the other
seven for the size. Machines were built that way once. It has two faults.
There are two zeros, a plus one and a minus one, which must be made to
count as equal. And adding needs different rules depending on the signs.

Two's complement has neither fault, and the second is the wonderful part.
**The machine adds these numbers exactly as it adds ordinary ones.** It does
not know or care which reading you intend.

Try it by hand. Minus one is `1111 1111`. Add one to it, the way you
learned to count up: the rightmost bead goes down and carries, the next goes
down and carries, and so on all the way along, until the carry falls off
the left-hand end. What is left is `0000 0000`. Minus one and one make
nothing.

To turn a number into its opposite there is a recipe: **swap every bead,
then add one.** Three is `0000 0011`. Swapped, `1111 1100`. Add one:
`1111 1101`, which is the −3 from the table.

## In your programs

That is all for the beads. If you have not written a program yet, the rest
of this room will keep until you have.

A type says how many beads, as you know. It also says which reading. In
Rust the two readings are two families of types: `u8` is eight beads read
the old way (*u* for unsigned), and `i8` is eight beads with the leftmost
worth less than nothing. The `i32` you have used all along is the second
kind, with 32 beads.

<!-- prints: ^11111101\n-3\n-128 127\n$ -->
```rust-cell
fn main() {
    let cold: i8 = -3;
    println!("{:08b}", cold);

    let beads: u8 = 0b1111_1101;
    println!("{}", beads as i8);

    println!("{} {}", i8::MIN, i8::MAX);
}
```

The first line printed is −3 as beads. The second takes the same beads from
a `u8`, where they mean 253, and asks for them to be read as an `i8`. No
bead moves. Only the reading changes.

## The edge

The largest `i8` is 127, which is `0111 1111`. Add one, the way a machine
adds, and you get `1000 0000`. Read that: −128. The largest number plus one
is the smallest.

That is called **overflow**: the answer needed a bead the type does not
have. What a language does about it differs, and here the brushes part ways
completely.

Rust watches for it. While you are writing and trying a program, it stops
the program at that moment.

<!-- fails: attempt to add with overflow -->
```rust-cell
fn main() {
    let mut count: i8 = 125;
    for step in 0..5 {
        count = count + 1;
        println!("{}", count);
    }
}
```

If going round the edge is what you want, Rust asks you to say so:
`count.wrapping_add(1)` does it and makes no complaint. Change the program
to use it, and watch 127 turn into −128.

Python has no edge. Its whole numbers are not kept in a fixed number of
beads. When a number outgrows its room, Python quietly gives it more.

<!-- prints: ^1267650600228229401496703205376\n$ -->
```python-cell
print(2 ** 100)
```

That number needs 101 beads. Python did not blink. The price is that
Python's arithmetic is slower, because every sum must first ask how big the
numbers are.

## It has happened

The edge is real, and it has cost a great deal.

- In 1996 a new European rocket, Ariane 5, flew for about forty seconds and
  then tore itself apart. A number that had always fitted in sixteen beads
  on the older, slower rocket did not fit on the faster one.
- Many machines count time as the number of seconds since the start of
  1970, in 32 beads read the signed way. That count reaches its edge early
  on the 19th of January 2038. Machines still counting that way will find
  themselves in 1901. Most have been moved to 64 beads by now, which is
  enough for some hundreds of thousands of millions of years.

## <span lang="ja">心得</span> kokoroe · to carry with you

- Make the leftmost column worth minus its usual value, and beads can go
  below zero. That is two's complement.
- Adding works unchanged. The machine does not know which reading you mean;
  the **type** does.
- A fixed number of beads has an edge, and the largest number plus one is
  the smallest. Rust stops you there. Python has no edge.

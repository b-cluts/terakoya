+++
title = "Working on the beads themselves"
summary = "Sliding beads along, and combining two rows bead by bead: shifts, and, or, exclusive or, and turning a row round."
+++

So far beads have stood for something: a number, a letter. A machine can
also work on them simply as beads, a column at a time, without caring what
they mean. These are among the quickest things a processor can do, and a
few of them are worth knowing by sight.

## Sliding

Here is five, in eight beads. Move **every bead one column to the left**:
lower each raised bead and raise the one on its left. Start from the left,
so that you do not move the same bead twice.

<tera-soroban bits="8" show="places value" start="00000101" goal="00001010"></tera-soroban>

It reads ten. Do it again in your head: twenty. Each column is worth twice
its right-hand neighbour, so sliding every bead left doubles the number,
just as writing a nought on the end of an ordinary number makes it ten times
bigger.

That is a **shift left**. A **shift right** goes the other way and halves,
dropping whatever falls off the right-hand end. Five shifted right is two,
and the odd one is lost.

Now watch it done. **Step** moves the row one column, and **Run** keeps
stepping. The number the row makes is written underneath.

<tera-beadwork work="shift-left shift-right" bits="8" start="00000101"></tera-beadwork>

Something falls off the left-hand end as well. Shift `1100 1000` left, in
eight beads, and the leftmost bead has nowhere to go.

A **rotation** is a shift in which nothing is lost: the bead that falls off
one end comes back on at the other. The row is treated as a ring.

Here is that row, `1100 1000`. Shift it left and a bead is lost. Start
again, rotate it left, and the same bead comes round.

<tera-beadwork work="shift-left rotate-left rotate-right shift-right" bits="8" start="11001000"></tera-beadwork>

## Two rows, bead by bead

The next three take two rows of beads and make a third. Each column is
settled by itself, looking only at the two beads in that column.

| | what the answer's bead is | 5 | 3 | answer |
|---|---|---|---|---|
| **and** | up only if *both* are up | `0101` | `0011` | `0001` |
| **or** | up if *either* is up, or both | `0101` | `0011` | `0111` |
| **exclusive or** | up if *exactly one* is up | `0101` | `0011` | `0110` |

The plain **or** is sometimes called *inclusive* or, since it includes the
case where both are up. **Exclusive or**, written **xor**, shuts that case
out. In everyday speech "or" wavers between the two. "Tea or coffee?"
usually means one of them. A machine cannot waver, so there are two
operations with two names.

There is a fourth, which takes one row: **not** swaps every bead.

Work this one by hand. Set the frame to `1100` **and** `1010`.

<tera-soroban bits="4" show="places" goal="1000"></tera-soroban>

Now watch the same two rows settled a column at a time. Then choose
another of the four and step through that. *Not* takes only the one row.

<tera-beadwork work="and or xor not" bits="4" first="1100" second="1010"></tera-beadwork>

## What they are for

**Picking beads out.** *And* with a row that has beads up only where you
are interested keeps those columns and lowers the rest. Such a row is called
a **mask**. `value and 0000 1111` keeps the right-hand four beads, which is
the right-hand hex digit.

**Raising a bead** is *or* with a row that has only that bead up. Whatever
else was there is left alone.

**Swapping a bead** is *xor* with a row that has only that bead up. Here is
a use you can check against the letters page. A capital letter and its
small letter differ in a single bead, the one worth 32. `A` is `0100 0001`
and `a` is `0110 0001`. So *xor* with 32 turns either into the other.

**Many yes-or-no answers in one byte.** Eight beads can be eight separate
facts. The files at the desk each carry a row like this, saying who may
read the file, who may change it and who may run it.

## In your programs

If you have not written a program yet, this part will keep until you have.

Both languages write these the same way: `&` for and, `|` for or, `^` for
xor, `<<` and `>>` for the shifts.

<!-- prints: ^0b1 0b111 0b110\n10 2\nA\n$ -->
```python-cell
print(bin(5 & 3), bin(5 | 3), bin(5 ^ 3))
print(5 << 1, 5 >> 1)
print(chr(ord("a") ^ 32))
```

<!-- prints: ^00000001 00000111 00000110\n10 2\nA\n$ -->
```rust-cell
fn main() {
    let a: u8 = 5;
    let b: u8 = 3;
    println!("{:08b} {:08b} {:08b}", a & b, a | b, a ^ b);
    println!("{} {}", a << 1, a >> 1);
    println!("{}", (b'a' ^ 32) as char);
}
```

## Where the brushes part

They part over the same thing as always: Rust's numbers have a fixed number
of beads, and Python's do not.

**Falling off the end.** In Rust a `u8` has eight beads, and a bead shifted
past the eighth is gone. Python's numbers have no end to fall off: it adds
columns as it needs them.

<!-- prints: ^144\n145\n250\n$ -->
```rust-cell
fn main() {
    let c: u8 = 200;
    println!("{}", c << 1);
    println!("{}", c.rotate_left(1));
    println!("{}", !5_u8);
}
```

<!-- prints: ^400\n-6\n1606938044258990275541962092341162602522202993782792835301376\n$ -->
```python-cell
print(200 << 1)
print(~5)
print(1 << 200)
```

Twice 200 is 400 in Python, and 144 in a Rust `u8`, where the bead worth 256
had nowhere to go.

**Turning round.** Rust has `rotate_left` and `rotate_right`. Python has
neither, and could not: to bring a bead round from the far end, there has
to be a far end.

**Not.** Rust swaps eight beads and gets 250. Python writes not as `~`, and
since it cannot swap endlessly many beads, it defines the answer to be
*minus the number, less one*. The two's complement room explains why that
is the same thing.

**Shifting too far.** Ask Rust to shift a `u8` by eight places or more and
it refuses, calling it a mistake. Try it: change `c << 1` to `c << 8`.

## How wide can it go?

Rust has these in five widths: 8, 16, 32, 64 and 128 beads (`u8` to
`u128`), and the operations are the same on all of them.

The processor is another matter. Its registers are 64 beads wide, on both
kinds of machine you are likely to meet, so 64 beads is the most that one
instruction can shift, and, or or xor as a single number.

| | x86-64 | arm64 |
|---|---|---|
| shift left, right | `shl`, `shr` | `lsl`, `lsr` |
| and, or, xor | `and`, `or`, `xor` | `and`, `orr`, `eor` |
| not | `not` | `mvn` |
| rotate | `rol`, `ror` | `ror` only |

A machine with only "rotate right" has lost nothing: turning a ring of 64
beads one place to the left is the same as turning it 63 to the right.

For a `u128` the compiler uses two registers side by side and writes a few
more instructions to hand beads from one to the other. Beyond that there is
no type to ask for, and a program wanting numbers of a thousand beads does
the same thing with a whole row of 64-bead pieces. That is what Python has
been doing for you all along.

(Processors also have much wider registers, of 128, 256 and even 512 beads.
They are for working on many small numbers at once, side by side, and not
for one enormous one.)

## <span lang="ja">心得</span> kokoroe · to carry with you

- A shift left doubles and a shift right halves. A rotation loses nothing.
- *And* keeps, *or* raises, *xor* swaps: each with a mask that says which
  beads.
- In Rust beads fall off the end of a type. In Python there is no end.

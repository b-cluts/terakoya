+++
title = "Which end first"
summary = "A number that takes four boxes can be laid in them two ways round. Machines had to choose."
+++

The page on the long row of boxes showed the number 12 kept in four boxes,
as `0C 00 00 00`, and remarked that this looks backwards and is a habit of
machines. This room is about that habit.

## Two ways to lay it down

A number that needs four boxes is four bytes, and the bytes are not equal:
one holds the biggest part of the number and one the smallest, just as the
left-hand figure of 1,984 is worth more than the right-hand one.

Take a number where all four bytes differ, so that they can be told apart.
In hex, `0A 0B 0C 0D`. The `0A` is the big end and the `0D` is the little
end. There are two ways to put it in the row.

| | box 2000 | box 2001 | box 2002 | box 2003 |
|---|---|---|---|---|
| **big end first** | `0A` | `0B` | `0C` | `0D` |
| **little end first** | `0D` | `0C` | `0B` | `0A` |

Big end first is the way you would write it. Little end first is the way
nearly every machine you will meet does it, including a desk machine, a
phone and a Raspberry Pi.

Neither is better. The little-end way suited an early machine that worked on
one bead at a time: adding has to start at the little end, as it does on
paper, so that was the end it wanted first. The processors that came after
copied its ways, and the habit stayed. The two ways have names taken from an old
story, *Gulliver's Travels*, in which two nations go to war over which end
of a boiled egg should be opened: **big-endian** and **little-endian**. The
man who borrowed the names meant the joke.

## See which your machine is

If you have not written a program yet, this part will keep until you have.

Both languages will show you a number's bytes in the order the machine
keeps them.

<!-- prints: ^\[0D, 0C, 0B, 0A\]\n\[0C, 00, 00, 00\]\n$ -->
```rust-cell
fn main() {
    let number: u32 = 0x0A0B0C0D;
    println!("{:02X?}", number.to_ne_bytes());

    let twelve: u32 = 12;
    println!("{:02X?}", twelve.to_ne_bytes());
}
```

The second line is the row from the path, exactly as it was drawn there.
`to_ne_bytes` means "to bytes, in this machine's own order". There are two
more, `to_be_bytes` and `to_le_bytes`, which give one order or the other
whatever the machine. Try each.

<!-- prints: ^little\n0D 0C 0B 0A\n0A 0B 0C 0D\n$ -->
```python-cell
import sys

number = 0x0A0B0C0D
print(sys.byteorder)
print(number.to_bytes(4, "little").hex(" ").upper())
print(number.to_bytes(4, "big").hex(" ").upper())
```

## When it matters

Inside one program it never does. The machine lays numbers down and picks
them up the same way round, and you see only the number. That is why the
path could call it nothing you need.

It matters the moment bytes **leave** the program: written into a file, or
sent to another machine. Whoever reads them must know which way round they
were written. Read them the other way and you do not get an error. You get
a different number.

<!-- prints: ^12\n201326592\n$ -->
```python-cell
written = (12).to_bytes(4, "little")

print(int.from_bytes(written, "little"))
print(int.from_bytes(written, "big"))
```

Twelve went in. Read back the wrong way round, it is two hundred million.

So every kind of file and every way of sending says, somewhere in its
rules, which end comes first. The rules of the internet were written when
big-end machines were common, and they say big end first. A little-end
machine therefore turns every such number round on its way in and on its
way out, millions of times a second, and nobody notices.

One thing is spared all this: text. In UTF-8 every piece is a single byte,
and a single byte has no ends to argue about.

## <span lang="ja">心得</span> kokoroe · to carry with you

- A number of several bytes can be kept big end first or little end first.
  Nearly all machines today keep the little end first.
- Inside a program it does not show. In a file or between machines, the
  reader must know which was used.
- Read the wrong way round, bytes give no error. They give a wrong number.

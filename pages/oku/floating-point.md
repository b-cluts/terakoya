+++
title = "Numbers with a point"
summary = "Why 0.1 + 0.2 is not quite 0.3, when it matters, and what to do about it."
+++

The path set numbers with a decimal point aside as a type that could wait.
Here it is. It behaves in a way that has surprised every programmer who
ever met it, so you may as well be surprised now, in a quiet room.

## The surprise

Run this. Before you do, say what it will print.

<!-- prints: ^0\.30000000000000004\nFalse\n$ -->
```python-cell
print(0.1 + 0.2)
print(0.1 + 0.2 == 0.3)
```

In Rust it is the same, to the last digit.

<!-- prints: ^0\.30000000000000004\nfalse\n$ -->
```rust-cell
fn main() {
    println!("{}", 0.1 + 0.2);
    println!("{}", 0.1 + 0.2 == 0.3);
}
```

Nothing is broken. Both languages are reporting faithfully what the machine
did, and the machine did what every machine does. To see why, go back to the
beads.

## Beads to the right of the point

In a whole number each column is worth twice the one to its right: 8, 4, 2,
1. Carry on to the right, past a point, and the columns keep halving.

| column | 8 | 4 | 2 | 1 | **.** | ½ | ¼ | ⅛ | 1⁄16 |
|---|---|---|---|---|---|---|---|---|---|
| 5.75 | 0 | 1 | 0 | 1 | **.** | 1 | 1 | 0 | 0 |

Five and three quarters is a four, a one, a half and a quarter. It fits
exactly.

Now try one tenth. A half is too big. So is a quarter, and an eighth. A
sixteenth fits, leaving a little. A thirty-second fits in what is left. Then
two columns that do not, then two that do, and on it goes:

    0.0001100110011001100110011...

It never ends. One tenth cannot be made out of halves, however many columns
you are given.

You have met this before. Write one third in ordinary figures and you get
0.3333 and never finish. Nothing is wrong with one third. It is that
tenths, hundredths and thousandths cannot make it. In beads, one tenth is
that kind of number.

## What the machine keeps

The machine has 64 beads for a number of this type and has to stop
somewhere. It keeps the closest number to one tenth that 64 beads can make.
You can ask to see more of it than is usually shown.

<!-- prints: ^0\.1000000000000000055511151\n$ -->
```python-cell
print(f"{0.1:.25f}")
```

<!-- prints: ^0\.1000000000000000055511151\n$ -->
```rust-cell
fn main() {
    println!("{:.25}", 0.1);
}
```

So the `0.1` in your program was never one tenth. It was a hair more. The
`0.2` is a hair off as well, and so is the `0.3`, and the hairs do not
cancel. When you add the first two the answer is the nearest neighbour of
three tenths on one side, and the `0.3` you compared it with is the nearest
on the other.

The type is called **floating point**, because the point is not fixed
between two particular columns: some of the 64 beads say where it is. That
lets one type hold both the width of an atom and the distance to a star.
Python calls it `float` and Rust calls it `f64`.

Unlike the stack, this is the same on every kind of machine. The makers of
processors agreed on one way of doing it in 1985, and they have all kept to
it since.

## When it matters

Most of the time the hair does no harm. A length, a temperature or a speed
is never known that finely anyway. There are three places it bites.

**Money.** People expect ten payments of ten cents to make a dollar.

<!-- prints: ^0\.9999999999999999\nFalse\n$ -->
```python-cell
total = 0.0
for payment in range(10):
    total = total + 0.1

print(total)
print(total == 1.0)
```

**Asking whether two of them are equal.** You saw it: `==` between two
floats asks whether every bead matches, and after any arithmetic that is
mostly luck. A loop that waits for a float to *equal* something can wait for
ever.

**Very large with very small.** A float has only so many beads for its
digits. Past sixteen figures or so it has none to spare for the ones.

<!-- prints: ^9007199254740992\n$ -->
```rust-cell
fn main() {
    let large: f64 = 9007199254740992.0;
    println!("{}", large + 1.0);
}
```

The one was added and has vanished.

## What to do about it

**Count in whole numbers of the smallest thing.** This is the first answer
and usually the best. Do not keep dollars with a point. Keep cents, as a
whole number. Whole numbers are exact.

<!-- prints: ^100\nTrue\n1\.00\n$ -->
```python-cell
cents = 0
for payment in range(10):
    cents = cents + 10

print(cents)
print(cents == 100)
print(f"{cents // 100}.{cents % 100:02}")
```

The point appears only at the very end, when the number is written out for
a person. Inside the program there was never a fraction to go wrong. The
same works for millimetres in place of metres and seconds in place of
hours.

**Ask "near enough?" in place of "equal?"** When floats are the right tool,
compare them by asking whether the difference is too small to care about.

<!-- prints: ^true\n$ -->
```rust-cell
fn main() {
    let sum: f64 = 0.1 + 0.2;
    let near = (sum - 0.3).abs() < 0.000000001;
    println!("{}", near);
}
```

**Use a type made for it.** Python comes with one for exact fractions and
one for exact decimals, and most languages can borrow one. They are slower,
and for money or anything counted they are worth it.

Try the till yourself. This one is wrong by a hair. Change it to count in
cents, so that it prints `True`.

<!-- prints: ^False\n$ -->
```python-cell
price = 0.7
paid = 1.0
change = paid - price

print(change == 0.3)
```

## <span lang="ja">心得</span> kokoroe · to carry with you

- A float is 64 beads, with columns worth a half, a quarter, an eighth.
  Most numbers with a point do not fit exactly, and the nearest one is kept.
- So do not ask whether two floats are equal. Ask whether they are near.
- For money, and for anything counted, use whole numbers of the smallest
  unit.

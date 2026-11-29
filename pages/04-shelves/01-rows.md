+++
title = "A long row of boxes"
summary = "Memory. Where the beads are kept, and how the machine finds them again."
+++

When you first gave a value a name, the page said: somewhere in the machine
there are now beads set to 12, and you do not need to know where.

That was true then. This subject is about where.

## The row

A machine's **memory** is a very long row of boxes. Each box holds one byte,
which is eight beads, and nothing else. There is no box for "a number" or "a
letter". There are only bytes, side by side.

Every box has a number of its own, counting from zero at one end of the row.
A box's number is called its **address**, for the same reason a house has
one. It is how you find it again.

::: figure ram-module
The memory of a small computer of today. This one board holds more than eight thousand
million bytes, each with its own address. The woven cores on the first page
of this school held one bit for each ring. The idea is the same. Only the
size of the rings has changed.
:::

Here is a small stretch of the row, somewhere in the middle. The word *Hana*
is stored in it, in ASCII, one letter to a box.

| Address | 1000 | 1001 | 1002 | 1003 | 1004 | 1005 |
|:--|:--|:--|:--|:--|:--|:--|
| Byte | `48` | `61` | `6E` | `61` | `00` | `2A` |
| Read as a letter | H | a | n | a | | |

The bytes are written in hex, as you learned to do. You can check them
against the chart on the letters page, or type the word into the box there.

Notice what is **not** in the row. Nothing says "a word begins at 1000" or "it
is four letters long". Box 1004 does not know it is not part of the word. The
row holds bytes, and that is all it holds.

So something outside the row has to remember two things: **where** a value
begins, and **how to read** what is found there. You have met both already.
The first is a name. The second is a type.

## What a name really is

When a program says "let `age` hold 12", three things happen.

1. Some boxes are set aside. How many depends on the type. A whole number is
   commonly given four boxes, or eight.
2. The beads in those boxes are set to make 12.
3. The program remembers the address of the first box, under the name `age`.

After that, every time the program says `age`, the machine goes to that
address, takes the right number of boxes, and reads them as the type says.

| Address | 2000 | 2001 | 2002 | 2003 |
|:--|:--|:--|:--|:--|
| Byte | `0C` | `00` | `00` | `00` |

There is the 12, in four boxes. `0C` is twelve, and the other three boxes are
the higher columns, all empty. (Most machines keep the lowest part first,
which looks backwards. It is a habit of theirs and nothing you need.)

This is the full meaning of the sentence from the kinds page: *a type is a
way of reading beads*. The type says how many boxes to take, and what they
mean together.

::: oku byte-order
Why is the 12 kept the wrong way round?
:::

## Addresses are numbers too

An address is a number, so it can be written down in beads like any other. A
machine can store an address in a box, or rather in several boxes, since
there are far too many addresses to fit in one byte.

::: copy
This frame has sixteen beads. Raise them all to see how many boxes a machine
could number if its addresses were two bytes long.

<tera-soroban bits="16" show="value hex" goal="1111111111111111"></tera-soroban>
:::

A machine today uses eight bytes for an address, which is enough to number
more boxes than any machine has ever had.

A value which is the address of another value is the most important idea in
this subject. On the pages that follow it is drawn as an arrow, →, and read
as "a note of where to look".

When you see an address written out, it will be in hex, and it will look
something like `0x7ffd4a3c91b0`. It is only a box number.

::: oku sizes
How many boxes does a number need, and how far can it count?
:::

## Who decides which boxes?

A program makes and drops values all the time. Something must decide which
boxes each one gets, and must take them back afterwards so that they can be
used again. If boxes were only ever handed out, the row would fill up.

There are two ways of doing it, and every program uses both. Each has a part
of the row to itself.

- **The stack** is orderly and quick. Boxes are handed out in order and taken
  back in the opposite order. It is tied to something you already know:
  calling a function and returning from it.
- **The heap** is free-for-all. Boxes are handed out on request, in any
  amount, and kept for as long as they are wanted. It costs more care.

The next two pages take them one at a time.

## One more thing the row does

It forgets. Memory needs power to hold its beads, and when the machine is
switched off the whole row is lost. Anything that must last longer is written
somewhere else, as a **file**. Files belong to the last subject, the desk.

(The woven cores did not forget. A ring stayed magnetised with the power off.
That is one of the few things the old memory did better.)

::: vary
No program on this page. Three questions instead. Decide on your answer
before you open each one.

<details>
<summary>How many boxes does the word <em>terakoya</em> need, in ASCII?</summary>

Eight, one for each letter. You can check by typing it into the letters box
on the page about letters.

</details>

<details>
<summary>The boxes at 1000 to 1003 hold <code>48 61 6E 61</code>. A program reads them as one whole number, not as four letters. Is that an error?</summary>

No. The row holds only bytes, and the machine will read them in whatever way
it is told to. Read as four letters they are *Hana*. Read as one number they
are 1,634,623,816. Nothing in the boxes says which was meant.

This is why types matter, and it is the kind of mistake that a language with
strict types refuses to let you make.

</details>

<details>
<summary>With addresses one byte long, how many boxes could a machine have?</summary>

256, numbered 0 to 255. A byte has 256 patterns, and each pattern can be the
number of one box.

The earliest home computers used two-byte addresses, and so had at most
65,536 boxes: the number you found on the sixteen beads, and one more for box
zero.

</details>
:::

::: master
Everything in a running program is somewhere in the row. When a program
puzzles you, ask where the value is and who is keeping its address. Much of
what looks like magic stops looking like it.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- **Memory** is a long row of boxes, one byte each.
- Each box has a number, its **address**.
- The row holds only bytes. It does not record where values begin or what
  they mean.
- A **name** stands for the address of a value. A **type** says how many
  boxes it takes and how to read them.
- An address is itself a number, and can be stored as a value. We draw it as
  an arrow, →.
- Boxes are handed out in two ways: by **the stack** and by **the heap**.
- Memory is lost when the power goes. What must last is kept in files.

Next: the stack, and what happens there each time a function is called.

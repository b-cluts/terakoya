+++
title = "Lines in order"
summary = "A program is strokes made in order, and the order is part of the meaning."
+++

A written character is made of strokes, and the strokes are made in a set
order. A program is the same. Each line is one stroke, and the machine makes
them in the order you wrote them, from the top down.

You have been doing this for three pages already. This page looks at it
squarely, because everything else in this subject is built on it.

::: figure loom-cards
The cards of a Jacquard loom, first used in 1804. Each card is one row of the
cloth: a hole lets a thread lift, and no hole holds it down. The loom takes
the cards one at a time, in order. Lace them in a different order and you
weave a different cloth.
:::

Those cards are bits, a hole or no hole, and they are also a program: a
list of instructions carried out in order by a machine. The idea is more than
two hundred years old.

## One line, one thing

Each line of a program is a single instruction. The proper word for it is a
**statement**.

::: tehon
```python-cell
price = 120
count = 3
total = price * count
print(total)
```

Four statements. The star `*` means "multiplied by", because the keyboard has
no × sign.
:::

Here are the signs for arithmetic:

| Sign | Meaning | Example | Gives |
|:--|:--|:--|:--|
| `+` | add | `7 + 2` | `9` |
| `-` | take away | `7 - 2` | `5` |
| `*` | multiply | `7 * 2` | `14` |
| `//` | divide, and drop what is left over | `7 // 2` | `3` |

Dividing has a wrinkle, which is why it is written with two strokes here. A
single `/` also divides, but its answer is a number with a decimal point,
such as `3.5`. That is a fourth type of value, and it can wait.

::: oku floating-point
Why is 0.1 + 0.2 not quite 0.3?
:::

## Following with a finger

On the first page of names, the master said to go through a program one line
at a time and say what each name holds. Here is that done properly, for the
program above.

| After the line | `price` | `count` | `total` |
|:--|:--|:--|:--|
| `price = 120` | 120 | | |
| `count = 3` | 120 | 3 | |
| `total = price * count` | 120 | 3 | 360 |
| `print(total)` | 120 | 3 | 360 |

A blank means the name does not exist yet. A table like this is called a
**trace**. When a program does something you did not expect, drawing its
trace is the surest way to find out why.

## The order is part of the meaning

Here are the same four lines, with the third moved to the top. Before you
run it, look at the trace above and decide what will go wrong.

```python-cell
total = price * count
price = 120
count = 3
print(total)
```

You have met this message before. The machine reached the first line, went to
look up `price`, and found no such name, because the line that makes it had
not happened yet.

It does not read ahead. It does not see that `price` is coming.

That mistake at least announces itself. This one does not:

```python-cell
price = 120
total = price * 3
price = 150
print(price, total)
```

The price went up to 150, and the total still says 360. No error, because
nothing here is against the rules. The total was worked out on line 2, from
the price as it stood **at that moment**. Changing the price afterwards does
not reach back and change it.

(Notice the last line, too. `print` will show several values if you put
commas between them.)

## Notes to the reader

A program is read by people as well as by the machine, and one of those
people is you, next month. You can leave notes.

```python-cell
# Work out the cost of three brushes.
price = 120          # in yen
count = 3
total = price * count
print("total:", total)
```

The machine ignores everything from a `#` to the end of the line. Such a note
is called a **comment**.

A good comment says **why**, or says what a number means. It does not repeat
the line. `count = 3  # make count 3` tells nobody anything.

::: copy
A day has 24 hours, an hour has 60 minutes, and a minute has 60 seconds.
Write a program that works out how many seconds there are in a day and prints
the answer. Give each of the three numbers a name, and work out the answer
from the names.

```python-cell
```

You should get 86400.
:::

::: vary
The lines of this program have been shuffled. It is meant to print the change
from a 500 yen coin after buying three brushes. Put the lines in an order that
works, and run it.

<tera-want prints="change: 140" lacking="Not yet. In the right order it prints the change from 500 yen: 140."></tera-want>

```python-cell
print("change:", change)
paid = 500
change = paid - cost
cost = 120 * 3
```

There is more than one order that works. Find a second one. Which two lines
can change places without harm, and why those two?

Then add a line to your seconds program so that it also prints the seconds in
a week.
:::

::: master
Before you run a program, say what you expect it to print. If you are right,
you have understood it. If you are wrong, you have found the exact thing you
did not understand, which is worth more.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- One line is one instruction, called a **statement**.
- The machine carries out statements **in order**, top to bottom, and never
  reads ahead.
- A name must be made **before** the line that uses it.
- A value worked out from a name is fixed at that moment. Changing the name
  later does not change it.
- A **trace** is a table of what each name holds after each line.
- `#` begins a **comment**, a note for people that the machine ignores.

So far the machine makes every stroke exactly once. On the next page it makes
the same stroke many times.

+++
title = "The same stroke, many times"
summary = "Repetition. Telling the machine to do something again, and when to stop."
+++

Suppose you want the numbers 0 to 4 printed. You could write five lines. For
0 to 99 you could, with patience, write a hundred. Nobody does, because
doing the same thing again and again without tiring or slipping is exactly
what a machine is for.

## For each one

::: tehon
```python-cell
for count in range(5):
    print(count)
```

Two lines, five numbers.
:::

Read the first line as "for each `count` in the range of five numbers, do
this". There are four things to see.

**`range(5)`** hands over five numbers, one at a time: 0, 1, 2, 3, 4. It
starts at zero, as the soroban does, where the first pattern is the empty
frame. Five numbers starting from zero end at 4, so the 5 itself never
appears.

**`count`** is a name, and you choose it. Each time round, the machine ties
it to the next number.

**The colon** at the end of the line says "here comes what to do".

**The space at the start of the second line** is how you say which lines are
to be repeated. That space is called **indentation**, and in Python it is not
decoration. It is part of the program. The custom is four spaces, and in the
writing box the Tab key makes them for you.

The indented lines are called the **body**. The whole arrangement is called a
**loop**, because the machine goes round it.

## Inside the loop and after it

```python-cell
for count in range(3):
    print("stroke")
    print(count)
print("done")
```

The two indented lines are the body, and they happen three times. The last
line is back at the left edge, so it is not part of the loop. It happens
once, after the loop has finished.

Move `print("done")` in by four spaces and run it again. Then put it back.

If you want to begin somewhere other than zero, give `range` two numbers:

```python-cell
for count in range(1, 6):
    print(count)
```

It begins at the first number and stops **before** the second. So `range(1,
6)` is 1, 2, 3, 4, 5.

## Keeping a running total

A loop becomes useful when something is carried from one turn to the next.

::: tehon
```python-cell
total = 0
for number in range(1, 11):
    total = total + number
print(total)
```

This adds up the numbers 1 to 10.
:::

The name `total` is made **before** the loop, holding 0. Each time round, one
more number is added to it. Here is the trace of the first four turns:

| Turn | `number` | `total` afterwards |
|:--|:--|:--|
| before the loop | | 0 |
| 1 | 1 | 1 |
| 2 | 2 | 3 |
| 3 | 3 | 6 |
| 4 | 4 | 10 |

What would happen if `total = 0` were inside the loop, as its first indented
line? Decide, then try it.

The thing carried along need not be a sum. Here is one you will recognise:

```python-cell
value = 1
for bead in range(8):
    print(value)
    value = value * 2
```

Those are the eight beads of a byte, each worth double the one before.

::: copy
Print the seven times table, from 7 × 1 up to 7 × 12. Twelve lines of
output, from a program of two or three lines.

```python-cell
```

The last number printed should be 84.
:::

## As long as

`for` is the loop to use when you know how many turns you want. Sometimes you
do not know. You only know when to stop.

::: tehon
```python-cell
value = 1
while value < 1000:
    value = value * 2
print(value)
```

Keep doubling as long as the value is under 1000.
:::

`while` is followed by a question, of the kind that gave `True` or `False` on
the kinds page. Before each turn the machine asks it. If the answer is
`True`, it does the body and comes back to ask again. When the answer is
`False`, it goes on to whatever follows the loop.

That is why this prints 1024 and not 512. At 512 the answer was still `True`,
so the body ran once more.

::: oku jumps
The machine has no `while`. So what is a loop made of?
:::

## A loop with no end

Something in the body of a `while` must, sooner or later, change the answer
to its question. If nothing does, the loop goes round for ever.

Everyone writes one of these by accident. Write your first on purpose, so
that you know what it looks like. In this program the line that would
increase `count` has been left out. Run it, and wait.

```python-cell
count = 0
while count < 5:
    print(count)
```

`count` is 0, and stays 0, and 0 is always less than 5. The writing box gives
a program ten seconds and then stops it. Nothing is harmed.

Now mend it: add one line to the body so that it prints 0 to 4 and stops.

::: vary
How many doublings does it take to pass 1000? Add a second name to the
`while` program above, starting at 0 and going up by 1 on each turn, and
print it at the end.

<tera-want prints="\b10\b" has="\bwhile\b" lacking="It runs, but it does not print the number of doublings yet. Count one for each turn of the while loop, and print the count at the end."></tera-want>

```python-cell
```

Then read this before you run it. `format(value, "04b")` writes a number out
as four binary digits. What will the whole program print?

```python-cell
for value in range(16):
    print(value, format(value, "04b"))
```

<details>
<summary>What is it?</summary>

It is the counting you did by hand on the soroban, on the page about columns
of beads: every pattern of four beads, in order, from none up to all four.
You did it bead by bead. The machine does it in two lines.

Change the 16 to 256 and the `"04b"` to `"08b"` to see every pattern a byte
can hold.

</details>
:::

::: master
When a loop goes wrong, it is nearly always at one of its two ends: it starts
one too early or stops one too late. Trace the first turn and the last turn
by hand. The middle looks after itself.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- A **loop** repeats its **body**.
- `for name in range(n):` goes round `n` times, with the name holding 0, then
  1, up to `n - 1`.
- `range(a, b)` begins at `a` and stops **before** `b`.
- In Python the **indentation** says what is in the body. A line back at the
  left edge comes after the loop.
- To carry something from turn to turn, make the name **before** the loop.
- `while question:` goes round as long as the answer is `True`. Something in
  the body must change the answer.

A loop makes the same stroke every time. On the next page the machine learns
to make a stroke only when it should.

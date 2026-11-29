+++
title = "A stroke made only sometimes"
summary = "Decision. Lines that happen only when the answer to a question is yes."
+++

Every program so far has done the same thing each time it was run. Most
useful programs do not. They look at a value and decide.

You already have what is needed. On the kinds page you asked the machine
questions, such as `12 > 5`, and it answered `True` or `False`. On the last
page, `while` used such an answer to decide whether to go round again. This
page uses one to decide whether to do something at all.

## If

::: tehon
```python-cell
number = 300
if number > 255:
    print("too big for one byte")
print("checked")
```

Run it. Then change 300 to 200 and run it again.
:::

`if` is followed by a question and a colon, and then by an indented body,
just as a loop is. If the answer is `True`, the body happens. If it is
`False`, the machine steps over the body.

Either way it then carries on with the lines below. That is why `checked` is
printed both times.

These are the questions you can ask about two numbers:

| Sign | Asks |
|:--|:--|
| `==` | are they equal? |
| `!=` | are they different? |
| `<` | is the first less? |
| `>` | is the first greater? |
| `<=` | is the first less, or equal? |
| `>=` | is the first greater, or equal? |

## Otherwise

Often there are two things you might do, and you want exactly one of them.

```python-cell
number = 300
if number > 255:
    print("too big for one byte")
else:
    print("fits in one byte")
```

`else` means "otherwise". It has no question of its own, because it takes
every case the `if` turned away. One of the two bodies always happens, and
never both.

Notice where `else` stands: at the left edge, level with its `if`.

## Odd and even

Here is a question worth being able to ask. There is one more arithmetic
sign, `%`, which gives what is **left over** after dividing. `7 % 2` is 1,
because two goes into seven three times with one left over.

A number is even when dividing it by two leaves nothing over.

::: tehon
```python-cell
for number in range(1, 9):
    if number % 2 == 0:
        print(number, "even")
    else:
        print(number, "odd")
```

An `if` inside a loop. The question is asked afresh on every turn.
:::

Look at the indentation. The `if` is in the loop's body, so it is four spaces
in. The `print` lines are in the body of the `if`, which is itself in the
loop, so they are eight spaces in. Each layer is one step further right.

You have seen odd and even on the soroban, though it was not pointed out. An
odd number is one whose last bead, the bead worth 1, is up. Every other bead
is worth an even amount.

::: copy
Print the numbers 1 to 20, and beside each one that divides exactly by 3,
print the word `clap`. The others are printed alone.

```python-cell
```

The first few lines should be `1`, `2`, `3 clap`, `4`.
:::

::: oku chance
A machine only follows rules. So how does it roll a die?
:::

## More than two ways

For three or more cases, put `elif` between the `if` and the `else`. It is
short for "else if", and it carries a question of its own.

```python-cell
hour = 15
if hour < 12:
    print("good morning")
elif hour < 18:
    print("good afternoon")
else:
    print("good evening")
```

The machine asks the questions **in order from the top**, and takes the
first one whose answer is `True`. Then it skips all the rest, without asking
them.

So `elif hour < 18` does not need to say "and not less than 12". If the
machine got as far as asking, the first answer was already `False`.

## Two questions at once

You can join two questions with `and`. The joined answer is `True` only if
both are.

::: tehon
```python-cell
byte = 0x4A
if byte >= 65 and byte <= 90:
    print(chr(byte), "is a capital letter")
elif byte >= 97 and byte <= 122:
    print(chr(byte), "is a small letter")
elif byte >= 48 and byte <= 57:
    print(chr(byte), "is a digit")
else:
    print(byte, "is something else")
```

Try it with 0x6A, with 0x37, and with 0x20.
:::

This is the ASCII chart from the letters page, turned into a program. The
capitals run from 65 to 90, so a byte is a capital if it is at least 65
**and** at most 90.

There is also `or`, which is `True` if either answer is, and `not`, which
turns an answer over.

## One slip to know

Asking "are these equal?" takes two equals signs. With one, you have written
something else. Run this and read what the machine says.

```python-cell
age = 12
if age = 12:
    print("twelve")
```

It is a `SyntaxError`, so nothing ran at all, and the machine has guessed
what you meant. You will make this slip often. Everyone does.

::: vary
Read this without running it. What does it print?

```python-cell
score = 95
if score > 50:
    print("good")
elif score > 90:
    print("excellent")
else:
    print("keep going")
```

<details>
<summary>What did it print, and why?</summary>

It prints `good`, and never `excellent`.

The questions are asked in order, and 95 is greater than 50, so the first
body is taken and the rest are skipped. The second question can never be
reached by a number that would pass it.

To mend it, ask the harder question first: put the test for 90 above the test
for 50.

</details>

Now write a program that goes through the numbers 0 to 127, and counts how
many of them are the code of a capital or small letter. Make a name for the
count before the loop, and print it after.

```python-cell
```

You should get 52: twenty-six letters, twice.
:::

::: master
When a program takes the wrong branch, do not stare at the branch. Print the
value just before the `if`, and read the question aloud with that value in
it. The answer is usually plain at once.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- `if question:` does its body only when the answer is `True`.
- `else:` takes every other case. One of the two always happens.
- `elif question:` adds more cases. They are tried **in order**, and only the
  first `True` one is taken.
- `%` gives what is left over after dividing. `n % 2 == 0` asks "is n even?"
- `and` needs both answers to be `True`. `or` needs either. `not` turns an
  answer over.
- `==` asks. `=` names.

You can now make strokes in order, repeat them, and choose between them.
That is enough to write any program at all. The last page of this subject is
about keeping a program in order as it grows: giving a set of strokes a name.

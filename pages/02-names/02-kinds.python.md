+++
title = "Kinds of values"
summary = "Number, text and truth. A kind is a way of reading beads."
+++

At the end of the beads you met an awkward fact: the byte `01000001` is 65,
and it is also the letter A, and the byte itself does not know which. What
decides is how it is read.

A program has to keep track of that for every value it holds. So every value
has a **kind**, which says how its beads are to be read. The proper word for
a kind is a **type**, and from here on we will use it.

## Three types to begin with

| Type | Python calls it | Examples |
|:--|:--|:--|
| Whole number | `int` | `12`, `0`, `-3` |
| Text | `str` | `"Hana"`, `"12"`, `""` |
| Truth | `bool` | `True`, `False` |

`int` is short for *integer*, the mathematician's word for a whole number.
`str` is short for *string*, as in a string of characters. `bool` is named
after George Boole, who worked out the arithmetic of true and false in the
1840s.

There is a fourth you will meet soon: numbers with a decimal point, such as
`1.5`, are a type of their own called `float`.

::: oku floating-point
Why is 0.1 + 0.2 not quite 0.3?
:::

## Asking the machine

You can ask what type a value is.

::: tehon
```python-cell
print(type(12))
print(type("Hana"))
print(type(True))
```

The answer comes back in a slightly fussy form. The word in quotation marks
is the type.
:::

A name has no type of its own. It takes on the type of whatever value it is
holding:

```python-cell
age = 12
print(type(age))
age = "twelve"
print(type(age))
```

## Why the machine cares

Because the type decides what an instruction **means**.

::: tehon
Read both lines and decide what each will print before you run them.

```python-cell
print(7 + 7)
print("7" + "7")
```
:::

With two numbers, `+` means *add*. With two pieces of text, `+` means *join
end to end*. It is the same sign, and the type of the values decides which of
the two things happens.

This is the trap from the ASCII chart again. `7` is the number seven. `"7"`
is text, one character long, stored as the byte 55. They look alike on the
screen, and they are not the same thing.

## Reading the beads both ways

Python lets you cross between the two readings of a byte directly.

::: tehon
```python-cell
print(ord("A"))
print(chr(65))
```

`ord` takes a character and gives its number in the table. `chr` goes the
other way.
:::

::: copy
Find the numbers for the first letter of your name, in capitals and in small
letters. They should be 32 apart. Then turn 0x4A back into a letter. Python
understands the `0x` mark, so you can write `chr(0x4A)`.

```python-cell
```
:::

## Truth

The third type has only two values, `True` and `False`. Note the capital
letters; Python insists on them.

You seldom write them out. Usually you get one as the answer to a question:

```python-cell
print(12 > 5)
print(12 < 5)
print(3 + 4 == 7)
```

`>` asks "is it greater than?" and `<` asks "is it less than?". To ask "are
these equal?" you write **two** equals signs, `==`, because a single `=`
already means "becomes".

A value that is one of two ways should sound familiar. A truth value is a
bit, with a type that says to read it as an answer and not as a number.

## Changing type on purpose

Sometimes you hold text that looks like a number and want the number, or the
other way about. You have to ask:

```python-cell
print(int("7") + 7)
print("7" + str(7))
```

`int(...)` reads a piece of text as a whole number. `str(...)` writes a value
out as text. Nothing is changed where it sits; each gives you a new value of
the other type.

::: vary
Make three names, one holding each of the three types, and print the type of
each.

<tera-want prints="int|||str|||bool" has="type\(" lacking="It runs. This box asks for three names, one of each type, and the type of each printed with type()."></tera-want>

```python-cell
```

Then try this one. Decide what you expect before you run it.

```python-cell
print("ha" * 3)
```

<details>
<summary>What happened?</summary>

It printed `hahaha`. With two numbers, `*` means multiply. With a piece of
text and a number, Python takes it to mean *repeat*. Once again the type
decided what the sign meant.

</details>
:::

::: master
When a program does something odd with a value, the first question is always
the same: what type is it? Ask with `type(...)`. Do not guess.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- Every value has a **type**, which says how its beads are to be read.
- Three to begin with: `int` for whole numbers, `str` for text, `bool` for
  truth.
- `type(...)` tells you the type of a value.
- The type decides what an instruction means. `7 + 7` adds; `"7" + "7"`
  joins.
- `=` means "becomes". `==` asks "are these equal?".
- `int(...)` and `str(...)` give you a value's counterpart in the other type.

`"7" + "7"` works, and so does `7 + 7`. On the next page we mix the two, and
read what the machine says about it.

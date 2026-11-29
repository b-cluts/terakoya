+++
title = "Naming a value"
summary = "Tying a name to a value, and changing what the name holds."
+++

In the last subject you set values on the beads by hand. From here on you
will tell the machine what to do in writing, and it will set the beads for
you.

A piece of writing that tells a machine what to do is called a **program**.
The programs on these pages are written in a language called **Python**.

## The writing box

Below is a box with one line of Python in it. Press **Run**.

```python-cell
print(12)
```

`print` asks the machine to show you a value. Whatever you put between the
round brackets appears underneath.

The box is yours to write in. Change the 12 to another number and run it
again. If you make a mess, **Put it back** restores what was there.

## A name for a value

A value that has only been shown is gone a moment later. To keep one, give it
a **name**.

::: tehon
```python-cell
age = 12
print(age)
```

The first line makes a name, `age`, and ties it to the value 12. The second
line asks to see whatever `age` holds.
:::

The `=` sign here does not mean what it means in arithmetic. It is not a
statement that two things are equal. It is an **instruction**: *let this name
hold this value*. Many people read it aloud as "becomes": age becomes twelve.

Somewhere in the machine there are now beads set to 12. You do not need to
know where. The name is how you ask for them.

::: copy
This box is empty. Type the two lines yourself, with your own age, and run
them. Typing it is the point. Do not paste.

```python-cell
```
:::

## Changing what a name holds

A name can be given a new value. The old one is let go.

::: tehon
```python-cell
age = 12
print(age)
age = 13
print(age)
```

The machine works through a program from the top line to the bottom, one line
at a time. So this prints 12, and then 13.
:::

A name holds **one value at a time**. After the third line, the 12 is gone.

You can also use what a name holds to work out its next value:

```python-cell
age = 12
age = age + 1
print(age)
```

As arithmetic, `age = age + 1` would be nonsense. As an instruction it is
plain. The machine does the right-hand side first: it looks up `age`, finds
12, and adds 1. Then it ties the name `age` to the answer.

## Text

Values are not only numbers. Text goes between quotation marks:

```python-cell
name = "Hana"
print(name)
print("name")
```

Look at what the last two lines print. Without quotation marks, `name` is a
name, and the machine looks up what it holds. With them, `"name"` is simply
the four letters n, a, m, e.

The quotation marks are how you tell the machine "this is text, do not go
looking it up."

## Choosing names

You make names up, within a few rules:

- Letters, digits and the underscore `_` are allowed. Spaces are not.
- A name cannot begin with a digit.
- Capitals matter. `age` and `Age` are two different names.

Within those rules, choose names that say what is held. `age` is a good name.
`a` will have you guessing next week. For a name of two words, join them with
an underscore: `first_name`.

::: vary
Make three names of your own for three things about yourself, and print each
one. Use at least one number and at least one piece of text.

<tera-want prints="\S" has="(=[^=][\s\S]*){3}|||[\x27\x22]|||print" lacking="It runs. This box asks for three names of your own, each printed, with at least one number and one piece of text."></tera-want>

```python-cell
```

Then read this program **without running it**, and decide what it will print.

```python-cell
a = 5
b = a
a = 9
print(b)
```

<details>
<summary>What did it print, and why?</summary>

It prints 5.

The line `b = a` looks up what `a` holds at that moment, which is 5, and ties
`b` to that value. It does not tie `b` to `a`. When `a` is given 9 on the next
line, `b` is not disturbed.

</details>
:::

::: master
When a program surprises you, go through it one line at a time with a finger,
and say what each name holds after each line. That is not a beginner's trick.
Everybody who writes programs does it.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- A **program** is writing that tells the machine what to do, one line at a
  time, top to bottom.
- `print(...)` shows a value.
- `name = value` ties a name to a value. Read `=` as "becomes".
- A name holds one value at a time. Giving it a new one lets the old one go.
- Text goes in quotation marks. Without them, the machine takes a word to be
  a name.

Numbers and text are different kinds of value. The next page is about kinds,
and why the machine cares.

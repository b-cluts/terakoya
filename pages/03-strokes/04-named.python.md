+++
title = "Strokes with a name"
summary = "Composition. A set of lines given a name, so that it can be used again."
+++

In the second subject you gave a name to a **value**, so that you could use
it again without writing it out. On this page you give a name to a **set of
lines**, for the same reason.

You have been using named sets of lines all along. `print` is one. So are
`type`, `chr` and `ord`. Somebody wrote the lines behind each of them, gave
them a name, and now you use them without ever seeing those lines. The proper
word for such a thing is a **function**.

Now you will write your own.

## Making one

::: tehon
```python-cell
def double(n):
    return n * 2

print(double(4))
print(double(21))
```

The first two lines make a function. The last two use it.
:::

**`def`** is short for *define*. It says "here is a new function".

**`double`** is its name. You choose it, by the same rules as any name.

**`(n)`** says that the function is handed one value when it is used, and
that inside the function the value will be called `n`. Such a name is called
a **parameter**.

**The indented body** is the lines the name stands for.

**`return`** says what the function hands back.

Using a function is called **calling** it. To call one, write its name and
then, in round brackets, the value to hand it. When the machine meets
`double(4)` it goes to the function, ties `n` to 4, runs the body, and comes
back carrying 8. The 8 then stands where `double(4)` stood, as though you had
written `print(8)`.

## Defining is not doing

Run this.

```python-cell
def greet():
    print("good morning")
```

Nothing is printed. A `def` only teaches the machine a new word. The body
does not happen until the function is called.

Add a line at the bottom, at the left edge, that says `greet()`. Run it. Then
add the same line twice more.

This function has empty brackets, because it needs nothing handed to it. The
brackets must still be written, both when you make it and when you call it.

The function must be defined **above** the line that calls it. The machine
reads from the top, as always, and cannot call a word it has not yet been
taught.

## Handing back, and showing

`return` and `print` are easy to confuse, because in a small program both
seem to make a number appear. They are different things.

- `print` **shows** a value to you. The program itself gets nothing.
- `return` **hands** a value back to the line that called, which can name
  it, add to it, or pass it on.

Here is a function that shows its answer and hands nothing back. Read what
the program prints.

```python-cell
def double(n):
    print(n * 2)

answer = double(4)
print(answer)
```

The 8 comes from the `print` inside the function. Then `answer` turns out to
hold `None`, which is Python's word for "nothing at all". The function handed
nothing back, so there was nothing to name.

Change `print(n * 2)` to `return n * 2` and run it again.

As a rule, have a function **return** its answer and leave the showing to
whoever called it. A function that returns can be used anywhere. One that
only prints can do nothing else.

## More than one parameter

A function may be handed several values. Separate them with commas.

```python-cell
def area(width, height):
    return width * height

print(area(3, 4))
print(area(10, 2))
```

The values are matched to the parameters in order: the first value to
`width`, the second to `height`.

::: copy
Write a function called `triple` that hands back three times what it is
given. Then call it on 5, and on 14, and print both answers.

```python-cell
```

You should see 15 and 42.
:::

## Building with them

Here the pieces of this subject come together. Last page you wrote a long
question to decide whether a byte was a capital letter. Give that question a
name, and it never has to be written out again.

::: tehon
```python-cell
def is_small(byte):
    return byte >= 97 and byte <= 122

def to_capital(byte):
    if is_small(byte):
        return byte - 32
    return byte

for byte in [0x74, 0x65, 0x72, 0x61, 0x21]:
    print(chr(to_capital(byte)))
```

`is_small` hands back `True` or `False`. `to_capital` calls it, and takes
away 32 only when the answer is `True`.
:::

Three things to notice.

A function can call another function. `to_capital` does not need to know how
`is_small` decides. It only needs the name.

`to_capital` has two `return` lines. A function stops at the first `return`
it reaches. If the byte is a small letter, it hands back `byte - 32` and goes
no further. Otherwise it steps over that body and reaches the second.

And the loop goes through a list of bytes written out in square brackets,
where before it went through a `range`. A `for` loop will go through either.

The 32 is the single bead you moved on the letters page to turn a small
letter into a capital.

## Names that stay inside

```python-cell
def double(n):
    result = n * 2
    return result

print(double(4))
print(result)
```

The first `print` works. The second gives a `NameError`, though `result` is
plainly there on line 2.

A name made inside a function belongs to that function. It comes into being
when the function is called, and it is gone when the function returns. The
parameter `n` is the same. Outside, neither has ever existed.

This is a kindness. It means you can use a function without knowing or caring
what names it uses inside, and that two functions can both have a `result`
without disturbing each other.

It also raises a question: where do those names live while the function is
running, and where do they go? That is the next subject.

::: vary
Write a function `is_even` that is handed a number and hands back `True` or
`False`. Use it in a loop to print only the even numbers from 1 to 10.

<tera-want prints="\b2\b[\s\S]*\b4\b[\s\S]*\b6\b[\s\S]*\b8\b[\s\S]*\b10\b" lacks="\b[13579]\b" has="def\s+is_even\b" lacking="It runs, but it is not yet a function called is_even used to print the even numbers from 1 to 10, and only those."></tera-want>

```python-cell
```

Then write a function `bigger` that is handed two numbers and hands back
whichever is greater. `bigger(3, 8)` should give 8, and so should
`bigger(8, 3)`.

<tera-want prints="\b8\b" has="def\s+bigger\b" lacking="It runs. This box asks for a function called bigger, and for bigger(3, 8) to be printed: it should give 8."></tera-want>

```python-cell
```

What does your `bigger` do when the two numbers are equal? Decide what it
ought to do, then check that it does.
:::

::: master
Give a function a name that says what it hands back or what it does:
`is_small`, `to_capital`, `area`. If you cannot find a short name for a
function, it is probably doing two things, and wants to be two functions.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- A **function** is a set of lines with a name.
- `def name(parameters):` makes one. The indented lines are its body.
- **Calling** it, `name(values)`, runs the body with the parameters tied to
  those values.
- `return` hands a value back to the caller, and ends the function. `print`
  only shows a value.
- A function with no `return` hands back `None`.
- Names made inside a function exist only while it runs.

That is the end of strokes. You can write lines in order, repeat them, choose
between them, and gather them under a name. Every program you will ever read
is made of those four things.

Next come the shelves: where the machine keeps all these values, and what
happens there each time a function is called.

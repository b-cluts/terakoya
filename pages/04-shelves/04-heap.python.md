+++
title = "The heap"
summary = "Room for values that grow, and for values that must outlast a call."
+++

The stack has two limits.

**A shelf is a fixed size.** It is made in one piece when the function is
called, with shelves packed above and below it. There is no room for
something on it to grow.

**A shelf does not outlast its call.** When the function returns, everything
on its shelf is gone.

Many values need more than that. A list of marks that gets longer as marks
come in. A piece of text that is built up a word at a time. Something a
function makes and hands back, which must still be there afterwards.

Those go in the other part of the row: **the heap**.

## Asking for room

The heap is a large open storeroom. A program asks it for some boxes, as many
as it needs, and is told the address where they begin. Nothing is on top of
them and nothing depends on their order, so they can stay as long as they are
wanted.

The value goes in the storeroom. The **address** goes on the shelf, beside
the name. That is the arrow from the first page of this subject: a note of
where to look.

To see it, you need a value that can grow. Here is your first: a **list**.

::: tehon
```python-cell
marks = [70, 85]
marks.append(90)
print(marks)
print(len(marks))
print(marks[0])
```

A list is written in square brackets, with commas between its items.
:::

- `marks.append(90)` adds an item to the end. The dot means "do this to the
  list that `marks` leads to".
- `len(marks)` gives the number of items.
- `marks[0]` is the first item. Items are numbered from **zero**, like
  addresses, and like `range`. So the last of three items is `marks[2]`.

Now watch where it all goes.

<tera-trace name="grow.python"></tera-trace>

Two things happened there that the stack could not have done. The list
**grew** after it was made. And when the name was tied to a new list, the old
one was taken away by itself.

::: oku overflow
What if a program writes past the end of its boxes?
:::

## Who tidies up?

On the stack, tidying is automatic: the shelf comes off. The heap has no such
order to it, so somebody must notice when a box is no longer wanted.

In Python, the language does it. It keeps count of how many names lead to
each box. When the count falls to nothing, no part of the program can ever
reach that box again, and Python gives the room back. This is called
**garbage collection**.

You never have to think about it. That ease is a large part of why Python is
pleasant to begin with. It has a cost, which is that Python is doing this
counting all the time, behind everything you write.

::: oku lists
A list has neighbours on both sides. So where does it find room to grow?
:::

## Outlasting a call

Here is the other thing the heap is for.

::: tehon
```python-cell
def first_squares(count):
    squares = []
    for n in range(1, count + 1):
        squares.append(n * n)
    return squares

print(first_squares(5))
```

`[]` is a list with nothing in it yet.
:::

The name `squares` lived on the function's shelf, and vanished when the
function returned, as names do. The list did not vanish, because the list was
never on the shelf. It was on the heap. All the shelf held was the note of
where to find it, and that note is what `return` handed back.

::: copy
Write a function `evens` that is handed a number and hands back a list of the
even numbers from 2 up to that number. `evens(10)` should give
`[2, 4, 6, 8, 10]`.

```python-cell
```
:::

## A confession about Python

On the last page, the drawings showed a 4 and an 8 sitting on the shelf. For
Python that was a simplification.

In truth Python keeps **every** value on the heap, even a small number. A
shelf in Python holds nothing but names, each with a note of where its value
is.

For numbers, text and truth you may go on picturing the value on the shelf,
and you will never be caught out. Those values cannot be altered once made.
`age = age + 1` does not change the 12. It makes a 13 and ties the name to
that.

A list **can** be altered once made. `append` does not make a new list. It
changes the one in the box. And that leads to the one real surprise Python
has for a beginner, which is the next page.

::: vary
Start with an empty list. Use a loop to put the eight bead values of a byte
into it, from 1 up to 128, and print the list.

<tera-want prints="\b1\D+2\D+4\D+8\D+16\D+32\D+64\D+128\b" has="\b(for|while)\b" lacking="It runs, but it does not yet print a list of the eight bead values, 1 up to 128, built with a loop."></tera-want>

```python-cell
```

Then find out what happens when you ask for an item that is not there. Make a
list of three items and print item number 3.

<tera-want fails="IndexError" lacking="That ran without complaint. Make a list of three items and ask for item number 3, and see what the machine says."></tera-want>

```python-cell
```

<details>
<summary>What happened?</summary>

An `IndexError`: *list index out of range*. A list of three items has items
0, 1 and 2. There is no item 3.

Python checked before it looked. Some languages do not, and simply read
whatever byte happens to be in the row beyond the end of the list. A great
many of the security faults you hear about in the news are exactly that.

</details>
:::

::: master
Counting from zero trips everyone for a while. It helps to read `marks[2]` as
"two steps along from the start" and not as "the second one".
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- **The heap** is room handed out on request, for as long as it is wanted.
- The value goes on the heap. The name holds its **address**, drawn as →.
- The heap is for values that **grow** and values that **outlast** the call
  that made them.
- A **list** is written `[1, 2, 3]`. `append` adds to it, `len` counts it,
  and `list[0]` is its first item.
- Python gives room back by itself when no name leads to it: **garbage
  collection**.
- In Python every value is on the heap. It matters for values that can be
  changed in place, such as lists.

Next: what happens when two names lead to the same list.

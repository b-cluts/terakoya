+++
title = "Two names, one list"
summary = "What a name really holds, and the surprise that follows from it."
+++

On the very first page of names, you were asked what this prints.

```python-cell
a = 5
b = a
a = 9
print(b)
```

It prints 5. The page said that `b = a` ties `b` to the value `a` holds at
that moment, and that changing `a` afterwards does not disturb `b`.

Now read this one, and decide what it prints before you run it.

```python-cell
a = [1, 2, 3]
b = a
b.append(4)
print(a)
```

Nobody touched `a`. And yet `a` has the 4.

## What happened

Step through it.

<tera-trace name="two-names.python"></tera-trace>

The rule has not changed. `b = a` looks up what `a` holds and gives the same
to `b`. But you now know what a name holds. It holds a **note of where the
value is**. Copying the note does not copy the list. It gives you two notes
to one list.

Two names that lead to the same value are called **aliases**, from an old
word for "also known as".

## Why the numbers behaved

In the first program, `a` and `b` were aliases too, for a moment. After
`b = a`, both led to the same 5.

The difference is in the third line. Compare them:

- `a = 9` **re-ties the name**. It makes `a` lead somewhere else. The 5 is
  not changed, and `b` still leads to it.
- `b.append(4)` **changes the value**. Both names still lead to the same
  box, and the box now has more in it.

A line with a name and an `=` re-ties that name. It never changes a value in
place, and it never affects any other name.

A line with a dot, like `.append`, reaches through the name to the value. If
the value can be changed, every name that leads to it will see the change.

A number cannot be changed in place, and nor can text. There is nothing like
`append` for them. So aliasing is invisible for numbers and text, and you may
forget about it. It matters for lists, and for every other changeable value
you meet later.

You can ask the machine whether two names lead to the same box:

```python-cell
a = [1, 2, 3]
b = a
c = [1, 2, 3]
print(a == b, a is b)
print(a == c, a is c)
```

`==` asks "do they hold equal contents?" `is` asks "are they the very same
box?" `a` and `c` have equal contents in two separate boxes.

## Making a real copy

When you want a second list that can go its own way, ask for one.

::: tehon
```python-cell
a = [1, 2, 3]
b = a.copy()
b.append(4)
print(a)
print(b)
```
:::

<tera-trace name="copy.python"></tera-trace>

## Handing a list to a function

When a function is called, each parameter is tied to the value it was handed,
just as `b = a` would tie it. So a function that is handed a list gets a note
to **your** list, not a copy.

```python-cell
def add_bonus(marks):
    marks.append(100)

mine = [70, 85]
add_bonus(mine)
print(mine)
```

The function's shelf has gone, and `marks` with it. The change it made has
not gone, because the change was made on the heap.

Sometimes that is exactly what you want. A function that fills in a list you
give it is a useful thing. Sometimes it is a nasty surprise, when you handed
a list to a function only for it to be looked at.

There are two habits that keep you out of trouble.

- If a function changes a list it was handed, **say so in its name**:
  `add_bonus`, not `bonus`.
- Where you can, have the function leave the list alone and **return a new
  one**.

::: copy
This function is meant to hand back a list with a bonus added, and leave the
list it was given as it was. It does not. Run it, see what is wrong, and mend
the function by adding one line.

```python-cell
def with_bonus(marks):
    result = marks
    result.append(100)
    return result

mine = [70, 85]
theirs = with_bonus(mine)
print(mine)
print(theirs)
```

When it is right, the first line printed is `[70, 85]`.
:::

::: vary
Read this without running it. What does it print?

```python-cell
a = [1, 2]
b = a
b = [9, 9]
print(a)
```

<details>
<summary>What did it print, and why?</summary>

It prints `[1, 2]`.

The third line has a name and an `=`, so it re-ties `b` to a new list. It
does not reach through to the old one. After it, `a` and `b` are no longer
aliases.

</details>

And this one?

```python-cell
def clear_all(items):
    items = []

mine = [1, 2, 3]
clear_all(mine)
print(mine)
```

<details>
<summary>What did it print, and why?</summary>

It prints `[1, 2, 3]`. The function did nothing useful.

Inside the function, `items = []` re-tied the function's own name `items` to
a new empty list. That name was on the function's shelf, and went with it.
`mine` was never touched.

To empty the list that was handed in, the function would have to change it
in place, with `items.clear()`.

</details>
:::

::: master
When a list changes and you cannot see who changed it, look for a second name
leading to it. It is nearly always an alias you forgot you had made.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- A name holds a note of where its value is. `b = a` copies the **note**, not
  the value.
- Two names leading to one value are **aliases**.
- `name = ...` re-ties one name and affects no other.
- `name.something(...)` may change the value itself, and then every alias
  sees it.
- Numbers and text cannot be changed in place, so aliasing never shows. Lists
  can.
- `.copy()` makes a separate list. `is` asks whether two names lead to the
  same box.
- A function handed a list can change **your** list.

That is the end of the shelves. You know what memory is, what the stack does
on every call, what the heap is for, and what a name really holds. This is
the ground the dojos build on.

One subject is left: the desk, where programs are kept, started, and joined
together.

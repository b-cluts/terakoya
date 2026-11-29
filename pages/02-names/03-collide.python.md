+++
title = "When kinds collide"
summary = "The first error message, read calmly."
+++

On the last page, `7 + 7` added and `"7" + "7"` joined. This page is about
what happens when you mix them, and about the most useful habit you will
learn in this school.

Run this.

```python-cell
age = "12"
print(age + 1)
```

The program stopped, and the machine wrote several lines in red.

This is called an **error message**. Almost everyone's first feeling on
seeing one is that they have broken something, or been told off. Neither is
so.

**The machine is not angry. It is speaking.** It reached an instruction it
could not carry out, and it has stopped to tell you, as exactly as it can,
which instruction and why. Nothing is broken. Nothing has been lost. An error
message is the most helpful thing a machine ever says to you, and people who
write programs for a living read dozens of them a day.

So let us read this one.

## Reading from the bottom

Here it is again.

```text
Traceback (most recent call last):
  File "your page", line 2, in <module>
    print(age + 1)
          ~~~~^~~
TypeError: can only concatenate str (not "int") to str
```

**Start with the last line.** It is the machine's summary.

- `TypeError` is the sort of trouble. It is about types, the subject of the
  last page.
- `can only concatenate str (not "int") to str` is the detail. *Concatenate*
  is a long word for "join end to end". So: "I can only join text to text,
  not a number to text."

**Then go up for the place.** `line 2` says which line. Beneath it the
machine shows you the line itself, with marks under the part it could not do:
`age + 1`.

Now it makes sense. `age` holds `"12"`, which is text, because of the
quotation marks on line 1. With text, `+` means join. But `1` is a number,
and the machine will not guess what joining a number to text ought to mean.

The first line, the one beginning `Traceback`, is only a heading. You can
pass over it.

## Mending it

The machine has told you what is wrong. It cannot tell you what you
**meant**, because there are two sensible things you might have meant.

Perhaps you wanted arithmetic. Then `age` should have been a number:

```python-cell
age = 12
print(age + 1)
```

Or perhaps you wanted to join text. Then the `1` should have been text:

```python-cell
age = "12"
print(age + "1")
```

Both run. They print different things, and only you know which you wanted.

::: copy
This program is meant to print how old someone will be next year. It stops
with an error. Run it, read the message from the bottom up, and mend it.

```python-cell
name = "Hana"
age = "12"
next_year = age + 1
print(name)
print(next_year)
```
:::

## Two more you will meet

**A name the machine has never heard of.**

```python-cell
age = 12
print(agee)
```

Read the last line of the message. `NameError` means the trouble is with a
name: there is no `agee`. The machine has even looked for a name that is
nearly the same and asked whether you meant that one. It is nearly always a
slip of the finger.

**Writing the machine cannot make out.**

```python-cell
print("hello)
```

`SyntaxError` means the line does not follow the rules of the language, so
the machine could not even begin on it. Here the text was opened with a
quotation mark and never closed. *Unterminated* means "never ended".

A `SyntaxError` is the only one of the three that stops the program before
any of it has run.

## The habit

When the red text appears:

1. **Read the last line.** What sort of trouble is it, and what is the
   detail?
2. **Find the line** it points to, and look at the marked part.
3. **Change one thing**, and run it again.

Change one thing only. If you change three things at once and the message
changes, you will not know which of them did it.

::: vary
The best way to stop fearing error messages is to cause them on purpose.

In the box below, write a program that produces a `TypeError`. Read the
message. Then change it to produce a `NameError`, and then a `SyntaxError`.

<tera-want fails="Error" lacking="That ran without complaint. This box wants a program the machine refuses. Try adding a number to a piece of text."></tera-want>

```python-cell
```

Last, see whether you can find a fourth sort that is not on this page. Try
dividing something by zero.
:::

::: master
You will see error messages every day for as long as you write programs.
What changes with practice is how long you spend alarmed before you start
reading. Bring that down to nothing.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- An **error message** is the machine telling you what it could not do. It
  is help, not blame.
- Read the **last line first**: the sort of trouble, then the detail.
- Then find the **line number** and the marked part.
- `TypeError`: a value of the wrong type. `NameError`: a name that does not
  exist. `SyntaxError`: writing that breaks the rules of the language.
- Change **one thing** and run it again.

That is the end of names. You can tie a name to a value, say what type the
value is, and read what the machine says when the types do not fit. Next come
the strokes: programs that do more than one thing.

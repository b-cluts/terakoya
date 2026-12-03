+++
title = "Asking for help"
summary = "How to tell another person about a fault so that they can help, and why writing it down so often finds the fault for you."
+++

There comes a point with some faults where the wise thing is to ask
someone. There is no shame in it. In the dojo, and in any team worth
joining, a person who asks well after an honest try is thought better
of than one who sits alone for a day.

But there is a way of asking that gets help, and a way that gets a
sigh. This page has no terminal and no boxes. It is about four
sentences.

## The report nobody can use

> My program is broken. It gives the wrong answer. Can you look?

The person you have asked now knows nothing. Which program? What did
you give it? What answer, and how do you know it is wrong? They must
ask you all of that before they can begin, and each question is a
turn of waiting. This is the report of the teacher on the second
page, who said only that the count was wrong for her class.

## Four things

A report that can be used says four things. You already have all
four, if you have followed this path, because they are the method
itself.

1. **What I did.** The exact input and the exact command. Small
   enough to paste: the smallest case that shows the fault.
2. **What I expected**, and why.
3. **What happened instead.** The machine's own words, copied and
   not retold. The whole message, from its first line.
4. **What I have ruled out.** Where I have looked, and what I found
   to be right.

Here is the fault from the page on halving, reported so.

> **What I did.** I ran the program below, which should add up the
> marks in a line of text. I have cut the line down to one entry:
> `"ken: 85"`.
>
> **What I expected.** 85. It is the only mark.
>
> **What happened.** It prints 0. There is no panic and no message.
>
> **What I have ruled out.** After cutting at the colon, the piece is
> `" 85"`, with a space in front. I printed it with `{:?}` to see
> that. The reading of numbers then drops it. With `"ken:85"` and no
> space, the answer is right.

Read the last paragraph again. The person who wrote it does not need
help any longer. They have found the fault in the act of describing
it.

## Why writing it down works

That happens far more often than you would think, and there is a
reason. To write "what I expected, and why", you must put your own
story into words, one step after another. A story in your head can
skip. A written one cannot, and the place where you find you cannot
write the next sentence is very often the place where the stories
part.

Programmers have a custom built on this. They keep some small object
on the desk, by tradition a toy duck, and when they are stuck they
explain the fault to it aloud, from the beginning, leaving nothing
out. The duck says nothing. It does not need to.

So write the four things before you ask anyone. If the fault survives
the writing, you have a report that someone can act on at once. If it
does not, you have saved their time and learned that you could do it
alone.

::: vary
<details>
<summary>What is wrong with this report? "The average function is broken, I think it's the loop. I tried changing a few things."</summary>

It gives a guess in place of evidence, and no evidence at all. It
does not say what was given, what came out, or what should have. "A
few things" were changed, so the program the helper would look at is
no longer the one that first went wrong, and nobody knows how it
differs.

Compare: "`average(&[60, 40])` gives 75 and should give 50. With
`[70, 85, 90]` it gives 81, which is right. I have changed nothing."
Shorter, and it holds everything.

</details>

<details>
<summary>Why copy the machine's message and not put it in your own words?</summary>

Because your own words are your belief about what the message means,
and your belief is the thing under suspicion.

"It says the index is wrong" might be any of a dozen messages. *index
out of bounds: the len is 3 but the index is 3* is one, and holds
two numbers that a helper can use at once. The exact words can also
be searched for, by you or by them. A retelling cannot.

</details>

<details>
<summary>When should you ask, and when should you go on alone?</summary>

Ask when you have stopped learning. While each look tells you
something new, you are getting nearer, and the practice is worth
having. When you have gone round the same three ideas twice and
learned nothing the second time, more time alone is only time.

Write the four things at that point. One way or the other, it ends
the going round.

</details>
:::

::: master
The same four things, turned about, are what to ask when someone
brings a fault to *you*. What did you do? What did you expect? What
happened, in the machine's words? What have you ruled out? Ask them
kindly and in that order, and say little else. You will find that you
are often of most use as the duck.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- A report that can be used says: what I did, what I expected, what
  happened, and what I have ruled out.
- Give the smallest case, and the machine's own words, copied.
- Write it down before you ask. Describing a fault step by step very
  often finds it.
- Ask when you have stopped learning from your own looks.

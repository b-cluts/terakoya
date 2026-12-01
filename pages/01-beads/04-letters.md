+++
title = "Beads that mean letters"
summary = "The same byte as a number and as a character. Why A is 65."
+++

Every pattern of beads so far has meant a number. But computers hold words
too: names, letters home, this page. And a computer has nothing to hold them
with except beads.

There is no way to bend a bead into the shape of a letter. So we do the only
thing we can: we **agree on a table**. The table gives every letter a number.
To store a letter, store its number. To read it back, look the number up.

You may have made a code like this as a child: A is 1, B is 2, C is 3. It
works perfectly well, as long as the person reading your message has the same
table you do.

## The table everybody agreed on

In the early 1960s there were many such tables, and machines from different
makers could not read each other's text. In 1963 a single table was published
for all of them to share. It is called **ASCII**, said "ask-ee", and it is
still underneath almost all text today.

It was drawn up with machines like this one in mind.

::: figure teletype
A Teletype Model 33, first sold in 1963. Press a key and it sends that
letter's number down a wire. Send it a number and it types the letter. The
strip on the left is paper tape: each row across it has room for eight
holes, and a hole or no hole is one bit.
:::

And here is the table, as it was printed in 1972.

::: figure ascii-chart
The ASCII table. It has 128 entries, in eight columns of sixteen.
:::

It looks crowded, but you already know how to read it, because it is laid out
in hex.

- The **column** number, 0 to 7, is the **first** hex digit.
- The **row** number, 0 to 15, is the **second** hex digit. Rows 10 to 15 are
  the hex digits A to F.

Find the capital **A**. It is in column 4, row 1. So A is `0x41`: four
sixteens and one, which is 65.

That is all the sentence "A is 65" means. Nothing about 65 is A-like. A long
time ago some people filled in a table, they put A in that box, and everyone
has used their table since.

::: tehon
The beads below are set to `0x41`. This frame also looks the byte up in the
ASCII table and shows you what it finds.

<tera-soroban bits="8" show="hex places4 value char" start="01000001"></tera-soroban>

Add one, the way you learned to count. Then add one again. The letters are in
the table in alphabetical order, so counting walks through the alphabet.
:::

::: copy
Find the capital **J** on the chart. Read off its column and its row, turn
them into two hex digits, and set the beads.

<tera-soroban bits="8" show="hex places4 char" goal="01001010"></tera-soroban>
:::

::: master
The table has 128 entries, which is seven beads' worth. A byte has eight. For
everything on this chart the leftmost bead stays down.
:::

## Three things hiding in the chart

**Small letters are separate entries.** To a person, A and a are the same
letter. In the table they are two different numbers. Capital A is `0x41` and
small a is `0x61`.

::: copy
These beads show a capital **A**. Turn it into a small **a** by moving
exactly one bead.

<tera-soroban bits="8" show="hex places char" start="01000001" goal="01100001"></tera-soroban>

<details>
<summary>Which bead was it?</summary>

The bead worth 32. Every small letter is exactly 32 more than its capital.
The people who drew up the table arranged it that way on purpose, so that a
machine could change case by flipping a single bit.

</details>
:::

**The digits are characters too.** Look in column 3. The character `7`, the
shape you see when someone types a seven, is in row 7 of column 3. That is
`0x37`, which is 55.

So the *number* seven and the *character* 7 are different bytes:

| | Beads | Number |
|:--|:-:|--:|
| The number seven | `00000111` | 7 |
| The character `7` | `00110111` | 55 |

This catches everyone sooner or later. Something that looks like a number on
the screen may be stored as characters, and then arithmetic on it goes wrong.

**The first two columns are not letters at all.** They are instructions to
the teletype. `BEL` rang its bell. `LF`, line feed, rolled the paper up one
line. `CR`, carriage return, sent the print head back to the left edge. A few
of them are still in daily use: every time you press Enter, a line feed goes
into your text.

## The byte does not know

Here is the idea this whole subject has been leading to.

The byte `01000001` is 65. The byte `01000001` is also A. The byte is not
secretly one or the other. It is eight beads, and the beads are all there is.

What decides is **how it is read**. Read it as a number and it is 65. Look it
up in the ASCII table and it is A. A program has to know which reading it
intends, for every byte it touches.

Keep hold of that. In the next subject, the kind of reading gets a name.

## Your own words

::: vary
Type your name, or any word you like. Each character is shown with its byte
as a number, in hex, and as beads.

<tera-letters text="Hi" label="Type a word:"></tera-letters>

Then try these, and see what changes:

- the same word in capitals, and in small letters
- a space in the middle
- a number, such as `42`

Last, pick one letter from your word and make it yourself on the beads.

<tera-soroban bits="8" show="hex places4 value char"></tera-soroban>
:::

## Beyond the chart

The chart has room for 128 characters, and they are the ones an American
office needed in 1963. There is no é in it, no ñ, and no 寺.

Today's agreement is called **Unicode**. It is a far larger table with room
for every writing system in use, and it keeps ASCII as its first 128 entries,
so everything on this page is still true. Characters past the first 128
simply take more than one byte each.

Copy and paste `寺` into the box above and count its bytes. You will meet Unicode
properly another day. For now it is enough to know that the idea has not
changed: a table, agreed on by everyone, that turns characters into numbers.

::: oku beyond-ascii
How do 寺子屋 and é fit into bytes?
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- A computer stores a letter by storing a **number** from an agreed table.
- The table almost everything uses is **ASCII**. In it, A is 65, or `0x41`.
- Capital and small letters are **different** entries, 32 apart.
- The character `7` is not the number seven.
- A byte does not know what it means. **The reading decides.**

That is the end of the beads. You can now say what a bit is, read a byte as a
number, write it in hex, and look it up as a letter. Next we start giving
values names.

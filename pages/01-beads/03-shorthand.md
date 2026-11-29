+++
title = "Big numbers from small beads"
summary = "Hex, a shorthand for bytes, and one byte read two ways."
+++

Read this byte aloud to someone, and ask them to write it down:

`01100100`

Now this one: `01101100`. Were they the same? It takes a moment to be sure.
Rows of 0s and 1s are easy for a machine and hard on the eye. People lose
their place, and a single slip changes the number.

So people who work with bytes use a shorthand. It does not change the beads
at all. It is only a shorter way of writing them down.

## Half a byte at a time

Split the byte down the middle, into two groups of four beads:

`0110` `0100`

Four beads make sixteen patterns, counting from 0 to 15. If we had **one
symbol** for each of those sixteen patterns, we could write any byte with
just two symbols.

We already have ten symbols, the digits 0 to 9. We need six more, for ten
through fifteen. The custom is to borrow the first six letters:

| Beads | Number | Symbol |
|:-:|--:|:-:|
| `0000` | 0 | 0 |
| `0001` | 1 | 1 |
| `0010` | 2 | 2 |
| `0011` | 3 | 3 |
| `0100` | 4 | 4 |
| `0101` | 5 | 5 |
| `0110` | 6 | 6 |
| `0111` | 7 | 7 |
| `1000` | 8 | 8 |
| `1001` | 9 | 9 |
| `1010` | 10 | A |
| `1011` | 11 | B |
| `1100` | 12 | C |
| `1101` | 13 | D |
| `1110` | 14 | E |
| `1111` | 15 | F |

Here **A** is not a letter. It is a digit that means ten, in the same way
that 7 is a digit that means seven.

This way of writing is called **hexadecimal**, which means "by sixteens".
Everybody shortens it to **hex**.

::: tehon
Four beads, with the hex digit shown in red beneath them.

<tera-soroban bits="4" show="hex places4 value"></tera-soroban>

Count upward from zero, one step at a time, as you did on the last page.
Watch what the red digit does when the count passes nine.
:::

::: copy
Make the hex digit **C**.

<tera-soroban bits="4" show="hex places4" goal="1100"></tera-soroban>
:::

## A byte in two digits

Now the whole byte. Each group of four gets its own hex digit, so a byte is
always exactly two of them.

::: tehon
This is the byte from the top of the page. The left group reads 6 and the
right group reads 4, so in hex this byte is written **64**.

<tera-soroban bits="8" show="hex places4 value" start="01100100"></tera-soroban>

Look at the total underneath. It says 100, not sixty-four.
:::

That is the one trap in hex, and it is worth walking into on purpose.

The same rule about columns applies here as everywhere else. In ordinary
numbers each column is worth ten times the one to its right. In hex each
digit has sixteen values, so each column is worth **sixteen** times the one
to its right. Hex 64 is six sixteens and four ones:

6 × 16 + 4 = 96 + 4 = 100

So `01100100`, hex 64 and one hundred are three ways of writing the same
beads. Nothing about the byte is different. Only the writing is.

Because hex 64 and sixty-four look identical on the page, people mark hex
numbers so that nobody is misled. The usual mark is `0x` in front:

- `0x64` means hex 64, which is one hundred.
- `64` with no mark means sixty-four.

::: master
When you see `0x`, read it as "what follows is hex." It is a label, not part
of the number.
:::

::: copy
Make the byte **0x2A**.

Work one digit at a time. Set the left four beads to 2. Then set the right
four beads to A, which is ten.

<tera-soroban bits="8" show="hex places4" goal="00101010"></tera-soroban>

<details>
<summary>What number is it?</summary>

Forty-two. Two sixteens and ten ones: 2 × 16 + 10 = 42.

</details>
:::

::: vary
Take the number you chose on the last page, or a new one between 0 and 255.
Make it on the beads, and read off its two hex digits.

<tera-soroban bits="8" show="hex places value"></tera-soroban>

Then find these two:

- the largest byte there is. What is it in hex?
- `0x0F`, and then the number that comes after it.

<details>
<summary>What did you find?</summary>

The largest byte is `0xFF`, with every bead up: 255.

After `0x0F` comes `0x10`. The right-hand digit ran out at F and spilled over
into the left one. `0x10` is one sixteen and no ones: sixteen. It is the same
spilling over as 9 becoming 10, with sixteen digits to get through instead of
ten.

</details>
:::

::: oku bits
What else can be done with a row of beads, besides counting?
:::

## Where you will meet it

Hex turns up wherever people need to write bytes down. One place you may
already have seen it is colour.

A colour on a screen is three bytes: how much red, how much green, and how
much blue. Written in hex that is six digits. The red used for the beads on
this page is written `B23A2B`:

| | Hex | Number |
|:--|:-:|--:|
| Red | `B2` | 178 |
| Green | `3A` | 58 |
| Blue | `2B` | 43 |

A good deal of red, and a little green and blue. Check the first one
yourself: B is eleven, so `B2` is eleven sixteens and two ones.

## <span lang="ja">心得</span> kokoroe · to carry with you

- **Hex** is a shorthand for writing bits. It changes nothing about the bits.
- One hex digit stands for **four** bits. The digits run 0 to 9, then A to F
  for ten to fifteen.
- A byte is always **two** hex digits.
- In hex, each column is worth **sixteen** times the one to its right.
- `0x` in front of a number says "this is hex." `0x64` is one hundred.

So far every pattern of beads has meant a number. On the next page the same
beads are made to mean letters.

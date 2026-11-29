+++
title = "Columns of beads"
summary = "How a row of bits becomes a number, and why eight of them make a byte."
+++

On the last page two beads made four patterns. Each bead you add doubles the
count, because every pattern you already had can now be made twice: once with
the new bead down, once with it up.

| Beads | Patterns |
|------:|---------:|
| 1 | 2 |
| 2 | 4 |
| 3 | 8 |
| 4 | 16 |

A pattern is only a pattern, though. `0101` is not a number yet. It becomes
one when we agree on a rule for reading it, and the rule is one you already
use every day.

## The rule you already know

Look at the number 352. The three digits are not worth the same. Reading from
the right, the 2 counts ones, the 5 counts tens, and the 3 counts hundreds.

Each column is worth **ten** times the column to its right. Why ten? Because
each column has ten digits to choose from, 0 to 9. When a column runs out of
digits, the count spills over into the next one.

A bead column has only **two** ways to be. So each bead column is worth
**two** times the column to its right:

| Column | 4th from right | 3rd | 2nd | rightmost |
|:--|--:|--:|--:|--:|
| Worth | 8 | 4 | 2 | 1 |

To read a row of beads, add up what the **up** beads are worth. Ignore the
ones that are down.

::: tehon
This frame shows what each column is worth along the top. Two beads are up:
the one worth 4 and the one worth 1.

4 + 1 = 5. This pattern means five.

<tera-soroban bits="4" show="places value" start="0101"></tera-soroban>

Move the beads and watch the total change. Try to guess the total before you
look at it.
:::

::: copy
Make the number **6**. You have beads worth 8, 4, 2 and 1. Which ones add up
to six?

<tera-soroban bits="4" show="places" goal="0110"></tera-soroban>

This frame does not show the total. When you have it right, the frame will
tell you.
:::

::: master
Always begin reading at the right-hand end. The rightmost bead is worth one,
and everything else is counted from there. Most early mistakes are a row read
from the wrong end.
:::

## Counting up

This is how to count on the beads, one step at a time. To add one:

1. Go to the rightmost bead.
2. If it is down, push it up. You are done.
3. If it is up, pull it down, move one column to the left, and go back to
   step 2.

Step 3 is the spilling over. It is the same thing that happens when 9 becomes
10, or 199 becomes 200.

Here is the count on three beads:

| Number | Beads | Sum |
|--:|:-:|:--|
| 0 | `000` | nothing up |
| 1 | `001` | 1 |
| 2 | `010` | 2 |
| 3 | `011` | 2 + 1 |
| 4 | `100` | 4 |
| 5 | `101` | 4 + 1 |
| 6 | `110` | 4 + 2 |
| 7 | `111` | 4 + 2 + 1 |

Eight patterns, and they count from 0 to 7. The count starts at zero, with
every bead down, so the largest number is always one less than the number of
patterns.

::: vary
Start with every bead down and count upward, one step at a time, using the
three steps above. Say each number aloud as you make it.

<tera-soroban bits="4" show="places value"></tera-soroban>

Then, without counting up to it, set the beads straight to a number of your
own choosing. Before you move anything, decide what the number after it will
look like. Then add one and see.

<details>
<summary>How far can four beads count?</summary>

To 15. With all four up, 8 + 4 + 2 + 1 = 15. Sixteen patterns, counting from
0 to 15.

</details>
:::

## On your fingers

You carry a soroban with you. A finger is either down or up, so one hand is a
row of five bits: 32 patterns, counting from 0 to 31. That is a good deal
further than five.

Both hands make ten bits. That is 1,024 patterns, the same count as the rings
on the memory board from the first page, and for the same reason.

## Eight beads: the byte

Bits are small, so computers handle them in groups. The group that everybody
settled on is eight bits, and it has its own name: a **byte**.

::: tehon
Here is one byte. The columns are worth 128, 64, 32, 16, 8, 4, 2 and 1.

<tera-soroban bits="8" show="places value"></tera-soroban>

Push every bead up. That is the largest number one byte can hold.
:::

Eight beads make 256 patterns, so a byte counts from 0 to 255.

Why eight? Nothing in nature says it must be eight. Early computers grouped
their bits in sixes, and in other sizes too. During the 1960s eight became the
common choice, and it has stayed that way since. It is a convention, like the
number of days in a week. But it is one that every computer you are likely to
meet agrees on.

::: copy
Make the number **100** in one byte.

A way to work: start at the left and take the largest bead that fits. 128 is
too big, so leave it down. 64 fits, so push it up, and you have 36 still to
make. Carry on to the right.

<tera-soroban bits="8" show="places" goal="01100100"></tera-soroban>
:::

::: vary
Choose a number of your own between 0 and 255, perhaps your age, or the
number of your house. Make it in the byte below.

<tera-soroban bits="8" show="places value"></tera-soroban>

Then look at the rightmost bead of your number. Make a few more numbers and
keep watching that one bead.

<details>
<summary>What does the rightmost bead tell you?</summary>

Whether the number is odd or even. Every other bead is worth an even amount,
so the bead worth one is the only thing that can make the total odd.

</details>
:::

::: oku negatives
How can beads mean a number below zero?
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- Each bead you add **doubles** the number of patterns.
- Each column is worth **twice** the column to its right: 1, 2, 4, 8, and
  onward.
- To read a row of bits, **add up what the up beads are worth**.
- Counting starts at **zero**, so the largest number is one less than the
  number of patterns.
- Eight bits make a **byte**. A byte has 256 patterns and counts from 0 to 255.

Writing out eight 0s and 1s for every byte soon gets tiring. On the next page
we learn the shorthand.

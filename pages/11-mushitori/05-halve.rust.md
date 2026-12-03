+++
title = "Halve it"
summary = "When the fault could be anywhere, look in the middle. One idea that finds a fault in a long program, a long input, or a long history."
+++

A program takes something in, does a number of things to it one after
another, and puts something out. What went in was right. What came out
is wrong. Somewhere along the way it went from right to wrong, and at
exactly one step.

You could check after the first step, then the second, then the third.
There is a much better way, and it is the most useful single idea in
debugging.

## Look in the middle

Check the value **halfway along**.

If it is right there, the fault is in the second half, and you need
never think about the first half again. If it is already wrong, the
fault is in the first half, and you can forget the second. One look,
and half the program has been cleared of suspicion.

Then do the same to the half that is left. And again. A program of a
hundred steps is searched in seven looks. One of a thousand takes ten.

You did this two pages ago without the name, when you cut the
teacher's list in half to find the mark that mattered.

## Six steps

This takes a line of text holding names and marks, and adds up the
marks. Whatever cannot be read as a number is left out. The marks that
can be read are 70, 85 and 60, so the total should be 215.

```rust-cell
fn main() {
    let line = "  hana:70, ken: 85, yuki:ninety, sora:60  ";

    // 1. Take the spaces off the ends.
    let tidy = line.trim();
    // 2. Cut it at the commas.
    let entries: Vec<&str> = tidy.split(',').collect();
    // 3. Take the spaces off each entry.
    let entries: Vec<&str> = entries.iter().map(|entry| entry.trim()).collect();
    // 4. Cut each entry at its colon, and keep what follows.
    let marks: Vec<&str> = entries.iter().map(|entry| entry.split(':').nth(1).unwrap()).collect();
    // 5. Read each as a number, leaving out any that cannot be read.
    let numbers: Vec<i32> = marks.iter().filter_map(|mark| mark.parse().ok()).collect();
    // 6. Add them up.
    let total: i32 = numbers.iter().sum();

    println!("{}", total);
}
```

It says 130. There are six steps, and no message to say which one.

The middle is after step 3. Say what you expect there before you look:
four entries, each a name, a colon and a mark, with no spaces at their
ends.

::: tehon
```rust-cell
fn main() {
    let line = "  hana:70, ken: 85, yuki:ninety, sora:60  ";

    let tidy = line.trim();
    let entries: Vec<&str> = tidy.split(',').collect();
    let entries: Vec<&str> = entries.iter().map(|entry| entry.trim()).collect();
    println!("{:?}", entries);
}
```

`["hana:70", "ken: 85", "yuki:ninety", "sora:60"]`. Four entries, tidy
at their ends, as expected. Steps 1, 2 and 3 are cleared. The fault is
in 4, 5 or 6.

The look used `{:?}` and not `{}`, and that matters. `{:?}` puts each
piece of text in quotes, so you can see exactly where it begins and
ends. A space at the end of a word is invisible without them.
:::

Three steps are left. The middle of those is after step 5: are the
numbers right? You expect `[70, 85, 60]`.

::: copy
Put a look after step 5, and one after step 4 if you need it. Find the
step at which right becomes wrong, and say what is wrong with the
value there. Then mend that step, take your looks out, and have the
program print 215.

<tera-want prints="^215\s*$" has="filter_map" lacking="It runs, but it should print 215 and nothing else: take your looks out when you are done."></tera-want>

```rust-cell
fn main() {
    let line = "  hana:70, ken: 85, yuki:ninety, sora:60  ";

    // 1. Take the spaces off the ends.
    let tidy = line.trim();
    // 2. Cut it at the commas.
    let entries: Vec<&str> = tidy.split(',').collect();
    // 3. Take the spaces off each entry.
    let entries: Vec<&str> = entries.iter().map(|entry| entry.trim()).collect();
    // 4. Cut each entry at its colon, and keep what follows.
    let marks: Vec<&str> = entries.iter().map(|entry| entry.split(':').nth(1).unwrap()).collect();
    // 5. Read each as a number, leaving out any that cannot be read.
    let numbers: Vec<i32> = marks.iter().filter_map(|mark| mark.parse().ok()).collect();
    // 6. Add them up.
    let total: i32 = numbers.iter().sum();

    println!("{}", total);
}
```
:::

::: vary
<details>
<summary>What did you find, and why had nothing complained?</summary>

After step 5 the numbers are `[70, 60]`: ken's mark is missing. After
step 4 the marks are `["70", " 85", "ninety", "60"]`, and the quotes
show it: ken's mark has a space in front. Text with a space in it is
not a number, so step 5 could not read it, and step 5 was told to
leave out whatever it could not read. So it did, without a word.

Step 4 made the bad value. Step 5 turned it into silence. Step 6 added
up what was left, and the symptom appeared at the print. Three steps
lie between the fault and the place it showed. Trimming the mark in
step 4 mends it.

</details>

<details>
<summary>"Leave out what cannot be read" was meant kindly. Was it wise?</summary>

It was meant for `ninety`, and it swallowed ` 85` as well. A rule that
quietly drops what it does not understand cannot tell a mark that was
never a number from one that was mangled on the way.

This is the commonest way a fault comes to be far from its symptom:
some step, meaning to be helpful, turned a problem into nothing.
When you write such a step, at least count what it drops. When you
hunt a fault, be suspicious of every place that swallows an error.

</details>
:::

## Everything can be halved

The idea is not about steps in a program only. Wherever something
went from right to wrong along a line of things, the middle of the
line is the place to look.

- **A long input** that upsets a program: take away half of it.
- **A long program**: look at the value halfway through.
- **A long history**: it worked last month and fails today. Try the
  change from halfway between. A later page has jj do this for you.
- **A long list of settings**, a long chain of machines, a long row of
  pipes joined in the shell: the same.

::: master
Halving feels slow, because the first look seems to tell you so
little: "it is somewhere in the second half". Going straight to where
you guess the fault to be feels quick. Sometimes the guess is right.
But a guess that is wrong leaves you where you started, having learned
only that one place is not it. A halving look cannot fail to shrink
the search, whichever way it comes out. When your first guess has
missed, stop guessing and start halving.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- Something went from right to wrong at exactly one step. Look in the
  **middle**, and you clear half the steps at once.
- Say what you expect at the middle before you look.
- Print text with `{:?}`, which shows spaces and where each piece ends.
- Be wary of a step that quietly drops what it cannot handle. It turns
  a fault into silence and moves the symptom far away.
- Inputs, programs and histories can all be halved.

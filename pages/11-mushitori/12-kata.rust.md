+++
title = "The first hunt"
summary = "A small project with three faults in it, one hiding behind another. Everything this path has taught, used in order."
+++

This is the last page of the path, and it teaches nothing new. It
hands you a broken project and asks you to hunt as you have learned
to: evidence first, the smallest look that can decide, one mending at
a time, and each one proved.

## The project

`report` reads a class roll, one student to a line, as a name, a
colon, and marks with commas between them. For each student it
should say what part of their marks were passes, out of a hundred.
Then it should name the student whose marks add up to the most.

For this roll:

```text
hana: 70, 85, 90
ken: 60, 40
sora: 95, 92, 99
```

it should print:

```text
hana: 100% passed
ken: 50% passed
sora: 100% passed
best: sora
```

It does not. There are **three faults** in it. There are also six
tests, which are right, and are not to be changed.

<tera-term name="mushi-kata"></tera-term>

## How to go about it

**Gather before you touch.** Read `src/main.rs`. Then run the program,
and run the tests, and read everything both of them say. You will
have a panic and some failing tests. Before changing a line, decide
which evidence belongs to which fault, as far as you can tell.

```text
cd report
cat src/main.rs
cargo run
cargo test
```

**One fault at a time.** Choose one. Find where the machine's story
parts from yours, with the smallest look that will tell you. Mend it.
Run the program and the tests again, and see exactly what changed:
which test now passes, and whether anything else moved.

**Expect the picture to change.** When the first fault is mended, the
program will get further than it did, and what it prints then is
evidence you could not have had before. One of these faults cannot
be seen in the program's printing at all until another is out of the
way.

**Account for each wrong answer.** Before you mend a fault, be able
to say why it gives exactly the wrong answer it gives.

::: copy
Mend all three, with the tests untouched. You are done when the
program prints the four lines above and all six tests pass.

```text
cargo run
cargo test
```
:::

When you have finished, and not before, open these.

::: vary
<details>
<summary>What were the three, and which tool of this path found each?</summary>

**The panic.** *called `Result::unwrap()` on an `Err` value:
ParseIntError*, in `parse`. The marks are cut apart at the commas
and each piece still has a space in front, so it cannot be read as a
number. It is the fault from the page on halving, and `{:?}` shows
it. One of the tests, `parse_with_spaces`, is the small case, already
written for you. The mending is to trim each piece.

**The nought.** `percent_passed` gives 0 for ken, where the test
`half_passed` wants 50. It is the fault of belief about dividing
whole numbers: one pass of two marks is 0, and 0 times 100 is 0. The
mending is to multiply before dividing.

**The wrong name.** `best` says hana, where `best_is_last` wants
sora. The loop goes over `students[1..students.len() - 1]`, which
stops one short and never looks at the last student. It is an
off-by-one, and the mending is `students[1..]`.

</details>

<details>
<summary>Which fault was hiding which?</summary>

The panic hid both of the others from the program's printing. While
`parse` panicked on the first line of the roll, nothing was printed
at all, and there was no wrong percentage or wrong name to notice.

The tests did not suffer from that, because each test calls one
function directly. That is worth remembering about tests: they let
you see past one fault to the next.

And once the panic was mended, the nought was half hidden too. Hana
and sora each showed 100%, which is right. Only ken's line was wrong.
Anyone trying the program on a class in which everybody passed
everything would have seen nothing amiss.

</details>

<details>
<summary>The six tests pass. Is the program right?</summary>

It is right about the six things that were asked. Try the edges
nobody asked about. A line with a name and no marks, such as `yuki:`,
and `parse` panics on the empty piece after the colon. Hand
`percent_passed` an empty list, and it divides by nought. A roll with
no students, and `best` asks for the first of nothing. A line with no
colon, and `parse` panics on its first `unwrap`.

None of those is yours to mend today. All of them are yours to have
noticed, and to say. A hunter who mends what was asked and reports
what else was seen is worth two who do only the first.

</details>

<details>
<summary>In what order did you look, and would you choose the same again?</summary>

There is no one right order, but there are better and worse reasons.
Taking the panic first is sound: it stops the program, it comes with
a line number, and nothing after it can be seen until it is gone.
Taking the fault you happened to recognise first is less sound.

In the estate's dojos, this is what a master reads in your
work: not whether you found the faults, but the order in which you
looked, and whether each look was one that could decide something.

</details>
:::

## What you can now do, and what is beyond

You can take a program that is wrong and find out why, without
guessing. You can make a fault happen at will and cut it down to its
smallest case. You can read a panic and a backtrace for what they
hold. You can look inside a running program and know beforehand what
you ought to see. You can halve a program, an input, or a history.
You can prove a mending with a test, and tell another person about a
fault so that they can use what you say.

Be exact about what this path did not give you. It did not give you
a **debugger**: the tool that stops a running program at a line of
your choosing and lets you walk it forward a step at a time, looking
at whatever you like. It did not touch faults that come and go with
timing, where two things happen at once and the order differs from
run to run. It did not touch programs that are too slow, or that use
more memory than they should, which are hunted with other
instruments. And every program here was small enough to read whole.

Those are what the dojo is for. The method does not change when you
get there. The instruments get sharper, and the programs get larger,
and the faults are set by people who know where students look last.

::: master
Speed comes of itself and matters less than it seems. What marks a
good hunter is order. They gather before they touch. They say what
they expect. They change one thing. They can account for the wrong
answer before they mend it, and prove the right one after. None of
that is difficult, and all of it is easy to drop when you are tired
and sure you know what is wrong. Keep to it then most of all.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- Gather the evidence before you change anything, and sort it by
  fault.
- One fault at a time. After each mending, run everything again and
  see what moved.
- One fault can hide another. Mending the first changes the picture.
- Passing tests show that what was asked is right. Look at the edges
  nobody asked about, and report what you see.
- The method is: reproduce, read, predict, look, halve, change one
  thing, prove it.

+++
title = "Faults of belief"
summary = "Sometimes the program is doing exactly what its lines say, and the mistake is in what you believe the lines mean."
+++

In every fault so far, a line said something you did not intend: `1`
where you meant `0`, `>` where you meant `>=`. Once you looked at the
right line, you saw it.

There is a harder kind. You look straight at the line, and it says
what you meant it to say, and the answer is still wrong. The mistake
is not in the line. It is in what you believe the line does. No amount
of staring finds these, because you read the line with the same belief
that wrote it.

What finds them is the method you already have: say what you expect,
look, and when the machine disagrees, **believe the machine**. Here
are four beliefs that nearly everyone holds at first.

## Dividing whole numbers

Three students of four passed. What part of the class is that, out of
a hundred?

```rust-cell
fn main() {
    let passed = 3;
    let class = 4;
    println!("{}%", passed / class * 100);
}
```

Nought. Not 75.

Every part of the line is what you meant. But `passed` and `class` are
whole numbers, and Rust divides whole numbers the way you did at
school before you met fractions: 3 divided by 4 is 0, with 3 left
over, and the remainder is thrown away. Then 0 times 100 is 0.

Look at the middle, as the last page taught:

```rust-cell
fn main() {
    println!("{}", 3 / 4);
    println!("{}", 7 / 2);
    println!("{}", 3 * 100 / 4);
}
```

The third line is the mending. Multiply first, while there is still
something to multiply, and divide last. The order matters with whole
numbers, though in arithmetic on paper it would not.

## Where a range stops

```rust-cell
fn main() {
    let mut total = 0;
    for n in 1..10 {
        total += n;
    }
    println!("{}", total);
}
```

The numbers from 1 to 10 add up to 55. This says 45. A range written
`1..10` runs from 1 up to but **not including** 10. You knew that, on
the day you learned it. The belief that "one to ten" includes ten is
older and stronger, and comes back whenever you are thinking about
something else. `1..=10` includes the 10.

This is the commonest fault in all of programming, common enough to
have a name: an **off-by-one** error. You have now met it three times
on this path: a loop that started one late, one that stopped one
early, and a `>` that should have been `>=`.

## Letters and bytes

```rust-cell
fn main() {
    let names = vec!["Hana", "Sora", "Zoë"];
    for name in &names {
        println!("{}", &name[0..3]);
    }
}
```

It prints `Han` and `Sor`, and then panics: *end byte index 3 is not
a char boundary; it is inside 'ë'*. The belief was that `[0..3]` means
the first three letters. It means the first three **bytes**. For
`Hana` they are the same thing. `ë` takes two bytes, and the third
byte of `Zoë` is the first half of it.

This fault passed every test anyone thought to write, and waited for
a student called Zoë.

::: oku string-parts
What is a String made of, and why are its lengths in bytes?
:::

## Numbers with a point

```rust-cell
fn main() {
    let total = 0.1 + 0.2;
    println!("{}", total == 0.3);
    println!("{}", total);
}
```

`false`, and the reason is on the second line. The belief was that a
number with a point in it is kept exactly. It is kept as closely as
the beads allow, and that is not quite the same.

::: oku floating-point
Why is 0.1 + 0.2 not 0.3?
:::

## Mending one

::: copy
This should say what part of each class passed, as a whole number out
of a hundred. Find which belief it rests on, and mend it.

<tera-want prints="^75%\s+100%\s+33%\s*$" has="fn\s+percent_passed" lacking="It runs, but it should print 75%, then 100%, then 33%."></tera-want>

```rust-cell
fn percent_passed(marks: &[i32]) -> usize {
    let passed = marks.iter().filter(|mark| **mark >= 60).count();
    passed / marks.len() * 100
}

fn main() {
    println!("{}%", percent_passed(&[70, 85, 60, 40]));
    println!("{}%", percent_passed(&[90, 61]));
    println!("{}%", percent_passed(&[30, 59, 88]));
}
```
:::

::: vary
<details>
<summary>Before you mended it, one of the three classes came out right. Which, and why does that matter?</summary>

The second: 2 divided by 2 is 1, and 1 times 100 is 100. A class in
which everyone passed is the one case where throwing away the
remainder loses nothing.

So a person who tried this function on a class where all had passed
would have seen 100% and called it done. It is the lesson of the
first page again: some inputs hide a fault. For a function about
proportions, the inputs to try are the ones in between.

</details>

<details>
<summary>How do you find a fault of belief, if reading the line cannot find it?</summary>

By making the line smaller until the machine's answer and yours
disagree about something too small to argue with. You do not believe
that `3 / 4` is 0 until you have seen a program print it. Once you
have, the belief is mended, and the line mends itself.

So: take the suspect line out of the program. Put the piece of it you
are surest of in a box by itself, with plain numbers, and say what it
will print. When you are wrong about something that small, you have
found it.

</details>
:::

::: master
When the machine and you disagree, the machine is right. It sounds
too plain to need saying. But watch yourself the next time a program
prints something impossible: you will run it again, to see whether it
does the same. You will suspect the compiler, the machine, the page.
Those are almost never at fault, and the time to consider them is
after you have looked at every belief of your own, including the ones
you are surest of. Above all those.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- A fault of belief is in what you think a line means. Reading the
  line will not find it. Running a smaller piece of it will.
- Whole numbers divide to whole numbers: `3 / 4` is 0. Multiply first.
- `1..10` stops at 9. `1..=10` includes the 10.
- Places in text are counted in bytes, and a letter may be several.
- Numbers with a point are close, and not exact. Do not ask whether
  two of them are equal.
- When the machine and you disagree, the machine is right.

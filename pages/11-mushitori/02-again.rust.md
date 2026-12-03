+++
title = "Make it happen again"
summary = "A fault you can produce whenever you like is half found. Getting from a vague report to the smallest case that shows it."
+++

Most faults do not arrive as a neat wrong number on your own screen.
They arrive as a report from someone else: "the count was wrong for my
class". Before you can find such a fault you must be able to *see* it,
whenever you wish, as often as you wish. That is called
**reproducing** it, and it is the first job.

## It works for me

Here is a function that counts how many marks are passes. A pass is 60
or more.

```rust-cell
fn passed(marks: &[i32]) -> usize {
    let mut count = 0;
    for mark in marks {
        if *mark > 60 {
            count += 1;
        }
    }
    count
}

fn main() {
    let marks = vec![70, 85, 90, 45];
    println!("{} passed of {}", passed(&marks), marks.len());
}
```

Three passed of four. That is right. You have run it many times, on
your own marks, and it has always been right.

Then a teacher writes: *"For my class it says 5 passed. I count 6."*

The worst reply, and the commonest, is "it works for me". It does work
for you. It does not work for her, and both are true, and the
difference between your case and hers is exactly where the fault is
hiding.

## Get the case

So the first thing to ask for is the case itself: not "what went
wrong?" but "what did you give it?" Her marks were these.

::: tehon
```rust-cell
fn passed(marks: &[i32]) -> usize {
    let mut count = 0;
    for mark in marks {
        if *mark > 60 {
            count += 1;
        }
    }
    count
}

fn main() {
    let marks = vec![72, 58, 91, 60, 66, 45, 88, 79];
    println!("{} passed of {}", passed(&marks), marks.len());
}
```

Five. Count them yourself: 72, 91, 60, 66, 88 and 79 are passes. Six.

You have reproduced the fault. It is no longer a rumour. It is on your
own screen, and it will happen every time you press the button. Nothing
has been mended, and yet this is the larger half of the work.
:::

## Make it small

Eight marks are more than you need. Somewhere among them is whatever
upsets the program, and the rest are in the way. So take marks out, and
keep whatever still shows the fault.

Take away the last four. Does it still miscount? Then the trouble is
in the first four, and the last four were only noise. If it now counts
rightly, the trouble went out with what you removed: put those back,
and take away the others.

::: copy
Cut the teacher's list down to the **smallest list that is still
counted wrongly**. Do not mend `passed` yet. When you have the
smallest case there is, the program will be wrong about a single mark.

<tera-want prints="^0 passed of 1\s*$" has="mark > 60" lacking="Keep cutting until one mark is left that should pass and is not counted. Leave passed as it is for now."></tera-want>

```rust-cell
fn passed(marks: &[i32]) -> usize {
    let mut count = 0;
    for mark in marks {
        if *mark > 60 {
            count += 1;
        }
    }
    count
}

fn main() {
    let marks = vec![72, 58, 91, 60, 66, 45, 88, 79];
    println!("{} passed of {}", passed(&marks), marks.len());
}
```
:::

Look at what you are left with. One mark, of exactly 60, which is a
pass and is not counted. The case is now so small that it nearly names
the fault by itself: the program is wrong *about sixty*. With eight
marks you would have had to read the whole function and wonder. With
one, you look for the place where 60 is treated differently from 61,
and there is only one such place.

::: copy
Now mend it. The program below checks the small case and the
teacher's whole class.

<tera-want prints="^1 passed of 1\s+6 passed of 8\s*$" has="fn\s+passed" lacking="It runs, but it should say 1 passed of 1 and then 6 passed of 8."></tera-want>

```rust-cell
fn passed(marks: &[i32]) -> usize {
    let mut count = 0;
    for mark in marks {
        if *mark > 60 {
            count += 1;
        }
    }
    count
}

fn main() {
    let small = vec![60];
    println!("{} passed of {}", passed(&small), small.len());

    let class = vec![72, 58, 91, 60, 66, 45, 88, 79];
    println!("{} passed of {}", passed(&class), class.len());
}
```
:::

::: vary
<details>
<summary>Why had the program always been right for you?</summary>

None of your marks was exactly 60. The fault is at an **edge**: the
one value where the rule changes from fail to pass. Values well inside
either side are treated rightly whether the program says `>` or `>=`.

Edges are where faults live. When you try a program, try the values on
the line itself: exactly 60, an empty list, a list of one, the first
and the last. Those are the cases a teacher's class will find for you
otherwise.

</details>

<details>
<summary>A fault happens "sometimes". What should you do before anything else?</summary>

Find out what "sometimes" depends on, until you can make it happen
every time. Which inputs? In what order? After what else has been
done? Write down exactly what you did each time, because the
difference between the time it failed and the time it did not is the
clue.

A fault you can only wait for cannot be hunted. And you cannot know
that you have mended a fault if you cannot make it happen: you may
only have been lucky.

</details>
:::

::: master
Keep the small case when you are done. You went to some trouble to
find the one input that shows this fault, and tomorrow someone will
"tidy" that line back to `>`. A later page shows where to keep such a
case so that the machine checks it for you every time.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- To **reproduce** a fault is to make it happen on demand. Do this
  before anything else.
- Ask for the exact input. "It works for me" is true and is no help.
- Make the case smaller, a half at a time, keeping whatever still
  shows the fault.
- The smallest case often names the fault by itself.
- Faults live at edges: the boundary value, the empty list, the first
  and the last.

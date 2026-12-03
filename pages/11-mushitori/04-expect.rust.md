+++
title = "Say what you expect"
summary = "Looking inside a running program with a print, and why you should say what you will see before you look."
+++

When the message is not enough, or there is no message, you must look
inside the program while it runs. The oldest way is still the one used
most: have the program print what it is doing.

There is a wrong way to do this, which is to scatter prints about and
read the heap that comes out, hoping to notice something. And there is
a right way, which takes one extra step and is many times quicker.

## Predict, then look

The right way is to **say what you expect to see before you look**.

A print that shows what you expected has told you one thing: the fault
is not here. A print that shows something else has found the place
where the stories part. Either way you have learned something. But if
you did not say beforehand what you expected, you cannot tell which of
the two has happened. You are only reading numbers.

## A streak

This should find the longest run of passes in a row. In these marks
the runs are of 2 and of 3, so the answer should be 3.

```rust-cell
fn best_streak(marks: &[i32]) -> i32 {
    let mut best = 0;
    let mut run = 0;
    for mark in marks {
        if *mark >= 60 {
            run += 1;
        } else {
            if run > best {
                best = run;
            }
            run = 0;
        }
    }
    best
}

fn main() {
    let marks = vec![70, 85, 40, 90, 65, 75];
    println!("{}", best_streak(&marks));
}
```

It says 2.

Before looking inside, write down your own story. After each mark,
what should `run` and `best` be?

| mark | `run` | `best` |
|---|---|---|
| 70 | 1 | 0 |
| 85 | 2 | 0 |
| 40 | 0 | 2 |
| 90 | 1 | 2 |
| 65 | 2 | 2 |
| 75 | 3 | 2 |

Make the table yourself before reading on, and notice the last row.
Writing the story down has already done some of the work.

Now have the program tell its own story, in the same shape.

::: tehon
```rust-cell
fn best_streak(marks: &[i32]) -> i32 {
    let mut best = 0;
    let mut run = 0;
    for mark in marks {
        if *mark >= 60 {
            run += 1;
        } else {
            if run > best {
                best = run;
            }
            run = 0;
        }
        println!("{} {} {}", mark, run, best);
    }
    best
}

fn main() {
    let marks = vec![70, 85, 40, 90, 65, 75];
    println!("{}", best_streak(&marks));
}
```

Hold the six lines against the table. They agree, every one. The
machine's story and yours are the same all the way through the loop.

That is a finding, though it feels like a disappointment. The fault is
not in the loop. The loop ends with a run of 3 and a best of 2, exactly
as you said it would, and then the function hands back `best`. Nobody
ever compares that last run with the best. The comparison happens only
when a fail ends a run, and this list does not end with a fail.

The fault was not a wrong line. It was a line that is not there.
:::

Three things made that look worth having.

- It was put **at the end of each turn of the loop**, where everything
  for that turn has been done.
- It printed **the values that the story is about**, and only those.
- It was in **the same shape as the prediction**, so that the two could
  be laid side by side.

::: copy
Take the look out, and mend the function. It is checked against two
lists: one that ends in a run of passes, and one that ends in a fail.

<tera-want prints="^3\s+2\s*$" has="fn\s+best_streak" lacking="It runs, but it should print 3 and then 2, and nothing else: take your looks out when you are done."></tera-want>

```rust-cell
fn best_streak(marks: &[i32]) -> i32 {
    let mut best = 0;
    let mut run = 0;
    for mark in marks {
        if *mark >= 60 {
            run += 1;
        } else {
            if run > best {
                best = run;
            }
            run = 0;
        }
    }
    best
}

fn main() {
    println!("{}", best_streak(&[70, 85, 40, 90, 65, 75]));
    println!("{}", best_streak(&[70, 85, 40, 90, 30]));
}
```
:::

## A look made for the purpose

Rust has a tool made for exactly this. `dbg!` is handed a value, and
prints it together with the file, the line, and the very words you
wrote. Then it hands the value on, so it can be wrapped round part of
a line without disturbing it.

```rust-cell
fn main() {
    let marks = vec![70, 85, 90];
    let total: i32 = marks.iter().sum();
    let average = dbg!(total) / dbg!(marks.len() as i32);
    println!("{}", average);
}
```

```text
[main.rs:4:19] total = 245
[main.rs:4:33] marks.len() as i32 = 3
```

Each look says where it is and what it is looking at, so you need not
write a label, and you cannot mix up which number is which.

`dbg!` does not print where `println!` does. It writes to the place
for complaints, the second of a program's two ways out. That is
deliberate: the looks are kept apart from the program's real answer,
and this page sets them apart as the machine having something to tell
you. It also means that a box which checks your answer will not be
satisfied while a `dbg!` remains. Take them out when you are done.
They are scaffolding, and are not left on the finished building.

::: vary
<details>
<summary>You have a suspicion about where the fault is. Should you put the look there?</summary>

Yes, and say first what you expect to see. But notice what each
outcome would mean before you run it. If the look could only ever
confirm what you already think, it is a poor look. A good one can
surprise you: it is placed where one answer means "the fault is
before here" and the other means "it is after".

The next page is about choosing such places.

</details>

<details>
<summary>The program prints a thousand lines of looks. What went wrong?</summary>

The looking came before the thinking. A thousand lines cannot be held
against a prediction, because nobody made a thousand predictions.

Go back to the smallest case that shows the fault, which the page
before this one was about. With one mark, or six, the looks fit on the
screen and every one of them can be checked.

</details>
:::

::: master
Say the prediction aloud, or write it down. It must exist outside your
head before you look, because the moment you see the real value, your
memory of what you expected will quietly change to match it. "Yes,
that is about what I thought." It is not what you thought. You thought
nothing, and now you will never know that this was the surprising line.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- Say what you expect to see **before** you look. A look that cannot
  surprise you teaches nothing.
- Write your story as a table, and have the program print the same
  table.
- If every line agrees, the fault is not there. That is a finding.
- Some faults are a line that is missing, and no look will land on it.
- `dbg!(value)` prints the place, the words and the value, and hands
  the value on. Take your looks out afterwards.

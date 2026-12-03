+++
title = "Two stories"
summary = "A bug is a difference between what you believe a program does and what it does. Finding one means finding where the two stories part."
+++

Until now the machine has told you when something was wrong. The
compiler refused, or the program panicked, and either way there was a
message to read. This path is about the other kind of trouble: the
program that runs to its end, complains of nothing, and is wrong.

Hunting such faults is called **debugging**, and the fault is called a
**bug**. The word on this path's door, *mushitori*, is catching insects
with a net. It is a skill of its own, apart from writing programs, and
it can be learned. Most of it is method, and very little of it is
cleverness.

## A program that is wrong

This should print the average of three marks. They add up to 245, and
245 divided by 3 is 81 and a bit, so it should say 81.

::: tehon
```rust-cell
fn average(marks: &[i32]) -> i32 {
    let mut total = 0;
    for i in 1..marks.len() {
        total += marks[i];
    }
    total / marks.len() as i32
}

fn main() {
    let marks = vec![70, 85, 90];
    println!("the average is {}", average(&marks));
}
```

It says 58. No message, no panic. If you had not worked out 81 for
yourself beforehand, you would have no way to know that anything was
wrong. That is the first lesson, before any hunting: **know what the
answer should be**. A program can only be wrong against an expectation.
:::

## Two stories

There are now two stories about this program.

One is in your head: *it goes through the marks, adds each to a total,
and divides by how many there are.* That story gives 81.

The other is what the machine did. It gave 58. The machine's story is
the true one, always. It did exactly what the program says.

The two stories agree in most places. They both begin with a total of
0. They both end with a division by 3. Somewhere between, there is a
first place where they part, and **that place is the bug**. Debugging
is finding it.

Walk the machine's story by hand. `1..marks.len()` is the numbers 1
and 2. So `i` is 1, and 85 is added. Then `i` is 2, and 90 is added.
Then the loop is over. The total is 175, and 175 divided by 3 is 58.

Your story said "adds each". The machine's said "adds the second and
the third". They part at the very first turn of the loop, which you
believed would take the 70.

## The symptom is not the fault

Notice where the trouble *showed*, and where it *was*.

It showed in the last line of `main`, where 58 was printed. That place
is called the **symptom**. Nothing is wrong with that line. Nothing is
wrong with the division either, though a wrong number came out of it.

The fault is in the `for` line, three lines and one function away. In a
real program it may be three hundred lines and ten functions away, and
the commonest mistake in all debugging is to stare at the place where
the trouble showed.

::: copy
Mend the program, so that the two stories agree.

<tera-want prints="the average is 81" has="fn\s+average" lacking="It runs, but it does not say the average is 81 yet."></tera-want>

```rust-cell
fn average(marks: &[i32]) -> i32 {
    let mut total = 0;
    for i in 1..marks.len() {
        total += marks[i];
    }
    total / marks.len() as i32
}

fn main() {
    let marks = vec![70, 85, 90];
    println!("the average is {}", average(&marks));
}
```
:::

::: copy
Here is another. It should print the highest of four marks, which is
90. Before you run it, say what you expect. Run it. Then walk the
machine's story by hand, a turn of the loop at a time, until you find
the first place it parts from yours. Only then change anything.

<tera-want prints="the highest is 90" has="fn\s+highest" lacking="It runs, but it does not say the highest is 90 yet."></tera-want>

```rust-cell
fn highest(marks: &[i32]) -> i32 {
    let mut top = marks[0];
    for mark in marks {
        if *mark < top {
            top = *mark;
        }
    }
    top
}

fn main() {
    let marks = vec![70, 40, 90, 85];
    println!("the highest is {}", highest(&marks));
}
```
:::

::: vary
<details>
<summary>In the first program, change the marks to <code>0, 85, 90</code> and run it. What does that tell you about testing?</summary>

It prints 58, and 58 is right: 175 divided by 3. The fault is still
there. It skips the first mark, and this time the first mark was 0, so
skipping it did no harm.

A program that gives the right answer once has not been shown to be
right. Some inputs hide a fault. When you check a program, choose
inputs that would show a mistake: marks that are all different, and
none of them 0.

</details>

<details>
<summary>Why is a program that runs and is wrong worse than one that panics?</summary>

A panic stops, and says where. Nobody goes on to use an answer that
was never given.

A wrong answer looks exactly like a right one. It is printed, read,
believed, and added into something else. By the time anyone doubts
it, it has travelled a long way from where it was made.

That is why Rust would sooner stop than guess, and why you met
`Option` and `Result`. It is also why the rest of this path is needed.

</details>
:::

::: master
When a program surprises you, do not start by changing it. Start by
saying, in a sentence, what you expected and what you got. "I expected
81 and got 58." It sounds too simple to be worth doing. But half the
time the sentence will not come out, and you find that you never knew
what you expected. And the other half, the two numbers side by side
begin to tell you something: 58 threes are 174, and what adds up to
that?
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- A **bug** is where what you believe the program does parts from what
  it does. The machine's story is always the true one.
- Know what the answer should be before you run the program.
- The **symptom** is where the trouble shows. The fault is usually
  somewhere else, earlier.
- A right answer for one input does not show that a program is right.
- Say what you expected and what you got, before you change anything.

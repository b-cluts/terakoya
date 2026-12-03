+++
title = "One thing at a time"
summary = "What happens when changes are piled on a fault that was never found, and the discipline that prevents it."
+++

You know where a fault shows. You have an idea what might help. The
temptation is to try it, and if the answer comes closer, to try
another idea on top. This page is about what that leaves behind.

## A program that has been helped

Someone found that this function gave too low an average, and was in
a hurry.

```rust-cell
fn average(marks: &[i32]) -> i32 {
    let mut total = 0;
    for i in 0..marks.len() - 1 {
        total += marks[i];
    }
    total += 90; // it was coming out 90 short
    total / marks.len() as i32
}

fn main() {
    println!("{}", average(&[70, 85, 90]));
    println!("{}", average(&[60, 40]));
}
```

For the first class it says 81, which is right. That is what the
hurried person saw, and they stopped there. For the second it says 75.
The average of 60 and 40 is 50.

Read the line with the comment. The total "was coming out 90 short",
so 90 was added. And for the class they were looking at, it *was* 90
short, and adding 90 made it right. The line is not a mending. It is a
second fault, laid on top of the first so as to hide it for one input.

A change like that is sometimes called a **fudge**: it changes the
answer without touching the cause. It is easy to spot one in somebody
else's program. In your own, at the end of a long afternoon, it looks
like progress.

## Why it goes wrong

The hurried person skipped a step. They saw a symptom ("90 short")
and acted on it, without asking the question the last four pages were
about: **where does the machine's story part from mine?**

Had they asked, they would have walked the loop. `0..marks.len() - 1`
is 0 and 1. The mark at 2, which is the 90, is never added. It was not
"90 short". It was *the last mark* short, and the last mark happened
to be 90.

## The discipline

When you try a change to a program you do not yet understand, hold to
three rules.

1. **Change one thing.** If you change two and the answer moves, you
   do not know which moved it, or whether one helped and the other
   hurt.
2. **Run it, on more than one case.** Include a case that was right
   before, to see that it still is.
3. **If it did not mend the fault, put it back.** All of it, exactly,
   before you try the next idea. A change that did not help is not
   harmless. It is one more thing that is different from the program
   you understood.

The third is the hard one, and the one that matters. Every change
left in "because it might be needed" makes the machine's story a
little further from the one in your head. After five of them you are
no longer debugging the program. You are debugging the program and
your five changes.

::: copy
Undo the hurried person's work, find the one true fault, and mend
that. Both classes should then be right.

<tera-want prints="^81\s+50\s*$" has="fn\s+average" lacking="It runs, but it should print 81 and then 50."></tera-want>

```rust-cell
fn average(marks: &[i32]) -> i32 {
    let mut total = 0;
    for i in 0..marks.len() - 1 {
        total += marks[i];
    }
    total += 90; // it was coming out 90 short
    total / marks.len() as i32
}

fn main() {
    println!("{}", average(&[70, 85, 90]));
    println!("{}", average(&[60, 40]));
}
```
:::

::: vary
<details>
<summary>How could the hurried person have caught their own mistake in ten seconds?</summary>

By running a second case. One class, one right answer, and they
stopped. Any second class whose last mark was not 90 would have come
out wrong and sent them back to look.

A fudge is made to fit the case in front of you, so it will nearly
always fail on another. Trying a different case is the cheapest test
there is of whether you mended the cause or only the symptom.

</details>

<details>
<summary>You have tried four changes and the program is now in a muddle. What is the quickest way forward?</summary>

Back. Return the program to the last state you understood, and begin
again from there, one change at a time.

If you have walked the jj path you already hold the tool for it. Every
state of your work is kept, `jj diff` shows exactly what you have
changed, and `jj restore` puts a file back. On this page, the button
that begins the box afresh does the same.

It feels like throwing away an hour's work. It is not. The hour's
work was finding out that those four changes do not help, and you
still know that.

</details>

<details>
<summary>The loop could be written <code>for mark in marks</code>. Would the fault have been possible then?</summary>

No. There would be no numbers to get wrong: no first place, no last
place, no `- 1`. The sabi path said of chains that a name you do not
need cannot be wrong, and the same is true here.

Some ways of writing make whole kinds of fault impossible. When you
mend a fault, ask whether the code could be written so that this
mistake cannot be made again. That is a better mending than a correct
`- 1`.

</details>
:::

::: master
Before you mend anything, you should be able to say why the fault
gives exactly the wrong answer that it gives. Not "something is off
in the loop", but "the last mark is skipped, so the total is 155, and
155 divided by 3 is 51". If you can account for the wrong number to
the last digit, you have found the fault. If you cannot, you have
found a place where changing things changes the answer, which is a
very different thing, and you should go on looking.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- A **fudge** changes the answer without touching the cause. It hides
  the fault for one input and leaves two faults behind.
- Change one thing, run more than one case, and put back whatever did
  not help.
- A second case is the cheapest test of whether you mended the cause.
- When in a muddle, go back to the last state you understood.
- You have found the fault when you can account for the wrong answer
  exactly.

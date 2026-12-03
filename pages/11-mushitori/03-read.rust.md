+++
title = "Read what it said"
summary = "The three ways a Rust program tells you of trouble, and how to read a panic for everything it holds."
+++

The estate you are bound for has a rule that it holds every student to:
**evidence before action**. Read what the system itself is telling you
before you touch anything. This page is about reading it all.

## Three kinds of trouble

A Rust program can go wrong at three moments, and they are worth
telling apart, because each leaves a different kind of evidence.

| when | what you see | what it has told you |
|---|---|---|
| before it runs | the compiler refuses, with a message | the kind of fault, the line, and often the mending |
| while it runs | a **panic**: the program stops itself, with a message | what went wrong, and the line where it was noticed |
| never | a wrong answer, and no message | nothing at all |

You learned to read the first on the sabi path. The last two pages
were about the third. This page is about the one between.

## The parts of a panic

```rust-cell
fn main() {
    let marks = vec![70, 85, 90];
    let last = marks[3];
    println!("the last mark is {}", last);
}
```

Read it slowly, as you learned to read the compiler.

```text
thread 'main' (4242) panicked at main.rs:3:21:
index out of bounds: the len is 3 but the index is 3
```

- **`thread 'main'`** is which line of work stopped. For now there is
  only the one. The number after it is one the system gave it, and
  yours will differ.
- **`panicked at main.rs:3:21`** is the place: the file, the line, and
  how far along the line. Line 3, and twenty-one characters along is
  the `[3]`.
- **The next line is what went wrong**, and it is exact. It does not
  say "bad index". It says that the list has 3 items and that you
  asked for the one numbered 3. Both numbers are in the message. Three
  items are numbered 0, 1 and 2.

A last line offers a backtrace, which a later page takes up.

The habit to form is to read the **numbers** in a message. They are
the values the program really had at the moment it stopped, and they
are often the whole answer.

## Other messages

```rust-cell
fn main() {
    let words = vec!["70", "85", "ninety"];
    let mut total = 0;
    for word in &words {
        let mark: i32 = word.parse().unwrap();
        total += mark;
    }
    println!("{}", total);
}
```

*called `Result::unwrap()` on an `Err` value: ParseIntError { kind:
InvalidDigit }*. The message has three parts, and each says something.
An `unwrap` was called. What it was called on was an `Err`. And the
error inside was that of reading a whole number from text that held
something other than a digit.

What it does not say is *which* text. The line number points at the
`unwrap`, which is in a loop and was reached three times. The message
is true and is not enough, and that is common. What you do then is the
next page's subject.

```rust-cell
fn average(marks: &[i32]) -> i32 {
    let total: i32 = marks.iter().sum();
    total / marks.len() as i32
}

fn main() {
    let none: Vec<i32> = Vec::new();
    println!("{}", average(&none));
}
```

*attempt to divide by zero*, at line 3. Here is the last page's lesson
again. The panic is at the division, and the division is not at fault.
A list with nothing in it was handed to a function that cannot answer
for one. The line in the message is where the trouble was **noticed**.

::: copy
Mend `average` so that it is honest about a list with no marks. Hand
back an `Option<i32>`, and have `main` say `no marks` for the empty
list.

<tera-want prints="^81\s+no marks\s*$" has="Option<i32>" lacking="It runs, but it should print 81 and then no marks, from an average that hands back an Option."></tera-want>

```rust-cell
fn average(marks: &[i32]) -> i32 {
    let total: i32 = marks.iter().sum();
    total / marks.len() as i32
}

fn main() {
    let class = vec![70, 85, 90];
    let none: Vec<i32> = Vec::new();
    println!("{}", average(&class));
    println!("{}", average(&none));
}
```
:::

::: vary
<details>
<summary>A message runs to twenty lines. Which do you read first?</summary>

The first. The top of a message is the thing itself, and what follows
is detail and advice about it. The same holds when there are several
messages: the first is the cause, and the later ones are often only
its echoes.

People who are in a hurry read the last line, because it is the one
nearest the prompt. It is nearly always the least useful.

</details>

<details>
<summary>Which of the three kinds of trouble would you sooner have?</summary>

The compiler's, every time. It comes before anyone has used the
program, it names the line, and nothing wrong has yet been done.

A panic is second best: it comes late, to whoever is using the
program, but it stops before a wrong answer gets out.

The silent wrong answer is the worst, and the art of writing careful
programs is largely the art of turning the third kind into the second,
and the second into the first. `Option` in place of a made-up value
does exactly that.

</details>
:::

::: master
Read the whole message before you form a view. You will feel that you
know what is wrong after the first four words, and you will be right
often enough to trust the feeling, and that is the danger in it. The
message cost the machine nothing to write and will cost you ten
seconds to read. An hour spent mending the wrong thing costs an hour.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- Trouble comes before the run (the compiler), during it (a panic), or
  without a word (a wrong answer). The earlier, the better.
- A panic gives the place, `file:line:column`, and what went wrong,
  with the values the program really had. Read the numbers.
- The place in a panic is where the trouble was noticed, which is not
  always where it was caused.
- Read the first message first, and all of it.

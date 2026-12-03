+++
title = "Option: perhaps nothing"
summary = "How Rust says that a value may be missing, and why it will not let you forget."
+++

What is the first mark in an empty list? Who is the student called
Yuki, when nobody of that name is on the roll? Some questions have no
answer some of the time.

Many languages answer such a question with a special nothing-value, and
trust you to check for it. You forget once, and the program fails at
some later moment, far from the cause. Rust has no nothing-value. It has
an enum.

```text
enum Option<T> {
    Some(T),
    None,
}
```

That is all `Option` is: an enum with two variants, written once in
Rust's own library. `Some` carries a value, and `None` carries nothing.
The `<T>` stands for "whatever kind you like": an `Option<i32>` is
perhaps a number, and an `Option<String>` is perhaps some text.

## A value that may be missing

::: tehon
```rust-cell
fn main() {
    let marks = vec![70, 85, 90];
    let empty: Vec<i32> = Vec::new();

    println!("{:?}", marks.first());
    println!("{:?}", empty.first());
}
```

`first` does not hand back a number. It hands back an `Option`, and the
two lines printed show its two cases: `Some(70)` and `None`. (What is
inside the `Some` is a loan of the mark, which prints like the mark.)
:::

An `Option<i32>` is not an `i32`. You cannot add to it or compare it.
Try:

```rust-cell
fn main() {
    let marks = vec![70, 85, 90];
    let bonus = marks.first() + 5;
    println!("{}", bonus);
}
```

Refused. The number is inside the `Some`, if it is there at all, and the
compiler will not let you act as though it surely is. To get at it you
must say what happens in **both** cases. You know the tool for that.

::: tehon
```rust-cell
fn main() {
    let marks = vec![70, 85, 90];
    match marks.first() {
        Some(mark) => println!("the first mark is {}", mark),
        None => println!("there are no marks"),
    }
}
```

`match` must cover every case, so the empty list cannot be forgotten.
The forgetting that other languages leave to luck is here a refusal.
:::

::: oku option-size
What does it cost in boxes to say that a value may be missing?
:::

## Shorter ways

Writing a whole `match` each time grows tiresome, so there are shorter
forms for the common wishes.

**When only `Some` matters**, `if let` does something for that case and
nothing for the other:

```rust-cell
fn main() {
    let marks = vec![70, 85, 90];
    if let Some(mark) = marks.last() {
        println!("the last mark is {}", mark);
    }
}
```

**When there is a sensible value to use in its place**, `unwrap_or`
gives what is inside the `Some`, or else the value you name. `get` asks
for the item at a place in a list, and gives an `Option` because the
place may be past the end:

```rust-cell
fn main() {
    let marks = vec![70, 85, 90];
    let third = marks.get(2).unwrap_or(&0);
    let tenth = marks.get(9).unwrap_or(&0);
    println!("{} {}", third, tenth);
}
```

(`&0` because `get` gives a loan of the item, so the stand-in must be a
loan too.)

## Giving one back

Your own functions should hand back an `Option` whenever they may have
nothing to give.

::: tehon
```rust-cell
fn highest(marks: &Vec<i32>) -> Option<i32> {
    if marks.is_empty() {
        return None;
    }
    let mut top = marks[0];
    for mark in marks {
        if *mark > top {
            top = *mark;
        }
    }
    Some(top)
}

fn main() {
    println!("{:?}", highest(&vec![70, 85, 90]));
    println!("{:?}", highest(&Vec::new()));
}
```

The function's first line now tells the truth to everyone who calls it:
there may be no highest mark. They cannot use the answer without saying
what they will do about that.
:::

::: copy
Write a function `find_long` that is lent a list of words and hands back
the first word with more than five letters, as an `Option<String>`, or
`None` if there is none. To hand back a word you own, make a copy of the
one in the list: `word.clone()`. Here two separate values really are
wanted, one staying in the list and one going to the caller.

It should print `Some("daffodil")` and then `None`.

<tera-want prints="Some\(&quot;daffodil&quot;\)\s+None" has="fn\s+find_long" lacking="It runs, but it does not yet print Some(&quot;daffodil&quot;) and then None from a function called find_long."></tera-want>

```rust-cell
fn main() {
    let words = vec![String::from("pond"), String::from("daffodil"), String::from("evening")];
    let short = vec![String::from("frog"), String::from("crow")];
    println!("{:?}", find_long(&words));
    println!("{:?}", find_long(&short));
}
```
:::

::: vary
There is one more way to get at the value, and it is the one to be wary
of. `unwrap` says: "give me what is inside; I am sure it is there."

```rust-cell
fn main() {
    let marks: Vec<i32> = Vec::new();
    let first = marks.first().unwrap();
    println!("{}", first);
}
```

<details>
<summary>What happened, and how is it different from the refusals you have met?</summary>

The compiler accepted it. Then the program stopped while it was running,
with *called `Option::unwrap()` on a `None` value*. A program stopping
itself like this is called a **panic**.

A refusal happens at your desk, before anyone uses the program. A panic
happens later, to whoever is using it. `unwrap` trades the first for the
second: it quietens the compiler by promising something the compiler
cannot check.

In the dojo, an `unwrap` where the value could truly be missing is one
of the things that caps your mark. Use `match`, `if let` or `unwrap_or`,
and let the missing case be handled where it arises.

</details>
:::

::: oku panics
What does a panic do between the trouble and the end?
:::

::: master
When you write `-> Option<...>` you are being honest in the one place
every caller must read. Resist the wish to hand back a made-up value in
place of `None`: a 0 for "no marks", or an empty word for "not found".
A made-up value looks like a real one, travels on through the program,
and is added into totals. `None` cannot be mistaken for anything.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- `Option<T>` is an enum: `Some(value)` or `None`. It is how Rust says
  "there may be nothing here".
- An `Option<i32>` is not an `i32`. The value must be taken out, and
  both cases answered for.
- `match` handles both cases. `if let Some(x) = ...` handles only the
  `Some`. `unwrap_or(v)` gives a stand-in for `None`.
- Hand back an `Option` from any function that may have nothing to give.
- `unwrap` panics on `None`. A panic happens to the user, not to you.

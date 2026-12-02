+++
title = "Result: it may fail"
summary = "How Rust says that something may go wrong, how a failure is passed along, and the ? that passes it."
+++

`Option` says a value may be missing. Often you need to say more: the
thing **failed**, and here is why. Turning text into a number fails if
the text is `eighty`. Opening a file fails if it is not there. Rust has
a second enum for this, as plain as the first.

```text
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

`Ok` carries the answer. `Err` carries an **error**: a value that says
what went wrong. `T` and `E` are the kinds of each.

If you have walked the shell path, you have met this idea in another
dress. A command leaves a status that says whether it worked, and a good
script checks it. In Rust the report of success or failure is a value,
handed back like any other, and the compiler makes sure you look at it.

## Something that may fail

::: tehon
```rust-cell
fn main() {
    let good: Result<i32, std::num::ParseIntError> = "85".parse::<i32>();
    let bad = "eighty".parse::<i32>();

    println!("{:?}", good);
    println!("{:?}", bad);
}
```

`parse::<i32>()` tries to read text as an `i32`. It cannot promise to
succeed, so it hands back a `Result`. The two lines printed are its two
cases: `Ok(85)`, and an `Err` holding a value that describes the
failure.

The kind of that error has a long name, `std::num::ParseIntError`. It
is written out once here so that you have seen it. Rust can nearly
always work it out for itself.
:::

As with `Option`, the number is inside, and `match` gets it out by
answering for both cases:

```rust-cell
fn main() {
    let text = "eighty";
    match text.parse::<i32>() {
        Ok(mark) => println!("the mark is {}", mark),
        Err(why) => println!("could not read {:?}: {}", text, why),
    }
}
```

The error value can be printed with `{}`, and says in words what was
wrong. Change `eighty` to `85`, and then to an empty text, and run it
each time.

## Failures of your own

A function of yours that may fail hands back a `Result`. For the error,
a `String` saying what went wrong will do for now.

::: tehon
```rust-cell
fn mark_from(text: &str) -> Result<i32, String> {
    let mark = match text.parse::<i32>() {
        Ok(number) => number,
        Err(_) => return Err(format!("{:?} is not a number", text)),
    };
    if mark < 0 || mark > 100 {
        return Err(format!("{} is not between 0 and 100", mark));
    }
    Ok(mark)
}

fn main() {
    println!("{:?}", mark_from("85"));
    println!("{:?}", mark_from("eighty"));
    println!("{:?}", mark_from("140"));
}
```

Two different things can go wrong, and each has its own message. The
caller is handed either a mark that is known to be good, or the reason
there is none.
:::

## Passing a failure along

Often a function cannot do anything useful about a failure except tell
its own caller. Written with `match`, that is four lines every time:
"if this is an `Err`, hand it straight back; otherwise carry on with
what was inside".

Rust has one character for those four lines: `?`.

::: tehon
```rust-cell
fn mark_from(text: &str) -> Result<i32, String> {
    match text.parse::<i32>() {
        Ok(number) => Ok(number),
        Err(_) => Err(format!("{:?} is not a number", text)),
    }
}

fn total_of(first: &str, second: &str) -> Result<i32, String> {
    let a = mark_from(first)?;
    let b = mark_from(second)?;
    Ok(a + b)
}

fn main() {
    println!("{:?}", total_of("70", "85"));
    println!("{:?}", total_of("70", "eighty"));
}
```

Read `mark_from(first)?` as "the mark, or else leave this function now
with the error". If all is well, `a` is a plain `i32`. If not,
`total_of` ends at that line, and its caller receives the `Err`.
:::

`?` may only be used inside a function that itself hands back a
`Result`, because it needs somewhere to send the failure. So a failure
travels up, function by function, each one passing it along with a `?`,
until it reaches one that knows what to do: print a message, ask again,
use something else. In the dojo this is put as *errors flow, they do
not explode*.

::: copy
Write a function `average_of` that is handed three texts and gives a
`Result<i32, String>`: the average of the three marks, or the first
failure. Use `mark_from` and `?`.

It should print `Ok(81)` and then an `Err` that mentions `ninety`.

<tera-want prints="Ok\(81\)[\s\S]*Err\([\s\S]*ninety" has="fn\s+average_of[\s\S]*\?" lacking="It runs, but it does not yet print Ok(81) and then an Err about ninety, from a function called average_of that uses the question mark."></tera-want>

```rust-cell
fn mark_from(text: &str) -> Result<i32, String> {
    match text.parse::<i32>() {
        Ok(number) => Ok(number),
        Err(_) => Err(format!("{:?} is not a number", text)),
    }
}

fn main() {
    println!("{:?}", average_of("70", "85", "90"));
    println!("{:?}", average_of("70", "85", "ninety"));
}
```
:::

::: vary
`Result` has an `unwrap` too, and a cousin, `expect`, which lets you say
what you were sure of.

```rust-cell
fn main() {
    let mark = "eighty".parse::<i32>().expect("the mark should be a number");
    println!("{}", mark);
}
```

<details>
<summary>What does it do, and when is it honest to use it?</summary>

It panics, as `unwrap` does, and prints your words with the error.

It is honest when a failure would mean the **program itself** is wrong,
and not the world outside it: a number you wrote into the program a few
lines above, say. It is not honest for anything that comes from a
person, a file or another program, because those can always be wrong,
and then the right thing is an `Err` that travels to someone who can
deal with it.

</details>

<details>
<summary>What is the difference between "there was no answer" and "it failed"? Which of these should give an <code>Option</code>, and which a <code>Result</code>: the first mark in a list; a mark read from text a person typed?</summary>

The first mark in a list is an `Option`. A list being empty is no
failure. There is simply nothing there, and nothing to explain.

A mark read from typed text is a `Result`. Something was attempted and
went wrong, and the person will want to know what.

The shell made the same distinction with `grep`: status 1 for "I looked,
and there was none", status 2 for "I could not look".

</details>
:::

::: master
Decide where a failure will be **dealt with**, and let everything
between there and the place it arose pass it along with `?`. Functions
in the middle that try to deal with it, by printing something and
carrying on with a made-up value, are the cause of programs that say
"done" when they have done nothing. A function should either handle a
failure fully or hand it up untouched.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- `Result<T, E>` is an enum: `Ok(answer)` or `Err(error)`. It is how
  Rust says "this may fail, and here is why".
- `match` answers for both cases. The error can be printed.
- A function that may fail hands back a `Result`, with an error that
  says what went wrong.
- `value?` means: the answer, or else leave this function with the
  error. It works only in a function that hands back a `Result`.
- Errors flow upward to whoever can deal with them. `unwrap` and
  `expect` turn them into panics.
- Nothing there: `Option`. Something went wrong: `Result`.

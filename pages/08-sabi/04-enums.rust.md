+++
title = "Enums and match"
summary = "A kind whose values are one of a few named cases, and match, which makes you answer for every case."
+++

A struct says "a student has a name **and** a year **and** marks". Some
things are not like that. A visitor to the school came, **or** was away,
**or** came late. A kind whose values are *one of several cases* is
called an **enum**, short for enumeration: a list of the possibilities.

## One of several

::: tehon
```rust-cell
enum Brush {
    Python,
    Rust,
}

fn describe(brush: Brush) -> &'static str {
    match brush {
        Brush::Python => "writes with the Python brush",
        Brush::Rust => "writes with the Rust brush",
    }
}

fn main() {
    let mine = Brush::Rust;
    println!("Hana {}", describe(mine));
}
```

The first block lists the cases. They are called **variants**. A value
of kind `Brush` is exactly one of them, written with two colons:
`Brush::Rust`.

`match` looks at a value and takes the line for its case. Each line is a
case, an arrow `=>`, and what to give for it. Here the whole `match` is
the last thing in the function with no semicolon after it, so its value
is what the function hands back.

(`&'static str` is the full name of the kind of text written in the
program itself. For now, read it as `&str`.)
:::

## Every case must be answered

Add a third brush to the box above. Put `Soroban,` in the list of
variants, change nothing else, and run it.

Refused: *non-exhaustive patterns: `Brush::Soroban` not covered*.
*Exhaustive* means leaving nothing out. A `match` must have a line for
**every** case, and the compiler checks.

This is the reason to use an enum. When a new case is added, months
later, the compiler finds every `match` in the program that has not been
taught about it, and refuses each one until you have said what should
happen. Nothing is left to be discovered by a student on a Tuesday.

Give `Soroban` a line of its own, and it runs.

## Cases that carry something

A variant can hold values of its own, and each variant may hold
something different.

::: tehon
```rust-cell
enum Visit {
    Came,
    Away,
    Late(u32),
}

fn report(name: &str, visit: Visit) {
    match visit {
        Visit::Came => println!("{} came", name),
        Visit::Away => println!("{} was away", name),
        Visit::Late(minutes) => println!("{} was {} minutes late", name, minutes),
    }
}

fn main() {
    report("Hana", Visit::Came);
    report("Ken", Visit::Late(10));
    report("Sora", Visit::Away);
}
```

`Late` carries a number. A `Came` has no number, and there is no way to
ask one for it. The only way to reach the minutes is through `match`, in
the line for `Late`, where the name in the brackets is given the value
for the length of that line.
:::

Think how this would be done with a struct: a field saying which case it
is, and a field for the minutes, which means nothing unless the first
field says "late". Nothing would stop a program reading the minutes of
someone who was away. With an enum, that mistake cannot be written.

## All the rest

Sometimes several cases get the same answer. `_` in a `match` means
"anything not yet covered", and must come last.

```rust-cell
enum Visit {
    Came,
    Away,
    Late(u32),
}

fn present(visit: Visit) -> bool {
    match visit {
        Visit::Away => false,
        _ => true,
    }
}

fn main() {
    println!("{}", present(Visit::Late(10)));
    println!("{}", present(Visit::Away));
}
```

::: copy
Write a function `minutes_lost` that is handed a `Visit` and gives a
`u32`: nothing for `Came`, the minutes for `Late`, and 60 for `Away`,
which loses the whole lesson.

It should print `0 10 60`.

<tera-want prints="0 10 60" has="fn\s+minutes_lost[\s\S]*match" lacking="It runs, but it does not yet print 0 10 60 from a function called minutes_lost that uses match."></tera-want>

```rust-cell
enum Visit {
    Came,
    Away,
    Late(u32),
}

fn main() {
    println!(
        "{} {} {}",
        minutes_lost(Visit::Came),
        minutes_lost(Visit::Late(10)),
        minutes_lost(Visit::Away)
    );
}
```
:::

::: vary
`match` works on more than enums. Decide what this prints, then run it.

```rust-cell
fn grade(mark: i32) -> &'static str {
    match mark {
        90..=100 => "excellent",
        60..=89 => "passed",
        0..=59 => "try again",
        _ => "not a mark",
    }
}

fn main() {
    println!("{}", grade(85));
    println!("{}", grade(42));
    println!("{}", grade(140));
}
```

<details>
<summary>Why is the last line of that <code>match</code> needed?</summary>

`90..=100` means "from 90 up to and including 100". The three ranges
cover 0 to 100, and an `i32` can be any of four thousand million
numbers. `match` must answer for all of them, so the rest are swept up
by `_`. Take the last line out, and the compiler will name numbers you
left uncovered.

</details>

<details>
<summary><code>_</code> is convenient. What does it cost?</summary>

It gives up the very thing an enum is for. If a `match` on `Visit` ends
with `_`, and someone later adds a variant, the compiler says nothing:
the new case is quietly swept up with the rest. Where each case of an
enum deserves thought, write each one out, and keep `_` for kinds such
as numbers, where the cases cannot be listed.

</details>
:::

::: master
Choose between a struct and an enum by listening to how you would say
it. "It has this **and** this" is a struct. "It is this **or** that" is
an enum. Many faults in programs come from saying "and" where the truth
was "or", and then carrying fields that mean something only some of the
time.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- An **enum** is a kind whose values are one of several named
  **variants**: `Brush::Rust`.
- A variant may carry values of its own: `Late(u32)`.
- `match` takes the line for a value's case, and is the way to reach
  what a variant carries.
- A `match` must cover **every** case. Add a variant, and the compiler
  shows each `match` that must be taught about it.
- `_` covers whatever is left. Use it sparingly on your own enums.
- "And" is a struct. "Or" is an enum.

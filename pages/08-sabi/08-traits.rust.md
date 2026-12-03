+++
title = "Traits: what a kind can do"
summary = "A trait names something that several kinds can do, so that one function can work with all of them."
+++

A struct says what a kind **is made of**. Often what matters to a
function is not what a value is made of, only what it can **do**. A
function that prints a summary does not care whether it has been handed
a student or a poem, so long as the thing can summarise itself.

A **trait** is the name for such an ability. It lists the methods a
kind must have in order to count as having it.

## Saying what is wanted

::: tehon
```rust-cell
trait Summary {
    fn summary(&self) -> String;
}

struct Student {
    name: String,
    year: u32,
}

struct Poem {
    first_line: String,
    lines: u32,
}

impl Summary for Student {
    fn summary(&self) -> String {
        format!("{}, year {}", self.name, self.year)
    }
}

impl Summary for Poem {
    fn summary(&self) -> String {
        format!("\"{}\" and {} more lines", self.first_line, self.lines - 1)
    }
}

fn main() {
    let hana = Student { name: String::from("Hana"), year: 2 };
    let pond = Poem { first_line: String::from("an old pond"), lines: 3 };
    println!("{}", hana.summary());
    println!("{}", pond.summary());
}
```

The first block is the trait. It has no body, only the first line of a
method: anything that is a `Summary` has a method `summary` that is
lent the value and hands back a `String`.

`impl Summary for Student` is where `Student` gains the ability, by
supplying the method. `Poem` does the same in its own way. The two
kinds have nothing else in common.
:::

## One function for all of them

Now a function can ask for "anything that can summarise itself".

```rust-cell
trait Summary {
    fn summary(&self) -> String;
}

struct Student {
    name: String,
}

struct Poem {
    first_line: String,
}

impl Summary for Student {
    fn summary(&self) -> String {
        format!("the student {}", self.name)
    }
}

impl Summary for Poem {
    fn summary(&self) -> String {
        format!("the poem \"{}\"", self.first_line)
    }
}

fn announce(item: &impl Summary) {
    println!("Next: {}.", item.summary());
}

fn main() {
    let hana = Student { name: String::from("Hana") };
    let pond = Poem { first_line: String::from("an old pond") };
    announce(&hana);
    announce(&pond);
}
```

`item: &impl Summary` reads "a loan of some kind that implements
`Summary`". `announce` was written once and works for both, and will
work for kinds that have not been written yet, the day they are given
a `summary`.

Try to hand it something without the ability: add
`announce(&String::from("a string"));` to `main`. The message tells you
exactly which trait is missing from which kind.

::: oku many-kinds
How can one function call a different summary for each kind?
:::

## A method given for nothing

A trait may supply a method's body itself. Every kind that implements
the trait then has that method without writing it.

::: tehon
```rust-cell
trait Summary {
    fn summary(&self) -> String;

    fn headline(&self) -> String {
        format!("** {} **", self.summary().to_uppercase())
    }
}

struct Student {
    name: String,
}

impl Summary for Student {
    fn summary(&self) -> String {
        format!("the student {}", self.name)
    }
}

fn main() {
    let hana = Student { name: String::from("Hana") };
    println!("{}", hana.headline());
}
```

`Student` wrote only `summary`. `headline` came with the trait, built on
top of `summary`. Write the one method that differs from kind to kind,
and the rest is shared.
:::

## The traits Rust already has

You have been using traits since your first Rust program. They had not
been named.

- `{:?}` works on any kind that implements the trait **`Debug`**. The
  line `#[derive(Debug)]` asks Rust to write that `impl` for you.
- `{}` works on any kind that implements **`Display`**: the form meant
  for people. Rust will not write that one, because only you know how a
  student should look to a reader.
- `.clone()` comes from the trait **`Clone`**, and `==` from
  **`PartialEq`**. Both can be derived.

Here is `Display` written out, which is how your own kinds come to work
with plain `{}`:

```rust-cell
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
struct Student {
    name: String,
    year: u32,
}

impl fmt::Display for Student {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} (year {})", self.name, self.year)
    }
}

fn main() {
    let hana = Student { name: String::from("Hana"), year: 2 };
    let twin = hana.clone();
    println!("{}", hana);
    println!("{:?}", hana);
    println!("{}", hana == twin);
}
```

The method's first line is fixed by the trait, and you may copy it as
it stands. The line that is yours is the `write!`, which works like
`println!` and writes into `f`.

::: copy
Give `Poem` the `Summary` trait. Its summary should be its first line,
followed by three dots.

It should print `Next: an old pond...`

<tera-want prints="Next: an old pond\.\.\." has="impl\s+Summary\s+for\s+Poem" lacking="It runs, but it does not yet print Next: an old pond... from an impl of Summary for Poem."></tera-want>

```rust-cell
trait Summary {
    fn summary(&self) -> String;
}

struct Poem {
    first_line: String,
}

fn announce(item: &impl Summary) {
    println!("Next: {}", item.summary());
}

fn main() {
    let pond = Poem { first_line: String::from("an old pond") };
    announce(&pond);
}
```
:::

::: vary
<details>
<summary>The messages on earlier pages said things like <em>the trait `Debug` is not implemented for `Student`</em>. Can you now read that sentence in full?</summary>

`{:?}` asks for a value with the ability `Debug`. `Student` had not been
given it. The help offered `#[derive(Debug)]`, which has Rust write
`impl Debug for Student`.

A great many of the compiler's messages have this shape: this place
needs a kind with such an ability, and that kind lacks it. Now that you
know what a trait is, they say exactly what they mean.

</details>

<details>
<summary>Could <code>announce</code> take <code>&amp;Student</code> and be written twice, once for each kind? What is lost?</summary>

It could, and for two kinds it would do. What is lost is that the two
copies must be kept the same by hand for ever, and a third kind needs a
third copy. With the trait, the function says once what it needs and
nothing more, and it never has to be touched again when kinds are
added.

</details>
:::

::: master
Ask for the least you need. A function that takes `&impl Summary` can be
handed anything that summarises itself. One that takes `&Student` can
be handed a student and nothing else, even if `summary` is the only
thing it ever calls. The less a function demands, the more places it
can be used, and the plainer it is to a reader what it does with what
it is given.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- A **trait** names an ability: a list of methods a kind must have.
- `impl Trait for Kind { ... }` gives a kind that ability.
- `&impl Trait` as a parameter accepts a loan of any kind that has it.
- A trait may supply a method's body, which every implementing kind
  then has.
- `Debug`, `Display`, `Clone` and `PartialEq` are traits. `derive`
  writes the first, third and fourth for you. `Display` is yours to
  write.
- Ask for the least you need.

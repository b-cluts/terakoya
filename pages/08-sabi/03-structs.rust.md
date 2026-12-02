+++
title = "Structs: values with named parts"
summary = "Making a kind of your own out of several values that belong together, and giving it functions of its own."
+++

So far every value has been of a kind that Rust supplied: a number, some
text, a list. Real programs are about students, poems and visits, and
Rust lets you make kinds for those. The first way is the **struct**:
several values that belong together, each with a name.

## Making one

::: tehon
```rust-cell
struct Student {
    name: String,
    year: u32,
    marks: Vec<i32>,
}

fn main() {
    let hana = Student {
        name: String::from("Hana"),
        year: 2,
        marks: vec![70, 85, 90],
    };
    println!("{} is in year {}", hana.name, hana.year);
    println!("{:?}", hana.marks);
}
```

The first block says what a `Student` **is**: three parts, each with a
name and a kind. The parts are called **fields**. Nothing is made yet.
It is a description, like the kinds on the first path.

In `main` a `Student` is made by giving every field a value. After
that, a field is reached with a dot: `hana.name`.
:::

A struct owns its fields. `hana` owns a `String` and a `Vec`, and they
live and die with it. Everything you know about one owner and lending
applies to the whole struct at once: give `hana` to a function and all
of it goes; lend `&hana` and the function may look at any field.

## Printing a whole one

```rust-cell
struct Student {
    name: String,
    year: u32,
}

fn main() {
    let hana = Student { name: String::from("Hana"), year: 2 };
    println!("{:?}", hana);
}
```

Refused, and the message is worth reading to the end. Rust does not know
how you would like a `Student` printed, and will not guess. But its help
offers to write the plain, for-the-programmer form for you, if you put
one line above the struct:

::: tehon
```rust-cell
#[derive(Debug)]
struct Student {
    name: String,
    year: u32,
}

fn main() {
    let hana = Student { name: String::from("Hana"), year: 2 };
    println!("{:?}", hana);
}
```

`#[derive(Debug)]` asks Rust to write the code that prints this kind
with `{:?}`. You will see that line above most structs.
:::

## Functions that belong to it

A function that works on a `Student` can be kept **with** `Student`, in
a block that begins `impl`, short for *implementation*. Functions kept
there are called **methods**, and are used with a dot, as you have long
used `marks.len()` and `name.to_uppercase()`.

::: tehon
```rust-cell
struct Student {
    name: String,
    marks: Vec<i32>,
}

impl Student {
    fn new(name: &str) -> Student {
        Student { name: String::from(name), marks: Vec::new() }
    }

    fn total(&self) -> i32 {
        let mut sum = 0;
        for mark in &self.marks {
            sum += *mark;
        }
        sum
    }

    fn add(&mut self, mark: i32) {
        self.marks.push(mark);
    }
}

fn main() {
    let mut hana = Student::new("Hana");
    hana.add(70);
    hana.add(85);
    println!("{} has {}", hana.name, hana.total());
}
```

Look at the first parameter of each.

- `total(&self)` is **lent** the student, to look. `self` is the value
  the method was called on, the `hana` in `hana.total()`.
- `add(&mut self, ...)` is lent it **with leave to change**.
- `new` has no `self` at all. It does not work on a student. It makes
  one, and is called on the kind itself, with two colons:
  `Student::new("Hana")`. You have written `String::from` and `Vec::new`
  many times. Now you know what they are.
:::

The `&` and `&mut` you learned for parameters are doing the same work
here. A reader of `impl Student` can tell from the first parameter alone
which methods may change a student and which only look.

::: copy
Add a method `average` to `Student`, which is lent the student and hands
back the average of the marks as an `i32`. Use `total` inside it:
`self.total()`. The number of marks is `self.marks.len() as i32`.

It should print `Hana averages 81`.

<tera-want prints="Hana averages 81" has="fn\s+average\s*\(\s*&self" lacking="It runs, but it does not yet print Hana averages 81 from a method called average that borrows self."></tera-want>

```rust-cell
struct Student {
    name: String,
    marks: Vec<i32>,
}

impl Student {
    fn total(&self) -> i32 {
        let mut sum = 0;
        for mark in &self.marks {
            sum += *mark;
        }
        sum
    }

}

fn main() {
    let hana = Student { name: String::from("Hana"), marks: vec![70, 85, 90] };
    println!("{} averages {}", hana.name, hana.average());
}
```
:::

::: vary
Decide before running: will Rust accept this?

```rust-cell
struct Student {
    name: String,
    marks: Vec<i32>,
}

impl Student {
    fn add(&mut self, mark: i32) {
        self.marks.push(mark);
    }
}

fn main() {
    let hana = Student { name: String::from("Hana"), marks: Vec::new() };
    hana.add(70);
    println!("{:?}", hana.marks);
}
```

<details>
<summary>The answer</summary>

Refused: *cannot borrow `hana` as mutable, as it is not declared as
mutable*. `add` asks for `&mut self`, and `hana` was made without `mut`.
The help shows the mending: `let mut hana`.

Notice what happened. Nothing in `main` says `&mut`. The method's first
parameter asked for it, and Rust checked that the value could give it.

</details>

<details>
<summary>What would a method that takes plain <code>self</code>, with no <code>&amp;</code>, mean?</summary>

That the method is **given** the value, and the caller no longer has it
afterwards. It is the same as handing any value to a function without
`&`. Such methods are for turning a value into something else, when the
original is used up in the making. You will meet them in the dojo.

</details>
:::

::: master
Make a struct when values travel together. If three functions each take
a name, a year and a list of marks, those three things are one thing
that has not been given its name yet. Once it has one, the functions get
shorter, and a mark can no longer be handed over beside the wrong name.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- A **struct** is a kind of your own: several **fields**, each with a
  name and a kind. A field is reached with a dot.
- A struct owns its fields. Giving it away gives all of it; lending it
  lends all of it.
- `#[derive(Debug)]` above a struct lets `{:?}` print it.
- `impl Kind { ... }` holds its **methods**. `&self` looks, `&mut self`
  may change, and a function with no `self` is called as `Kind::name()`.
- When several values always travel together, give them a struct.

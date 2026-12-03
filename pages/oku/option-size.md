+++
title = "How big is an Option?"
summary = "What it costs in boxes to say that a value may be missing, and the cases where Rust makes it cost nothing at all."
+++

An `Option<i32>` is perhaps a number. An `i32` takes four boxes, and all
four are spoken for: every pattern of their beads is some number. So where
does Rust write down whether the number is there?

## Ask the machine

`size_of` says how many boxes a kind takes.

<!-- prints: ^4 8\n1 2\n8 16\n$ -->
```rust-cell
use std::mem::size_of;

fn main() {
    println!("{} {}", size_of::<i32>(), size_of::<Option<i32>>());
    println!("{} {}", size_of::<u8>(), size_of::<Option<u8>>());
    println!("{} {}", size_of::<u64>(), size_of::<Option<u64>>());
}
```

The middle line is the plain case. A `u8` takes one box, and an
`Option<u8>` takes two: one more box, to say `Some` or `None`. That extra
box is called the **tag**. Every enum that carries values has one, and
`Option` is an enum like any other.

The other two lines are odd. An `i32` is four boxes, and its `Option` is
not five. It is eight.

The machine reads a four-box number fastest when it begins at an address
that divides by four. So Rust keeps every `i32` at such an address, and to
make that easy it keeps the size of anything holding an `i32` at a
multiple of four. The tag needs one box. The next multiple of four after
five is eight. Three boxes are left empty, and are called **padding**.

For a `u64` the rule is eight, so the tag costs eight boxes.

## The free ones

Now the same question for a loan.

<!-- prints: ^8 8\n16 16\n24 24\n$ -->
```rust-cell
use std::mem::size_of;

fn main() {
    println!("{} {}", size_of::<&i32>(), size_of::<Option<&i32>>());
    println!("{} {}", size_of::<&str>(), size_of::<Option<&str>>());
    println!("{} {}", size_of::<String>(), size_of::<Option<String>>());
}
```

No tag. The `Option` is the same size as the thing itself, on every line.

A loan is an address, kept in eight boxes. An address is a number, and
there is one number that is never the address of anything a loan could
point to: zero. So one pattern of those eight boxes is going spare, and
Rust uses it. All zeros means `None`. Anything else is `Some`, and is the
address.

A spare pattern like this is called a **niche**. A `String` has one too,
because one of its parts is an address.

You can look. The next box asks Rust to hand over the eight boxes of an
`Option<&i32>` as a plain number. That is not something Rust will check
for you, so it has to be written inside `unsafe`, which means "I have
checked this myself". You will not need `unsafe` in the dojo. Here it is
a window.

<!-- prints: ^0x0\n0x[0-9a-f]+\n0x[0-9a-f]+\n$ -->
```rust-cell
fn main() {
    let mark = 85;
    let nothing: Option<&i32> = None;
    let something: Option<&i32> = Some(&mark);

    let a: usize = unsafe { std::mem::transmute(nothing) };
    let b: usize = unsafe { std::mem::transmute(something) };

    println!("{:#x}", a);
    println!("{:#x}", b);
    println!("{:p}", &mark);
}
```

The first line is `None`: zero. The second is `Some(&mark)`, and the third
is the address of `mark`, asked for in the ordinary way. They are the same
number.

This is why the Option page could say that Rust has no nothing-value and
lose nothing by it. Other languages keep a missing address as zero, and
trust you to check for it. Rust keeps a missing address as zero too. The
difference is all in the compiler, which will not let you use the address
until you have said what happens when it is `None`. The safety costs no
boxes and no time.

## Other spare patterns

A `bool` takes a whole box and uses two of its 256 patterns. A `char`
takes four boxes, and there are far more patterns of four boxes than
there are characters.

<!-- prints: ^1 1 1\n4 4\n$ -->
```rust-cell
use std::mem::size_of;

fn main() {
    println!(
        "{} {} {}",
        size_of::<bool>(),
        size_of::<Option<bool>>(),
        size_of::<Option<Option<bool>>>()
    );
    println!("{} {}", size_of::<char>(), size_of::<Option<char>>());
}
```

An `Option<bool>` fits in the one box, with `None` as a third pattern. An
`Option` of that still fits, with a fourth.

## Your own enums

The same rules size the enums you write.

<!-- prints: ^1 1\n2\n24\n$ -->
```rust-cell
use std::mem::size_of;

enum Day {
    Mon,
    Tue,
    Wed,
}

enum Mark {
    Present(u8),
    Absent,
}

enum Shape {
    Circle(f64),
    Rect(f64, f64),
    Dot,
}

fn main() {
    println!("{} {}", size_of::<Day>(), size_of::<Option<Day>>());
    println!("{}", size_of::<Mark>());
    println!("{}", size_of::<Shape>());
}
```

- `Day` carries no values, so it is only a tag: one box. Three of its
  patterns are used, so its `Option` is free.
- `Mark` is a tag and a `u8`: two boxes.
- `Shape` must have room for its largest variant, `Rect`, which is two
  `f64`s and so sixteen boxes. Then the tag, which with the rule of eight
  makes twenty-four. A `Dot` takes twenty-four boxes as well, and uses
  one of them. An enum is always the size of its largest case.

Add a variant `Line(f64, f64, f64, f64)` to `Shape` and run it again.
Every shape grows, the dots included.

::: oku sizes
How many boxes does a plain number need, and how far can it count?
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- An enum that carries values keeps a **tag** to say which variant it is.
  The tag is rounded up with **padding** to suit what is carried.
- Where the value has a pattern it never uses, a **niche**, `None` is
  kept there, and the `Option` costs nothing.
- An `Option` of a loan is one address. `None` is zero.
- An enum is the size of its largest variant, and the tag.

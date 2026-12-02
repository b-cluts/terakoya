+++
title = "Strokes with a name"
summary = "Composition. A set of statements given a name, so that it can be used again."
+++

In the second subject you gave a name to a **value**, so that you could use
it again without writing it out. On this page you give a name to a **set of
statements**, for the same reason. The proper word for such a thing is a
**function**.

You have been writing one all along. `fn` is short for *function*, and
`fn main() { }` makes a function called `main`. It is the one the machine
calls for you, to begin the program. That is the whole secret of the frame.

Now you will write a second.

## Making one

::: tehon
```rust-cell
fn double(n: i32) -> i32 {
    n * 2
}

fn main() {
    println!("{}", double(4));
    println!("{}", double(21));
}
```

The first three lines make a function. The two statements in `main` use it.
:::

**`fn`** says "here is a new function".

**`double`** is its name. You choose it, by the same rules as any name.

**`(n: i32)`** says that the function is handed one value when it is used,
that the value is an `i32`, and that inside the function it will be called
`n`. Such a name is called a **parameter**.

**`-> i32`** says what type of value the function hands back. Read the arrow
as "gives".

**The body**, in curly brackets, is the statements the name stands for.

**The last line of the body**, `n * 2`, is what the function hands back.
Look at it closely: it has **no semicolon** after it. That is how Rust
tells the value a function gives from the statements that come before it.

So the first line reads: "the function `double`, handed an `i32` called `n`,
gives an `i32`".

Elsewhere, Rust has been willing to work a type out for itself. Here it is
not. The types of a function's parameters, and of what it hands back, must
always be written down. That first line is a promise to everyone who uses the
function, and Rust holds both sides to it.

Using a function is called **calling** it. To call one, write its name and
then, in round brackets, the value to hand it. When the machine meets
`double(4)` it goes to the function, ties `n` to 4, runs the body, and comes
back carrying 8. The 8 then stands where `double(4)` stood.

## Defining is not doing

Run this.

```rust-cell
fn greet() {
    println!("good morning");
}

fn main() {
}
```

Nothing is printed. Writing a function only teaches the machine a new word.
The body does not happen until the function is called, and the only function
the machine calls by itself is `main`.

Put the statement `greet();` inside `main`. Run it. Then add the same
statement twice more.

This function has empty round brackets, because it needs nothing handed to
it. It has no arrow either, because it hands nothing back. The brackets must
still be written, both when you make it and when you call it.

In Rust the order in which functions are written does not matter. `greet`
could come after `main` and the program would be the same. Inside a function,
the order of statements matters as much as ever.

## Handing back, and showing

Handing a value back and `println!` are easy to confuse, because in a small
program both seem to make a number appear. They are different things.

- `println!` **shows** a value to you. The program itself gets nothing.
- The last line of a function **hands** a value back to the statement that
  called, which can name it, add to it, or pass it on.

Here is a function that shows its answer and hands nothing back, and a `main`
that tries to name what it was handed. Run it, and read the message.

```rust-cell
fn double(n: i32) {
    println!("{}", n * 2);
}

fn main() {
    let answer: i32 = double(4);
    println!("{}", answer);
}
```

`mismatched types`: expected `i32`, found `()`. The empty pair of brackets
`()` is how Rust writes "nothing at all". The function promised to hand
nothing back, so there is nothing for `answer` to hold, and Rust will not let
you pretend otherwise.

Mend the function, not `main`: give it the arrow, `-> i32`, and change the
body to `n * 2`, with no semicolon.

As a rule, have a function **hand back** its answer and leave the showing to
whoever called it. A function that hands its answer back can be used
anywhere. One that only prints can do nothing else.

## The semicolon matters

That missing semicolon is easy to put in out of habit. Here it is, put in.
Run it, and read the message to the end.

```rust-cell
fn double(n: i32) -> i32 {
    n * 2;
}

fn main() {
    println!("{}", double(4));
}
```

`mismatched types` again, and again Rust found `()`, nothing at all, where
it was promised an `i32`. With a semicolon after it, `n * 2;` is a
statement like any other: the machine works it out and throws the answer
away. Nothing is left for the function to hand back.

Rust has seen this slip many times. The last part of its message points at
the semicolon and says what to do with it. Take it out, and run it again.

## More than one parameter

A function may be handed several values. Separate them with commas, and give
each its type.

```rust-cell
fn area(width: i32, height: i32) -> i32 {
    width * height
}

fn main() {
    println!("{}", area(3, 4));
    println!("{}", area(10, 2));
}
```

The values are matched to the parameters in order: the first value to
`width`, the second to `height`.

::: copy
Write a function called `triple` that hands back three times what it is
given. Then call it on 5, and on 14, and print both answers.

```rust-cell
fn main() {

}
```

You should see 15 and 42. The function goes outside `main`, above it or below
it, and not inside its brackets.
:::

## Building with them

Here the pieces of this subject come together. Last page you wrote a long
question to decide whether a byte was a capital letter. Give that question a
name, and it never has to be written out again.

::: tehon
```rust-cell
fn is_small(byte: u8) -> bool {
    byte >= 97 && byte <= 122
}

fn to_capital(byte: u8) -> u8 {
    if is_small(byte) {
        return byte - 32;
    }
    byte
}

fn main() {
    for byte in [0x74, 0x65, 0x72, 0x61, 0x21] {
        println!("{}", to_capital(byte) as char);
    }
}
```

`is_small` gives a `bool`. `to_capital` calls it, and takes away 32 only when
the answer is `true`.
:::

Three things to notice.

A function can call another function. `to_capital` does not need to know how
`is_small` decides. It only needs the name, and the promise in its first
line: hand it a `u8`, get a `bool`.

`to_capital` has a new word in it, **`return`**. It is for handing a value
back **early**, from the middle of a function, without going on to the last
line. A function stops at the first `return` it reaches. If the byte is a
small letter, `to_capital` hands back `byte - 32` there and goes no further.
Otherwise it steps over that body and reaches its last line, `byte`, which
is handed back in the ordinary way.

So there are two ways out of a function: the last line, and a `return`
before it. Use `return` only for leaving early. On the last line, the value
alone is how Rust is written.

And the loop goes through a list of bytes written out in square brackets,
where before it went through a range. A `for` loop will go through either.

The 32 is the single bead you moved on the letters page to turn a small
letter into a capital.

## Names that stay inside

```rust-cell
fn fourth_power(n: i32) -> i32 {
    let square = n * n;
    square * square
}

fn main() {
    println!("{}", fourth_power(3));
    println!("{}", square);
}
```

Rust cannot find `square`, though it is plainly there on line 2.

A name made inside a function belongs to that function. It comes into being
when the function is called, and it is gone when the function returns. The
parameter `n` is the same. In `main`, neither has ever existed.

This is a kindness. It means you can use a function without knowing or caring
what names it uses inside, and that two functions can both have a `square`
without disturbing each other.

It also raises a question: where do those names live while the function is
running, and where do they go? That is the next subject.

::: vary
Write a function `is_even` that is handed an `i32` and gives a `bool`. Use it
in a loop to print only the even numbers from 1 to 10.

<tera-want prints="\b2\b[\s\S]*\b4\b[\s\S]*\b6\b[\s\S]*\b8\b[\s\S]*\b10\b" lacks="\b[13579]\b" has="fn\s+is_even\b" lacking="It runs, but it is not yet a function called is_even used to print the even numbers from 1 to 10, and only those."></tera-want>

```rust-cell
fn main() {

}
```

Then write a function `bigger` that is handed two numbers and hands back
whichever is greater. `bigger(3, 8)` should give 8, and so should
`bigger(8, 3)`.

<tera-want prints="\b8\b" has="fn\s+bigger\b" lacking="It runs. This box asks for a function called bigger, and for bigger(3, 8) to be printed: it should give 8."></tera-want>

```rust-cell
fn main() {

}
```

What does your `bigger` do when the two numbers are equal? Decide what it
ought to do, then check that it does.
:::

::: master
Give a function a name that says what it hands back or what it does:
`is_small`, `to_capital`, `area`. If you cannot find a short name for a
function, it is probably doing two things, and wants to be two functions.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- A **function** is a set of statements with a name. `main` is the one the
  machine calls to begin.
- `fn name(parameter: type) -> type { }` makes one. The types must be written
  down.
- **Calling** it, `name(values)`, runs the body with the parameters tied to
  those values.
- The **last line** of the body, with **no semicolon**, is what the function
  hands back. `println!` only shows a value.
- `return value;` hands a value back early, from the middle, and ends the
  function there.
- A function with no arrow hands back nothing, written `()`.
- Names made inside a function exist only while it runs.

That is the end of strokes. You can write statements in order, repeat them,
choose between them, and gather them under a name. Every program you will
ever read is made of those four things.

Next come the shelves: where the machine keeps all these values, and what
happens there each time a function is called.

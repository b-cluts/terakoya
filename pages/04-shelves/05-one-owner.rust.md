+++
title = "One owner"
summary = "Every value on the heap belongs to exactly one name. What follows from that."
+++

The last page ended on a rule: every value on the heap has exactly **one
owner**, and when the owner's shelf comes off the stack, the value is given
back.

That one rule is the reason Rust needs no programmer to tidy the heap by hand
and no collector to watch it. It also has consequences, and this page is
about the first of them.

## Handing over

On the very first page of names, you were asked what this prints.

```rust-cell
fn main() {
    let mut a = 5;
    let b = a;
    a = 9;
    println!("{}", b);
}
```

It prints 5. `let b = a;` gave `b` its own 5, and what happened to `a`
afterwards did not disturb it.

Now the same thing with text on the heap. Run it.

```rust-cell
fn main() {
    let a = String::from("Hana");
    let b = a;
    println!("{}", a);
}
```

Rust refuses. Read the message from the top, as you know how to.

```text
error[E0382]: borrow of moved value: `a`
 --> main.rs:4:20
  |
2 |     let a = String::from("Hana");
  |         - move occurs because `a` has type `String`, which does not implement the `Copy` trait
3 |     let b = a;
  |             - value moved here
4 |     println!("{}", a);
  |                    ^ value borrowed here after move
```

There is a new word in it: **moved**. Rust marks three places. On line 3,
"value moved here". On line 4, `a` was used "after move". And on line 2, the
reason: the type is `String`.

Step through a version that compiles, and watch what `let b = a;` does.

<tera-trace name="move.rust"></tera-trace>

`let b = a;` handed the note to `b`, and with it the ownership. This is
called a **move**. The letters on the heap did not go anywhere. What moved
was the right to them.

After a move, the old name is finished. Rust will not let you use it, and it
tells you so before the program ever runs.

## Why so strict?

Suppose Rust allowed both `a` and `b` to go on leading to the same box.

When `main` ends, its shelf comes off. `a` is an owner, so the box is given
back. `b` is an owner, so the box is given back **again**. But by then the
storeroom may have lent those boxes to something else. Giving back boxes
that are not yours corrupts whatever now lives there.

In languages that leave tidying to the programmer, this fault is real and
common. It even has a name, the *double free*. Rust makes it impossible, by
insisting there is only ever one owner.

## Why the numbers were different

Then why was `let b = a;` allowed when `a` was 5?

An `i32` is four boxes, sitting on the shelf itself. There is no note and
nothing on the heap. Giving `b` its own four boxes with the same beads in
them is all there is to copying it, and it costs almost nothing. Nothing has
to be given back afterwards, so there is no owner to argue about.

So Rust simply **copies** such values, and both names stay good. The same is
true of `u8`, `bool` and `char`: small values of a fixed size, kept wholly on
the shelf. That is what the line about the `Copy` trait in the message meant.
A `String` is not one of them.

## Asking for a real copy

If you do want two separate pieces of text, say so. This is what the `help`
at the foot of Rust's message was offering.

::: tehon
```rust-cell
fn main() {
    let a = String::from("Hana");
    let mut b = a.clone();
    b.push_str("ko");
    println!("{}", a);
    println!("{}", b);
}
```

`clone` asks the heap for a second box and copies the letters into it. Now
there are two values, and each name owns one.
:::

Rust makes you write `clone` out because copying something on the heap takes
real work, and more work the longer it is. In Rust that cost is never hidden
from you.

## Handing a value to a function

Calling a function ties each parameter to the value it is handed, just as
`let` would. So handing a `String` to a function **moves** it.

```rust-cell
fn shout(text: String) {
    println!("{}!", text);
}

fn main() {
    let name = String::from("Hana");
    shout(name);
    println!("{}", name);
}
```

The same message, with the move on the line that calls `shout`. The
parameter `text` became the owner. When `shout` returned, its shelf came off,
and the text was given back to the heap there and then. `main` is left
holding a name with nothing behind it.

A function can hand ownership back, by returning the value:

```rust-cell
fn shout(text: String) -> String {
    println!("{}!", text);
    return text;
}

fn main() {
    let name = String::from("Hana");
    let name = shout(name);
    println!("{}", name);
}
```

That works, and it is clumsy. Passing a value in and catching it again, only
so that a function could look at it, is not how anyone wants to write.

What you want is to **lend** the value: let the function use it for a while,
and keep the ownership yourself. Rust's message was already pointing that
way. Its `note` said to consider changing the parameter "to borrow instead".
That is the next page.

::: copy
This program does not compile. Read the message, find the line where the
value was moved, and mend the program so that it prints both lines. There are
two different mendings. Find both.

```rust-cell
fn main() {
    let first = String::from("tera");
    let second = first;
    println!("{}", first);
    println!("{}", second);
}
```

<details>
<summary>The two mendings</summary>

One is to make a real copy: `let second = first.clone();`. Then there are two
values with an owner each.

The other is to stop using `first` after the move, and print `second` twice.
That is not a trick. Very often the right answer to "moved value" is that you
no longer needed the old name.

</details>
:::

::: vary
Three small programs. For each, decide **before running it** whether Rust
will accept it.

```rust-cell
fn main() {
    let a: u8 = 65;
    let b = a;
    println!("{} {}", a, b);
}
```

```rust-cell
fn main() {
    let a = vec![1, 2, 3];
    let b = a;
    println!("{:?}", a);
}
```

```rust-cell
fn main() {
    let a = vec![1, 2, 3];
    let b = a;
    println!("{:?}", b);
}
```

<details>
<summary>The answers</summary>

The first is accepted. A `u8` is one box on the shelf, and is copied.

The second is refused. A `Vec` keeps its items on the heap, so `let b = a;`
moves it, and `a` cannot be used afterwards.

The third is accepted. The same move happens, and nothing uses `a` after it.
A move is not an error. Using the old name afterwards is.

</details>
:::

::: master
"Moved value" is the message every Rust learner meets most in the first
month. It is never a puzzle. Rust shows you the line where the value moved
and the line where you used the old name. Decide which of the two you did not
mean.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- Every heap value has exactly **one owner**.
- `let b = a;` on a `String` or a `Vec` **moves** it: `b` becomes the owner,
  and `a` can no longer be used.
- Handing such a value to a function moves it into the function.
- Small fixed-size values kept on the shelf, such as `i32`, `u8`, `bool` and
  `char`, are **copied**, and both names stay good.
- `.clone()` makes a real second value on the heap. It is always written out.
- One owner means each value is given back exactly once, with nobody having
  to remember to do it.

Next: lending a value without giving it away.

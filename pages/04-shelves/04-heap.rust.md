+++
title = "The heap"
summary = "Room for values that grow, and for values that must outlast a call."
+++

The stack has two limits.

**A shelf is a fixed size.** Rust settles it before the program runs, and the
shelf is made in one piece with others packed above and below it. There is no
room for something on it to grow.

**A shelf does not outlast its call.** When the function returns, everything
on its shelf is gone.

Many values need more than that. A list of marks that gets longer as marks
come in. A piece of text that is built up a word at a time. Something a
function makes and hands back, which must still be there afterwards.

Those go in the other part of the row: **the heap**.

## Asking for room

The heap is a large open storeroom. A program asks it for some boxes, as many
as it needs, and is told the address where they begin. Nothing is on top of
them and nothing depends on their order, so they can stay as long as they are
wanted.

The value goes in the storeroom. The **address** goes on the shelf, beside
the name. That is the arrow from the first page of this subject: a note of
where to look.

To see it, you need a value that can grow. Here is your first: a list. Rust
calls it a **`Vec`**, which is short for *vector*.

::: tehon
```rust-cell
fn main() {
    let mut marks = vec![70, 85];
    marks.push(90);
    println!("{:?}", marks);
    println!("{}", marks.len());
    println!("{}", marks[0]);
}
```

`vec![70, 85]` makes a list holding those two numbers.
:::

- `marks.push(90)` adds an item to the end. The dot means "do this to the
  list that `marks` holds". The list must be `mut`, since this changes it.
- `marks.len()` gives the number of items.
- `marks[0]` is the first item. Items are numbered from **zero**, like
  addresses, and like a range. So the last of three items is `marks[2]`.
- `{:?}` is a second kind of gap. The plain `{}` is for values with one
  obvious way of being shown, such as a number. A list has no such way, so
  you ask for it to be shown plainly, as a programmer would write it.

The type of this list is `Vec<i32>`, read "a Vec of i32". Every item in a
`Vec` has the same type.

Now watch where it all goes.

<tera-trace name="grow.rust"></tera-trace>

The list **grew** after it was made, which nothing on a shelf can do. The
shelf itself stayed the same size throughout: it holds only the note of where
the list is and how long it is.

## Text that can grow

You have been writing text as `"Hana"`, with the type `&str`. Text written
that way is fixed. It is part of the program itself and cannot be added to.

For text that can grow there is a second type, **`String`**, which keeps its
letters on the heap.

```rust-cell
fn main() {
    let mut name = String::from("Ha");
    name.push_str("na");
    println!("{}", name);
    println!("{}", name.len());
}
```

`String::from("Ha")` asks the heap for room and copies the two letters into
it. `push_str` adds more on the end.

A `String` is to text what a `Vec` is to numbers. In fact it is very nearly a
`Vec<u8>`: a growing list of bytes, with a type that says to read them as
letters. `len` counts the bytes.

::: oku overflow
What if a program writes past the end of its boxes?
:::

## Who tidies up?

On the stack, tidying is automatic: the shelf comes off. The heap has no such
order to it, so somebody must give each box back when it is no longer wanted.

Languages have tried three answers.

- **Leave it to the programmer**, who must write "give this back" at the
  right moment. Forget, and the heap slowly fills. Do it twice, or too early,
  and the program is reading boxes that now belong to something else.
- **Have the language watch**, while the program runs, for boxes nothing
  leads to any more, and collect them. This is safe and easy. It costs some
  speed, and the watching never stops. Python works this way.
- **Rust's answer**, which you saw in the last step above. Every box on the
  heap has exactly one name that **owns** it. When the owner's shelf comes
  off the stack, the box is given back at that moment.

So in Rust the tidy order of the stack is used to tidy the heap as well.
Nobody has to remember, and nothing has to watch. Rust works it all out
before the program runs.

That answer comes with rules about owners, and they are what Rust is known
for. They are the next two pages.

::: oku lists
A list has neighbours on both sides. So where does it find room to grow?
:::

## Outlasting a call

Here is the other thing the heap is for.

::: tehon
```rust-cell
fn first_squares(count: i32) -> Vec<i32> {
    let mut squares = Vec::new();
    for n in 1..=count {
        squares.push(n * n);
    }
    squares
}

fn main() {
    println!("{:?}", first_squares(5));
}
```

`Vec::new()` makes a list with nothing in it yet.
:::

The name `squares` lived on the function's shelf and vanished when the
function returned, as names do. The list did not vanish. The function's last line handed
the note to `main`, and ownership went with it. The owner did not go away. It
changed.

::: copy
Write a function `evens` that is handed an `i32` and gives a `Vec<i32>` of
the even numbers from 2 up to that number. `evens(10)` should give
`[2, 4, 6, 8, 10]`.

```rust-cell
fn main() {

}
```
:::

::: vary
Start with an empty list. Use a loop to put the eight bead values of a byte
into it, from 1 up to 128, and print the list.

<tera-want prints="\b1\D+2\D+4\D+8\D+16\D+32\D+64\D+128\b" has="\b(for|while|loop)\b" lacking="It runs, but it does not yet print a list of the eight bead values, 1 up to 128, built with a loop."></tera-want>

```rust-cell
fn main() {

}
```

Then run this, which asks for an item that is not there.

```rust-cell
fn main() {
    let marks = vec![70, 85, 90];
    let which = 3;
    println!("{}", marks[which]);
}
```

<details>
<summary>What happened?</summary>

The program compiled, started, and then stopped itself with a message that
begins `thread 'main' panicked`. A list of three items has items 0, 1 and 2.
There is no item 3, and the message says so: *the len is 3 but the index is
3*.

This is a new sort of trouble. Until now every Rust error you have met was
found before the program ran. This one was found **while** it ran, because
only then did Rust know how long the list was. A program stopping itself like
this is called a **panic**.

Rust checked before it looked. Some languages do not, and simply read
whatever byte happens to be in the row beyond the end of the list. A great
many of the security faults you hear about in the news are exactly that.

</details>
:::

::: master
Counting from zero trips everyone for a while. It helps to read `marks[2]` as
"two steps along from the start" and not as "the second one".
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- **The heap** is room handed out on request, for as long as it is wanted.
- The value goes on the heap. The name holds its **address**, drawn as →.
- The heap is for values that **grow** and values that **outlast** the call
  that made them.
- A **`Vec`** is a list: `vec![1, 2, 3]`. `push` adds to it, `len()` counts
  it, and `list[0]` is its first item. `{:?}` shows it.
- A **`String`** is text on the heap, which can grow. `"Hana"` alone is fixed
  text, a `&str`.
- Every heap value has one **owner**. When the owner's frame goes, the value
  is given back.

Next: what having exactly one owner means for the programs you write.

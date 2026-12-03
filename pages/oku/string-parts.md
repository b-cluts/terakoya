+++
title = "What a String is made of"
summary = "A String is three numbers on the stack and a run of bytes on the heap. Seeing them explains owning, lending and why text is measured in bytes."
+++

You have owned a `String`, lent it as a `&str`, and been refused when you
used one after giving it away. This room takes one apart, and the rules
turn out to be descriptions of what is there.

## Three numbers

<!-- prints: ^24 16\n$ -->
```rust-cell
use std::mem::size_of;

fn main() {
    println!("{} {}", size_of::<String>(), size_of::<&str>());
}
```

A `String` takes twenty-four boxes whatever text it holds: a word, or a
whole book. So the text is not in those boxes. The twenty-four are three
numbers of eight boxes each, and the `String` will tell you all three.

<!-- prints: ^0x[0-9a-f]+ 4 \d+\n0x[0-9a-f]+ 13 \d+\n$ -->
```rust-cell
fn main() {
    let mut pond = String::from("pond");
    println!("{:p} {} {}", pond.as_ptr(), pond.len(), pond.capacity());

    pond.push_str(" and frog");
    println!("{:p} {} {}", pond.as_ptr(), pond.len(), pond.capacity());
}
```

Each line prints the three numbers.

- **Where the text is.** An address on the heap, where the bytes of the
  text lie in a row.
- **The length.** How many of those bytes are in use: 4, and then 13.
- **The capacity.** How many bytes were asked for from the heap. It is
  never less than the length.

When `push_str` needs more room than the capacity, the `String` asks the
heap for a longer run, and the text may have to move to it. Look at the
two addresses you were given. If they differ, it moved. If they are the
same, there happened to be free boxes just after it.

::: oku lists
A list grows in the same way. How does it keep from moving every time?
:::

## What moves when it moves

The page on the three refusals called giving a value away a **move**.
Here is what a move copies, and what it leaves alone.

<!-- prints: ^0x[0-9a-f]+ 0x[0-9a-f]+\n0x[0-9a-f]+ 0x[0-9a-f]+\n$ -->
```rust-cell
fn main() {
    let first = String::from("an old pond");
    println!("{:p} {:p}", first.as_ptr(), &first);

    let second = first;
    println!("{:p} {:p}", second.as_ptr(), &second);
}
```

Each line prints two addresses: where the text is, and where the three
numbers themselves are kept.

The text did not move. The first address is the same on both lines. The
three numbers were copied to a new place, twenty-four boxes, and that is
the whole cost of a move however long the text is.

Now there are two sets of three numbers pointing at one text. If both
could be used, both would hand the text back to the heap when they were
done with it, and it would be handed back twice. So Rust declares the
first set dead. That is the refusal *value used after being moved*. It is
not a rule added for tidiness. It is the only honest thing to do with two
notes for one text.

## A loan of part

A `&str` took sixteen boxes in the first box: two numbers. It is an
address and a length, with no capacity, because a loan cannot grow.

<!-- prints: ^frog\n9 4\n$ -->
```rust-cell
fn main() {
    let pond = String::from("pond and frog");
    let word = &pond[9..13];

    println!("{}", word);
    println!("{} {}", word.as_ptr() as usize - pond.as_ptr() as usize, word.len());
}
```

The second line says where `word` begins, counted from where `pond`
begins, and how long it is: nine bytes in, four bytes long. Nothing was
copied to make it. `word` is a note that says "four bytes, starting
there", and *there* is inside the text that `pond` owns.

That is why `pond` may not be changed or thrown away while `word` is in
use. If the text moved, the note would point at boxes that are no longer
it.

The words that `split_whitespace` hands you are all notes of this kind,
which is why taking a line apart is cheap.

## Bytes, not letters

The length is in bytes.

<!-- prints: ^5 2\n$ -->
```rust-cell
fn main() {
    let word = String::from("é寺");
    println!("{} {}", word.len(), word.chars().count());
}
```

Two characters, five bytes: `é` takes two and `寺` takes three.

::: oku beyond-ascii
How do 寺 and é fit into bytes at all?
:::

So a loan of part of a text is measured in bytes too, and it is possible
to ask for a piece that ends in the middle of a character.

<!-- fails: not a char boundary -->
```rust-cell
fn main() {
    let word = String::from("é寺");
    let piece = &word[0..1];
    println!("{}", piece);
}
```

The compiler allowed it, because it cannot know where the characters fall
in a text that may come from anywhere. The program stopped itself when it
ran, and said exactly what was wrong. Half a character is not text, and a
`&str` is promised always to be text.

Change `0..1` to `0..2` and it runs.

When you need the characters one at a time, ask for them with `.chars()`
and let Rust find where each one ends.

## <span lang="ja">心得</span> kokoroe · to carry with you

- A `String` is three numbers: where its bytes are on the heap, how many
  are in use, and how many it has room for.
- Moving a `String` copies the three numbers and leaves the text where it
  is. The old three are dead, so that the text has one owner.
- A `&str` is two numbers: where, and how long. It can point at part of a
  text, and nothing is copied.
- Lengths and positions in text are counted in bytes.

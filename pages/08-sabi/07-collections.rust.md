+++
title = "Lists, text and maps"
summary = "The three collections every Rust program leans on: slices of a Vec, the working parts of text, and the HashMap."
+++

You have used `Vec` and `String` since the first path, mostly to make
one and print it. This page fills in the parts of them that the dojo
assumes you have at your fingers, and adds a third collection that
programs use nearly as much: the map.

## A loan of part of a list

A function that only reads a list has been written `marks: &Vec<i32>`.
There is a better type for that parameter.

::: tehon
```rust-cell
fn total(marks: &[i32]) -> i32 {
    let mut sum = 0;
    for mark in marks {
        sum += *mark;
    }
    sum
}

fn main() {
    let marks = vec![70, 85, 90, 40];
    println!("{}", total(&marks));
    println!("{}", total(&marks[0..2]));
    println!("{}", total(&marks[2..]));
}
```

`&[i32]` is a **slice**: a loan of a run of items, wherever they live.
A loan of a whole `Vec` will do for one, and so will a loan of part of
it. `&marks[0..2]` is the items at places 0 and 1, and `&marks[2..]`
is everything from place 2 onward.
:::

You have met this shape before. `&str` is to `String` what `&[i32]` is
to `Vec<i32>`: a loan of some or all of it. And the advice is the same.
A function that only reads should ask for the slice, and then it can be
lent a whole list or any part of one.

## Text, taken apart

Text arrives in lumps: a line from a file, something a person typed.
The first job is nearly always to take it apart.

```rust-cell
fn main() {
    let line = "  wed hana 85  ";

    let tidy = line.trim();
    println!("[{}]", tidy);

    for word in tidy.split_whitespace() {
        println!("{}", word);
    }

    let words: Vec<&str> = tidy.split_whitespace().collect();
    println!("{:?}", words);
    println!("{} came on {}", words[1], words[0]);
}
```

- `trim` gives the text without the spaces at its ends.
- `split_whitespace` gives the words one at a time, to a `for` loop.
- `.collect()` gathers them into a list, when you want them all at
  once. The type written on the name, `Vec<&str>`, tells `collect` what
  to gather them into.

Every one of those words is a `&str`: a loan of part of `line`. Nothing
was copied. The list `words` is three notes saying where in `line` each
word begins and ends.

And put together again:

```rust-cell
fn main() {
    let mut report = String::new();
    report.push_str("hana");
    report.push_str(": ");
    report.push_str(&85.to_string());
    println!("{}", report);

    let same = format!("{}: {}", "hana", 85);
    println!("{}", same);
}
```

`push_str` adds to the end of a `String` you own. `format!` is
`println!` that hands the text back and does not print it. Use
`format!` when you are making a text in one go, and `push_str` when you
are building one up bit by bit.

::: oku string-parts
What is a String made of, and what is a &str?
:::

## The map

A list finds a value by its place. A **map** finds a value by a **key**
of your choosing: a mark by the student's name, a count by a word.

::: tehon
```rust-cell
use std::collections::HashMap;

fn main() {
    let mut marks: HashMap<String, i32> = HashMap::new();
    marks.insert(String::from("hana"), 85);
    marks.insert(String::from("ken"), 47);

    println!("{:?}", marks.get("hana"));
    println!("{:?}", marks.get("yuki"));
}
```

The first line fetches `HashMap` from Rust's library. It is not at hand
by default, as `Vec` is. `HashMap<String, i32>` is a map from names to
numbers. `insert` puts a pair in, and `get` looks a key up.

Look at what `get` hands back. There may be nobody of that name, so it
is an `Option`. You already know everything about using it.
:::

## Counting with a map

The use you will write most often is counting. On the shell path the
door book was counted with `sort | uniq -c`. Here is the same count in
Rust.

::: tehon
```rust-cell
use std::collections::HashMap;

fn main() {
    let book = "hana ken yuki hana sora hana ken";

    let mut visits: HashMap<&str, i32> = HashMap::new();
    for name in book.split_whitespace() {
        *visits.entry(name).or_insert(0) += 1;
    }

    let mut names: Vec<&&str> = visits.keys().collect();
    names.sort();
    for name in names {
        println!("{} {}", name, visits[*name]);
    }
}
```

The line inside the loop is one to learn whole. `entry(name)` goes to
that key's place in the map. `or_insert(0)` puts a 0 there if the key
is new, and either way hands back a `&mut` loan of the number. `*` and
`+= 1` add one to what the loan leads to. One look-up, whether the name
was there or not.

The last part prints in order of name. A `HashMap` keeps its pairs in no
order you can rely on, and the order may differ from one run to the
next. When order matters, gather the keys and sort them.
:::

::: copy
Count how many times each **word length** appears in the poem: how many
words of 1 letter, of 2, and so on. The key is a length, `word.len()`,
and the value a count. Print the lengths in order, each with its count.

It should print five lines, beginning `1 1` and ending `5 3`.

<tera-want prints="1 1\s+2 3\s+3 2\s+4 2\s+5 3" has="entry" lacking="It runs, but it does not yet print the five lengths in order with their counts (1 1, 2 3, 3 2, 4 2, 5 3), using entry."></tera-want>

```rust-cell
use std::collections::HashMap;

fn main() {
    let poem = "an old pond a frog jumps in the sound of water";

}
```
:::

::: vary
<details>
<summary>In the counting box, what would go wrong with <code>visits.get(name)</code>, add one, and <code>insert</code>?</summary>

It would work, with more lines and two look-ups: `get` hands back an
`Option`, so you must answer for the name not being there yet, then add,
then `insert` the new count. `entry` does the whole of that in one
movement, and looks the key up once. The dojo expects you to reach for
it.

</details>

<details>
<summary>Why is the map's key a <code>&amp;str</code> in the counting box and a <code>String</code> in the box before it?</summary>

In the counting box every name is a loan of part of `book`, which lives
for the whole of `main`. The map can keep the loans, and nothing need be
copied.

In the box before, the map was to own its names, so that it could
outlive wherever they came from. Both are right. It is the old question
again: does this own the text, or borrow it? A map that will be handed
back from a function usually has to own its keys.

</details>
:::

::: master
Before writing a loop, ask what collection the answer wants to be. A
list when order and place matter. A map when you will look things up by
a key, or count. Many long programs are short ones that were written
with a list where a map was wanted, and so search the list from the top
each time they need something.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- `&[T]` is a **slice**: a loan of some or all of a list. Functions that
  only read should ask for it.
- `trim`, `split_whitespace` and `collect` take text apart. The pieces
  are `&str`, loans of the original.
- `push_str` adds to a `String`. `format!` makes one.
- A `HashMap<K, V>` finds values by key. `get` hands back an `Option`.
- `*map.entry(key).or_insert(0) += 1` counts.
- A `HashMap` has no order. Sort the keys when order matters.

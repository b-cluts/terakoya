+++
title = "Closures and iterators"
summary = "Small functions written in place, and chains of steps that say what is wanted from a list without a loop."
+++

Most loops you have written do one of a few things: change each item,
keep some of them, or boil them all down to one value. Rust has a way
to say each of those directly. The dojo calls it *thinking in
iterators*, and gives it a belt of its own.

Two new things are needed, and the first is small.

## A function written in place

A **closure** is a function with no name, written right where it is
used. Its parameters go between upright bars, and its body follows.

::: tehon
```rust-cell
fn main() {
    let double = |n: i32| n * 2;
    let bonus = 5;
    let with_bonus = |n: i32| n + bonus;

    println!("{}", double(21));
    println!("{}", with_bonus(80));
}
```

`|n: i32| n * 2` is a function that is handed `n` and gives `n * 2`.
Kept under a name, it is called like any function.

The second one does something a plain function cannot. It uses `bonus`,
a name from the lines around it. A closure can see the names in the
place where it is written. That is where the word comes from: it closes
over them.
:::

Closures are seldom kept under a name. They are written to be handed
straight to something else, and that something is usually an iterator.

## One item at a time

An **iterator** is a value that hands over items one at a time. A `for`
loop has been using one all along, behind the scenes. `marks.iter()`
gives you the iterator over a list's items yourself, and then you can
attach **steps** to it.

::: tehon
```rust-cell
fn main() {
    let marks = vec![70, 85, 90, 40];

    let doubled: Vec<i32> = marks.iter().map(|m| m * 2).collect();
    println!("{:?}", doubled);

    let passed: Vec<&i32> = marks.iter().filter(|m| **m >= 60).collect();
    println!("{:?}", passed);

    let total: i32 = marks.iter().sum();
    println!("{}", total);
}
```

- **`map`** is handed a closure and applies it to every item: here,
  each mark doubled.
- **`filter`** is handed a closure that answers yes or no, and keeps
  the items for which it says yes.
- **`sum`** adds them all up. **`collect`** gathers them into a list.
  These two end a chain: they are what finally draws the items through.
:::

Read the first chain as a sentence: the marks, each doubled, gathered
into a list. No name was needed for a running total or for the place in
the list, and so none can be got wrong.

(The stars in `**m` are the price of loans: `iter` hands over a loan of
each item, and `filter` lends that loan to its closure. Two loans deep
is two stars. The compiler tells you when you have the number wrong.)

## Chains

The steps join end to end, each working on what the one before hands
it.

```rust-cell
fn main() {
    let marks = vec![70, 85, 90, 40];

    let total_of_passes: i32 = marks
        .iter()
        .filter(|m| **m >= 60)
        .map(|m| m + 5)
        .sum();

    println!("{}", total_of_passes);
}
```

The marks; keep those of 60 or more; add 5 to each; add them up. If you
have walked the shell path this shape is familiar. It is a pipe:
`grep` to keep some lines, `sed` to change each, `wc` to boil them down
to one number. The same idea, small tools joined in a line, each doing
one thing.

Here is a loop and the chain that replaces it, side by side:

```rust-cell
fn main() {
    let words = vec!["pond", "daffodil", "frog", "evening"];

    let mut long_loop: Vec<String> = Vec::new();
    for word in &words {
        if word.len() > 4 {
            long_loop.push(word.to_uppercase());
        }
    }

    let long_chain: Vec<String> = words
        .iter()
        .filter(|w| w.len() > 4)
        .map(|w| w.to_uppercase())
        .collect();

    println!("{:?}", long_loop);
    println!("{:?}", long_chain);
}
```

::: oku chain-cost
Is a chain slower than the loop it replaces? (A room for after the next page.)
:::

## More ends for a chain

| Ends with | Gives |
|:--|:--|
| `.count()` | how many items came through |
| `.max()` and `.min()` | the greatest or least, as an `Option` |
| `.any(closure)` | `true` if the closure says yes for at least one |
| `.all(closure)` | `true` if it says yes for every one |
| `.find(closure)` | the first item it says yes for, as an `Option` |

```rust-cell
fn main() {
    let marks = vec![70, 85, 90, 40];
    println!("{}", marks.iter().filter(|m| **m >= 60).count());
    println!("{:?}", marks.iter().max());
    println!("{}", marks.iter().all(|m| *m >= 50));
    println!("{:?}", marks.iter().find(|m| **m > 80));
}
```

`max` and `find` hand back an `Option`, and you know why: the list may
be empty, and there may be no such item.

::: copy
With one chain and no `for`, work out the total number of letters in the
words that begin with `s`. A word begins with `s` when
`w.starts_with("s")` is true.

It should print `14`.

<tera-want prints="\b14\b" has="^(?![\s\S]*\bfor\b)[\s\S]*\.iter\(\)[\s\S]*\.filter\(" lacking="It runs, but it does not yet print 14 from a chain that uses iter and filter, with no for loop."></tera-want>

```rust-cell
fn main() {
    let words = vec!["snow", "pond", "storm", "frog", "stone"];

}
```
:::

::: vary
A chain with no end does nothing at all. Run this:

```rust-cell
fn main() {
    let marks = vec![70, 85, 90];
    marks.iter().map(|m| println!("saw {}", m));
    println!("done");
}
```

<details>
<summary>Why was nothing seen?</summary>

Only `done` is printed. `map` does not do its work when it is written.
It makes a new iterator that **will** apply the closure to each item as
the item is asked for, and here nothing ever asks. Iterators are
**lazy**: they do nothing until an ending such as `collect`, `sum` or
`count`, or a `for` loop, draws the items through.

This is why a chain can be long without being slow. The items are not
copied into a new list at every step. Each item travels the whole chain
in one go, when the end asks for it.

To do something with each item and want nothing back, a `for` loop is
the honest tool.

</details>

<details>
<summary>When is a <code>for</code> loop still the better choice?</summary>

When the body **does** something, such as printing, or changing things
outside itself, and when the steps are tangled enough that a chain would
need a paragraph to explain. A chain is for turning one collection into
another, or into one value. The dojo marks a chain above a loop where
the chain reads like a sentence, and not otherwise.

</details>
:::

::: master
Write the sentence first. "The names of the students who passed, in
capitals." Then the chain is that sentence with dots in it: the
students, `filter` those who passed, `map` to the name in capitals,
`collect`. If you cannot say the sentence, a chain will not rescue you,
and it is the thinking that wants more work.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- A **closure** is a function written in place: `|n| n * 2`. It can use
  names from the lines around it.
- `.iter()` gives an **iterator** over a collection, to which steps are
  attached.
- `map` changes each item. `filter` keeps some. `sum`, `count`, `max`,
  `find`, `any`, `all` and `collect` end the chain.
- Iterators are **lazy**. Nothing happens until an ending draws the
  items through.
- A chain turns a collection into another or into one value. A `for`
  loop is for doing something with each item.

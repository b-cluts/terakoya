+++
title = "Two more readers"
summary = "cargo fmt sets the code out the way all Rust is set out. cargo clippy reads it and points at what could be better said."
+++

The compiler reads your program and decides whether it may run. Two
more tools come with cargo, and they read it for other things. One
cares only how it is **set out** on the page. The other cares whether
it is **well said**. In the Rust dojo, work is not looked at until
both have read it and have nothing to say.

The desk holds a project, `marks`. It compiles, it runs, and its tests
pass. It is also untidy, and written the long way round in several
places.

<tera-term name="sabi-two-readers"></tera-term>

## fmt: how it is set out

Where the braces go, how far lines are pushed in, where a long line is
broken: people have argued about such things for as long as there have
been programs. Rust ended the argument by having one layout, and a
tool that applies it. Nearly all Rust everywhere is set out by it, so
that any Rust you open looks like Rust you have read before.

::: tehon
Open the terminal, go into the project, and look at the file:

```text
cd marks
cat src/main.rs
```

Loops squeezed onto one line, some lines pushed in two spaces and some
eight, numbers with gaps between them. Ask whether it is set out
properly:

```text
cargo fmt --check
```

It shows each place it would change, the lines as they are marked `-`
and as they would be marked `+`. Nothing has been changed yet:
`--check` only looks. Now let it do the work:

```text
cargo fmt
cat src/main.rs
```

The same program, set out afresh. `cargo fmt` changes only layout,
never what the program does.
:::

There is nothing to learn here except the habit. Run `cargo fmt`
before you show your work to anyone.

## clippy: how it is said

**Clippy** is a far more interesting reader. It knows several hundred
ways in which Rust that compiles could be plainer, shorter, or less
likely to hide a fault, and it reads your program looking for them.
Each thing it looks for is called a **lint**.

::: copy
Set the code out with `cargo fmt` as the model did. Then ask clippy:

```text
cargo clippy
```

It has a good deal to say, and every piece has the shape of a
compiler's message, which you know how to read: what it found, where,
the line with marks under it, and a `help` showing the line as it
would write it. These are **warnings**. The program still builds.

Work through them from the top, in `nano src/main.rs`, running
`cargo clippy` again after each. You will meet these:

- **unneeded `return` statement.** You learned this with your first
  function: the last line, with no semicolon, is what a function hands
  back, and `return` is for leaving early. Whoever wrote this had not
  learned it. `return sum;` at the end of a function is written `sum`.
- **writing `&Vec` instead of `&[_]`.** The lesson of the page on
  lists: a function that only reads should ask for a slice, `&[i32]`.
- **the loop variable `i` is only used to index.** Counting places and
  then looking each one up is the long way to go through a list. Go
  through the items themselves: `for mark in marks`.
- **manual implementation of an assign operation.** `sum = sum + x`
  has the short form you have been writing since the page on loops,
  `sum += x`.
- **using `clone` on type `i32`.** A number is copied simply by using
  it. `*mark` gives the number the loan leads to.
:::

## Nothing to say

In the dojo, clippy is run more strictly:

```text
cargo clippy -- -D warnings
```

`-D warnings` turns every warning into an error, so that a program
with anything left to mend does not pass at all. The two dashes by
themselves mark where cargo's own options end and clippy's begin.

::: vary
Mend the program until all three of these are satisfied together:

```text
cargo fmt --check
cargo clippy -- -D warnings
cargo test
```

The tests passed before you began. They must still pass when you have
finished: you were mending how the program is said, and not what it
does. When you change a function to take a slice, the tests that call
it go on working as they are: a loan of a whole list will always do
where a slice is asked for.

<details>
<summary>Clippy offers to do some of this itself: <code>cargo clippy --fix</code>. Should you let it?</summary>

Later, yes, for the dull ones. Not yet. Each of these warnings is a
small lesson in how Rust is ordinarily written, and you learn it by
making the change with your own hands and seeing why it is better.
After you have mended the same lint by hand a few times, you will stop
writing it in the first place, which is the real aim.

</details>

<details>
<summary>A lint can be switched off for one function, by writing <code>#[allow(clippy::needless_return)]</code> above it. When is that honest?</summary>

When you have understood what clippy is pointing at, and can say why
this place is the exception. That does happen. It is rare, and it
calls for a note beside it giving the reason.

Switching a lint off because mending it is a nuisance is the same
fault as silencing ShellCheck, or quietening the compiler with
`clone`. The goals on this page do not accept it, and in the dojo it
counts against you.

</details>
:::

::: master
Notice the order the three tools have settled into: the compiler says
whether the program is **allowed**, the tests say whether it is
**right**, clippy says whether it is **well put**, and fmt sets it
out. Satisfy them in that order. There is no use polishing the wording
of a function that gives the wrong answer.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- `cargo fmt` sets the code out in the one layout all Rust shares.
  `cargo fmt --check` only says whether it would change anything.
- `cargo clippy` points at code that compiles but could be plainer.
  Each thing it looks for is a **lint**, and its messages read like the
  compiler's.
- `cargo clippy -- -D warnings` refuses a program with any warning
  left. This is how the dojo runs it.
- The last line of a function, without a semicolon, is what it hands
  back. `return` is for leaving early.
- Mend what a lint points at. Do not switch it off.
- Allowed, right, well put, set out: compiler, tests, clippy, fmt.

+++
title = "Three refusals"
summary = "The three messages every Rust learner meets about owning and lending, and the honest mending for each."
+++

The first path ended with one owner and with lending. Those two ideas
give rise to three refusals that every learner of Rust meets, again and
again, until they stop. The Rust dojo's first exercise is exactly these
three. This page takes them one at a time: the message, what it means,
and the mending.

There is a short saying that mends all three:

**Own what you make. Borrow what you only read.**

## One: used after it was given away

::: tehon
```rust-cell
fn longest(words: Vec<String>) -> usize {
    let mut most = 0;
    for word in &words {
        if word.len() > most {
            most = word.len();
        }
    }
    most
}

fn main() {
    let words = vec![String::from("pond"), String::from("daffodil")];
    let n = longest(words);
    println!("{} of {:?}", n, words);
}
```

`error[E0382]: borrow of moved value: words`. Read the marks. One says
where the value was **moved**, which is Rust's word for given away: in
the call `longest(words)`. Another says where it was used afterwards.
And a note points at the function's first line: *this parameter takes
ownership of the value*.

`longest` only reads the list. It has no need to own it. So the function
is asking for more than it uses, and the mending is in the function:
have it borrow.
:::

Change two places in the box above: the parameter's type to
`&Vec<String>`, and the call to `longest(&words)`. Run it again.

The compiler's help offered something else: `words.clone()`, which makes
a second copy of the whole list to give away. That would run. It would
also copy every word, every time, so that a function could read them
once. Reach for `clone` when you truly need two separate values, and not
to quieten a message.

## Two: changed while it was lent

```rust-cell
fn main() {
    let mut marks = vec![70, 85, 90];
    for mark in &marks {
        if *mark > 80 {
            marks.push(100);
        }
    }
    println!("{:?}", marks);
}
```

`error[E0502]: cannot borrow marks as mutable because it is also borrowed
as immutable`. This is the rule of loans from the first path: any number
may read, or one may write, never both. The marks show both loans. The
loop holds a plain loan of the list for as long as it runs, and `push`
inside it asks for a `&mut` loan.

Rust is protecting you from a real fault. A loop that walks along a list
while the list grows under it has no good answer to "where am I now?".

The mending is to finish reading before you begin writing. Count first,
then add:

::: tehon
```rust-cell
fn main() {
    let mut marks = vec![70, 85, 90];
    let mut bonuses = 0;
    for mark in &marks {
        if *mark > 80 {
            bonuses += 1;
        }
    }
    for _ in 0..bonuses {
        marks.push(100);
    }
    println!("{:?}", marks);
}
```

The first loop's loan ends when the loop does. After that the list is
free to be changed. (`_` in place of a name says "I do not need this
value".)
:::

## Three: a loan of something about to be thrown away

```rust-cell
fn greeting(name: &str) -> &str {
    let text = format!("Good morning, {}.", name);
    &text
}

fn main() {
    println!("{}", greeting("Hana"));
}
```

`error[E0515]: cannot return reference to local variable text`. You know
enough about the stack to see why. `text` is made inside `greeting`.
When `greeting` returns, its shelf comes off the stack, and the `String`
it owned is given back to the heap. A loan of it would be a note leading
to boxes that are no longer there: the dangling reference from the
lending page.

The function **made** this value, so the function's caller should
**own** it. Hand back the `String` itself, and not a loan of it.

::: tehon
```rust-cell
fn greeting(name: &str) -> String {
    let text = format!("Good morning, {}.", name);
    text
}

fn main() {
    println!("{}", greeting("Hana"));
}
```

`name` is borrowed, because the function only reads it. The greeting is
owned, because the function made it. Own what you make. Borrow what you
only read.
:::

::: copy
Each of these three is refused. Read the message, say to yourself which
of the three refusals it is, and mend it the honest way: no `clone`.

The first should print `3 marks, the first is 70`.

<tera-want prints="3 marks, the first is 70" has="^(?![\s\S]*clone)[\s\S]*fn count" lacking="It runs, but either it does not print 3 marks, the first is 70, or it uses clone where lending would do."></tera-want>

```rust-cell
fn count(marks: Vec<i32>) -> usize {
    marks.len()
}

fn main() {
    let marks = vec![70, 85, 90];
    let n = count(marks);
    println!("{} marks, the first is {}", n, marks[0]);
}
```

The second should print `Hana came first of 3`.

<tera-want prints="Hana came first of 3" has="^(?![\s\S]*clone)[\s\S]*push" lacking="It runs, but either it does not print Hana came first of 3, or it uses clone."></tera-want>

```rust-cell
fn main() {
    let mut names = vec![String::from("Hana"), String::from("Ken")];
    let first = &names[0];
    names.push(String::from("Yuki"));
    println!("{} came first of {}", first, names.len());
}
```

The third should print `HANA`.

<tera-want prints="HANA" has="fn shout" lacking="It runs, but it does not print HANA from a function called shout yet."></tera-want>

```rust-cell
fn shout(name: &str) -> &str {
    let loud = name.to_uppercase();
    &loud
}

fn main() {
    println!("{}", shout("Hana"));
}
```
:::

::: vary
<details>
<summary>The second box can be mended by moving one line. Which, and why does that satisfy the rule of loans?</summary>

Move the `push` up, above `let first`. Then the list is changed first,
while nothing is lent, and the loan is made afterwards and used at once.
The two never overlap.

Nothing was added and nothing copied. Often a refusal about loans is
answered by putting the lines in the order the work really happens.

</details>

<details>
<summary>When <strong>is</strong> <code>clone</code> the right answer?</summary>

When the program really needs two separate values that will go separate
ways: one list to keep as it was, and another to sort or change. Then
there are two things in the world, and `clone` says so.

The test is to ask what each copy is **for**. If the only answer is "to
make the message go away", lend.

</details>
:::

::: master
In the dojo these are marked by how little you changed. A mending that
adds one `&` in the right place earns more than one that rewrites the
function, and far more than one that clones. The compiler has shown you
both ends of the trouble, where the value went and where you wanted it
again. The smallest honest change is nearly always at one of those two
places.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- **E0382, used after move.** The value was given away and then wanted
  again. If the taker only reads, have it borrow.
- **E0502, changed while lent.** Something is reading while something
  else wants to write. Finish reading first.
- **E0515, a loan of a local.** A function cannot lend out what dies
  when it returns. Hand back the value itself.
- **Own what you make. Borrow what you only read.**
- `clone` is for when you need two things, and not for quietening the
  compiler.

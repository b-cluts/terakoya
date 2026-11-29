+++
title = "A stroke made only sometimes"
summary = "Decision. Statements that happen only when the answer to a question is yes."
+++

Every program so far has done the same thing each time it was run. Most
useful programs do not. They look at a value and decide.

You already have what is needed. On the kinds page you asked the machine
questions, such as `12 > 5`, and it answered `true` or `false`. On the last
page, `while` used such an answer to decide whether to go round again. This
page uses one to decide whether to do something at all.

## If

::: tehon
```rust-cell
fn main() {
    let number = 300;
    if number > 255 {
        println!("too big for one byte");
    }
    println!("checked");
}
```

Run it. Then change 300 to 200 and run it again.
:::

`if` is followed by a question, and then by a body in curly brackets, just as
a loop is. If the answer is `true`, the body happens. If it is `false`, the
machine steps over the body.

Either way it then carries on with the statements below. That is why
`checked` is printed both times.

These are the questions you can ask about two numbers:

| Sign | Asks |
|:--|:--|
| `==` | are they equal? |
| `!=` | are they different? |
| `<` | is the first less? |
| `>` | is the first greater? |
| `<=` | is the first less, or equal? |
| `>=` | is the first greater, or equal? |

The answer to every one of them has the type `bool`, and `if` will take
nothing else.

## Otherwise

Often there are two things you might do, and you want exactly one of them.

```rust-cell
fn main() {
    let number = 300;
    if number > 255 {
        println!("too big for one byte");
    } else {
        println!("fits in one byte");
    }
}
```

`else` means "otherwise". It has no question of its own, because it takes
every case the `if` turned away. One of the two bodies always happens, and
never both.

Notice where `else` stands: straight after the closing bracket of the first
body, on the same line.

## Odd and even

Here is a question worth being able to ask. There is one more arithmetic
sign, `%`, which gives what is **left over** after dividing. `7 % 2` is 1,
because two goes into seven three times with one left over.

A number is even when dividing it by two leaves nothing over.

::: tehon
```rust-cell
fn main() {
    for number in 1..=8 {
        if number % 2 == 0 {
            println!("{} even", number);
        } else {
            println!("{} odd", number);
        }
    }
}
```

An `if` inside a loop. The question is asked afresh on every turn.
:::

Count the layers. The frame holds the loop, the loop holds the `if`, and each
body of the `if` holds a `println!`. Every opening bracket has its closing
bracket directly beneath the line that opened it. If you keep to that custom,
you can check your brackets by running a finger down the page.

You have seen odd and even on the soroban, though it was not pointed out. An
odd number is one whose last bead, the bead worth 1, is up. Every other bead
is worth an even amount.

::: copy
Print the numbers 1 to 20, and beside each one that divides exactly by 3,
print the word `clap`. The others are printed alone.

```rust-cell
fn main() {

}
```

The first few lines should be `1`, `2`, `3 clap`, `4`.
:::

::: oku chance
A machine only follows rules. So how does it roll a die?
:::

## More than two ways

For three or more cases, put `else if` between the `if` and the `else`. It
carries a question of its own.

```rust-cell
fn main() {
    let hour = 15;
    if hour < 12 {
        println!("good morning");
    } else if hour < 18 {
        println!("good afternoon");
    } else {
        println!("good evening");
    }
}
```

The machine asks the questions **in order from the top**, and takes the
first one whose answer is `true`. Then it skips all the rest, without asking
them.

So `else if hour < 18` does not need to say "and not less than 12". If the
machine got as far as asking, the first answer was already `false`.

## Two questions at once

You can join two questions with `&&`, which is read "and". The joined answer
is `true` only if both are.

::: tehon
```rust-cell
fn main() {
    let byte: u8 = 0x4A;
    if byte >= 65 && byte <= 90 {
        println!("{} is a capital letter", byte as char);
    } else if byte >= 97 && byte <= 122 {
        println!("{} is a small letter", byte as char);
    } else if byte >= 48 && byte <= 57 {
        println!("{} is a digit", byte as char);
    } else {
        println!("{} is something else", byte);
    }
}
```

Try it with 0x6A, with 0x37, and with 0x20.
:::

This is the ASCII chart from the letters page, turned into a program. The
capitals run from 65 to 90, so a byte is a capital if it is at least 65
**and** at most 90.

There is also `||`, read "or", which is `true` if either answer is, and `!`,
read "not", which turns an answer over.

## One slip to know

Asking "are these equal?" takes two equals signs. With one, you have written
something else. Run this and read what Rust says.

```rust-cell
fn main() {
    let age = 12;
    if age = 12 {
        println!("twelve");
    }
}
```

`mismatched types` again: `if` expected a `bool`, an answer, and was handed
an instruction instead. Look for the `help`. Rust has guessed what you meant.
You will make this slip often. Everyone does.

::: vary
Read this without running it. What does it print?

```rust-cell
fn main() {
    let score = 95;
    if score > 50 {
        println!("good");
    } else if score > 90 {
        println!("excellent");
    } else {
        println!("keep going");
    }
}
```

<details>
<summary>What did it print, and why?</summary>

It prints `good`, and never `excellent`.

The questions are asked in order, and 95 is greater than 50, so the first
body is taken and the rest are skipped. The second question can never be
reached by a number that would pass it.

To mend it, ask the harder question first: put the test for 90 above the test
for 50.

</details>

Now write a program that goes through the numbers 0 to 127, and counts how
many of them are the code of a capital or small letter. Make a name for the
count before the loop, with `mut`, and print it after.

```rust-cell
fn main() {

}
```

You should get 52: twenty-six letters, twice.
:::

::: master
When a program takes the wrong branch, do not stare at the branch. Print the
value just before the `if`, and read the question aloud with that value in
it. The answer is usually plain at once.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- `if question { }` does its body only when the answer is `true`.
- `else { }` takes every other case. One of the two always happens.
- `else if question { }` adds more cases. They are tried **in order**, and
  only the first `true` one is taken.
- `%` gives what is left over after dividing. `n % 2 == 0` asks "is n even?"
- `&&` needs both answers to be `true`. `||` needs either. `!` turns an answer
  over.
- `==` asks. `=` names.

You can now make strokes in order, repeat them, and choose between them.
That is enough to write any program at all. The last page of this subject is
about keeping a program in order as it grows: giving a set of strokes a name.

+++
title = "What a chain costs"
summary = "A chain of iterator steps looks like a great deal of machinery. Measure what is left of it when the compiler has finished."
+++

A chain such as `marks.iter().map(|m| m * 2).sum()` reads as though a
lot is going on: an iterator is made, a `map` is wrapped round it, a
closure is handed over, and `sum` draws the items through them all. A
plain loop with a running total looks like less work for the machine.

Is it? This room does not ask you to believe an answer. It has you
measure one.

It needs the real terminal from the page *A project of your own*. If you
have not reached that page, the room will keep until you have.

## The race

On your desk is a project called `race`. Read its program first:

```text
cat race/src/main.rs
```

<tera-term name="oku-chain-cost"></tera-term>

There are two functions that do the same job, doubling every mark and
adding them up: `by_loop` with a loop, and `by_chain` with a chain.
`main` makes a million marks, runs each function over them twenty times,
and prints how long each took. (`black_box` is there to stop the compiler
working the answer out in advance and skipping the race.)

Run it as you have run every project so far.

```text
cd race
cargo run
```

Both print the same total, so they agree. Look at the times.

A word about them first. The times you see are your machine's, today.
They will not match anyone else's, and they will differ a little each
time you run it, because your machine is doing other things as well.
So this room quotes no times. What it asks you to look at is which of
the two is ahead, and by roughly how much, and you should run a thing
more than once before you believe it.
 The chain is
slower, and not by a little. On the machines this room was tried on it
took half as long again as the loop, or more.

So the chain does cost something. But read the line cargo printed before
it ran your program:

```text
Finished `dev` profile [unoptimized + debuginfo] target(s) in ...
```

*Unoptimized*. Until now cargo has built your programs in the quickest
way, turning each thing you wrote into instructions just as it stands,
which suits a program you are still changing. It can be asked to take
more trouble:

```text
cargo run --release
```

Then look at the two times.

Both are many times smaller than before. And on the machines this room
was tried on, they are now about the same. Run it again, and once more: sometimes one is a little ahead and
sometimes the other.

## What became of the machinery

The times say the chain's machinery is gone. You can also look for it.

Go back to the desk, where there are two small files, each holding one
of the two functions on its own.

```text
cd ..
cat chain.rs loop.rs
```

(The line `#[no_mangle]` tells the compiler to keep the function under
its plain name, and to keep it even though nothing here calls it.)

`rustc` can be asked to stop before it makes a program and write out the
instructions it would have used, as text. Do that for the chain twice:
once the plain way, and once with `-O`, which is the trouble that
`--release` takes.

```text
rustc --crate-type lib --emit asm -o chain-debug.s chain.rs
rustc --crate-type lib --emit asm -O -o chain-fast.s chain.rs
wc -l chain-debug.s chain-fast.s
```

Some hundreds of lines the plain way. Under a hundred with `-O`.

You do not have to read them to learn something from them. Every function
in such a file is labelled with its name, and the names of Rust's own
functions say what they are for. Count the lines that mention `map`:

```text
grep -c map chain-debug.s chain-fast.s
```

Dozens in the first. None in the second.

The plain way, `map` is really there: a function for making the `map`
step, another for taking an item from it, another that is your closure,
and each one calls the next for every mark. With `-O`, the compiler has
put each of those small functions into the place where it was called,
and then tidied what was left. No `map` remains, and no closure. What
remains is one function with a loop in it.

Now the loop, for comparison:

```text
rustc --crate-type lib --emit asm -O -o loop-fast.s loop.rs
wc -l loop-fast.s chain-fast.s
```

About the same length. Open them side by side with `less` if you are
curious. They are not the same line for line, because the compiler came
to them by different roads. They are the same kind of thing.

This is what Rust people mean by saying that iterators are a
**zero-cost abstraction**: you write the sentence, and the compiler
writes the loop.

## A harder job

Do not take the saying further than you have measured it.

Open `race/src/main.rs` with nano and give both functions the harder job
from the iterators page: keep the marks of 60 or more, add 5 to each,
and add them up.

In `by_loop`, the body of the `for` becomes:

```text
        if *mark >= 60 {
            sum += *mark + 5;
        }
```

And `by_chain` becomes:

```text
    marks.iter().filter(|m| **m >= 60).map(|m| *m + 5).sum()
```

Then race them, with the compiler trying its hardest:

```text
cd race
cargo run --release
```

::: vary
<details>
<summary>Are they still the same?</summary>

On the machines this room was tried on, a desk machine and the small
machine a school like this one runs on, they were not. The loop was
four or five times faster than the chain.

Nothing came back. There is still no `filter` function being called and
no closure. Both are single loops. But the compiler found a clever way
to do the loop's work on several marks at once, and did not find it for
the chain, whose loop it had arrived at by a longer road.

On another machine, or with next year's compiler, it may come out the
other way. That is the point.

</details>

<details>
<summary>So which should you write?</summary>

The one that reads best. The difference you just measured was a few
hundredths of a second over twenty million marks. Almost no program
has a loop that matters so much, and a clear program with a slow spot
is easy to speed up, where a fast and tangled one is hard to put right.

When a loop truly does matter, you now know what to do, and it is not
guessing. Build with `--release`, and measure both.

</details>
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- `cargo run` builds quickly and plainly. `cargo run --release` takes
  longer and makes a far faster program. Never judge speed without it.
- In a release build the steps of a chain and its closures are put in
  place and melt away. What is left is a loop.
- Usually that loop is as quick as one written by hand. Not always.
- Write what reads best, and when speed matters, measure.

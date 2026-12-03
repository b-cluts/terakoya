+++
title = "What a panic does on its way out"
summary = "A panicking program does not simply stop. It walks back up through every function it was in, tidying as it goes."
+++

A panic stops the program, and prints why. That much you have seen. But
between the trouble and the end, a good deal happens, and it happens in
an order you can watch.

## Something to watch

To see it, we need values that speak when they are thrown away. Rust lets
a kind say what should happen at that moment, with a trait called `Drop`.

<!-- prints: ^writing\nputting away the fine brush\nputting away the broad brush\n$ -->
```rust-cell
struct Brush {
    name: String,
}

impl Drop for Brush {
    fn drop(&mut self) {
        println!("putting away the {} brush", self.name);
    }
}

fn main() {
    let broad = Brush { name: String::from("broad") };
    let fine = Brush { name: String::from("fine") };
    println!("writing");
}
```

Nobody called `drop`. Rust called it, at the closing brace of `main`,
where the two brushes went out of use. And it put them away in the
opposite order to their making: the last made is the first away.

Every `String` and `Vec` you have used has a `drop` of its own. It is
what hands their boxes back to the heap.

## Now a panic

Here one function is called from another, each with a brush of its own.
The second call asks for an item that the list does not have.

<!-- fails: ^line 1: 85\nputting away the fine brush\nPANIC: .*\nindex out of bounds.*\nputting away the fine brush\nputting away the broad brush\n$ -->
```rust-cell
struct Brush {
    name: String,
}

impl Drop for Brush {
    fn drop(&mut self) {
        println!("putting away the {} brush", self.name);
    }
}

fn write_line(n: usize) {
    let fine = Brush { name: String::from("fine") };
    let marks = vec![70, 85, 90];
    println!("line {}: {}", n, marks[n]);
}

fn main() {
    std::panic::set_hook(Box::new(|trouble| println!("PANIC: {}", trouble)));
    let broad = Brush { name: String::from("broad") };
    write_line(1);
    write_line(7);
    println!("finished");
}
```

The first line of `main` is new. A panic's message is ordinarily sent to
the place for complaints, apart from what the program prints, and this
page would show it after everything else. That line asks for it to be
printed among the program's own lines, so that you can see when it came.

Read what was printed against the program, slowly.

1. `line 1: 85`, and the fine brush is put away. That is the first call,
   ending in the ordinary way.
2. The panic, in the second call: *index out of bounds*, with the line it
   happened on.
3. Then *putting away the fine brush*. The second call never printed its
   line and never reached its closing brace, and its brush was put away
   all the same.
4. Then *putting away the broad brush*. That one belongs to `main`.
5. `finished` was never printed.

So a panic is not the program being switched off. The panic leaves the
function it happened in, then the function that called that one, and so
on up to `main`, and on the way out of each it drops what that function
owned, exactly as the closing brace would have. This walk is called
**unwinding**. The heap is handed back and the brushes are put away. What
is skipped is everything those functions had still to do.

The page on the stack showed a shelf for each call, the newest on top.
Unwinding takes them off from the top, one at a time.

## Where it stops

The walk goes up until there is nothing above. In a program with one line
of work, that is `main`, and the program ends.

A program can have several lines of work going at once, each called a
**thread**, each with a stack of its own. A panic unwinds the stack it is
on, and no other.

<!-- prints: ^PANIC: .*\nindex out of bounds.*\nthe worker panicked, and main carries on\nfinished\n$ -->
```rust-cell
use std::thread;

fn main() {
    std::panic::set_hook(Box::new(|trouble| println!("PANIC: {}", trouble)));
    let worker = thread::spawn(|| {
        let marks: Vec<i32> = Vec::new();
        marks[0]
    });

    match worker.join() {
        Ok(mark) => println!("the worker handed back {}", mark),
        Err(_) => println!("the worker panicked, and main carries on"),
    }
    println!("finished");
}
```

`thread::spawn` starts the closure on a thread of its own. `join` waits
for it, and hands back a `Result`: `Ok` with what the closure gave, or
`Err` if it panicked.

The panic's message is printed, and then `main` goes on and finishes. The
worker's stack was unwound to its top, and that was the end of the
worker. This is how a program that serves many people at once can lose
one piece of work to a mistake and keep serving the rest.

::: oku overflow
A panic leaves tidily. What about a program whose stack runs out of room?
:::

## What the caller is told

A program that ends by panic tells whoever started it that it failed. In
the terminal of the cargo pages, run a program that panics, and then ask
the shell for its exit status:

```text
cargo run
echo $?
```

The answer is 101, which is the number Rust uses for "ended by a panic".
A script that ran your program can test for it, as the shell path's page
on status showed.

## Panic or Result?

Both say that something went wrong. They are for different things.

A `Result` is for trouble that the caller can do something about: the
file is not there, the text is not a number. It is handed back, and the
caller must answer for it.

A panic is for a mistake in the program itself: an index past the end, a
promise broken. Nobody above can sensibly mend it, so the right thing is
to stop, tidy up, and say where. Unwinding is what makes that stop a
clean one.

## <span lang="ja">心得</span> kokoroe · to carry with you

- Values are dropped where they go out of use, the last made first. A
  kind can say what its dropping does with `Drop`.
- A panic **unwinds**: it leaves each function in turn, dropping what
  that function owned, and skipping what it had still to do.
- A panic unwinds one thread. `join` reports it to the others as an
  `Err`.
- A program ended by a panic exits with status 101.
- `Result` for trouble the caller can answer. A panic for a mistake in
  the program.

+++
title = "A project of your own"
summary = "Leaving the page's boxes for a real terminal: cargo makes a project, builds it, and runs it."
+++

Every Rust program you have written so far lived in a box on a page.
You pressed Run, and somewhere out of sight a compiler was started and
its answer brought back. Nobody writes Rust that way for long. From
this page to the end of the path you work as the dojo does: at a real
terminal, with your program in files of its own, and a tool named
**cargo** to look after them.

Cargo comes with Rust. It makes new projects, builds them, runs them,
tests them, and more, and nearly everybody who writes Rust drives the
compiler through it and seldom calls the compiler by name.

The terminal below is a machine of your own, as on the shell and jj
paths. If you have not walked the shell path, the desk subject of the
first path is enough to follow along: `cd`, `ls` and `cat` are the
commands you will need, and `nano` to edit a file.

## A new project

::: tehon
Open the terminal, and have cargo make a project called `marks`:

```text
cargo new marks
```

It answers that it has created a *binary (application) package*: a
project that builds into a program you can run. It made a folder. Go
in and look round:

```text
cd marks
ls
cat Cargo.toml
cat src/main.rs
```

Two things matter.

- **`Cargo.toml`** describes the project: its name, its version, and
  which edition of the Rust language it is written in. The section
  `[dependencies]` is where other people's libraries would be listed.
  It is empty, and will stay empty on this path.
- **`src/main.rs`** is the program. The folder `src` holds the source,
  and `main.rs` is where `fn main` lives. Cargo has written the smallest
  program there is, so that a new project builds from its first moment.
:::

<tera-term name="sabi-cargo"></tera-term>

## Build and run

::: copy
Make the project as the model did, and go into its folder. Then:

```text
cargo run
```

Three lines of cargo's own, and then the program's. *Compiling* is the
compiler at work. *Finished* says the build is done. *Running* names
the program that was built, and after it comes what the program
printed: `Hello, world!`

Look again at what is in the folder:

```text
ls
```

There is a new folder, `target`. It holds everything cargo builds,
and the program itself is `target/debug/marks`. You never need to look
inside. You may remove the whole folder at any time, and cargo will
build it again.

Now make the program yours. Open it in the editor:

```text
nano src/main.rs
```

Replace what is there with this, then Ctrl+O and Enter to save, and
Ctrl+X to leave:

```text
fn main() {
    let marks = vec![70, 85, 90];
    let mut total = 0;
    for mark in &marks {
        total += mark;
    }
    println!("The total is {}.", total);
}
```

And run it:

```text
cargo run
```

Cargo sees that the file has changed, compiles it afresh, and runs it.
Run it once more without changing anything. This time there is no
*Compiling* line. Cargo builds only what has changed.
:::

## Asking without building

Most of the time, while you are writing, you do not want the program
run. You want to know whether the compiler will accept it.

```text
cargo check
```

`cargo check` does all of the compiler's examining and none of the
building, so it answers sooner. On a project this small you will not
feel the difference. On a large one it is the difference between
waiting and not waiting, and it is the command people run most.

The compiler's messages are the ones you learned to read on the first
page of this path, with one change: where the boxes said `main.rs`,
the place is now given as `src/main.rs:2:9`, the path of the file from
the project's folder.

::: vary
Take the `mut` out of `let mut total`, save, and run `cargo check`.
Read the message as you learned to: the kind of fault, the place, the
marks, the help. Then put the `mut` back, and check again until cargo
has nothing to say.

<details>
<summary>What is the difference between <code>cargo build</code> and <code>cargo run</code>?</summary>

`cargo build` compiles the program and stops. `cargo run` does the
same, and then starts it. After a build you can start the program
yourself, by its path, as you would any program:
`./target/debug/marks`.

So there are three, each doing a little more than the last: `check`
examines, `build` also makes the program, and `run` also starts it.

</details>

<details>
<summary>Cargo also made a file called <code>Cargo.lock</code>, the first time you built. What is it for?</summary>

It records the exact version of every library the project was built
with, so that the next person to build it gets the same ones. This
project uses no libraries, so there is little in it. Leave it alone.
Cargo writes it, and you never edit it by hand.

</details>
:::

::: oku chain-cost
Is a chain slower than the loop it replaces? Measure it, here in the terminal.
:::

::: master
Check often. After every few lines, not after every fifty. A message
about the line you have just written is easy to understand, because you
still know what you meant by it. Twenty messages at once about an
afternoon's work are a different matter. People who write Rust well
keep the compiler beside them as they go, and treat `cargo check` as
part of typing.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- **cargo** is the tool that looks after a Rust project. `cargo new
  name` makes one.
- `Cargo.toml` describes the project. `src/main.rs` is the program.
- `cargo check` asks whether it would compile. `cargo build` makes the
  program. `cargo run` makes it and runs it.
- What cargo builds goes in `target`. The program is
  `target/debug/name`.
- Cargo builds again only what has changed.
- Check often, a few lines at a time.

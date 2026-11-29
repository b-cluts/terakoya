+++
title = "Writing the machine's instructions yourself"
summary = "Setting aside the compiler for a line or two and saying exactly what the processor is to do."
+++

In the room about what a shelf is made of, you read the instructions the
compiler wrote.
Here you write some. Rust lets you put a few lines of the machine's own
instructions in the middle of a program, and it will use exactly those,
unchanged.

This is the deepest room so far, and the least needed. Hardly any
programmer does this in an ordinary year. It is here because it is a fine
way to find out that the instructions are real.

## Doubling, by hand

On the stack page, and in that room, `double` was compiled to an
instruction that slides every bead one column left. Here that instruction is
written out by hand.

<!-- prints: ^42\n(x86_64|aarch64)\n$ -->
```rust-cell
use std::arch::asm;

fn double(n: u64) -> u64 {
    let result: u64;
    unsafe {
        #[cfg(target_arch = "x86_64")]
        asm!(
            "mov {r}, {n}",
            "shl {r}, 1",
            n = in(reg) n,
            r = out(reg) result,
        );

        #[cfg(target_arch = "aarch64")]
        asm!(
            "lsl {r}, {n}, #1",
            n = in(reg) n,
            r = out(reg) result,
        );
    }
    return result;
}

fn main() {
    println!("{}", double(21));
    println!("{}", std::env::consts::ARCH);
}
```

There is a good deal here that is new. Take it a piece at a time.

**`asm!`** holds the instructions, each one as a piece of text. The
compiler does not improve them or check that they make sense. It puts them
in the program as they stand.

**`{n}` and `{r}`** are gaps for registers. You do not choose which
registers. `n = in(reg) n` says: pick a register, put the value of `n` in it
beforehand, and write that register's name wherever `{n}` appears.
`r = out(reg) result` says: pick another, and afterwards put what is in it
into `result`. So the compiler still does the fetching and carrying. The
work in the middle is yours.

**There are two `asm!` blocks**, and only one of them is used. The two
kinds of machine do not share a single instruction, so the program carries
a version for each. `#[cfg(target_arch = "x86_64")]` says "keep the next
thing only when compiling for that kind of machine". The second line the
program prints tells you which kind it was compiled for, and so which block
ran.

On x86-64 it takes two instructions: copy, then shift. On arm64 one
instruction does both, because there an instruction may put its answer in a
different register from the one it read.

**`unsafe`** is a word you have not needed until now. Rust checks a great
deal on your behalf: types, borrowing, the places in a row. It cannot check
instructions written by hand. `unsafe` is how you tell Rust that you know
that, and that you answer for what is inside the braces. Outside them,
everything is checked as before.

Now change it. Make the function multiply by eight. One number is all that
has to change, on whichever machine you are on.

## Asking the processor a question

Instructions written by hand can reach what the language keeps from you.
Here is a function that reads a register directly: the address of the top
of the stack.

<!-- prints: ^(0x[0-9a-f]+\n){4}$ -->
```rust-cell
use std::arch::asm;

fn top_of_stack() -> u64 {
    let top: u64;
    unsafe {
        #[cfg(target_arch = "x86_64")]
        asm!("mov {t}, rsp", t = out(reg) top);

        #[cfg(target_arch = "aarch64")]
        asm!("mov {t}, sp", t = out(reg) top);
    }
    return top;
}

fn deeper(calls: u32) {
    println!("{:#x}", top_of_stack());
    if calls > 1 {
        deeper(calls - 1);
    }
}

fn main() {
    deeper(4);
}
```

It prints four addresses, one for each call of `deeper`, each call inside
the one before.

Read them from the top. They get **smaller**. You were told the stack grows
downward, and here it is, on the machine in front of you. Take one address
from the one above it, in hex, and you have the size of one shelf of
`deeper`.

Run it again. The addresses have very likely changed, though the distances
between them have not. The system puts the stack in a different place on
each run, on purpose, to make life harder for anyone trying the trick in
the overflow room.

## When this is really done

Rarely, and for a few particular reasons.

- **To use an instruction the compiler does not know how to reach.**
  Processors keep gaining special instructions, for scrambling secrets or
  for counting time very finely, and sometimes the only way to one is to
  write it.
- **In the first moments of a machine's life.** When a machine is switched
  on there is no stack yet. Somebody has to set one up before any function
  can be called, and that cannot be written in a language whose every
  function needs a stack.
- **When every step must take the same time.** Programs that guard secrets
  must not let slip, by how long they take, what the secret was. A compiler
  may rearrange a careful program into a careless one, and hand-written
  instructions stay as they were put.

For everything else the compiler writes better instructions than a person
does, and it writes them for every kind of machine at once. The skill worth
having is the other one: **reading** them.

## And Python?

Python has no way to do this, and that follows from what Python is. Your
Python is carried out by the interpreter, a step at a time. There is no
moment at which your program is the processor's own instructions, and so
nowhere to put some of yours.

One curious thing, since you have come this far. The Python on these pages
runs inside your browser, on a machine that does not exist. The interpreter
was compiled for a made-up processor, with instructions of its own, which
every browser knows how to carry out. That is how the same Python runs in
any browser on any real machine.

## <span lang="ja">心得</span> kokoroe · to carry with you

- A language can let you write the processor's instructions directly. Rust
  does, inside `asm!` and `unsafe`.
- Such lines belong to one kind of machine. A program that is to run on two
  kinds needs them written twice.
- It is seldom the right thing to do. Reading the instructions is the
  useful skill.

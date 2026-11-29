+++
title = "What a shelf is really made of"
summary = "The stack as the machine has it: what is put down for a call, and in what order."
+++

On the stack page a call got a shelf, and the shelf was a drawing. This room
is about what is there in the machine, which has no shelves. It has
[a long row of boxes](../shelves/rows.html), and that is all it has.

So the stack is boxes too: one stretch of the row, set aside for the purpose
when the program starts. And the pile of shelves is kept with a single
number, the address of the top. You were told that much already. Here you can
watch it happen.

## Three things you need first

**Registers.** The processor has a few boxes of its own, inside it, apart
from the long row. They are called registers. There are only a few dozen,
each has a name instead of an address, and they are much the quickest boxes
there are. A machine does its work in registers and keeps in memory what
will not fit.

**Instructions.** The machine does not run the program you wrote. Your
program is first turned into the machine's own instructions, which are very
small: copy this register to that one, add these two, jump to that address.
Written out so that people can read them, they look like `mov eax, edi`.
This is called **assembly**. You do not need to learn it here. Each line will
be explained as it comes.

**What a call has to remember.** When `main` calls `double`, the machine
jumps away to another part of the program. To get back it must have kept
**the way back**: the address of the instruction after the call. Everything
else on a shelf is there for convenience. The way back is the one thing a
call cannot do without.

## The program

It is the one from the stack page, in Rust. Rust is turned into the
machine's instructions before it runs, so there is something to look at.
(Python goes about it differently. That is at the end.)

```rust
fn double(n: i32) -> i32 {
    let result = n * 2;
    return result;
}

fn main() {
    let answer = double(4);
    println!("{}", answer);
}
```

Below is what the Rust compiler really wrote for it, with nothing tidied
away. The lines that do the printing are left out, since they are long and
are not about this call.

There is one more thing to settle before you step through it. Does every
machine do this the same way? No. The idea is always the same: a stretch of
boxes, a top, last on and first off. The details belong to the kind of
processor, and there are two kinds you are likely to meet.

## On a desk machine or a laptop

Most desk machines and laptops have a processor of the kind called
**x86-64**. The addresses here are shortened to their last three hex digits,
and they will be different every time a program runs.

Newest is drawn on top, as before. The registers to watch are `rsp`, which is
the address of the top of the stack, and `rbp`, which a function uses as a
bookmark for where its own boxes are.

<tera-trace name="frame.x86-64"></tera-trace>

## On a Raspberry Pi or a phone

Phones, the Raspberry Pi and many newer laptops have a processor of the kind
called **arm64**. It is the same program and the same compiler. Here the top
of the stack is `sp`, the bookmark is `x29`, and there is a register with no
twin on the other machine: `x30`, which holds the way back.

<tera-trace name="frame.arm64"></tera-trace>

## What was the same, and what was not

Go to the last step of each and compare the two stacks. They are box for box
alike: 48 boxes for `main`, with `answer` the same distance below the
bookmark, then a bookmark, then a way back. Two machines designed by different people, years
apart, ended in the same place.

How they got there differed.

| | x86-64 | arm64 |
|---|---|---|
| The way back is put | on the stack, by the `call` itself | in a register, `x30` |
| Who writes it on the stack | the caller, always | the function that was called, if it needs to |
| Room for a shelf is made | a push at a time, then one subtraction | all at once |
| The first argument travels in | `edi` | `w0` |
| Arguments that go in registers | six (on Linux) | eight |
| The answer comes back in | `eax` | `w0` |

And some things that are true of both:

- **The stack grows downward.** A new shelf has smaller addresses than the
  one before it. The top of the stack is its lowest address. It is drawn
  with the newest on top all the same, here and nearly everywhere.
- **A shelf is made by moving one number.** Nothing is searched for and
  nothing is cleared.
- **Nothing is wiped when a shelf goes.** The boxes keep what they held until
  something writes over them. This is why Rust will not let you use a name
  before it has been given a value: the box is there, and it holds whatever
  the last call left in it.
- **Arguments mostly do not go on the stack.** They go in registers. Only
  when a function has more arguments than there are registers for them do
  the rest go on the stack.
- **Names are gone.** `answer` is "four boxes at such a distance from the
  bookmark". `n` and `result` were never in memory at all.

The rules a kind of machine keeps to (which register carries what, who saves
what, which way the stack grows) are called its **calling convention**.
Every program on a machine has to keep the same one, or a function compiled
by one person could not call a function compiled by another.

## Two honest notes

**Older pictures show more on the stack.** An older kind of desk machine,
with fewer registers, pushed every argument onto the stack, last one first.
Many books still draw a stack that way. It was true of those machines and it
is not true of these.

**A compiler asked to hurry does less than this.** What you stepped through
is the compiler writing everything out plainly. Asked to make the program
fast, it would see that `double` is tiny and put its work straight into
`main`, with no call and no shelf at all. The stack on the stack page is
what your program *means*. The compiler is free to do less, so long as
nobody can tell.

**The compiler was asked for two things it does not do by itself.** It was
told to keep the bookmark in every function, where left alone it often does
without one. And it was told to leave out a check it normally adds while a
program is being written: whether `n * 2` has grown too big for its beads.
With the check in, `double` has a few more lines and a second way out. So
if you ever look at what the compiler writes for this program in the
ordinary way, it will be a little longer than what is here. One line of the
Raspberry Pi's `main` is also left out along with the printing, since it
belongs to the printing and happens to sit between two lines shown.

::: oku by-hand
Can you write the machine's instructions yourself?
:::

## And Python?

Python is not turned into the machine's instructions beforehand. A program
called the **interpreter** reads your Python and does what it says, a step
at a time.

So when a Python function is called, there is a frame for it, exactly as the
stack page drew it: it holds the function's names and remembers where to go
back to. But that frame is not on the machine's stack. The interpreter
keeps Python's frames in a stretch of memory it sets aside for them, and
keeps track itself of which frame is on top. It is last on and first off
because the interpreter makes it so.

Underneath, the interpreter is itself a program made of the machine's
instructions, with a stack like the ones above. So a Python program has
both: the frames you can see, kept by the interpreter, and beneath them the
interpreter's own.

## <span lang="ja">心得</span> kokoroe · to carry with you

Nothing here is needed for the pages ahead. If you keep anything, keep this:

- The stack is ordinary memory, and one register holds the address of its top.
- A call must keep the way back. One kind of machine pushes it; another
  holds it in a register until it has to be written down.
- The stack grows downward, and nothing is wiped when a shelf goes.
- The details are a **calling convention**, and they differ between kinds of
  machine. The idea does not.

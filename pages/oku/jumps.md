+++
title = "What a loop is made of"
summary = "The machine has no if and no while. It has a comparison and a jump, and everything is built from those."
+++

You have written `if` and `while`, and the machine did as it was told. But
the machine's own instructions have no `if` in them and no `while`. This
room shows what they have in their place.

## Two instructions

A processor carries out its instructions one after another, in the order
they lie in memory. It keeps one register for the address of the next
instruction, and after each one it moves that register along.

A **jump** is an instruction that puts a different address in that
register. The next instruction is then taken from somewhere else. That is
all a jump is.

Some jumps are taken always. Others are taken only if the last
**comparison** came out a certain way: jump if equal, jump if less, and so
on. If it came out the other way, the jump does nothing and the machine
carries on to the next line.

Those two are enough.

- An `if` is a comparison and a jump **forward**, over the lines that are
  to be skipped.
- A `while` is the same, with one more jump at the end of the body that
  goes **back** to the question.

## Watch one

Here is a small function that adds up the whole numbers from 1 to `n`.

```rust
fn total(n: i32) -> i32 {
    let mut sum = 0;
    let mut i = 1;
    while i <= n {
        sum = sum + i;
        i = i + 1;
    }
    return sum;
}
```

Below are the instructions the Rust compiler wrote for it on a desk machine
(the kind of processor called x86-64), and `total(2)` to step through. Two
honest notes first. The compiler was asked to write everything out plainly
and to leave out its usual checks for a number growing too big, so that the
loop is not buried. And its own names for the two places, `.LBB31_1` and
`.LBB31_3`, are changed here to `again` and `body`.

`dword ptr [rsp - 8]` is how this machine writes "the four boxes that begin
eight below the top of the stack". There are three such places, and the
walk calls them by the names they had in the program.

<tera-trace name="loop.x86-64"></tera-trace>

Go through it twice. The second time, before each `jle`, say whether the
jump will be taken.

## What to notice

**The body comes after the way out.** In your program the body of the loop
sits between the question and the end. In the instructions the compiler put
the leaving first (`mov`, `ret`) and the body below it. The order on the
page does not matter to a machine that jumps. Compilers move things about
freely, and when asked to make a program fast they move them a great deal
more.

**One line of yours is several of the machine's.** `sum = sum + i;` was
three instructions: fetch, add, put back.

**The names are gone.** `sum` is a place, eight boxes below the top of the
stack.

**A loop with no end** is easy to see now. It is a jump back with no jump
out, or with a question that never comes out the other way.

## On the other kind of machine

On a Raspberry Pi or a phone (arm64) the same function comes out in other
words, and the shape is the same. This is the part that asks the question:

```text
again:
    ldr   w9, [sp, #4]         fetch n
    ldr   w8, [sp, #12]        fetch i
    subs  w8, w8, w9           compare them, by taking one from the other
    b.le  body                 jump if less or equal
```

and the body ends with `b again`, a jump back with no question asked.
There `b` stands for *branch*, which is that maker's word for a jump.

## Python has jumps too

Python is not turned into the processor's instructions. But it is turned
into instructions of a kind: small steps for the interpreter to carry out,
one after another. And Python will show them to you.

<!-- prints: POP_JUMP_IF_FALSE[\s\S]*JUMP_BACKWARD -->
```python-cell
import dis

def total(n):
    sum = 0
    i = 1
    while i <= n:
        sum = sum + i
        i = i + 1
    return sum

dis.dis(total)
```

The numbers down the left are the lines of your program. Read down the
steps and find two of them: one with `JUMP_IF_FALSE` in its name, which
leaves the loop when the question fails, and `JUMP_BACKWARD`, at the end of
the body. It is the same shape again: a question with a jump out, and a jump
back.

Now change the `while` into an `if` (it will run the body once at most) and
run it again. Which of the two jumps has gone?

## <span lang="ja">心得</span> kokoroe · to carry with you

- The machine has a comparison and a jump. `if`, `else`, `while` and `for`
  are all built from them.
- A decision is a jump that is taken or not.
- A loop is a jump backward.

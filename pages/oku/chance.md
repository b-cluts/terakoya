+++
title = "Where chance comes from"
summary = "A machine only follows rules. So how does it roll a die?"
+++

Everything on the path so far has been a machine doing exactly what it was
told. The same program gives the same answer every time, and that has been
the whole point. Then how does a game shuffle cards, or a program pick a
number you cannot guess?

For the most part it does not. It cheats, and the cheat is worth seeing.

## Numbers that only look wild

Take a number. Multiply it by something large, add something, and keep
only the remainder after dividing by something else. The answer looks
nothing like what you started with. Now do the same to the answer, and
again to that.

<!-- prints: ^1103527590\n377401575\n662824084\n1147902781\n2035015474\n$ -->
```python-cell
seed = 1

for turn in range(5):
    seed = (seed * 1103515245 + 12345) % 2147483648
    print(seed)
```

Nobody could guess the next one by looking. And yet there is no chance in
it anywhere. Run it again: the same five numbers. Run it tomorrow, or on
another machine, and they will be the same.

Here it is in Rust, to prove the point.

<!-- prints: ^1103527590\n377401575\n662824084\n1147902781\n2035015474\n$ -->
```rust-cell
fn main() {
    let mut seed: u64 = 1;

    for turn in 0..5 {
        seed = (seed * 1103515245 + 12345) % 2147483648;
        println!("{}", seed);
    }
}
```

A different language, and the same five numbers. A recipe like this is
called a **pseudo-random** generator: *pseudo* means it only looks the
part. The number it starts from is called the **seed**. Change the seed to
2 and the whole run is different. Put it back to 1 and you have the first
run again.

## Rolling a die with it

To turn those great numbers into a die, take the remainder after dividing
by six, which is 0 to 5, and add one.

Before you do, look at something. Ask only whether each number is odd or
even.

<!-- prints: ^\[0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1\]\n$ -->
```python-cell
seed = 1
ends = []

for turn in range(12):
    seed = (seed * 1103515245 + 12345) % 2147483648
    ends.append(seed % 2)

print(ends)
```

Even, odd, even, odd, without fail. The numbers looked wild, and their
last bead is as tame as a clock. A coin tossed with this would come up
heads, tails, heads, tails for ever.

This recipe is a famous old one, and that is its famous fault: its
right-hand beads are poor and its left-hand beads are good. So a careful
program throws the right-hand beads away before using the number.

<!-- prints: ^\[3, 5, 4, 2, 2, 6, 1, 4, 1, 1, 2, 6\]\n$ -->
```python-cell
seed = 1
rolls = []

for turn in range(12):
    seed = (seed * 1103515245 + 12345) % 2147483648
    rolls.append(seed // 65536 % 6 + 1)

print(rolls)
```

That is a passable die. The recipes in use today are better made, and much
longer, and the idea is the same. Python comes with one, and lets you set
its seed.

<!-- prints: ^\[3, 2, 4, 6, 1\]\n\[3, 2, 4, 6, 1\]\n$ -->
```python-cell
import random

random.seed(7)
print([random.randint(1, 6) for roll in range(5)])

random.seed(7)
print([random.randint(1, 6) for roll in range(5)])
```

The same seed gives the same rolls. That is often exactly what is wanted. A
game that builds a whole world from a seed can build the same world again
for a friend who is given the number. A programmer hunting a fault that
shows up one time in a hundred can make it show up every time.

(Rust does not come with a generator. Its makers left that to be borrowed,
so that a program can choose the recipe that suits it. You have just
written one, so you are not short.)

## Then where does the seed come from?

If you never set a seed, the rolls are different every time you start the
program. So a first number is coming from somewhere, and it cannot come
from a recipe.

It comes from outside. The system the program runs on keeps a store of
things nobody could foretell: the exact instant, to a thousand-millionth of
a second, at which each key was pressed and each message arrived, and on
many machines a part of the processor made to measure the hiss of its own
electricity. It stirs these together and hands a little out to any program
that asks.

<!-- prints: ^[0-9a-f]{8}\n$ -->
```python-cell
import os

print(os.urandom(4).hex())
```

Four bytes from that store, in hex. Run it as often as you like. No seed
will bring these back.

## Two kinds, for two purposes

So there are two things, and it matters which one a program uses.

A **recipe** is quick, and anyone who learns the seed knows every number
that will ever come out of it. For a game, a shuffle or a picture, that is
perfectly good.

**The system's store** cannot be foretold. For anything a stranger must
not be able to guess, a password, a key, the number that proves you are
signed in, it is the only right choice. More than one lock has been picked
because its maker used a recipe, and the seed was the time of day.

## <span lang="ja">心得</span> kokoroe · to carry with you

- Most "random" numbers come from a recipe, and are the same every time
  for the same seed.
- That can be useful: a seed lets you have the same run again.
- Chance that cannot be foretold has to come from outside the program.
  Secrets need that kind.

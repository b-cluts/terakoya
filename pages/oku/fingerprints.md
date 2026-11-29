+++
title = "A fingerprint for a file"
summary = "A short number worked out from any amount of bytes, which changes if a single one of them does."
+++

Suppose you have two files of a million bytes each and want to know whether
they are exactly the same. You could compare them byte by byte. But suppose
one is on your machine and the other is on the far side of the world.

What you want is something short that stands for the whole file: a number
you can work out from its bytes and read down a telephone. If the two
numbers match, the files match. Such a number is called a **hash**, or a
**fingerprint**.

## A first try

If you have not written a program yet, the idea is all here in words, and
the boxes will keep.

The simplest fingerprint is to add up all the bytes, keeping only what fits
in one byte.

<!-- prints: ^143\n143\n$ -->
```python-cell
def fingerprint(text):
    total = 0
    for byte in text.encode():
        total = (total + byte) % 256
    return total

print(fingerprint("listen"))
print(fingerprint("silent"))
```

It is short, and the same text always gives the same number. And it has
failed at once: two different words with one fingerprint. The same letters
in another order add up the same.

That is called a **collision**. Some collisions cannot be helped. There are
only 256 fingerprints here and endlessly many texts, so many texts must
share. What is wrong with this one is that the collisions are *easy to
find*, and likely to happen by accident: swap two letters and nothing
shows.

## A better try

Make the order matter. Before adding each byte, multiply what you have so
far.

<!-- prints: ^3192458695\n3392640085\n$ -->
```python-cell
def fingerprint(text):
    total = 0
    for byte in text.encode():
        total = (total * 31 + byte) % 4294967296
    return total

print(fingerprint("listen"))
print(fingerprint("silent"))
```

Now the two words come out far apart, and there are four thousand million
possible fingerprints where there were 256. The same recipe in Rust gives
the same answer, as it must, since it is only arithmetic.

<!-- prints: ^3192458695\n$ -->
```rust-cell
fn fingerprint(text: &str) -> u64 {
    let mut total: u64 = 0;
    for byte in text.bytes() {
        total = (total * 31 + byte as u64) % 4294967296;
    }
    return total;
}

fn main() {
    println!("{}", fingerprint("listen"));
}
```

Recipes like this one are in use everywhere, for quick jobs inside a
program. Try one more pair with it, though: `hello` and `hellp`. The
fingerprints differ by exactly one. A small change in the text made a small
change in the number, and somebody who wanted to cheat could use that to
steer the number where they liked.

## The real thing

The fingerprints used where it matters are made to behave quite
differently. Python comes with several. This one is called SHA-256.

<!-- prints: ^2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824\nfdd7585e08c4e2afd71dcabdb4636c89d557a3f42db9e2040c8bbd1708aa4ce7\n$ -->
```python-cell
import hashlib

print(hashlib.sha256("hello".encode()).hexdigest())
print(hashlib.sha256("hellp".encode()).hexdigest())
```

One letter was changed, to the next letter of the alphabet. Compare the two
lines. Nothing of the first is left in the second.

Each is 64 hex digits, which is 256 beads, whatever went in: one word, or
every book ever written. Four things are true of a fingerprint of this
kind.

- **The same bytes always give the same fingerprint**, on any machine.
- **The smallest change gives a wholly different one.**
- **It cannot be run backwards.** From the fingerprint there is no way to
  work out the text, short of trying texts until one fits.
- **Nobody can find two texts with the same one.** They must exist, since
  there are more texts than fingerprints. But there are so many
  fingerprints of 256 beads that no machine will stumble on a pair before
  the sun burns out, and no cleverer way is known.

Change the text in the box to your own name and look at its fingerprint.
Nobody could have told you beforehand what it would be, and it will be the
same for as long as there are machines to work it out.

## Where you have already met them

**Is this the file I asked for?** A program fetched from far away often
comes with its fingerprint published beside it. Work out the fingerprint of
what arrived. If one bead went astray on the journey, or somebody put
something else in its place, the two will not match.

**Keeping history.** The tools that keep every version of your work name
each version by a fingerprint of everything in it. That is what the long
strings of letters and digits in such a tool are. Two people with the same
fingerprint have the same history, to the last byte, and no version can be
quietly altered afterwards: its name would change.

**Keeping a secret without keeping it.** A careful service does not store
your password. It stores a fingerprint of it. When you sign in, it takes
the fingerprint of what you typed and compares. Somebody who steals the
list has fingerprints, which cannot be run backwards. (The real thing takes
further care, because people choose passwords that are easy to guess.)

**Finding things quickly.** When Python looks a word up in a dictionary of
a million entries, it does not search. It takes a quick fingerprint of the
word and goes straight to the place that number names.

## <span lang="ja">心得</span> kokoroe · to carry with you

- A fingerprint is a short number worked out from any amount of bytes.
- A good one changes completely when anything changes, cannot be run
  backwards, and is never shared by two things anyone can find.
- It lets you check that bytes are what they should be without having the
  original to compare.

+++
title = "Letters beyond the chart"
summary = "How 寺子屋, é and a thumbs-up fit into bytes, and why the length of a piece of text is a harder question than it looks."
+++

The chart on the letters page has 128 places, and they went to the letters
of one language. This school's own name does not fit in it. Nor does *café*,
nor most of what people write. This room is about how every script in the
world was fitted into bytes without breaking the chart that was already
there.

## One number for every character

The first step was to make a much longer chart: one number for every
character of every script, and for a great many signs and pictures besides.
It is called **Unicode**, and it has room for more than a million.

The first 128 numbers are the old chart, unchanged. `A` is still 65. After
them come the accented letters, Greek, Cyrillic, Arabic, and far along, the
characters of Chinese and Japanese: 寺 is number 23,546.

That settles which number. It does not settle the bytes. A byte holds only
0 to 255, and 23,546 does not fit in one.

## How the bytes are shared out

The simple answer would be to give every character four bytes. It was
tried. It makes every English text four times as long, and no program
written for the old chart can read it.

The answer that won is cleverer, and it is called **UTF-8**. A character
takes one, two, three or four bytes, as it needs, and the leftmost beads of
each byte say what sort of byte it is.

| the byte begins | it is |
|---|---|
| `0` | a whole character by itself: one from the old chart |
| `110` | the first of two bytes |
| `1110` | the first of three |
| `11110` | the first of four |
| `10` | a byte that carries on from the one before |

The beads after those markers hold the character's number, spread across
the bytes.

Take 寺. Its number is 23,546, and it is kept as the three bytes
`E5 AF BA`. The two do not look alike, yet the one is inside the other.
Step through and see it taken out.

<tera-utf8 char="寺"></tera-utf8>

Type into the box and watch it happen. Try `A`, then `é`, then `寺`, and
count the bytes each takes. Look at how each byte begins.

<tera-letters text="aé寺" label="Type something:"></tera-letters>

Three things were won by doing it this way.

- **Old text is already right.** A file of plain English is the same bytes
  as it ever was, because the old chart's bytes all begin with `0`.
- **A program can find its place.** Drop it anywhere in a text and it can
  tell at a glance whether the byte in front of it begins a character or
  carries one on.
- **Nothing is mistaken for something else.** No byte of a long character
  ever looks like a plain letter.

Nearly everything written for a machine today is kept this way.

## How long is a piece of text?

If you have not written a program yet, this part will keep until you have.

Here is a question that sounds too simple to ask. How long is 日本, the
name of Japan? Two characters, anyone would say. Ask both languages.

<!-- prints: ^2\n6\n$ -->
```python-cell
word = "日本"
print(len(word))
print(len(word.encode()))
```

<!-- prints: ^6\n2\n$ -->
```rust-cell
fn main() {
    let word = "日本";
    println!("{}", word.len());
    println!("{}", word.chars().count());
}
```

Both know both answers, and they disagree about which is *the* length.
Python's `len` counts characters and says two. Rust's `len` counts bytes
and says six. Neither is wrong. They were asked different questions, and
"how long" did not say which.

Rust is careful about this to the point of stubbornness. Ask it for the
first **byte** of that word as though it were text, and it stops the
program, because one third of a character is not text.

<!-- fails: is not a char boundary -->
```rust-cell
fn main() {
    let word = "日本";
    println!("{}", &word[0..1]);
}
```

Read what it says. It tells you which character you cut through and where
its bytes lie. Change `0..1` to `0..3` and it will give you 日.

## It is harder still

Even "characters" is not the end of it. Some things that look like one
letter are made of two numbers: a plain letter, followed by a mark that
says "put an accent on the one before".

<!-- prints: ^1\n2\n$ -->
```python-cell
one = "é"   # one number: 233, an e with its accent already on
two = "é"   # two numbers: 101, a plain e, then 769, the accent

print(len(one))
print(len(two))
```

Both of those are é on the screen. One is a single character and the other
is an `e` followed by an accent. Print them and you will not be able to
tell them apart, and yet `one == two` is false. Try it.

So "how long is this text" has at least three honest answers: how many
bytes, how many numbers from the chart, and how many letters a reader sees.
Programs that cut text to fit a space, or count the letters in a name, have
to know which one they mean. A great many have got it wrong.

## <span lang="ja">心得</span> kokoroe · to carry with you

- Unicode gives every character a number. UTF-8 is how those numbers are
  kept in bytes: one to four bytes each, with the old chart unchanged.
- The length of a text in bytes and in characters are different numbers.
  Python counts characters and Rust counts bytes.
- What looks like one letter may be more than one character.

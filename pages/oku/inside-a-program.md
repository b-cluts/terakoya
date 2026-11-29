+++
title = "What is inside a program"
summary = "A compiled program is a file of bytes. Open one up and read what you can."
+++

At the desk you had two files: the text you wrote, and the program the
compiler made from it. The first you can read. This room is about the
second. It is a file like any other, a row of bytes, and nothing stops a
program from opening one and looking.

So here is a program that opens **itself**.

<!-- prints: ^this program is \d+ bytes long\nit begins: 7F 45 4C 46\nit was made for: (x86-64|arm64)\nthe message is at byte \d+\n$ -->
```rust-cell
use std::fs;

fn main() {
    let message = "a note left in the program";

    let path = std::env::current_exe().unwrap();
    let bytes = fs::read(&path).unwrap();

    println!("this program is {} bytes long", bytes.len());

    print!("it begins:");
    for byte in &bytes[0..4] {
        print!(" {:02X}", byte);
    }
    println!();

    let kind = match bytes[18] {
        0x3E => "x86-64",
        0xB7 => "arm64",
        _ => "another kind of machine",
    };
    println!("it was made for: {}", kind);

    let wanted = message.as_bytes();
    for place in 0..bytes.len() - wanted.len() {
        if &bytes[place..place + wanted.len()] == wanted {
            println!("the message is at byte {}", place);
        }
    }
}
```

It uses a few things the path has not taught, and you need not follow every
line. `current_exe` asks the system where this program's own file is,
`fs::read` reads the whole file into a row of bytes, and `match` is an `if`
with several branches. Run it, and then take its four answers one at a
time.

## It is enormous

The program you wrote is about thirty lines. The file is millions of bytes
long.

Very little of that is yours. To print a number, a program needs the
instructions for turning beads into digits. To read a file it needs the
instructions for asking the system. The compiler puts all of that in,
together with a long list of names kept so that a programmer can find their
way about when something goes wrong. Your own thirty lines became a few
hundred bytes somewhere in the middle.

## It begins `7F 45 4C 46`

Look the last three up on the letters page: `45` is `E`, `4C` is `L`, `46`
is `F`. The file begins by saying what kind of file it is. **ELF** is the
name of the layout that Linux uses for programs.

The system reads these four bytes before anything else. If they are not
there, it will not try to run the file.

After them comes a short table of contents, which says where in the file
each part is to be found. The main parts are these.

| part | what is in it |
|---|---|
| the instructions | the machine's own instructions: `main`, your functions, and everything borrowed |
| the fixed values | things that never change, such as the text of every message the program can print |
| the names | which function is where, for the use of programmers and their tools |

The stack and the heap are **not** in the file. They are made fresh each
time the program is started.

## It was made for one kind of machine

Byte 18 of the table of contents says which kind of processor the
instructions are for. The program read it and told you.

This is why a program built on a desk machine will not run on a Raspberry
Pi. It is the right kind of file with the wrong instructions in it. The
text you wrote would do for either. The compiled program will not.

## Your message is in there, as you wrote it

The program searched its own bytes for the text of `message` and found it.
Text in a compiled program is not hidden or scrambled. It lies in the fixed
values exactly as you typed it, in ASCII, a letter to a byte.

Change the message and run the program again. The place moves a little, or
not at all. Then make the message much longer and see what happens to the
length of the file.

There is a lesson in this for later. Whatever you write into a program,
anyone holding the program can read: a message, a name, a password. People
have learned that the hard way.

## And Python?

A Python program is never made into a file like this. The text you wrote
*is* the program, and what runs is the interpreter, which is itself a large
compiled program of the kind above.

But the interpreter does not work from your text directly. First it turns
the text into a row of small steps for itself. You can ask to see that row.

<!-- prints: ^\d+ bytes\n[0-9A-F ]+\n\('hello', None\)\n\('print',\)\n$ -->
```python-cell
text = "print('hello')\n"
steps = compile(text, "hello.py", "exec")

print(len(steps.co_code), "bytes")
print(steps.co_code.hex(" ").upper())
print(steps.co_consts)
print(steps.co_names)
```

The second line it prints is the whole program, as the interpreter will
carry it out. Below it are the fixed values the program uses and the names
it mentions, kept apart from the steps, much as they were in the compiled
file.

These steps are for the interpreter and not for the processor, so they are
the same on every kind of machine. That is the trade the two languages
make. Rust does the turning once, beforehand, for one kind of machine, and
the result runs fast. Python does it every time, wherever it is, and the
result runs anywhere.

## <span lang="ja">心得</span> kokoroe · to carry with you

- A compiled program is a file of bytes: instructions, fixed values, and a
  table of contents saying where each is.
- It is made for one kind of processor and will not run on another.
- Text in a program can be read by anyone who has the program.

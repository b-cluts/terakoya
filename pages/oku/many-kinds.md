+++
title = "How one function serves many kinds"
summary = "A function that takes any kind with a trait is really several functions, one for each kind. There is another way, with one function and a table."
+++

On the traits page you wrote `announce` once, and it worked for a
`Student` and for a `Poem`. But the machine's instructions are exact
about where everything is. A `Student`'s `summary` and a `Poem`'s
`summary` are different instructions at different addresses. How can one
`announce` call both?

It cannot, and it does not.

## One for each

First, a longer way of writing what you already know. These two lines
mean the same:

```text
fn announce(item: &impl Summary)
fn announce<T: Summary>(item: &T)
```

The second gives the kind a name, `T`, and says that `T` may be any kind
with `Summary`. Having a name for it lets the function ask what it is.

<!-- prints: \(I am the copy for \S*Student\)\n.*\(I am the copy for \S*Poem\)\n$ -->
```rust-cell
trait Summary {
    fn summary(&self) -> String;
}

struct Student {
    name: String,
}

struct Poem {
    first_line: String,
}

impl Summary for Student {
    fn summary(&self) -> String {
        format!("the student {}", self.name)
    }
}

impl Summary for Poem {
    fn summary(&self) -> String {
        format!("the poem \"{}\"", self.first_line)
    }
}

fn announce<T: Summary>(item: &T) {
    println!("Next: {}. (I am the copy for {})", item.summary(), std::any::type_name::<T>());
}

fn main() {
    let hana = Student { name: String::from("Hana") };
    let pond = Poem { first_line: String::from("an old pond") };
    announce(&hana);
    announce(&pond);
}
```

The words "the copy" are meant exactly. When the compiler meets
`announce(&hana)`, it writes out a whole `announce` with `Student` in the
place of `T`, and in that one the call to `summary` goes straight to the
`Student`'s. When it meets `announce(&pond)`, it writes out another, for
`Poem`. You wrote one function. The program holds two.

They can be found. A function has an address, like everything else in
memory, and Rust will tell you the address of each copy.

<!-- prints: ^0x[0-9a-f]+\n0x[0-9a-f]+\n(true|false)\n$ -->
```rust-cell
trait Summary {
    fn summary(&self) -> String;
}

struct Student {
    name: String,
}

struct Poem {
    first_line: String,
}

impl Summary for Student {
    fn summary(&self) -> String {
        format!("the student {}", self.name)
    }
}

impl Summary for Poem {
    fn summary(&self) -> String {
        format!("the poem \"{}\"", self.first_line)
    }
}

fn announce<T: Summary>(item: &T) {
    println!("Next: {}.", item.summary());
}

fn main() {
    let for_students = announce::<Student> as fn(&Student);
    let for_poems = announce::<Poem> as fn(&Poem);

    println!("{:p}", for_students);
    println!("{:p}", for_poems);
    println!("{}", for_students as usize == for_poems as usize);
}
```

`announce::<Student>` is how to name one copy without calling it. Two
addresses, and the last line says whether they are the same place. They
are not: there are two functions.

This is how `Vec<i32>` and `Vec<String>` work too, and `Option`, and
every `<T>` you have met. Each kind you use one with gets its own copy,
made to measure. The calls inside are as direct as if you had written
each copy by hand, and that is why they cost nothing when the program
runs. The price is paid elsewhere: the compiler has more to write, and
the finished program is larger.

## What copies cannot do

Each copy is for one kind. So what is a list of things that can be
summarised?

<!-- fails: mismatched types -->
```rust-cell
struct Student {
    name: String,
}

struct Poem {
    first_line: String,
}

fn main() {
    let hana = Student { name: String::from("Hana") };
    let pond = Poem { first_line: String::from("an old pond") };
    let items = vec![hana, pond];
}
```

Refused. A `Vec` holds items of one kind, all of one size, side by side.
The first item made it a list of students, and a poem is not one.

Often an enum is the answer: you know every kind there will be, and you
list them. But sometimes you do not know. Others will add kinds later,
and the list should take anything that has the trait.

## One function and a table

For that there is `dyn`.

<!-- prints: ^Next: the student Hana\.\nNext: the poem "an old pond"\.\n8 8 16\n$ -->
```rust-cell
use std::mem::size_of;

trait Summary {
    fn summary(&self) -> String;
}

struct Student {
    name: String,
}

struct Poem {
    first_line: String,
}

impl Summary for Student {
    fn summary(&self) -> String {
        format!("the student {}", self.name)
    }
}

impl Summary for Poem {
    fn summary(&self) -> String {
        format!("the poem \"{}\"", self.first_line)
    }
}

fn announce(item: &dyn Summary) {
    println!("Next: {}.", item.summary());
}

fn main() {
    let hana = Student { name: String::from("Hana") };
    let pond = Poem { first_line: String::from("an old pond") };

    let items: Vec<&dyn Summary> = vec![&hana, &pond];
    for item in items {
        announce(item);
    }

    println!(
        "{} {} {}",
        size_of::<&Student>(),
        size_of::<&Poem>(),
        size_of::<&dyn Summary>()
    );
}
```

`&dyn Summary` reads "a loan of something with `Summary`, and which kind
it is will be known only when the program runs". A student and a poem now
sit in one list, and this `announce` has no `<T>`. There is one copy of
it, and it serves both.

The last line says how. A loan of a `Student` is eight boxes: an address.
A `&dyn Summary` is sixteen. It is two addresses. The first is where the
value is. The second is where a small **table** for that value's kind is,
and the table holds the address of that kind's `summary`.

So when `announce` calls `item.summary()`, it does not know where to go.
It reads the table that came with the item, finds the address there, and
jumps to it. The one function serves every kind because every item brings
its own directions.

::: oku real-stack
A call jumps to a function's address. What does the machine put down so that it can find its way back?
:::

## Which to use

| | `<T: Summary>` or `impl Summary` | `dyn Summary` |
|---|---|---|
| copies of the function | one for each kind used | one |
| a call inside it | goes straight there | looks in the table first |
| kinds mixed in one list | no | yes |

Reach for `impl` first. It is the plain way, and the compiler can do the
most with it. Reach for `dyn` when you truly need different kinds in the
same place.

## <span lang="ja">心得</span> kokoroe · to carry with you

- A function with `<T>` is written out by the compiler once for each
  kind it is used with. The copies are real and have their own addresses.
- That makes such functions as quick as hand-written ones, and the
  program larger.
- `&dyn Trait` is two addresses: the value, and a table of its kind's
  methods. One function then serves every kind, by looking in the table.
- `dyn` lets different kinds share a list. `impl` cannot.

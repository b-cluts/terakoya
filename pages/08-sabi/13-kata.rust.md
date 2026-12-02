+++
title = "The first kata"
summary = "A small broken project, in the shape of the dojo's own exercises: read the evidence, and mend it with the least change."
+++

This is the last page of the path, and it teaches nothing new. It asks
you to use what you have, on a piece of work in the shape the Rust dojo
will hand you at its door.

A dojo exercise is called a **kata**. You are given a small project
that is broken in particular ways, and tests that say what it must do.
You mend it. Two things are then looked at.

- **The floor**: it builds, the tests pass, and fmt and clippy have
  nothing to say. This is pass or fail.
- **The how**: what you changed to get there. The least change that
  is honest earns the most. A mending that adds one `&` in the right
  place is worth more than one that rewrites the function, and a
  `clone` put in to quieten the compiler is worth least of all.

So the aim is not only to make it work. It is to make it work with
the change a seasoned hand would have made.

## The project

The desk holds a project called `roll`: the school's roll, a list of
names, and three questions asked of it. It does not compile.

<tera-term name="sabi-kata"></tera-term>

::: tehon
Before anything else, read. Open the terminal, go in, and read the
program from top to bottom:

```text
cd roll
cat src/main.rs
```

Read the tests at the bottom as carefully as the rest. They are the
statement of what each function must do, and of how it is to be
called. Then ask the compiler what it makes of it:

```text
cargo check
```

Three refusals, and you have met every one of them. Do not change
anything yet. For each, find the number, find the place, and say to
yourself in your own words what the compiler is objecting to.
:::

## The work

::: copy
Mend the project. The tests are not to be changed. They are right.

1. **The three refusals.** Take them one at a time, the first first,
   with `cargo check` after each. For every one, the compiler has
   shown you two places: where the trouble began and where it was
   felt. Ask which of the two is asking for more than it needs. Own
   what you make, borrow what you only read, and do not reach for
   `clone`.
2. **The tests.** When it compiles, run `cargo test`. Look at how the
   tests call each function: that tells you what each parameter should
   be. One test will fail for a reason that has nothing to do with
   loans. Read what was found and what was expected, and mend the
   function.
3. **The two readers.** Finish with `cargo fmt --check` and
   `cargo clippy -- -D warnings`, and mend whatever they point at.

When all four goals beside the terminal are met, run the program:

```text
cargo run
```
:::

::: vary
When you have finished, and not before, look back over what you did.

<details>
<summary>How few changes could it have been done in?</summary>

Four places, and no line added.

- `longest` only reads the names, so its parameter is lent: a slice,
  `&[String]`, which is also how the tests call it. Its loop then goes
  over `names` and not `&names`. In `main`, the call lends:
  `longest(&names)`. That answers the *use after move*.
- In `main`, the `push` is moved above `let first`, so that the list
  is changed before anything is lent. That answers the *changed while
  lent*.
- `initials` makes a new `String`, so it hands back the `String`
  itself and not a loan of it: the return type becomes `String`, and
  the last line `letters`. That answers the *loan of a local*.
- `longest` began its count at 1, and an empty roll has no name one
  letter long. It should begin at 0. That is what the failing test
  found.

If you changed much more than that, look at where, and ask what you
would do differently. Nobody does it in the fewest changes the first
time. The kata is there to be done again.

</details>

<details>
<summary>What would the mending with <code>clone</code> have looked like, and why is it marked down?</summary>

`longest(names.clone())` compiles, as the compiler's own help says. It
copies every name on the roll so that a function may read them once,
and it leaves `longest` still demanding to own a list it has no use
for owning. The fault was in what the function asks for, and the
`clone` leaves the fault where it was and pays for it on every call.

</details>

<details>
<summary>In the dojo you may be asked to explain your mending. Try it: say aloud, for each change, why that place and not the other.</summary>

For example: "The compiler showed me the call, where `names` was given
away, and the later line where I still needed it. I could have changed
the call to give a copy. But the function only reads the list, so it
was the function that asked for too much, and I changed what it asks
for."

Being able to say that is the difference between having mended it and
having understood it. The higher belts of the dojo are earned by
explaining.

</details>
:::

::: master
You have reached the dojo's door. What it will ask of you is what
this page asked: read before you act, change as little as the truth
allows, and be able to say why. The exercises grow harder. That way of
working stays the same to the last belt.

Do this kata once more tomorrow, from the beginning, with **Begin
afresh**. The second time, see whether you can go straight to the four
places.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- A **kata** is a small broken project with tests that say what it
  must do.
- **The floor**: it builds, the tests pass, fmt and clippy are silent.
- **The how**: the least honest change. No `clone` to quieten the
  compiler, no lint switched off, no test altered.
- Read everything first: the program, the tests, and what the compiler
  says. Evidence before action.
- The tests show how each function is meant to be called.
- Be able to say why you changed that place and not another.

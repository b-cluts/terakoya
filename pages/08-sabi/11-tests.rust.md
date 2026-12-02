+++
title = "Tests"
summary = "Small functions that check your other functions, run by cargo test, and how to read one that fails."
+++

So far you have known a function worked because you ran the program
and looked at what it printed. That holds for a program of ten lines.
It does not hold for one of a thousand, where a change in one place
breaks something in another that you did not think to look at.

A **test** is a small function that calls one of your functions and
checks the answer. You write it once, and from then on cargo runs it
for you, every time you ask, together with all the others. In the Rust
dojo every exercise comes with tests already written. They say what
the work must do, and passing them is the floor, before anything else
about your work is looked at.

## What a test looks like

The desk holds a project, `marks`, with two functions and three tests.
The tests are at the bottom of `src/main.rs`:

```text
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn total_of_three() {
        assert_eq!(total(&[70, 85, 90]), 245);
    }
}
```

Take it from the inside out.

- **`assert_eq!(a, b)`** insists that the two are equal. If they are,
  nothing happens. If they are not, the test fails, and both values are
  shown.
- **`#[test]`** above a function marks it as a test. `cargo test` runs
  every function so marked. A test passes if it reaches its end without
  failing.
- **`mod tests { ... }`** is a **module**: a named part of the program,
  kept together. The line `#[cfg(test)]` above it says that this part is
  only compiled when testing, so the tests add nothing to the finished
  program.
- **`use super::*;`** lets the tests call the functions written above
  them, outside the module.

A test's name should say what it checks. When one fails, its name is
the first thing you read.

<tera-term name="sabi-tests"></tera-term>

## Running them

::: tehon
Open the terminal, go into the project, and run the tests:

```text
cd marks
cargo test
```

Cargo builds the program in a form made for testing, runs every test,
and reports. Each test has a line of its own, ending `ok` or `FAILED`.
Two pass and one fails.

For the one that failed there is more, under the heading *failures*:

```text
---- tests::average_of_two stdout ----
... panicked at src/main.rs:34:9:
assertion `left == right` failed
  left: 46
 right: 70
```

This is evidence, as a compiler's message is, and it reads the same
way. **Which test**: `average_of_two`. **Where**: line 34 of
`src/main.rs`, which is the `assert_eq!` inside that test. **What was
found**: the left of the two values, the one your function gave, was
46, and the right, the one the test expected, was 70.
:::

## Mending the function

::: copy
Run the tests as the model did, and find the failing one in the file:

```text
nano src/main.rs
```

The test says that the average of 60 and 80 should be 70, and it is
right. So the fault is in `average`. Read that function. It gave the
right answer for three marks and the wrong one for two, and that is
all the hint you need.

Mend the **function**, save, and run `cargo test` again. Go round
until the last line reads *3 passed; 0 failed*.

`cargo test` leaves an exit status, like any command: 0 when every
test passed. If you have walked the shell path you will know what that
is for.
:::

A failing test can always be made to pass in a second way: change the
test until it agrees with the function. That is the one mending that
is never right when the test is. The test is the statement of what was
wanted. In the dojo the tests are locked, and the goals on this page
look to see that these three still say what they said.

## A test of your own

::: vary
Add a fourth test, for something the three do not check: that the
total of **no marks at all** is 0. An empty list is written `&[]`.
Give the test a name that says what it checks, and run them all.

<details>
<summary>A hint</summary>

Inside `mod tests`, beside the others:

```text
#[test]
fn total_of_none() {
    assert_eq!(total(&[]), 0);
}
```

</details>

<details>
<summary>Now ask the same of <code>average</code>: what is the average of no marks? Write the test with <code>assert_eq!(average(&amp;[]), 0)</code>, run it, and read what happens.</summary>

The test fails, and not because the answer was wrong. The function
**panicked**: *attempt to divide by zero*. There are no marks, so the
function divided by nought.

The test has found a real fault that running the program never showed,
because the program was only ever run with three marks. This is what
tests are for: the empty case, the single case, the awkward case, each
written down once and checked for ever.

What should the average of no marks be? There is none. You know how
Rust says that. A better `average` would hand back an `Option<i32>`,
with `None` for an empty list. Take the test out again for now, or
mend the function that way if you would like the practice. The other
tests would then need to expect `Some(81)` and `Some(70)`.

</details>

<details>
<summary>To run only some of the tests, give part of a name: <code>cargo test average</code>.</summary>

Only the tests with `average` in their names are run, and the report
says how many were *filtered out*. When one test is failing among
hundreds, this is how you keep your eye on it.

</details>
:::

::: master
Write the test for a fault **before** you mend the fault. First a test
that fails because of it, then the mending, then the test passes. Now
you know two things you would not otherwise know: that your mending is
what cured it, and that if the fault ever comes back, something will
say so.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- A **test** is a function marked `#[test]` that checks another
  function. `assert_eq!(a, b)` fails the test if the two differ.
- Tests live in `mod tests`, under `#[cfg(test)]`, with
  `use super::*;` to reach the functions above.
- `cargo test` runs them all. A failure names the test, the line, and
  the two values: `left` is what was found, `right` what was expected.
- Mend the function. A right test is never changed to make it pass.
- Test the empty case and the awkward case, and not only the ordinary
  one.
- `cargo test name` runs only the tests whose names contain it.

+++
title = "Catch it in a test"
summary = "Before mending a fault, write a test that fails because of it. Then the mending is proved, and the fault cannot come back unseen."
+++

You have a fault you can reproduce, and a small case that shows it.
The natural next thing is to mend it. There is one step worth taking
first, and it is the mark of a careful hand: **write the small case
down as a test, and watch it fail.**

## Why first

A test written after the mending tells you little. It passes, and so
it should. But you never saw it fail, so you do not know that it
*can* fail. Perhaps it checks the wrong thing. Perhaps it would have
passed before you changed a line.

A test written first, and seen to fail, has been proved to detect
this very fault. When it then passes, you know two things at once:
the fault is mended, and the test works. And it stays in the project
afterwards. If anyone brings the fault back, on any day, the test
will say so before a teacher has to.

## The middle mark

There is a project called `middle` on your desk. Its one function
finds the middle mark of a class: the mark that half the class is at
or below.

```text
cd middle
cat src/main.rs
cargo test
```

<tera-term name="mushi-test"></tera-term>

Two tests, and both pass. `middle_of_three` and `middle_of_one`.

Now the report from outside. A teacher has a class of four, with
marks of 60, 90, 70 and 80. In order those are 60, 70, 80 and 90.
There is no one mark in the middle of four: the middle falls between
70 and 80, and the custom is to take what lies halfway between them,
which is 75. The program told her 80.

Notice the two tests that pass. One is for three marks and one is
for one mark. Both are odd numbers. Nobody ever asked the function
about an even number, and the tests gave no sign of what they had
left out.

## Write the test

::: tehon
Open `src/main.rs` with nano, and add a third test beneath the other
two, inside the same `mod tests`. Call it by what it checks.

```text
    #[test]
    fn middle_of_four() {
        assert_eq!(middle(&[60, 90, 70, 80]), 75);
    }
```

The test says what **should** be so. It is the teacher's report,
written in a form the machine can check. Run the tests.

```text
cargo test
```

```text
test tests::middle_of_four ... FAILED

---- tests::middle_of_four stdout ----
thread 'tests::middle_of_four' (407) panicked at src/main.rs:29:9:
assertion `left == right` failed
  left: 80
 right: 75
```

It fails, and that is what you wanted. `left` is what the function
gave and `right` is what the test said it should give: 80 and 75,
the teacher's own numbers. You have the fault on your desk, in a form
that one command will show you again as often as you like.
:::

## Now mend it

Only now change `middle`. When the list has an even number of marks,
the answer is halfway between the two in the middle. `sorted.len() %
2 == 0` asks whether the number of marks is even, and with `half` as
`sorted.len() / 2`, the two middle marks are at `half - 1` and at
`half`.

::: copy
Mend `middle`, leaving all three tests as they are, and run them
until all three pass.

```text
cargo test
```

```text
test result: ok. 3 passed; 0 failed; ...
```
:::

Look at what you now hold. The fault is mended. There is proof that
it is mended, which anyone can run. And the first two tests still
pass, which is proof of something just as important: that in mending
the even case you did not break the odd one.

::: vary
<details>
<summary>The test failed before you had changed <code>middle</code> at all. Why is that worth so much?</summary>

Because a test can be wrong, like any other code. Suppose you had
mistyped it as `middle(&[60, 90, 70])`, with three marks. It would
have passed straight away, and gone on passing whatever you did to
the function. A test that cannot fail is worse than none, because it
is believed.

Seeing it fail, with the very numbers from the report, is the proof
that it is aimed at this fault.

</details>

<details>
<summary>What other cases has nobody asked this function about?</summary>

A class with no marks at all. `sorted[sorted.len() / 2]` with an
empty list asks for item 0 of nothing, and panics.

That is not the fault you were sent to mend, and you should not mend
it in passing without saying so. But you have found it, and the
right thing is to write it down: a test, or a note to whoever owns
the code. When you find one fault at an edge, look at the other
edges. They were all written on the same day by the same person.

</details>

<details>
<summary>Should the test stay in the project once the fault is mended?</summary>

Yes, for good. It costs nothing to keep and a moment to run. A test
kept to stop an old fault returning is called a **regression test**,
and a project's tests are in large part a list of every mistake that
has been made in it, each one fenced off.

</details>
:::

::: master
On the sabi path you were told to mend the function and not the test.
Here you wrote the test yourself, so the rule needs one more clause:
the test must say what is *right*, and you must know that from
somewhere other than the program. The teacher said 75. The custom of
the middle mark says 75. If you had written the test by running the
program and copying down its answer, you would have a test that
proves the program does what it does.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- Before mending, write the small case as a test, and **see it fail**.
- A failing `assert_eq!` shows `left`, what was given, and `right`,
  what was wanted.
- Then mend, and see it pass, with the older tests still passing.
- A test you never saw fail may not be able to.
- Keep the test. It fences the fault off for good.
- Passing tests say nothing of the cases nobody thought to ask about.

+++
title = "The change that broke it"
summary = "It worked once and does not now. Somewhere in the history is the change that broke it, and jj can find it by halving."
+++

Some faults come with a gift: the knowledge that the program **used to
work**. If it was right a month ago and is wrong today, then somewhere
between is one change that broke it. And that change is small. It may
be a single line, where the whole program is hundreds.

Finding it is the halving of an earlier page, done to history. Try
the change halfway between. If the program works there, the guilty
change is later. If it fails there, earlier. Twelve changes take four
tries.

This page uses jj, which keeps the history. If you have not walked
the jj path, the commands here are given in full and can be followed
as written, and that path will tell you what lies behind them.

## A test that fails today

There is a project called `marks` on your desk, kept with jj. Go in
and run its tests.

```text
cd marks
cargo test
```

<tera-term name="mushi-history"></tera-term>

```text
test tests::sixty_is_a_pass ... FAILED
  left: 2
 right: 3
```

The test says that of the marks 70, 85, 60 and 40, three are passes.
The program counts two. Now look at the history.

```text
jj log
```

A dozen or so changes, each with a line saying what it did, from `Begin` at
the bottom to the empty change you are standing in at the top. The
first one has a bookmark, `begin`. The tests were written in that
first change, and they passed then. Since then nobody has run them.

You could read the twelve descriptions and guess. One of them may
even look guilty to you. Guessing is how an afternoon is lost, and
there is no need: the question "does the test pass at this change?"
can be answered by a machine.

## Having jj search

`jj bisect run` is given a stretch of history and a command. It goes
to the change in the middle, runs the command there, and takes a
passing command to mean *good* and a failing one to mean *bad*. Then
it halves again, and goes on until it has found the first bad change.

::: tehon
```text
jj bisect run --range begin..@- -- cargo test
```

`begin..@-` is the stretch to search: the changes after `begin`, up
to the one beneath where you stand. After the `--` comes the command
to run at each.

The tests scroll past several times, once for each change tried.
Among them jj says what it is doing:

```text
Now evaluating: ... Name the pass mark
The revision is good.
Now evaluating: ... Add the spread of marks
The revision is bad.
```

And at the end:

```text
Search complete. To discard any revisions created during search, run:
  jj op restore ............
The first bad revision is: ........ ........ Tidy the pass rule
```

Four tries, and it has named one change of the twelve.
:::

## Tidying after the search

To run the tests at each change, jj stood you in several places in
the history, and left a few empty changes behind. `jj log` now shows
them branching off to the side. The search told you how to clear
them away. Run the `jj op restore` line exactly as it was printed to
you, with its own letters and digits, and look again:

```text
jj op restore ............
jj log
```

The history is as it was before the search, and you are standing at
the top again.

## Reading the guilty change

Now look at what that one change did. Give `jj show` the short name
that the search printed for it, the first word after "is:".

```text
jj show ........
```

```text
    Tidy the pass rule

Modified regular file src/main.rs:
  10     :     marks.iter().filter(|mark| **mark >= PASS).count()
       10:     marks.iter().filter(|m| **m > PASS).count()
```

One line. The change did two things to it. It shortened a name, from
`mark` to `m`, which is the tidying it claimed and does no harm. And
`>=` became `>`, so that a mark of exactly 60 stopped being a pass.
Whoever made it no doubt believed that it changed nothing.

Compare that with what you would have faced without the search: a
program of fifty lines, a count that is one too low, and no idea
where to look. Now there is one line, with the old and the new side
by side.

## Mending it where it was made

There are two places the mending could go.

One is a new change on top of the history, saying "sixty is a pass
again". The fault would then still be in the history, with its cure
five changes later. Anyone who took the work as far as the fourth of
those would have the fault and not the cure. And a cure that is a
separate change can be lost, set aside or forgotten, and the fault
is back.

The other is to put the mending **into the guilty change itself**, so
that the change never held the fault at all. With jj this is easy, and
it is the way jj is meant to be used on work that is still your own.
You make the mending where you stand, at the top, where you can run
the tests. Then you fold it down into the change it belongs to, and
jj carries every change above along.

::: copy
Open `src/main.rs`, put the rule right, and run the tests.

```text
cargo test
jj diff
```

Both tests pass, and `jj diff` shows your mending: one line, in the
change you are standing in. Now fold it into the guilty change, by
the same short name you gave `jj show`:

```text
jj squash --into ........
```

```text
Rebased 4 descendant commits.
```

The four changes that came after the guilty one have been laid again
on top of the mended one. Look at what the guilty change holds now,
and at the history, and run the tests a last time.

```text
jj show ........
jj log
cargo test
```

`Tidy the pass rule` now does what it says and nothing more: `mark`
became `m`, and `>=` is `>=` on both sides. The history is one
straight line, the change you stand in is empty again, and the tests
pass. The fault is not cured. It is gone, as though it had never been
made.
:::

::: vary
<details>
<summary>The search needs one thing to be true of the history. What is it?</summary>

That the fault, once it came in, stayed in: good, good, good, then
bad for ever after. Halving depends on it. If the fault had come and
gone and come again, a "good" in the middle would not prove that
everything before was good.

It also needs a command that answers without a person: one that
succeeds when all is well and fails when it is not. That is what a
test is, and it is the best reason of all for the last page's habit.
A fault that is caught in a test can be hunted through any length of
history by a machine while you make tea.

</details>

<details>
<summary>The guilty change was described as "Tidy the pass rule". What would have made it easy to catch on the day?</summary>

Running the tests. They existed, and they would have failed at once,
on the very change that broke them, when the cause was one line that
its author had typed a minute before.

Every change that went on top without the tests being run made the
search longer. The cheapest moment to find a fault is the moment it
is made.

</details>

<details>
<summary>When should the mending go on top, as a new change, and not into the old one?</summary>

When the old change is no longer yours alone. Folding a mending into
a change gives that change, and every change above it, new contents.
If others have already fetched those changes and built on them, their
work now stands on something that has been altered beneath it.

jj guards against the commonest case by itself. Changes that have
been sent to the shared main line are marked as not to be altered,
and jj refuses to squash into one. Then the honest course is a new
change on top that says what was wrong.

On this desk the whole history was yours and had gone nowhere, so
mending it at the root was both allowed and best.

</details>

<details>
<summary>The guilty change did two things, and only one was harmful. What if it had done nothing but harm?</summary>

Then there would be nothing in it worth keeping, and the mending is
to take the whole change away: `jj abandon` with its name. The
changes above are carried along, as they were by the squash.

Had you squashed your mending into such a change, you would have
found it left with nothing in it at all, which is jj's way of telling
you the same thing.

</details>
:::

::: master
"It used to work" is the most valuable thing a person reporting a
fault can tell you, and they seldom think to say it. Always ask. And
ask when: yesterday, last week, before the last delivery. Each answer
shortens the stretch of history to be searched, and a short enough
stretch needs no search at all.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- If it worked once, one change broke it, and that change is small.
- `jj bisect run --range GOOD..BAD -- COMMAND` finds the first change
  at which the command fails, by halving.
- Clear up after the search with the `jj op restore` line it prints.
- `jj show CHANGE` shows what the guilty change did, old beside new.
- On work that is still your own, mend at the top where you can test,
  then `jj squash --into CHANGE` to fold the mending into the change
  that made the fault. On shared work, mend in a new change on top.
- A test is what lets a machine do the searching. Run the tests at
  every change, and there is nothing to search for.

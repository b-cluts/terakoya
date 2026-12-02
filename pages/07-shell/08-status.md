+++
title = "The answer is a number"
summary = "Every program leaves a number behind when it ends, saying whether it worked. The shell can act on it."
+++

When a program ends it hands one last thing back to the shell: a small
number, called its **exit status**. You have not seen one yet, because the
shell keeps it quietly. It is the program's own report on how things went.

- **0** means *it worked*.
- **Anything else** means *it did not*, and the number may say why.

Nought for success looks backwards at first. The reason is that there is
one way for things to go right, and many ways for them to go wrong, so the
other numbers are kept for saying which.

The shell keeps the status of the last program in a place named `$?`.
`echo` will print it for you.

::: tehon
The desk holds two poems. List one of them, and then ask for the number
`ls` left behind. A `;` lets you put two commands on one line, one after
the other:

```text
ls pond.txt; echo $?
```

`ls` prints the name, and the status is `0`. Now a file that is not
there:

```text
ls nothing.txt; echo $?
```

`ls` complains, and the status is `2`. The complaint was for you to read.
The number is for the shell, and for scripts, which cannot read
complaints.
:::

<tera-term name="shell-status"></tera-term>

## Three answers from grep

`grep` shows why more than one number is wanted.

::: copy
Look for a frog in the pond poem, then for a toad, then for a toad in a
file that is not there. Ask for the status each time:

```text
grep frog pond.txt; echo $?
grep toad pond.txt; echo $?
grep toad nothing.txt; echo $?
```

Three different numbers:

- `0`: a line was found
- `1`: `grep` looked, and there was none
- `2`: `grep` could not look at all

The second and third are very different things. "There is no toad" is an
answer. "I could not open the file" is not an answer at all, and a script
that treats the two alike will one day tell you there are no toads in a
pond it never saw.

Often the number is all you want. `-q`, for *quiet*, tells `grep` to print
nothing and only leave its status:

```text
grep -q frog pond.txt; echo $?
```
:::

## Acting on the number

The shell can decide whether to run a second command by the status of the
first.

- `a && b` runs `b` **only if** `a` worked. Read it "and then".
- `a || b` runs `b` **only if** `a` failed. Read it "or else".

```text
grep -q frog pond.txt && echo there is a frog
grep -q toad pond.txt && echo there is a toad
```

The first line prints. The second prints nothing: `grep` left a `1`, so
the shell never ran the `echo`.

::: vary
Make a folder called `backup` and, **only if** that worked, copy
`pond.txt` into it. One line, with `&&`.

Then write a line that prints `no toads here` when `grep` finds no toad
in `pond.txt`. Use `-q` and `||`.

<details>
<summary>Run your <code>mkdir backup &amp;&amp; cp ...</code> line a second time. What happens, and why is that right?</summary>

`mkdir` complains that the folder is already there, and leaves a status
that is not `0`. So the copy is not run.

That is the point of `&&`. With `;` between them the copy would be tried
whatever had happened to the `mkdir`. Here that would do no harm. In a
line such as `cd somewhere && rm *` it is the difference between removing
the files you meant and removing the files wherever you happened to be
standing.

</details>

<details>
<summary>What is the status of a whole pipe? Try <code>ls nothing.txt | wc -l; echo $?</code></summary>

`0`, although `ls` failed. The status of a pipe is the status of its
**last** program, and `wc` was content: it counted no lines and said so.
A failure early in a pipe can pass unseen. The dojo has a whole lesson on
that.

</details>
:::

::: master
Two programs do nothing but leave a status. `true` always leaves `0` and
`false` always leaves `1`. Try `true; echo $?`. They seem pointless until
you write scripts, where they are handy for trying out a line: put `false`
where a command will one day stand, and see what your script does when
that command fails.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- Every program ends with an **exit status**: `0` for *it worked*, any
  other number for *it did not*.
- `$?` holds the status of the last program. `echo $?` prints it.
- The complaint is for the person. The status is for the shell.
- "Nothing found" and "could not look" are different failures, and good
  programs give them different numbers.
- `a && b`: run `b` only if `a` worked. `a || b`: run `b` only if `a`
  failed.

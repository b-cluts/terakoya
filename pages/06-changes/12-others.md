+++
title = "Someone else's work"
summary = "The shelf is shared. Fetching what a classmate pushed, and what to do when you forgot to."
+++

On the ninth page you pushed your work to a shelf. A shelf is worth having
because **other people use it too**. They push their changes there, and you
fetch them.

On this page you have a classmate. Her name is Yuki, and she is played by
the desk: when your work arrives on the shelf, she adds a poem of her own
on top of it. Everything jj does in answer is real.

`jj git fetch` asks the shelf what it holds now, and brings back any
changes you do not have. It never alters your own changes. It only adds
what is new.

::: tehon
The desk holds the pond poem, with the bookmark `main` on it, and you stand
in an empty change above. Send it to the shelf:

```text
jj git push --bookmark main
```

Yuki has seen it, and added to it. You cannot know that until you ask:

```text
jj git fetch
```

jj says `bookmark: main@origin [updated]`. Look at the picture. There is a
new change, *the moon poem*, labelled with Yuki's name, standing on your
pond poem. Its mark is `◆`: it came from the shelf, so it is fixed, and it
is not yours to alter.

The bookmark `main` has moved up to it. That is jj being sensible: `main`
was where the shelf's work stood, and the shelf's work has gone on.

You are still standing in your empty change, off to one side. Step onto
the new top:

```text
jj new main
ls
```

Her `moon.txt` is in your folder now.
:::

<tera-term name="others"></tera-term>

::: copy
Push, fetch, and `jj new main`, as above.

Then add to what is there. Write a poem in `crow.txt`, describe the change,
move the bookmark up, and push:

```text
jj describe -m "the crow poem"
jj bookmark move main --to @
jj git push
```

The shelf now holds three poems by two people, in one row.
:::

::: vary
Now do it the way it usually happens: **forgetting to fetch**.

Press **Begin afresh**. Push `main` as before. Then, without fetching,
write `crow.txt`, describe it, move the bookmark to it, and push again.

jj refuses:

```text
Warning: The following references unexpectedly moved on the remote:
  refs/heads/main (reason: stale info)
Hint: Try fetching from the remote, ...
Error: Failed to push some bookmarks
```

Nothing is wrong and nothing is lost. The shelf has moved on since you last
looked, and jj will not put your work over the top of Yuki's. Do as it
says:

```text
jj git fetch
```

The picture now shows a fork: your crow poem on one side, Yuki's moon poem
on the other, both standing on the pond. The bookmark is written `main??`
on each. The question marks are jj saying that `main` now stands in two
places, yours and the shelf's, and it does not know which you mean.

Set your change on top of hers, and the question answers itself. Her
change is where the shelf's `main` stands, which jj calls `main@origin`:

```text
jj rebase -s @ -o main@origin
jj git push
```

One row again, and this time the push goes through.
:::

::: master
Fetch before you begin, and fetch before you push. And when you forget,
which you will, read what jj says. It told you exactly what had happened
and what to do.
:::

+++
title = "A second reader"
summary = "ShellCheck reads a script and points at its faults before they bite. Mending a script, and writing one to carry to the dojo."
+++

The shell forgives a great deal. It let you use a name that was never
set. It cut a file's name in two and said nothing. A script with such a
fault in it runs well for weeks, and then meets a file with a space in
its name.

Rust has a compiler that reads your program and refuses it. Bash has
nothing of the kind built in. What it has is a separate program, written
for the purpose, that reads a script and points at the lines that will
one day go wrong. It is called **ShellCheck**. In the shell dojo, no
script is looked at until ShellCheck has read it and found nothing to
say.

::: tehon
The desk holds three poems, the door book, and a script somebody else
wrote, `tidy.sh`. Read it:

```text
cat tidy.sh
```

It is meant to copy every `.txt` file into a folder you name, and say
how many lines each has. Run it:

```text
./tidy.sh kept
```

Read what it printed, complaints and all, and then look in the folder
with `ls kept`. One poem is missing.

You could find the fault by reading. You have met every part of it on
this path. But ask the second reader first:

```text
shellcheck tidy.sh
```
:::

<tera-term name="shell-second-reader"></tera-term>

## Reading what it says

ShellCheck's report looks long, and every part of it has the same form:

```text
In tidy.sh line 4:
mkdir $folder
      ^-----^ SC2086 (info): Double quote to prevent globbing and word splitting.

Did you mean:
mkdir "$folder"
```

- **Which line**, and the line itself.
- **Marks under the very place** it means.
- **A number**, here `SC2086`. Each kind of fault has its own, and people
  who write scripts come to know the common ones by number.
- **What is wrong**, in a sentence. *Word splitting* is the cutting of a
  line into words, and *globbing* is the star being replaced by file
  names. You know both.
- Often, **the line as it should be**.

::: copy
Remove the half-filled folder, so as to start clean:

```text
rm -r kept
```

Open `tidy.sh` in `nano` and mend what ShellCheck pointed at. Most of it
is quotes, and it shows you where they go. One complaint is about the
`for` line, *Iterating over ls output is fragile. Use globs.* You saw
why on the page about loops, and you know what to write in its place.

Save, and ask again:

```text
shellcheck tidy.sh
```

Go round until it prints **nothing at all**. Silence is its way of saying
it found no fault, and like any program it says the same with its exit
status. Then run the script, and look in the folder:

```text
./tidy.sh kept
ls kept
```

Every file is there, `my poem.txt` among them.
:::

## The piece to carry with you

You now have every part of what the shell dojo asks for at its door: a
pipe of filters, kept in a script, handed its file as an argument,
answering with an honest exit status, and read by ShellCheck without a
word.

::: vary
Write `rank.sh`, by yourself.

- `./rank.sh visits.txt` prints the three names that come most often in
  the file it is given, each with its count, the commonest first.
- Given no argument, or more than one, it prints a line beginning
  `usage:` by the second way out, prints nothing by the first, and leaves
  `2`.
- `shellcheck rank.sh` prints nothing.

Everything it needs is on the pages behind you. Build the pipe at the
prompt first, a piece at a time, and put it in the script when it works.

<details>
<summary>A hint, if the usage test will not come</summary>

`[ $# -ne 1 ]` asks whether the number of arguments is anything other
than one (`-ne` is *not equal*). And in the pipe, the file's name is
`"$1"` now.

</details>

<details>
<summary>ShellCheck can be told to be quiet about a line, with a note saying <code># shellcheck disable=SC2086</code>. Should you?</summary>

Hardly ever. The note does not mend the fault. It only stops you being
told about it. There are rare lines where the splitting is wanted and
the note is the honest thing to write, and you will know one when you
have one. In the dojo a script silenced this way does not earn the top
mark, and the goals on this page do not accept it.

</details>
:::

::: master
ShellCheck reads the text of your script. It does not run it, and it
cannot know what you meant. It will not tell you that your pipe counts
the wrong column, or that your exit status says `0` when the file was
missing. A script that passes is free of the faults that can be seen
from the outside. Whether it does the right thing is still yours to
check, by running it on the cases that matter: the ordinary one, the
empty one, the one with a space in its name, and the one that is not
there.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- The shell forgives faults that bite later. **ShellCheck** reads a
  script and points at them: `shellcheck name.sh`.
- Each finding gives the line, marks the place, has a number such as
  `SC2086`, and often shows the line mended.
- Silence, and an exit status of `0`, mean it found nothing.
- Mend the fault. Do not silence the finding.
- ShellCheck cannot tell whether the script does what you meant. Run it
  on the ordinary case, the empty one, the awkward one, and the missing
  one.

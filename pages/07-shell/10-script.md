+++
title = "A script of your own"
summary = "Lines kept in a file for the shell to read: the first line that says who reads it, and the leave to run."
+++

Everything on this path so far was typed, ran once, and was gone. A line
worth typing twice is worth keeping. Put the lines in a file, and the
shell will read them from there as if you had typed them. Such a file is
called a **script**.

There is nothing new to learn about what goes in it. A script is the
lines you already know how to type.

::: tehon
Open a new file in the editor:

```text
nano hello.sh
```

Type these three lines, then Ctrl+O and Enter to save, and Ctrl+X to
leave:

```text
#!/bin/bash
echo "Good morning."
echo "There are $(ls | wc -l) things on the desk."
```

Now hand the file to bash, which is a program like any other and takes a
file name as its argument:

```text
bash hello.sh
```

Bash reads the file a line at a time and does what each line says.
:::

<tera-term name="shell-script"></tera-term>

## Leave to run

`ls`, `sort` and `grep` are run by typing their names. Your script can be
run that way too, once two things are settled.

::: copy
Write `hello.sh` as the model did. Then try to run it by its path:

```text
./hello.sh
```

*Permission denied.* The file is there, and you may read it, but you have
not been given leave to **run** it. Look at it the long way:

```text
ls -l hello.sh
```

The line begins `-rw-r--r--`. Leave the first dash aside. The other nine
letters are three groups of three, and each group answers the same three
questions: may this file be **r**ead, **w**ritten, and e**x**ecuted,
which is the old word for run? The first group is for the file's owner,
which is you, and the other two are for everyone else.

Yours says `rw-`: read, write, and a dash where the `x` would be. Add the
`x`:

```text
chmod +x hello.sh
ls -l hello.sh
```

Now it begins `-rwxr-xr-x`, and the script runs:

```text
./hello.sh
```
:::

`chmod` is short for *change mode*, and a file's mode is those nine
letters. A new file is never given leave to run. You give it, on purpose,
to the files that are meant to be programs.

## Why ./

On the last page you saw how the shell finds `ls`: it looks through the
folders listed in `$PATH`. Your desk is not one of those folders, so
plain `hello.sh` is answered with *command not found*. Try it.

A name with a `/` in it is different. The shell takes it as a path and
goes straight there, without looking anything up. `./hello.sh` is the
shortest such path: "the file `hello.sh`, in the folder I am standing in".

## The first line

`#!/bin/bash` is not for bash. Bash takes any line beginning with `#` as
a note for people, and passes over it.

It is for the system. When you run a file by its path, the system looks
at its first two bytes. If they are `#!`, it reads the rest of that line
as the path of a program, starts **that** program, and hands it your
file. So the first line says who is to read the rest. You wrote
`/bin/bash`, and `type bash` will show you that is where bash is kept.

That line has a nickname, the **shebang**, and it should tell the truth.
There is more than one shell, and they do not all understand the same
things. A script that begins `#!/bin/bash` should be written for bash.

::: vary
On an earlier page you built a line of pipes that prints the three people
who came to the school most often. The door book, `visits.txt`, is on
this desk. Put that line in a script called `top.sh`, give it leave to
run, and run it. From now on the answer is one short word away.

<details>
<summary>If you have forgotten the line</summary>

`cut -d' ' -f2 visits.txt | sort | uniq -c | sort -rn | head -n 3`

That is the reason for scripts. Nobody wants to work that out twice.

</details>

<details>
<summary>What does <code>bash hello.sh</code> need that <code>./hello.sh</code> does not, and the other way round?</summary>

`bash hello.sh` starts bash yourself and hands it the file as something
to read. The file needs no leave to run, and its first line is passed
over as a note.

`./hello.sh` asks the system to run the file. It needs the `x`, and it
needs the first line to say who reads it.

</details>
:::

::: master
A script's name need not end in `.sh`. The system never looks at the
ending, only at the first line and the `x`. The ending is for people, and
for editors that colour the text. Many of the commands you type every
day are scripts with no ending at all.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- A **script** is a file of lines for the shell, the same lines you would
  type.
- `bash file` has bash read it. `./file` runs it by its path, which needs
  two things.
- First, leave to run: `chmod +x file`. `ls -l` shows the nine letters,
  `r`, `w` and `x` for the owner and for others.
- Second, a first line saying who reads it: `#!/bin/bash`.
- The shell finds bare names in `$PATH`. A name with a `/` in it is taken
  as a path, which is why you type `./`.

+++
title = "Programs while they run"
summary = "A running program is a process. Seeing what is running, running something behind you, and stopping it."
+++

A program is a file. It sits where it is kept and does nothing. When the
shell starts it, the system makes a **process**: the program, running,
with memory of its own and a number of its own. The same program can be
running several times at once, and each of those is a separate process.

Until now every process you started finished in a blink, so there was
nothing to see. This page uses programs that take their time.

::: tehon
`sleep` is a program that does nothing for as many seconds as you say,
and then ends. Open the terminal and run it for half a minute:

```text
sleep 30
```

No prompt comes back. The shell started `sleep`, and is waiting for it
to finish, as the first page of this path said it does. You cannot type
another command until it has.

You need not wait. Hold Ctrl and press C.

The prompt returns at once. Ctrl+C tells the process you are waiting on
to stop. It is the first thing to try whenever a program will not let
go of the terminal.
:::

<tera-term name="shell-processes"></tera-term>

## Running something behind you

Put `&` at the end of a line, and the shell starts the program and does
**not** wait. The prompt comes back at once, and the program runs on
behind you. This is called running it **in the background**.

The desk holds a script, `clock.sh`, which writes a line into the file
`ticks.txt` every second and never stops by itself. Read it with `cat`
if you like. Most of it you can already follow.

::: copy
Start the clock in the background:

```text
./clock.sh &
```

The shell prints something like `[1] 113` and gives you the prompt back.
The second number is the process's own number, its **process ID**, or
PID for short. Yours will differ. Every process has one, and no two that
are running share one.

The clock is running. Look at what it has written so far, and look again
a few seconds later:

```text
cat ticks.txt
```

Ask the shell what it has running behind you:

```text
jobs
```

And ask the system for every process there is on this machine:

```text
ps
```

`ps` gives a line for each, with its PID in the first column. Find your
clock in the list. You will also find `bash`, the shell you are typing
to, and `ps` itself, which was running at the moment it looked.
:::

## Asking a process to stop

Ctrl+C reaches only the process the shell is waiting on. For any other
there is `kill`, which is handed a PID.

Despite its name, plain `kill` does not kill. It sends the process a
**signal** that means *please stop*, and a well-made program may put its
things away before it goes. The clock was written to do so: when it is
asked to stop, it leaves a note in `farewell.txt` first.

::: copy
Ask the clock to stop. Use the PID that `ps` or `jobs -l` shows for it,
in place of the number here:

```text
kill 113
```

Press Enter once more, and the shell tells you that job 1 is done. Then
read what the clock left behind:

```text
cat farewell.txt
```
:::

::: vary
A process that will not listen can be stopped without being asked.
`kill -9` does not send a request. The system simply ends the process,
which is given no chance to do anything at all.

Remove `farewell.txt`, start the clock again, and this time stop it with
`kill -9` and its PID. Is there a farewell?

<details>
<summary>What you should find</summary>

No `farewell.txt`. The clock never learned that it was being stopped, so
it could not put anything away. A program stopped this way may leave a
half-written file, or a mess for you to clear up.

So ask first, with plain `kill`. Keep `-9` for the process that has been
asked and has not gone.

</details>

<details>
<summary>The shell has a shorter name for the jobs it started. Start the clock, and stop it with <code>kill %1</code>.</summary>

`%1` means "job number 1", the number `jobs` shows in square brackets.
It saves looking up the PID. It works only for jobs started from the
shell you are typing to. For anything else you need the PID.

</details>

<details>
<summary>In a pipe such as <code>sort file | uniq -c | sort -rn</code>, which program runs first?</summary>

None of them. The shell starts all three as processes **at the same
time**, joined by the pipes, and each works on its input as it arrives.
A pipe is several processes running at once. You have been running
things side by side since the practice desk.

</details>
:::

::: master
Before you stop a process, be sure which one it is. Read the line `ps`
gives for that PID, the command above all. A PID is only a number, and
`kill` does what it is told. Typing a wrong digit stops a different
program from the one you meant, and it will not ask you whether you
are sure.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- A **process** is a program while it runs. Each has a number, its
  **PID**.
- The shell waits for the process it started. **Ctrl+C** stops that one.
- `command &` runs it in the background: the shell does not wait.
- `jobs` lists what this shell has running behind you. `ps` lists the
  processes on the machine, with their PIDs.
- `kill PID` **asks** a process to stop, and it may tidy up first.
  `kill -9 PID` ends it unasked. Ask first.
- The programs of a pipe run at the same time.

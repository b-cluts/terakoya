+++
title = "A process with walls"
summary = "A container is an ordinary process that the kernel shows a world of its own. Nothing more, and nothing less."
+++

The Kubernetes dojo is about running programs on many machines at once.
Every one of those programs runs inside a **container**, so before the
cluster there is this to settle: what is a container?

The word suggests a box with a little machine inside it. That picture is
wrong, and people who hold it are puzzled later by things that are plain
to those who know the truth. The truth is simpler than the picture.

A container is **a process with walls round it**.

You know what a process is, from the shell path: a program while it
runs. You know that the shell starts processes, and that `ps` lists
them. Underneath the shell and every other program is one more, the
**kernel**, the heart of the operating system. The kernel starts every
process, and a process can do nothing outside itself without asking the
kernel: read a file, send something over the network, find out what
else is running.

That is the whole secret. Because every question goes to the kernel,
the kernel can give one process **different answers** from the rest.

Step through the picture. Twice it will stop and ask you something:
click the box that answers.

<tera-scene name="walls"></tera-scene>

## What the walls are made of

The walls are not a thing. They are the kernel keeping a separate set
of answers for one process, and there is a separate set for each kind
of question.

| The process asks | Outside any walls it is told | Inside its walls it is told |
|:--|:--|:--|
| what files are there? | the machine's files | a tree of files of its own |
| who else is running? | every process on the machine | itself, and what it has started |
| what is my address? | the machine's | one of its own |
| how much memory may I have? | whatever is free | so much, and no more |

A process can be given some of these and not others. What people call
a container is a process given all of them at once.

::: vary
<details>
<summary>On the shell path, your terminal's <code>ps</code> showed only a handful of processes, and your script could see only your own desk. What does that tell you about the terminal you were typing at?</summary>

It was a container. Your terminal on those pages is a process with
walls round it, running on one of the school's machines beside the
terminals of other students. It was shown its own files and its own
short list of processes, and told how much memory it might have. You
have been working inside containers since the first page of the shell
path.

</details>

<details>
<summary>A program inside a container is slower than the same program outside one. True?</summary>

Not in any way you would notice. There is no second machine being
imitated and no second kernel. The program's instructions run on the
real processor exactly as they would outside the walls. The kernel
only answers its questions differently.

This is what sets a container apart from a **virtual machine**, which
does imitate a whole computer, and runs a second kernel of its own
inside it. A virtual machine takes a while to start and a good deal of
memory to keep. A container starts as quickly as any process, because
that is what it is.

</details>

<details>
<summary>If the kernel has a fault, how many containers on the machine are affected?</summary>

All of them. They share the one kernel, so its faults are everybody's.
The walls are as strong as the kernel that keeps them, and no stronger.
That is the price of being so light, and it is why work that must be
kept strictly apart is sometimes still given machines of its own.

</details>
:::

::: master
When something about a container puzzles you, go back to the sentence:
it is a process, and the kernel is answering its questions. Why can it
not see that file? The kernel did not show it. Why did it stop when it
ran out of memory, with plenty free on the machine? The kernel was told
to ration it. Almost every puzzle about containers is answered by
asking what the kernel was told to say.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- A **container** is a process with walls round it. It is not a small
  machine.
- The **kernel** starts every process and answers all its questions, so
  it can give one process different answers from the rest.
- Inside its walls a process is shown its own files, its own list of
  processes and its own address, and is rationed in memory and
  processor.
- From outside, a container's process is on the machine's list like any
  other. There is one kernel for all.
- A virtual machine imitates a whole computer. A container does not.

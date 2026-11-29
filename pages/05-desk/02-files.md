+++
title = "Files and folders"
summary = "Where things are kept when the power is off, and how to find your way among them."
+++

The first page of the shelves ended with a warning: memory forgets. When the
machine is switched off, the whole row of boxes is lost. Whatever must last
is written somewhere that keeps it, as a **file**.

A file is a run of bytes with a name. That is the whole of it. The bytes may
be the letters of a poem, or a picture, or a program. Like the boxes of
memory, a file does not know what its bytes mean. Its name is how you find
it again.

A machine holds hundreds of thousands of files, so they are sorted into
**folders**. A folder holds files, and it may hold other folders, which may
hold others. (The old word for a folder is a *directory*, and the machine's
own messages use it.)

## The tree

Folders inside folders make a shape like a tree, drawn upside down, with the
single folder that holds everything at the top. That folder is called the
**root**, and its name is just `/`.

Here is the practice desk's tree.

```text
/
└── home
    └── student
        ├── poem.txt
        └── lessons
            ├── beads.txt
            └── names.txt
```

A folder that holds folders, each of which may hold folders: this is one of
the things that contains smaller copies of itself. If you walked the side
path on recursion, you will recognise the shape.

## Where am I?

At a terminal you are always **in** one folder. It is called your **working
directory**, and commands look there unless you tell them otherwise.

<tera-desk name="files"></tera-desk>

Type `pwd`. It stands for *print working directory*.

```text
/home/student
```

That line is a **path**: the way to a file or folder, written as the names
you pass through, with `/` between them. Read it from the left. Start at the
root, `/`. Go into `home`. Go into `student`.

`/home/student` is your **home**: the folder that belongs to you, where you
are placed when you begin. It is used so often that it has a short name, `~`.
That is the `~` in the prompt.

## Looking

`ls` lists what is in the folder you are in.

```text
ls
```

You should see `lessons/` and `poem.txt`. The practice desk marks a folder
with a `/` after its name.

To read a file, use `cat` with the file's name as its argument.

```text
cat poem.txt
```

You can also ask `ls` about a folder you are not in:

```text
ls lessons
```

## Moving

`cd` changes the folder you are in. It stands for *change directory*.

```text
cd lessons
```

It prints nothing, because it worked. Look at the prompt, though. It has
changed, and now ends `~/lessons$`. The prompt always shows where you are.
Run `pwd` and `ls` to see the difference for yourself.

To go back up to the folder that holds this one, use two dots.

```text
cd ..
```

`..` means "the folder above". Every folder has one, except the root.

And `cd` with no argument takes you home from anywhere.

## Two kinds of path

A path that begins with `/` starts from the root. It means the same thing
wherever you are standing. It is called an **absolute** path.

```text
cat /home/student/lessons/beads.txt
```

A path that does not begin with `/` starts from **where you are**. It is
called a **relative** path.

```text
cat lessons/beads.txt
```

That second line works from your home folder, and from nowhere else. Go into
`lessons` and try it, and read the reply. From inside `lessons` the file is
simply `beads.txt`.

`No such file or directory` is the message you will meet most often at a
terminal. It nearly always means one of two things: the name is misspelt, or
you are not where you think you are. Run `pwd` and `ls`, and look.

## Making

`mkdir` makes a new, empty folder. `touch` makes a new, empty file.

```text
mkdir copybook
touch copybook/page1.txt
```

::: copy
At the desk above, press **Start again**, and then:

1. Read `poem.txt` on the screen.
2. Make a folder called `copybook`.
3. Go into it.
4. Make an empty file there called `page1.txt`.
5. Come back home.

Use `ls` freely as you go, to see what you have done.
:::

## A shorter way to type names

Type `cat po` and then press the **Tab** key, before pressing Enter.

The desk finishes the name for you. If only one file begins with what you
have typed, Tab completes it. If several do, Tab completes as far as it can
and shows you the choices.

This is not only a convenience. If Tab will not complete a name, the file is
not there, and you have found that out before making the mistake.

::: oku fingerprints
How could you tell that two files are exactly the same, without comparing them?
:::

## Copying, renaming, removing

| Command | What it does |
|:--|:--|
| `cp from to` | makes a copy of a file |
| `mv from to` | moves a file, or gives it a new name |
| `rm name` | removes a file |
| `rmdir name` | removes a folder, if it is empty |

`mv` does two jobs that are really one. Moving `draft.txt` to `page1.txt` in
the same folder is renaming it. Moving it to `copybook/` puts it in that
folder under its old name.

Now a serious word about `rm`.

**At a terminal there is no wastebasket.** A file removed with `rm` is not
put aside to be fetched back. It is gone, at once, and the machine does not
ask whether you are sure. On the practice desk that costs you nothing. On a
real machine it has cost people years of work.

So before `rm`, look. Run `ls`. Read the name you have typed. Then press
Enter.

Here is a second desk, with some tidying to do.

<tera-desk name="tidy"></tera-desk>

::: vary
At the second desk:

1. Copy `poem.txt` into the `copybook` folder.
2. Rename `draft.txt` to `page1.txt`.
3. Remove `rubbish.txt`.

Then, on either desk, find out by trying:

<details>
<summary>What does <code>rm copybook</code> say, and why is that a kindness?</summary>

`rm: cannot remove 'copybook': Is a directory`. Plain `rm` refuses to remove
a folder, because a folder may hold a great deal.

There is a way to make it do so, `rm -r`, which removes the folder and
everything inside it, however much that is. It is the most dangerous command
a beginner is likely to type. Know that it exists, and treat it with respect.

</details>

<details>
<summary>Where does <code>cd ..</code> take you from the root, <code>/</code>?</summary>

Nowhere. The root has no folder above it, so you stay where you are.

</details>
:::

::: master
Before any command that changes or removes something, run `pwd`. The commonest
serious mistake at a terminal is not a wrong command. It is the right
command, in the wrong folder.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- A **file** is a named run of bytes that lasts when the power is off. A
  **folder** holds files and other folders.
- You are always **in** one folder. `pwd` says which, `ls` lists it, `cd`
  changes it.
- A **path** is the way to a file. From `/` it is **absolute**. Otherwise it
  starts from where you are, and is **relative**.
- `~` is your home, and `..` is the folder above.
- `cat` shows a file. `mkdir` and `touch` make things. `cp` copies, `mv`
  moves or renames.
- `rm` removes for good. **There is no wastebasket.**
- **Tab** finishes a name for you.

Next: what commands do with their output, and how to join them together.

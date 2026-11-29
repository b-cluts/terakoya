+++
title = "Every command in one place"
summary = "All the jj you have met in this subject, on one page, for when you have forgotten how something is said."
reference = true
+++

This page teaches nothing new. It is every command from the pages before,
gathered up, each with the page where it was taught. Come back to it
whenever you know what you want to do and have forgotten how it is said.

## Reading the picture

| Mark | What it is | Taught on |
|---|---|---|
| `@` | the change you are standing in | [Why keep history](history.html) |
| `○` | a change | [Why keep history](history.html) |
| `◆` | the root, or a change that is fixed because it has been pushed or fetched | [Why keep history](history.html), [Bookmarks, and sending](sending.html) |
| `×` | a change with a conflict in it | [When two changes disagree](conflict.html) |
| `~` | the row goes on, unseen | [Saying which changes](choosing.html) |
| `main??` | the bookmark stands in two places, yours and the shelf's | [Someone else's work](others.html) |

## Saying which change

| You write | It means | Taught on |
|---|---|---|
| `qp` | the change whose id begins with those letters | [Looking back](looking.html) |
| `@` | the change you are standing in | [Looking back](looking.html) |
| `@-` | the one below it, its parent | [Looking back](looking.html) |
| `@--` | the one below that | [Looking back](looking.html) |
| `main` | the change the bookmark `main` is on | [Bookmarks, and sending](sending.html) |
| `main@origin` | where `main` stands on the shelf | [Someone else's work](others.html) |

Most commands take `-r` and one of these, to mean "this change, not the one
I am standing in".

## Looking

| Command | What it does | Taught on |
|---|---|---|
| `jj log` | draws the changes, newest at the top | [Why keep history](history.html) |
| `jj log -r 'all()'` | draws every change there is | [Saying which changes](choosing.html) |
| `jj st` | says what the change you are standing in has done | [The change you are standing in](standing.html) |
| `jj show @-` | a change, whole: who, when, what was said, what it did | [Looking back](looking.html) |
| `jj diff` | what the change you are standing in did to the files | [Tidying](tidy.html) |
| `jj diff -r @-` | what another change did to the files | [Looking back](looking.html) |
| `jj file show -r @- snow.txt` | one file, as it stood in a change | [Looking back](looking.html) |
| `jj op log` | everything you have done to the repository | [Nothing is lost](undo.html) |
| `jj resolve --list` | the files in a change that are still conflicted | [When you and a classmate disagree](disagree.html) |

When what jj prints is longer than the window: **Space** for more, **q** to
leave.

## Making changes

| Command | What it does | Taught on |
|---|---|---|
| `jj describe -m "the last line"` | says what the change you are standing in is for | [The change you are standing in](standing.html) |
| `jj describe` | the same, written in the editor | [The change you are standing in](standing.html) |
| `jj describe -r @- -m "..."` | describes a change you are not standing in | [Splitting a file, line by line](pick.html) |
| `jj new` | a new, empty change on top of where you stand | [One change after another](next.html) |
| `jj new -m "the snow poem"` | the same, described in one stroke | [One change after another](next.html) |
| `jj new sq` | a new change on top of *that* one | [Going back](back.html) |
| `jj edit qp` | steps into an existing change, to mend it | [Going back](back.html) |

## Tidying

| Command | What it does | Taught on |
|---|---|---|
| `jj squash` | folds the change you are standing in into the one below | [Tidying](tidy.html) |
| `jj squash -i` | folds in only the parts you tick | [Splitting a file, line by line](pick.html) |
| `jj abandon kk` | removes a change from the history | [Tidying](tidy.html) |
| `jj split crow.txt -m "the crow poem"` | makes one change into two, the named files first | [Splitting a change](split.html) |
| `jj split` | the same, in the chooser, a part or a line at a time | [Splitting a file, line by line](pick.html) |
| `jj rebase -s @ -o sq` | moves a change, and all that stands on it, onto another | [Moving a change](moving.html) |

In the chooser: **f** unfolds a file, **↓** and **↑** move, **Space** ticks,
**c** confirms, and **q** leaves with nothing changed. Do not press `?`.

## Taking it back

| Command | What it does | Taught on |
|---|---|---|
| `jj undo` | takes back the last thing you did | [Nothing is lost](undo.html) |
| `jj redo` | does it again | [Nothing is lost](undo.html) |

## Sharing

| Command | What it does | Taught on |
|---|---|---|
| `jj bookmark create main -r @-` | puts a bookmark on a change | [Bookmarks, and sending](sending.html) |
| `jj bookmark move main --to @` | slides the bookmark to another change | [Bookmarks, and sending](sending.html) |
| `jj git push --bookmark main` | sends everything up to the bookmark, the first time | [Bookmarks, and sending](sending.html) |
| `jj git push` | sends again, after the bookmark has moved | [Bookmarks, and sending](sending.html) |
| `jj git fetch` | brings back what others have pushed | [Someone else's work](others.html) |
| `jj new main` | steps onto the newest work from the shelf | [Someone else's work](others.html) |
| `jj rebase -s @ -o main@origin` | sets your change on top of the shelf's, when a push was refused | [Someone else's work](others.html) |

## Saying which changes, many at once

These go after `-r`, in single quotes. All are from
[Saying which changes](choosing.html).

| You write | It means |
|---|---|
| `all()` | every change there is |
| `::main` | `main` and everything that led up to it |
| `main::` | `main` and everything built on it |
| `main..@` | what you have that `main` does not |
| `description(substring:"poem")` | changes whose description has *poem* in it |
| `files("crow.txt")` | changes that touched that file |
| `author(substring:"Yuki")` | changes made by Yuki |
| `mine()` | changes made by you |
| `heads(all())` | the tips: changes with nothing built on them |
| `a & b` | both |
| `a \| b` | either |
| `~a` | not |

## Mending a conflict

There is no command for it. Open the file, delete every marker line from
`<<<<<<<` to `>>>>>>>`, leave what the file should say, and let jj look
with `jj st`. After `+++++++` is the change you landed on. After `%%%%%%%`
is what your change did. It is all on
[When two changes disagree](conflict.html).

## In the editor

In nano: **Ctrl+O** and **Enter** to write the file, **Ctrl+X** to leave.

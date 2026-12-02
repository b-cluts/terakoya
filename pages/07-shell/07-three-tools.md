+++
title = "Three larger tools"
summary = "A first look at sed, awk and jq: one changes text as it passes, one works in columns, one reads JSON."
+++

The filters so far each do one small thing. Three others are larger. Each
is a little language of its own, and whole books have been written about
two of them. The dojo teaches all three properly. This page only
introduces you, so that when you meet them there you know which is which
and what each is for.

| Tool | What it is for |
|:--|:--|
| `sed` | changing text as it flows past |
| `awk` | text set out in columns |
| `jq` | text written as JSON |

<tera-term name="shell-tools"></tera-term>

## sed: change text as it passes

`sed` reads lines, does what you tell it to each one, and writes them out.
The instruction used far more than any other is **substitute**: put one
thing where another was.

::: tehon
The desk holds the pond poem. Put a toad where the frog is:

```text
sed 's/frog/toad/' pond.txt
```

Read the instruction from the left: `s` for substitute, then what to look
for, then what to put in its place, with `/` between the parts. What is
looked for is a pattern, of the kind you met with `grep`.

The poem comes out with a toad in it. Now look at the file:

```text
cat pond.txt
```

The frog is still there. `sed` did not touch the file. It read it, and
wrote the changed lines to its output, like every filter you have met. To
keep the changed poem, send the output into a **new** file.
:::

::: copy
Keep the toad poem:

```text
sed 's/frog/toad/' pond.txt > toad.txt
```

Now change every `o` to a `0`:

```text
sed 's/o/0/' pond.txt
```

Look closely. Only the **first** `o` on each line was changed. To change
every one on the line, put a `g` at the end of the instruction:

```text
sed 's/o/0/g' pond.txt
```
:::

## awk: work in columns

`awk` reads lines too, and cuts each line into pieces wherever there are
spaces. Inside an `awk` program the pieces are called `$1`, `$2`, `$3`,
and so on. That makes it the tool for anything set out in columns.

`marks.txt` has a name and a mark on each line.

::: copy
Print only the second column:

```text
awk '{print $2}' marks.txt
```

Print the columns the other way round:

```text
awk '{print $2, $1}' marks.txt
```

An `awk` program may have a test in front of the braces. Then the part in
braces is done only for the lines that pass:

```text
awk '$2 > 60 {print $1}' marks.txt
```

Those are the names of everyone with more than 60. Notice that `awk`
compared the marks as numbers. Send that list into `passed.txt`.
:::

`awk` can also remember things from one line to the next. This adds up
the second column, and prints the total when the lines have run out:

```text
awk '{sum += $2} END {print sum}' marks.txt
```

You need not write lines like that yet. It is here so you know what `awk`
is reached for: columns, tests, and sums.

## jq: read JSON

Programs often hand each other data in a form called **JSON**. It is plain
text, laid out by a few rules:

- `{ }` holds named values, each written `"name": value`
- `[ ]` holds a list
- text goes in double quotes, and numbers do not

`students.json` is a list of three students, each with a name, a year and
a brush. Look at it with `cat`.

You could run `grep` over a file like that, and sooner or later it would
go wrong: JSON may be laid out on one line or on forty and mean the same
thing. `jq` reads the JSON itself, whatever its layout.

::: copy
Hand `jq` the simplest instruction, a dot, which means "all of it":

```text
jq '.' students.json
```

The same data comes out, set out afresh, one value to a line. Now ask for
less. `.[0]` is the first thing in the list (counting from nought, as
lists do), and `.name` is the value with that name:

```text
jq '.[0]' students.json
jq '.[0].name' students.json
```

`.[]` with nothing in the brackets means "each thing in the list":

```text
jq '.[].name' students.json
```

The names come out in double quotes, because that is how JSON writes
text. To have them as plain lines for the next program in a pipe, add
`-r`:

```text
jq -r '.[].name' students.json
```

Send those plain names into `names.txt`.
:::

::: vary
<details>
<summary>How many students use each brush? Start with <code>jq</code> and finish with a line you know by heart.</summary>

`jq -r '.[].brush' students.json | sort | uniq -c`

`jq` turns the JSON into plain lines, and from there the tools you
already know take over.

</details>

<details>
<summary>Write the pond poem with a lake for the pond, all in capitals.</summary>

`sed 's/pond/lake/' pond.txt | tr a-z A-Z`. `sed` is a filter, so it
joins a pipe like the rest.

</details>
:::

::: master
Each of these three could do the others' work, badly. Choose by the shape
of what you have. Lines to be changed: `sed`. Columns: `awk`. JSON: `jq`.
A long struggle with one of them is often a sign that the work belonged to
another.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- `sed 's/old/new/'` writes each line with the first `old` changed to
  `new`. Add `g` to change every one. The file itself is not touched.
- `awk '{print $2}'` prints the second column. A test in front of the
  braces picks the lines.
- **JSON** is text for data: `{ }` for named values, `[ ]` for lists.
- `jq '.[].name'` takes the `name` from each thing in a list. `-r` writes
  plain text for the next program.
- Lines: `sed`. Columns: `awk`. JSON: `jq`.

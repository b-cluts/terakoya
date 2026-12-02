+++
title = "Names the shell keeps"
summary = "Variables in the shell, putting one command's answer inside another line, and how the shell finds ls."
+++

On the first path you gave values names, in Python or in Rust. The shell
has names too. They are simpler than those you know: every value is text,
and there are no kinds to keep apart.

## Giving and using

To give a name a value, write the name, an `=`, and the value, with **no
spaces** round the `=`. To use the value, put a `$` in front of the name.

::: tehon
Open the terminal, give a name a value, and print it:

```text
name=hana
echo $name
```

When the shell reads a line and meets `$name`, it writes the value in its
place, and only then cuts the line into words and starts the program. It
is the same order of things as with the star: `echo` was handed the word
`hana`, and never saw a `$`.

Now put a space on each side of the `=`:

```text
name = hana
```

The shell complains that there is no command called `name`. You know
enough to see why. It cut the line into three words, and the first word
of a line names a command.
:::

<tera-term name="shell-names"></tera-term>

## Double quotes and single quotes

The page on words promised to say what double quotes still let the shell
do. This is it. Inside `"double quotes"` the shell still writes values in
place of `$names`. Inside `'single quotes'` it does nothing at all.

::: copy
Give `name` a value as the model did, and try both:

```text
echo "Good morning, $name"
echo 'Good morning, $name'
```

Now a value with a space in it. The quotes make the value one word:

```text
poem="my poem.txt"
cat $poem
```

`cat` complains about two files, `my` and `poem.txt`. The shell wrote the
value into the line, and **then** cut the line into words, and the space
inside the value was a place to cut.

Put the name in double quotes. The value is still written in, and it is
kept as one word:

```text
cat "$poem"
```
:::

That is the habit to form now and never drop: **when you use a name, put
it in double quotes**. `"$poem"`, not `$poem`. Without them the line works
until the day the value has a space in it.

## One command's answer inside another line

Write a command inside `$( )`, and the shell runs it first and writes its
**output** into the line at that place.

```text
echo "Today is $(date +%A)"
```

The shell ran `date +%A`, which prints the day of the week, and put what
it printed into the line before starting `echo`.

The answer can be kept under a name, too:

```text
count=$(wc -l < pond.txt)
echo "$count"
```

(`wc -l < pond.txt` prints the number alone. Given the file name as a
word, `wc` prints the name after the number. Given the file by `<`, it
never learns the name.)

::: vary
Write the line `pond.txt has 3 lines` into a file called `report.txt`.
Do not type the 3: have `$( )` count it.

<details>
<summary>The shell keeps some names of its own. Print <code>$HOME</code> and <code>$PATH</code>. What are they?</summary>

`$HOME` is your home folder. `cd` with nothing after it takes you there.

`$PATH` is a list of folders with `:` between them. It answers a question
left open on the first page of this path: when you type `ls`, how does
the shell find the file? It looks in each folder of `$PATH`, in order,
for a file of that name, and starts the first one it meets. `type ls`
shows which that was.

</details>

<details>
<summary>What does <code>echo $nothing_here</code> print, for a name that was never given a value?</summary>

An empty line, and no complaint. A name that was never set is simply
empty. Python and Rust both stop you when you use a name that does not
exist, and the shell does not, so a misspelt name does its damage
silently. This is one of the things the last page of this path gives you
a helper for.

</details>

<details>
<summary>Why does <code>echo "$name_poems"</code> print nothing, when <code>name</code> is set?</summary>

The shell read the name as `name_poems`, because `_` may be part of a
name, and no such name is set. To show where the name ends, wrap it in
braces: `echo "${name}_poems"`.

</details>
:::

::: master
Names given this way belong to the shell you are typing to, and are not
handed on to the programs it starts. To have a name handed on, say
`export name`. `HOME` and `PATH` are exported, which is why every program
knows them. The names that are handed on to programs are called the
**environment**.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- `name=value` gives, with no spaces round the `=`. `$name` uses.
- The shell writes the value into the line **before** it cuts the line
  into words. So write `"$name"`, in double quotes, every time.
- Inside double quotes `$name` still works. Inside single quotes nothing
  does.
- `$( command )` is replaced by what the command prints.
- A name never given a value is empty, and the shell does not complain.
- `$PATH` is the list of folders the shell looks in to find a command.

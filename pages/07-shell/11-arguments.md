+++
title = "What a script is handed"
summary = "A script is handed words like any other program. $1, $#, and \"$@\"."
+++

`cat pond.txt` works on whatever file you name. Your `top.sh` works on
one file only, because its name is written inside. A program that can be
told what to work on is worth ten that cannot, and telling it is done the
way you already know: with words after its name.

When the shell starts your script, it hands it the rest of the words on
the line, as it does for every program. Inside the script they have
names:

| Name | What it holds |
|:--|:--|
| `$1` | the first word after the script's name |
| `$2` | the second, and so on |
| `$#` | how many words there were |
| `"$@"` | all of them, each kept as a word of its own |

::: tehon
Write a script called `greet.sh`, with `nano` as before:

```text
#!/bin/bash
echo "Good morning, $1."
```

Give it leave to run, and hand it a name:

```text
chmod +x greet.sh
./greet.sh hana
```

`$1` is used like any name: with a `$`, and inside double quotes. The
only difference is who gave it its value. You did, on the line that
started the script.
:::

<tera-term name="shell-arguments"></tera-term>

::: copy
Write `greet.sh` as the model did, and greet someone. Then hand it two
words:

```text
./greet.sh hana ken
```

Only hana is greeted. `ken` arrived as `$2`, and the script never looks
at `$2`.

To greet them as one, make one word of them. You know how:

```text
./greet.sh "hana and ken"
```

The shell cut the line into words before the script started, exactly as
it does for `cat` and `echo`. Quotes made one word, so all of it arrived
as `$1`.

And with no word at all:

```text
./greet.sh
```

`Good morning, .` An argument that was not given is empty, like any name
that was never set, and the script carries on without a murmur. The next
page mends that.
:::

## All of them at once

Many commands take as many file names as you care to give. A script can
pass every one of its words on to such a command with `"$@"`.

Write a second script, `lines.sh`:

```text
#!/bin/bash
echo "You gave me $# names."
wc -l "$@"
```

and run it on two poems, and then on everything the star finds:

```text
chmod +x lines.sh
./lines.sh pond.txt crow.txt
./lines.sh *.txt
```

The second time, the shell wrote the three names in place of `*.txt`
before your script started. So the script was handed three words, and
says so.

The double quotes in `"$@"` are doing the work you would expect by now.
One of the files on this desk is `my poem.txt`. With the quotes, each
word the script was handed is passed on as one word, spaces and all.
Without them, the shell would cut every word again at its spaces, and
`wc` would be sent looking for `my` and for `poem.txt`.

::: vary
Make sure `lines.sh` counts `my poem.txt` rightly:

```text
./lines.sh pond.txt "my poem.txt"
```

<details>
<summary>Take the quotes off <code>"$@"</code> in the script, run that line again, and read the complaints. Then put them back.</summary>

`wc` complains that there is no `my` and no `poem.txt`. You have now seen
this same fault three times on this path: in a line you typed, in a name
you set, and in a script's arguments. It is always the same cut, in the
same place, and the same quotes mend it.

</details>

<details>
<summary>What is <code>$0</code>? Put <code>echo "I am $0"</code> in a script and run it.</summary>

It is the name the script was started by, such as `./greet.sh`. The
counting of arguments begins at 1 because the word before them, the
command itself, is number 0. Scripts use `$0` to say their own name in a
complaint.

</details>
:::

::: master
Your script is now used just as `wc` and `sort` are: a name, then words.
That is no accident. To the shell there is one kind of command, and
whoever runs yours need not know or care that it is a script. So give it
the manners of the others: work on what you are handed, and write your
answer to the first way out.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- A script is handed the words that follow its name, already cut and
  unquoted by the shell.
- `$1`, `$2` ... are the words in order. `$#` is how many there are.
- An argument that was not given is empty. Nothing complains.
- `"$@"` is all the words, each still one word. Use it to pass them on,
  and always with the double quotes.
- `$0` is the name the script was started by.

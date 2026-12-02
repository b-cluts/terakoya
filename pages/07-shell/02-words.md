+++
title = "Words and quotes"
summary = "The shell cuts your line into words before any program sees it. Quotes are how you say where the cuts go."
+++

The last page said that the shell reads your line, starts the program the
first word names, and hands it the rest of the words. This page is about
that handing over, because the shell does more to your line on the way
than you might think.

## The line is cut into words

A program never sees the line you typed. It is handed a list of **words**,
and it is the shell that cuts the line into them. It cuts wherever there is
a space, and it does not matter how many spaces there are.

`echo` is the program to watch this with. All it does is print the words it
was handed, with one space between each.

::: tehon
Type this, with three spaces between the words:

```text
echo an   old   pond
```

It prints `an old pond`, with single spaces. The shell cut the line into
four words, `echo`, `an`, `old` and `pond`, and threw the spaces away.
`echo` was never told how many there had been.

Now put the same words inside double quotes:

```text
echo "an   old   pond"
```

This time the spaces are kept. Quotes tell the shell: *do not cut here,
this is one word*. `echo` was handed a single word with spaces inside it,
and printed it as it was. The quotes themselves are not handed over. They
are a message to the shell, and the shell takes them off.
:::

<tera-term name="shell-words"></tera-term>

## A name with a space in it

This matters as soon as a file has a space in its name, and sooner or later
one will.

::: copy
The desk holds three poems and a list. One of the poems is called
`my poem.txt`. Try to read it:

```text
cat my poem.txt
```

`cat` complains twice: there is no file called `my`, and no file called
`poem.txt`. Read those two complaints again, because they tell you exactly
what happened. The shell cut the line at the space, and `cat` was handed
two names.

Say that it is one word:

```text
cat "my poem.txt"
```

Now look at what the shell does with a star:

```text
echo *.txt
```

`echo` prints the names of the three poems. It did not go looking for
them. When the shell sees a word with `*` in it, the **shell** finds every
file name that fits, and writes those names into the line in place of the
word. Then it starts the program. `echo` was handed three names and never
saw a star.

Quotes stop that as well:

```text
echo "*.txt"
```
:::

So before a program starts, the shell has already been over your line: it
has cut it into words, taken off the quotes, and written file names in
place of stars. Quotes are how you tell it to leave a part alone.

::: vary
Make **one** folder called `autumn poems`. Then copy every `.txt` file
into it with one line, using a star. Look inside with `ls` to see that all
three arrived, the one with a space in its name among them.

<details>
<summary>What does <code>mkdir autumn poems</code> do, with no quotes? Guess, then try it.</summary>

It makes two folders, one called `autumn` and one called `poems`. `mkdir`
was handed two words, and it makes a folder for every word it is given.
Nothing complained, because nothing went wrong as far as `mkdir` could
tell. Remove them with `rmdir autumn poems`.

</details>

<details>
<summary>There is another way to keep one space: put a <code>\</code> before it. Try <code>cat my\ poem.txt</code>.</summary>

A backslash tells the shell to leave the very next character alone. So
`my\ poem.txt` is one word. This is what the Tab key writes for you: type
`cat my` and press Tab, and the shell finishes the name with the backslash
in it.

</details>
:::

::: master
Single quotes work too, and they are stricter: inside `'single quotes'` the
shell leaves **everything** alone. Inside `"double quotes"` it leaves
spaces and stars alone, and still does one or two things you will meet on a
later page. When you want a word left exactly as you typed it, use single
quotes.

In the dojo the first rule of the shell is *quote by default*. A name with
a space in it is the commonest way a line that worked yesterday breaks
today.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- The shell cuts your line into **words** at the spaces. A program is
  handed the words and never sees the line.
- **Quotes** make one word of what is inside them: `"my poem.txt"`. The
  shell takes the quotes off before handing the word over.
- A word with `*` in it is replaced, by the shell, with every file name
  that fits. The program is handed the names.
- Quotes stop the star too. So does a `\` in front of one character.
- When a command complains about names you did not type, look for a space
  that cut one name in two.

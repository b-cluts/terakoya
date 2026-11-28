+++
title = "Nothing is lost"
summary = "jj undo takes back the last thing you did. The operation log remembers all of them."
+++

On the last page you threw a change away. Suppose it had been the wrong
one.

In jj that is not a disaster, and it is worth meeting that fact early,
because it changes how boldly you can work. jj keeps a second history
beneath the first: a list of **everything you have done to the
repository**. Every `jj new`, every `jj describe`, every `jj abandon` is on
it. And `jj undo` steps back along it.

::: tehon
The desk holds three poems. Throw the middle one away on purpose, by its
coloured letters:

```text
jj abandon wz
ls
```

`crow.txt` is gone, and the picture shows two poems where there were three.

Now take it back:

```text
jj undo
ls
```

The file is there again, and so is its change, with its description, in its
place in the row. jj says what it undid:

```text
Undid operation: ... abandon commit ...
```
:::

<tera-term name="undo"></tera-term>

::: copy
Abandon the crow poem's change, look, then `jj undo`, and look again.
:::

::: vary
See the list that makes this possible:

```text
jj op log
```

It is long, so it stops at the bottom of the window: **Space** for more,
**q** to leave. Read from the top:

- The top entry is your `jj undo`.
- Below it is your `jj abandon`.
- Below those are the steps by which this desk was set out before you
  arrived: each poem written, each change described.

Each entry shows the very command that was typed, after `args:`.

Try `jj undo` a second time. It goes one step further back. `jj redo` comes
forward again.
:::

::: master
A mistake with jj costs you one command. So try things. If you wonder what
a command does, run it and look. Then `jj undo` if you do not like what you
see.
:::

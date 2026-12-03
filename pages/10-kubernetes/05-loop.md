+++
title = "Wish against world"
summary = "How a cluster keeps a wish: a controller that counts what there is against what was asked for, and puts the difference right, for ever."
+++

The pods you have made so far were each one wish for one pod. If such
a pod is lost, it is gone: you wished for it once, and the cluster
placed it once.

Nobody runs real work that way. What is wanted is larger: "there
should always be three of these". A wish like that needs someone to
keep it, and the keeper is the subject of this page. There is no
terminal here. Step through the picture, and the next page puts it
under your hands.

<tera-scene name="loop"></tera-scene>

## What the loop explains

A program that keeps a wish in this way is called a **controller**,
and its work is called **reconciling**: making what there is agree
with what was asked for.

Three things follow from the picture, and each will surprise you at a
terminal if you have not taken it in.

**A deleted pod comes back.** More exactly, a different pod takes its
place. If you want fewer, deleting is the wrong tool. Change the wish.

**The controller does not remember.** It keeps no list of what it has
made, and no history of what went wrong. Each time round it counts
afresh. That is why it survives its own failure: stop a controller
and start it again, and it reads the wish, counts, and carries on.

**Pods are not mended.** The lost pod was not revived. A new one was
made from the same description, with a new name and a new address.
This is why nothing worth keeping is stored inside a container, as the
containers subject said, and why nothing should depend on a pod's
name or address. A later page shows what to depend on in their
place.

## How it knows which pods are its own

Look again at what the wish in the picture said: three pods **labelled
`app=web`**. The controller does not count pods it remembers making.
It counts pods that carry the label. That is a selector, the same thing
you typed after `-l` on the last page, now used by a program.

This is meant literally. A pod that carries the label is counted,
wherever it came from. A pod that loses the label is no longer
counted, though the controller made it. You will try both.

::: vary
<details>
<summary>A wish says three pods labelled <code>app=web</code>, and three are running. Somebody makes a fourth pod by hand, with the same label. What happens?</summary>

The controller counts four against a wish for three, and has one
removed. It may well be the newcomer. It does not ask where the fourth
came from. It counts labels.

</details>

<details>
<summary>The same three pods. Somebody changes the label on one of them to <code>app=other</code>. How many pods are there a few seconds later, and how many are labelled <code>app=web</code>?</summary>

Four pods, three of them labelled `app=web`. The controller counted
two with its label and made one more. The relabelled pod is untouched
and goes on running. It no longer belongs to any wish, and nothing
will replace it if it is lost.

This is done on purpose now and then: a pod that is behaving oddly is
taken out of its set by changing its label, so that it can be studied
while a fresh one does its work.

</details>

<details>
<summary>Why is "count, compare, act, and begin again" a better design than "make three, and then deal with each failure as it is reported"?</summary>

The second depends on every failure being reported, and on the report
arriving, and on the program that receives it being alive at that
moment. Miss one and the count is wrong for ever.

The first needs no reports. Whatever happened, by whatever cause,
while whoever was not looking, the next count finds it.

</details>
:::

::: master
Think of a cluster as a set of standing wishes, and of your own part
as editing wishes. When you catch yourself about to do something to a
pod, stop and ask what wish that pod belongs to, because whatever you
do to the pod, the wish will be kept. Work on the pod and you are
arguing with a controller, and it has more patience than you.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- A **controller** keeps a wish: it counts what there is, compares it
  with what was asked for, acts on the difference, and begins again.
  The work is called **reconciling**.
- Delete a pod that belongs to a wish, and another takes its place. To
  have fewer, change the wish.
- A replacement is a new pod with a new name and address. Pods are
  replaced, never mended.
- A controller knows its pods by their labels and by nothing else.

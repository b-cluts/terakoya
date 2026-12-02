+++
title = "From a wish to a running container"
summary = "Who does what when a cluster runs a container: your description, the record, the kubelet, the runtime, the registry, and a pod."
+++

You know what a container is, what an image is, and how an image is
named. This page puts them together and takes one step further, to the
door of the cluster: what happens, and who does it, when a container
comes to be running on a machine you have never seen.

## The tools, and why there are several

First, a word on tools, because you will hear many names.

On a desk machine, a container is made and started by a tool. The best
known is **Docker**. Another is **Podman**, and there are more. They do
the same two jobs: follow a recipe to build an image, and start a
container from one.

They can stand in for one another because images are made to a shared,
published standard. An image built by one tool is an image, and any of
the others will run it, as any music player will play a recording.
What you have learned on these pages is the standard, and it holds
whichever tool is in front of you.

A cluster uses a tool of the second kind only: one that starts
containers and does not build them. It is called the cluster's
**runtime**. Nobody types to it. It is given its orders by another
program, as you will see.

## A wish, written down

At a desk you start a container by typing a command, and it starts. A
cluster is not worked that way, and the difference is the most
important idea on the whole helm path.

You do not tell a cluster to **do** something. You tell it what you
want to be **so**: "there should be one container running from this
image". The cluster writes that down, and then programs inside it work,
for as long as the wish stands, to make the world agree with what is
written.

<tera-scene name="run"></tera-scene>

## What follows from that

Go back over the picture, and notice who did what.

- **You** wrote down a wish and did nothing more.
- **The record** kept it. It is the one place that says what should be
  so, and everything else in the cluster reads it.
- **The kubelet**, on the node, compared the record with the node and
  acted on the difference. It went on comparing afterwards. That is why
  the crashed container was replaced without anyone asking.
- **The runtime** fetched the image and started the process within its
  walls.
- **The registry** handed over the layers.

Nothing in that list is new to you except the arrangement. The
container is the process with walls from the first page, its files are
the layers from the second, and it was found by the name from the
third.

One new word arrived: a **pod**. A cluster does not deal in bare
containers. It wraps each in a pod, and a pod may hold more than one
container when two programs need to sit close together, sharing an
address. Most pods hold one. For now, read "pod" as "a running
container, as the cluster knows it".

::: vary
<details>
<summary>You tell the cluster you want three containers of the same image, and one of the cluster's machines loses power. What do you expect to happen, and who will do it?</summary>

The record still says three. The cluster finds that fewer than three
are running, and has new ones started on the nodes that are left, from
the same image. You are not asked, and need not be awake.

This is the reason for working by wishes. A command is done once. A
wish is kept.

</details>

<details>
<summary>A program in a pod keeps its users' work in a file inside its own container. The container crashes and is replaced. Where is the work?</summary>

Gone, with the old container's top layer, exactly as the page on
layers said. The new container began clean from the image.

A cluster replaces containers freely, so anything worth keeping is
given a place outside them, which the cluster attaches to whichever
container is running at the time. How that is done belongs to the
cluster path.

</details>

<details>
<summary>The terminal you used on the shell path was a container. By what you now know, what was it really, and what happened when you stayed away from it for a quarter of an hour?</summary>

It was a pod on one of the school's nodes, started from an image that
holds bash and the tools those pages teach. The school has a program
of its own that writes the wish for a pod when you open a terminal,
and takes the wish back when you have been idle for a while. With the
wish gone, the pod was removed, and everything on its desk with it.

You have been a user of a cluster for some time. The next subject
puts you on the other side of it.

</details>
:::

::: master
The habit to bring from this page to the dojo is in one question: what
does the record say should be so? When something is not running that
ought to be, do not start it by hand. Read what was wished for, and
read what the cluster says about why the world does not yet agree. A
thing started by hand, outside the record, is a thing the cluster does
not know about and will not keep.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- Images follow a shared standard, so the tools that build and run
  them can stand in for one another.
- A cluster is told what should be **so**, and not what to do. The wish
  is written in its record.
- The **kubelet** on each node compares the record with the node and
  acts on the difference, for as long as the wish stands.
- The **runtime** pulls the image and starts the container. The
  cluster's wrapping for a running container is a **pod**.
- A container that dies is replaced by a clean one from the same
  image. Nothing kept inside it survives.
- When something is wrong, read the record and the cluster's own
  account before changing anything.

+++
title = "An image, in layers"
summary = "The tree of files a container is shown comes from an image: sealed layers, made by a recipe, with one thin layer on top for each container."
+++

Inside its walls a container is shown a tree of files of its own. Those
files must come from somewhere. They come from an **image**: a tree of
files packed up so that it can be kept, copied and sent from one machine
to another, together with a note of which program to start.

An image holds everything the program needs in order to run: the
program, the libraries it uses, a small Linux's worth of ordinary files
around them. That is what an image is for. The program was built and
tried with exactly those files, and wherever the image goes, those are
the files it will find. "It worked on my machine" stops being a
complaint, because the machine's own files no longer come into it.

An image is not made by hand. It is made by a tool following a
**recipe**, and it is built in **layers**.

<tera-scene name="layers"></tera-scene>

## Why layers

Keeping each step of the recipe as a separate sealed layer looks like a
complication. It earns its keep three times over.

- **Nothing is kept twice.** A hundred images that all begin
  `FROM alpine:3.24` share that one bottom layer. It is stored once on a
  machine, however many images stand on it.
- **Nothing is sent twice.** When an image is fetched, only the layers
  the machine does not already have are sent.
- **Starting is quick.** A new container is the sealed layers, which
  are already there, and one empty layer on top.

## The recipe

The recipe in the picture is a real one, in the form nearly every tool
reads. It is kept in a file named `Containerfile`, or `Dockerfile`,
which is the same thing under an older name.

```text
FROM alpine:3.24
COPY server /usr/local/bin/server
COPY site /srv/site
CMD ["server"]
```

You will read a great many of these and, for a long time, write few.
Four words do most of the work:

| Line | What it does |
|:--|:--|
| `FROM image` | begin from an image that already exists |
| `COPY here there` | put files from your desk into the image |
| `RUN command` | run a command inside the image being made, and keep what it changed as a layer |
| `CMD [...]` | note which program a container should start |

::: vary
<details>
<summary>The school you are reading this in is served from an image. Its recipe first compiles the school's programs, and then has a line reading <code>FROM scratch</code>. What do you suppose <code>scratch</code> is?</summary>

Nothing at all: an image with no layers and no files. An image built
on it holds only what the recipe copies in. The school's programs need
no libraries, so its image is those programs, the pages, and nothing
else. There is no shell in it, no `ls`, no Linux to speak of.

An image need not hold an operating system. It need only hold what its
program asks the kernel for by name.

</details>

<details>
<summary>A recipe has a line that copies in a password, and a later line that removes the file again. Is the password in the image?</summary>

Yes. Each line makes a layer, and layers are sealed. The later line
adds a layer saying "that file is gone", so a container started from
the image will not see it. The layer that holds it is still in the
image, and anyone who has the image can open that layer and read it.

What is put into an image stays in it. Secrets are handed to a
container when it starts. They are never baked into the image. The
dojo has a lesson on exactly that.

</details>

<details>
<summary>Two containers are started from the same image, and one of them removes <code>/srv/site</code>. What does the other see?</summary>

`/srv/site`, untouched. The first container cannot alter a sealed
layer. Its own top layer records that, for it, the folder is gone. The
second container has a top layer of its own and has recorded nothing.

</details>
:::

::: master
Treat a container as something you would not mind losing. Its own layer
is thrown away with it, and a cluster throws containers away often and
without asking. If a program keeps anything that matters in its own
files, it will one day be gone. Decide what must be kept, and keep it
outside the container. Everything else should be remade from the image
each time, and that is the strength of the thing.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- An **image** is a tree of files, packed to be kept and sent, with a
  note of what to start. A container's files come from one.
- An image is made by a tool following a **recipe**, a `Containerfile`:
  `FROM`, `COPY`, `RUN`, `CMD`.
- Each step adds a **layer** holding only what changed. Layers are
  sealed, and shared between images that begin alike.
- A container gets one layer of its own on top, the only one it can
  write to. It is thrown away with the container.
- What goes into an image stays in it. Keep secrets out, and keep
  anything that must last outside the container.

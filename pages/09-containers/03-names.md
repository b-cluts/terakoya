+++
title = "An image's name"
summary = "Where an image is kept, what its name is made of, and why a tag may change under you while a digest cannot."
+++

An image is made on one machine and run on another, often on hundreds
of others. So images are kept where every machine can fetch them: in a
**registry**, a server whose whole work is to keep images and hand them
out.

To run a container, a machine is told the **name** of an image. If it
does not already hold that image, it goes to the registry for it. This
is called **pulling** the image. Putting one into a registry is
**pushing**.

Everything a machine needs in order to find the image is in the name.
In the files that tell a cluster what to run, the line you will read
and write most often is a single name of this kind, so it is worth
knowing every part of one.

<tera-scene name="name"></tera-scene>

## Shorter names

The parts may be left out, and usually some are.

| Written | Means |
|:--|:--|
| `registry.example.org/school/terakoya:0.1.0` | that image, the version with that tag |
| `registry.example.org/school/terakoya` | the same image, with the tag `latest` |
| `alpine:3.24` | no registry named: a public one is assumed |
| `...terakoya@sha256:8d0e…` | exactly the image with that fingerprint |

Two of those rows hide a trap each.

**`latest` is only a tag.** It does not mean "the newest". It is the
tag used when you give none, and whoever keeps the image puts it on
whatever they like, or forgets to move it. A file that says `latest`
does not say which image it means.

**No registry means the open internet.** A bare name such as
`alpine:3.24` is taken to mean a public registry. Where machines have
no way out to the internet, that name leads nowhere.

## Tag or digest

A tag is easy to read and may be moved. A digest is unreadable and
cannot be. Which to write depends on which you can afford.

For something you are trying out, a tag is fine. For anything that must
be the same tomorrow as it was today, give the digest. Many careful
files give both, the tag for the reader and the digest for the machine:
when both are there, the digest is the one that is obeyed.

::: vary
<details>
<summary>The school you are reading was built from recipes whose first lines name an image by digest, such as <code>docker.io/library/rust@sha256:8d0e…</code>. What is that protecting against?</summary>

Against the image changing between one build and the next. The tag
`rust:latest`, or even `rust:1.100`, may be moved to a newly built
image at any time. A build that named the tag could produce a
different school next week from the same recipe, with nobody having
changed a line.

With the digest, the build either gets exactly the image it got
before, or fails. It cannot quietly get something else.

</details>

<details>
<summary>A digest is a fingerprint of the image. If you have walked the inner room on fingerprints, what does that let a machine check when an image arrives?</summary>

That what arrived is what was asked for. The machine works out the
fingerprint of what it was sent and compares it with the digest in the
name. If one byte was altered on the way, or the registry sent the
wrong thing, the two differ, and the image is refused.

So a digest in a name is two things at once: which image, and the
means of proving that this is it.

</details>

<details>
<summary>On a network with no way out to the internet, what has to be true before any container can run?</summary>

Every image it needs must already be in a registry inside the network,
and its name must point there. Someone has to have carried the images
in beforehand: every layer of every one, the small Linux at the bottom
included.

That is why people who work on such networks keep a careful list of
every image they depend on. An image that was forgotten cannot be
fetched on the day it is wanted.

</details>
:::

::: master
When a container will not start, read the image's name before anything
else, one part at a time. Is the registry one this machine can reach?
Is the image's path spelt as the registry spells it? Does that tag
exist? More failures to start come from a wrong name than from
everything else together, and the name is the cheapest thing to check.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- A **registry** keeps images. A machine **pulls** an image from one,
  by name, when it does not already hold it.
- A name has up to four parts: the registry, the image's path, a
  **tag** after `:`, and a **digest** after `@`.
- A tag is a label and can be moved. A digest is a fingerprint of the
  contents and cannot.
- `latest` is only the tag used when none is given.
- A name with no registry means a public one on the internet. Without
  a way out, every image must come from a registry inside.

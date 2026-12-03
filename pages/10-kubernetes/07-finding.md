+++
title = "A name that stays"
summary = "Pods come and go, each with a new address. A Service is a name and an address that stay, and a selector that finds whichever pods are there now."
+++

The last page ended on a difficulty. A Deployment's pods are replaced
freely, and each replacement has a new name and a new address. Yet
other programs must be able to reach them. The web servers must find
the database. Something outside must find the web servers.

Nothing can be given a list of pod addresses, because the list is
wrong as soon as it is written. What is needed is one name that stays
put, and something behind it that always knows which pods are there
at present. That is a **Service**.

There is no terminal on this page. The next one has you make a
Service and watch it follow its pods about.

<tera-scene name="service"></tera-scene>

## What a Service is, and is not

A Service is not a program, and nothing is "running" when you make
one. It is a short record with three parts.

- **A name and an address** that last as long as the Service does.
  Inside a cluster, other pods can reach it by the name alone: a
  program in the same namespace need only be told `web`.
- **A selector.** You know what that is. It is the third use you have
  met for the same idea: you typed one after `-l`, a Deployment used
  one to count its pods, and a Service uses one to find where to send.
- **A list of addresses**, kept by a controller, of the pods that match
  the selector and are ready for work.

Notice what is not in it: any mention of a Deployment. A Service knows
nothing of how its pods came to be. It finds pods by label. Usually
the label is one that a Deployment's template puts on its pods, and
that is how the two come to work together, and neither refers to the
other.

## Two port numbers

A Service has a port of its own, and the pods behind it have theirs,
and the two need not be the same. A manifest gives both:

```text
ports:
  - port: 80
    targetPort: 8080
```

`port` is where the Service is spoken to. `targetPort` is where the
program inside each pod is listening. This says: what arrives at the
Service on port 80 is to be passed to port 8080 of one of the pods.
The server may listen wherever suits it, and everybody else uses the
ordinary number.

::: vary
<details>
<summary>A Service's selector is misspelt: <code>app: wbe</code>. What does the cluster say when the manifest is applied?</summary>

`service/web created`. Nothing is wrong with it as far as the cluster
can tell: you asked for pods labelled `app=wbe`, and there happen to
be none. You saw the same on the labels page, when a selector that
matched nothing was simply an empty answer.

The Service exists, with its name and address, and an empty list
behind it. Whatever is sent to it goes nowhere. This is among the
commonest faults in all of Kubernetes, and no message announces it.
You find it by looking at the list.

</details>

<details>
<summary>A Deployment replaces all five of its pods with a new image. What must be done to the Service?</summary>

Nothing. The new pods carry the same label, so as each becomes ready
its address joins the list, and as each old one goes its address
leaves. This is what makes a rolling update invisible to whoever is
using the Service.

</details>

<details>
<summary>Two Deployments, <code>web-old</code> and <code>web-new</code>, both put the label <code>app=web</code> on their pods. A Service selects <code>app=web</code>. Which pods are behind it?</summary>

All of them, from both. The Service does not know there are two
Deployments. People use this deliberately, to try a new version on a
small share of the pods before trusting it with all the work.

It also happens by accident, to people whose labels were not chosen
with care.

</details>
:::

::: master
When one part of a system cannot reach another through a Service, do
not begin with the network. Begin with the labels. Read the Service's
selector, read the labels on the pods, and see whether the list behind
the Service has anything in it. Most "network problems" in a cluster
are two strings that were meant to be the same.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- A **Service** is a name and an address that stay, a selector, and a
  list of the addresses of the pods that match it now.
- It finds pods by label only, and knows nothing of Deployments.
- `port` is where the Service is spoken to. `targetPort` is where the
  pods listen.
- A selector that matches nothing is accepted without complaint, and
  leaves the Service with nothing behind it.

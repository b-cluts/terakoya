+++
title = "A kata, to the dojo's door"
summary = "One piece of work from an empty cluster, with no steps given: a namespace, a Deployment with honest requests, and a Service in front of it."
+++

This is the last page of the helm path. It asks you to do, in one
piece and without being led, what the pages before it taught a part
at a time. The cluster is standing and empty. The manifests are yours
to write.

## The work

A team wants its `notes` server run on the cluster. Give them:

1. A **namespace** called `kata`. Everything else goes in it.
2. A **Deployment** called `notes`: three pods, labelled
   `app=notes`, each with one container from the image
   `registry.example.org/school/notes:1.0`. The server listens on
   port 8080.
3. **Requests** on that container: `250m` of CPU and `128Mi` of
   memory.
4. A **Service** called `notes`, on port 80, passing to the pods'
   port 8080.

It is done when the Deployment shows `3/3`, and the Service has three
addresses behind it.

<tera-term name="kube-kata"></tera-term>

## How to go about it

Work as the pages taught, and as the dojo will expect.

- **Write files.** One manifest for the Deployment and one for the
  Service, or both in one file with a line of three dashes (`---`)
  between them, which is how YAML holds several things in a file.
- **Say the namespace.** Either give `-n kata` each time you apply and
  each time you look, or write `namespace: kata` under `metadata` in
  each manifest. The second cannot be forgotten at the terminal.
- **Apply, and then look.** `created` means the wish was written
  down. It does not mean the wish has come true.
- **When something is not so, read.** `get`, `describe`, events.

If a field's name escapes you, `kubectl explain deployment.spec` and
its like are on the desk, and so is everything you wrote on earlier
pages if you kept your eyes open: every manifest on this path had the
same four parts.

::: vary
When the goals are met, try yourself against these. Each is answered
by one or two commands you know.

<details>
<summary>Which node is each of the three pods on, and how much CPU has each node now promised?</summary>

`kubectl get pods -n kata -o wide` gives the nodes.
`kubectl describe node NAME` gives, under `Allocated resources`, the
sum of requests: 250m for each pod placed there.

</details>

<details>
<summary>Delete one pod. Without looking at the pods, how can you tell from the Service that it was replaced?</summary>

`kubectl get endpointslices -n kata` before and after: one address
is gone and a new one is in the list. The Service's own address has
not changed.

</details>

<details>
<summary>How many pods could this Deployment be scaled to before one was left waiting? Work it out, and then try.</summary>

Each node has 2 CPUs, and each pod asks for a quarter of one, so a
node holds eight, and two nodes sixteen. By memory there is room for
many more (4Gi holds thirty-two at 128Mi), so CPU decides. The
seventeenth pod will be `Pending`, with `Insufficient cpu`.

</details>

<details>
<summary>You typed <code>kubectl get pods</code> and saw nothing. What had you forgotten?</summary>

`-n kata`. You were looking in `default`.

</details>
:::

## What you can now do, and what is beyond

You can read and write a manifest, hand it to a cluster, and say what
each program in the cluster then does with it. You know why a deleted
pod returns, how a Service finds its pods, how the scheduler decides,
and where a cluster writes down what is wrong.

Be exact about what this path did not give you, because the practice
cluster could not: a container truly starting, an image truly being
fetched, a program's logs, a request truly answered through a
Service. You have the ideas, from the pictures. The first time you
work on a real cluster, those are the things to do first.

And there is a great deal of Kubernetes that these pages did not
open: settings and secrets handed to pods, storage that outlives a
pod, work that runs once and finishes, who is allowed to do what. They
are all kinds of thing, each with a manifest in the four parts you
know, each kept by a controller running the loop you know. That is
what the dojo is for.

::: master
A cluster is a patient machine for keeping written wishes. Nearly all
the skill is in writing down exactly what you want, in files that
others can read, and in reading with care what the cluster says back.
Speed comes later and matters less than it seems. Take the habits to
the dojo: files first, read before you change, and when something
will not stay as you put it, look for the wish that says otherwise.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- Work in files. Say the namespace. Apply, then look.
- A wish written down is not yet a wish come true: read the status.
- Labels join everything: a Deployment to its pods, a Service to its
  pods, a pod to its node.
- The cluster's side is `get`, `describe` and events. The program's
  side is `logs` and `exec`, on a real cluster.
- When something will not stay as you put it, look for the wish.

+++
title = "Where the cluster explains itself"
summary = "Finding out why something is not as it should be: status, describe, and events. Three things are wrong on this page's cluster, and the cluster says what."
+++

Most of the work of running things on a cluster is finding out why
something is not as it was wished. The cluster is good at saying why,
to anyone who knows where it writes its explanations down. There are
three places, and you have met them all in passing.

1. **The status** in `kubectl get`: one word for each thing.
2. **`kubectl describe`**: everything about one thing, with its
   events at the bottom.
3. **`kubectl get events`**: what has happened lately, to everything
   in the namespace.

Work from the first to the third. Each narrows the question for the
next.

## Three faults

Somebody has applied four manifests to this page's cluster, and three
of them are not working. The files are on the desk. Do not read them
yet. Ask the cluster first, as you would have to if the files were
somebody else's.

<tera-term name="kube-describe"></tera-term>

::: tehon
Begin wide:

```text
kubectl get pods
```

Three pods of `web` are `Running`. A pod called `ledger` is
`Pending`, and so are two pods of `cook`. That is two questions
already. Now the events:

```text
kubectl get events
```

There are lines of two types. `Normal` lines are the cluster going
about its work: pods created, pods placed. `Warning` lines are the
ones to read. To see those alone:

```text
kubectl get events --field-selector type=Warning
```

Each names the thing it is about, a reason in one word, and a message.
Then go close to one thing:

```text
kubectl describe pod ledger
```

and read its `Events`, at the bottom.
:::

## The first: a pod that fits nowhere

`ledger`'s event says:

```text
0/2 nodes are available: 2 node(s) didn't match Pod's node affinity/selector.
```

This is not the fault of the last page. Nothing is short. The pod has
asked for a particular sort of node, and no node is of that sort. Look
higher in the same description for `Node-Selectors`: it says
`disk=ssd`.

A pod's manifest may carry a `nodeSelector`. It is a selector as
before, this time held against the labels on nodes, and the scheduler
will place the pod only on a node that carries the label. Nodes have
labels as pods do:

```text
kubectl get nodes --show-labels
```

No node carries `disk=ssd`.

::: copy
There are two honest ways to mend it, and which is right depends on
the facts. If the pod does not truly need such a disk, the line should
come out of its manifest. If it does, and one of the nodes has one,
then the node was never labelled. Suppose that is so, and say it:

```text
kubectl label node node-000001 disk=ssd
kubectl get pod ledger -o wide
```

`Running`, on `node-000001`. You did nothing to the pod. The
scheduler tried it again when a node changed, as the page before last
said it would.
:::

## The second and third

The other two are yours. For each, the way is the same: find the thing
that is wrong, `describe` it, read what the cluster says, and only
then open the file and mend the wish.

::: copy
**The Service `web`.** Its three pods are Running, and nothing shows
`Pending`, and it does not work. No event will tell you so. Ask what
is behind it:

```text
kubectl describe service web
kubectl get pods --show-labels
```

Mend `web-service.yaml` and apply it.

**The Deployment `cook`.** Describe one of its waiting pods. You
have read this message before. Then decide what is wrong with the
wish, mend `cook.yaml`, and apply it.
:::

::: vary
<details>
<summary>What was wrong with the Service?</summary>

Its selector said `app=wbe`, and the pods are labelled `app=web`.
`describe` showed the selector, and an empty `Endpoints`.

No event recorded it, because to the cluster nothing had gone wrong.
This is why `Endpoints` is the first thing to read on any Service.

</details>

<details>
<summary>What was wrong with <code>cook</code>, and what did you change?</summary>

`0/2 nodes are available: 2 Insufficient cpu`. Each pod asks for 3
CPUs, and a node has 2. Unlike the last page, this is true even of an
empty cluster: no number of pods removed would make room.

The mend is to ask for what the program needs, something a node can
give: `500m`, say. Adding nodes of the same size would not have
helped at all.

</details>

<details>
<summary>After the mend, <code>kubectl get events</code> still shows the old warnings. Is something still wrong?</summary>

No. Events are a diary and not a status. They say what happened, and
when (the first column is how long ago). The cluster keeps them for
about an hour and then forgets them.

To know how things stand now, read the status. To know how they came
to stand so, read the events.

</details>
:::

## What you will see on a real cluster

On this practice cluster every pod that is placed is at once
`Running`, because nothing has to start. On a real cluster more can
go wrong after a pod has its node, and the same three places tell you.
You will meet these words in the status column:

- `ContainerCreating`: placed, and the node is fetching the image and
  starting the container.
- `ErrImagePull`, then `ImagePullBackOff`: the image could not be
  fetched. You know the usual causes from the containers subject: a
  name mistyped, a tag that does not exist, a registry that cannot be
  reached.
- `CrashLoopBackOff`: the container starts, and its program stops,
  again and again.

For each of them the next step is the one you have practised here:
`kubectl describe pod`, and read the events.

::: master
Read before you change anything. The cluster has nearly always
written down what is wrong, in words, a few lines from where you are
looking. The people who mend clusters fastest are those who can
bear to spend one minute reading `describe` before touching anything.
The slowest delete the pod to see if that helps.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- Three places, in order: the status in `get`, the events at the
  bottom of `describe`, and `kubectl get events`.
- `--field-selector type=Warning` shows only the warnings.
- `FailedScheduling` gives the reason for every node: `Insufficient
  cpu`, or `didn't match Pod's node affinity/selector`.
- A `nodeSelector` places a pod only on nodes carrying a label.
- A Service with nothing behind it raises no event. Read its
  `Endpoints`.
- Events are a diary. Status is how things stand now.

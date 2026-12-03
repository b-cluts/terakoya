+++
title = "A cluster of your own"
summary = "Making the practice cluster, giving it nodes, and the first questions to ask of any cluster: what nodes, what namespaces, what pods."
+++

The terminal on this page is a new pod of your own, and in it there is
no cluster yet. You will make one. It takes two commands and a few
seconds, and afterwards `kubectl` has something to talk to.

On every later page the cluster will be standing when you arrive. On
this one you raise it yourself, once, so that you know what it is made
of.

## No cluster yet

::: tehon
Open the terminal, and ask for the cluster's nodes:

```text
kubectl get nodes
```

Several lines of complaint, and then the one to read:

```text
The connection to the server localhost:8080 was refused - did you specify the right host or port?
```

`kubectl` is only a messenger. It tried to reach an API server, found
none, and said so. This is what it looks like whenever `kubectl` has
not been told where its cluster is, or the cluster is not there. You
will see it again one day, on a real one.
:::

<tera-term name="kube-raise"></tera-term>

## Raising it

::: copy
The practice cluster is made by a tool called `kwokctl`:

```text
kwokctl create cluster
```

It reports that the cluster is being created, and then started. In
those two seconds it started the four programs of the control plane
from the last page, and kwok beside them. They are ordinary processes
in your pod.

It also wrote a small file telling `kubectl` where the API server is.
Ask again:

```text
kubectl get nodes
```

This time the answer comes from a cluster: `No resources found`. There
is a control plane, and not one node for it to place anything on. Give
it two:

```text
kwokctl scale node --replicas 2
kubectl get nodes
```

```text
NAME          STATUS   ROLES   AGE   VERSION
node-000000   Ready    agent   0s    kwok-v0.8.0
node-000001   Ready    agent   0s    kwok-v0.8.0
```

Two nodes, both `Ready`. The last column is honest about what they
are: where a real node shows the version of its kubelet, these show
kwok.
:::

You will not need `kwokctl` again on this path. It belongs to the
practice cluster. Everything from here on is `kubectl`, and is the
same on any cluster in the world.

## Looking round

Nearly every `kubectl` command has the same shape:

```text
kubectl  get   nodes
         verb  kind of thing
```

`get` lists things of a kind. Three kinds will do for a first look.

```text
kubectl get namespaces
```

A **namespace** is a named room within a cluster. Things in one room
are kept apart from things in another, so that two teams may both have
something called `web`. A new cluster has four. `default` is where
your work goes unless you say otherwise. The three whose names begin
`kube-` are the cluster's own.

```text
kubectl get pods
```

`No resources found in default namespace.` Read the whole sentence.
`kubectl` looked in one room, the default one, and said which. To
look in every room at once:

```text
kubectl get pods -A
```

Still none. On a real cluster this list is never empty, because some
of the cluster's own parts run there as pods.

The second verb to know is `describe`, which tells everything about
one thing:

```text
kubectl describe node node-000000
```

It is long. For now find two parts of it. `Conditions` is the node's
report on its own health. `Capacity` is what the node has: so many
CPUs, so much memory, room for so many pods. A later page comes back
to those numbers.

::: vary
<details>
<summary>Run <code>kubectl version</code>. It gives two versions. Whose are they?</summary>

`Client Version` is `kubectl` itself, the messenger. `Server Version`
is the API server it reached. They are separate programs, often on
separate machines, and on a real cluster they may differ a little. If
the second line is missing, `kubectl` reached no server.

</details>

<details>
<summary>You typed <code>kubectl get pods</code> and saw nothing, and a colleague says there are forty pods on the cluster. Who is right?</summary>

Very likely both. You were shown the `default` namespace, and the
forty are in others. `kubectl get pods -A` shows every namespace, and
`kubectl get pods -n NAME` shows one.

Looking in the wrong namespace is the commonest reason for a cluster
seeming empty.

</details>
:::

::: master
When you come to a cluster you do not know, ask these three before
anything else: what nodes are there and are they Ready, what
namespaces are there, and what is running in all of them. It takes
half a minute, changes nothing, and tells you what kind of place you
are standing in.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- `kubectl` is a messenger to an API server. With none to reach, it
  says the connection was refused.
- `kwokctl create cluster` makes the practice cluster, and
  `kwokctl scale node --replicas 2` gives it nodes. Only here.
- `kubectl get KIND` lists. `kubectl describe KIND NAME` tells all
  about one.
- A **namespace** is a room within a cluster. `default` is yours
  unless you say otherwise. `-n NAME` looks in one, `-A` in all.
- First questions of any cluster: nodes, namespaces, pods everywhere.

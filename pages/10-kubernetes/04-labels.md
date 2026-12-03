+++
title = "Labels, and rooms"
summary = "Labels are how things in a cluster are picked out, selectors are how you ask by label, and namespaces keep one team's things apart from another's."
+++

A cluster may hold thousands of pods. Their names are no help in
finding the ones you want: most names are made up by the cluster, and
end in a scatter of letters. Things are picked out by **labels**.

A label is a name and a value that you attach to a thing:
`app=web`, `tier=back`. The cluster attaches no meaning to them.
They mean what you and your colleagues agree they mean. And yet they
are the most important few characters in a manifest, because every
part of the cluster that must find pods finds them by label and by
nothing else.

## Asking by label

Five pods are waiting on this page's cluster.

<tera-term name="kube-labels"></tera-term>

::: tehon
```text
kubectl get pods --show-labels
```

```text
NAME    READY   STATUS    RESTARTS   AGE   LABELS
api-a   1/1     Running   0          9s    app=api,tier=back
db-a    1/1     Running   0          9s    app=db,tier=back
lost    1/1     Running   0          9s    <none>
web-a   1/1     Running   0          9s    app=web,tier=front
web-b   1/1     Running   0          9s    app=web,tier=front
```

To ask for the pods that carry a label, give `-l` and the label. This
is called a **selector**.

```text
kubectl get pods -l app=web
kubectl get pods -l tier=back
```

Two labels with a comma between ask for pods that carry both:

```text
kubectl get pods -l app=web,tier=front
```
:::

::: copy
Ask for a label that no pod carries:

```text
kubectl get pods -l app=mail
```

`No resources found`. A selector that matches nothing is no mistake to
the cluster. Remember this answer. It is exactly what a misspelt label
gives, and on a later page that will matter.

The pod called `lost` has no labels, so no selector will ever find
it. Give it some:

```text
kubectl label pod lost app=web
kubectl label pod lost tier=back
```

The second was a slip: it should have been `front`. Try to put it
right the same way:

```text
kubectl label pod lost tier=front
```

Refused: the pod already has a `tier`, and `kubectl` will not change
a label that is there unless you say you mean to.

```text
kubectl label pod lost tier=front --overwrite
kubectl get pods -l app=web
```

Three web pods now. To have labels shown as columns of their own:

```text
kubectl get pods -L app,tier
```
:::

`kubectl label` changes the cluster without a file, which the last
page warned against. It is right for a lesson, and for mending
something in a hurry. Labels that matter belong under `metadata` in
the manifest, where `hello.yaml` had its one.

## Rooms

Labels pick things out. **Namespaces** keep things apart. You met the
four that a new cluster has. Make a fifth:

```text
kubectl create namespace practice
kubectl get pods -n practice
```

Empty. A name need only be its own within one namespace, so the same
manifest can be used in two rooms. `hello.yaml` is on your desk
again. Apply it to the new room:

```text
kubectl apply -f hello.yaml -n practice
kubectl get pods -n practice
kubectl get pods
kubectl get pods -A
```

The pod is in `practice` and nowhere else. Most kinds of thing live in
a namespace: pods do, and so does nearly everything on the pages to
come. A few belong to the whole cluster. Nodes are one: you never said
which namespace to look in for them.

::: vary
<details>
<summary><code>kubectl delete</code> takes a selector too. What will <code>kubectl delete pods -l tier=back</code> remove? Decide, and then run it.</summary>

`api-a` and `db-a`, and nothing else. `lost` is safe, since you
changed its tier to `front`.

A selector with a verb that destroys deserves a moment's care. Run
`get` with the same selector first and read the list, as you would
run `ls` with a pattern before `rm` with it.

</details>

<details>
<summary>Could two pods called <code>hello</code> exist on the cluster at once?</summary>

Yes, in two namespaces: there is one in `practice`, and you could
apply the same file without `-n` to have another in `default`. In one
namespace a second would be no second at all. Applying the file again
would only say `unchanged`.

</details>

<details>
<summary>A colleague names pods <code>web-front-1</code>, <code>web-front-2</code> and intends to find them by the beginning of the name. What will go wrong?</summary>

Nothing in the cluster finds pods by a part of their name. Selectors
look only at labels. And the cluster makes up most pod names itself,
as you will see on the page after next, so the names will not stay as
chosen. Say it with labels: `app=web`, `tier=front`.

</details>
:::

::: master
Choose a few labels and use them the same way everywhere: what
application a thing belongs to, and what part of it this is. Write
them in the manifests. A cluster whose pods are labelled with care can
be asked any question in one line. One whose labels grew by accident
has to be searched by eye, and sooner or later somebody's selector
catches a pod it was never meant to.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- A **label** is a name and value attached to a thing. Labels mean
  what you agree they mean.
- A **selector** asks by label: `-l app=web`, or
  `-l app=web,tier=front` for both.
- A selector that matches nothing is no error. A misspelt label looks
  the same as an empty answer.
- `--show-labels` and `-L NAME` show labels. `kubectl label` sets
  one, and needs `--overwrite` to change one.
- A **namespace** keeps names apart. `-n NAME` says which. Nodes
  belong to no namespace.

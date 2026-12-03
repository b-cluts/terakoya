+++
title = "A wish, in a file"
summary = "Reading and writing a manifest in YAML, handing it to the cluster with apply, and what the cluster says when the wish is badly made."
+++

You tell a cluster what should be so by handing it a description. The
description is a file, and the file is written in a plain form called
**YAML**. Such a file is called a **manifest**.

Keeping wishes in files is the whole point. A file can be read before
it is used, kept beside the program it runs, put under version control
with jj, and handed to the cluster again tomorrow with the same
result.

## Reading one

There is a manifest on your desk. Open the terminal and read it:

```text
cat hello.yaml
```

<tera-term name="kube-wish"></tera-term>

```text
apiVersion: v1
kind: Pod
metadata:
  name: hello
  labels:
    app: hello
spec:
  containers:
    - name: server
      image: registry.example.org/school/terakoya:0.1.0
```

YAML has three ideas, and all three are here.

- **A name and its value**, with a colon and a space between:
  `kind: Pod`.
- **Things that belong to a name** are written beneath it, moved in by
  two spaces. `name` and `labels` belong to `metadata`. The spaces
  are the meaning. There are no brackets, and tabs are not allowed.
- **A list** has a dash before each item. `containers` is a list, here
  with one item in it. That item has two names of its own, `name` and
  `image`.

Every manifest for Kubernetes has the same four parts at its left
edge.

| part | says |
|---|---|
| `apiVersion` | which edition of the rules this kind is written to |
| `kind` | what kind of thing is wished for |
| `metadata` | what it is called, and the labels it carries |
| `spec` | the wish itself: what it should be |

Read this one aloud: a Pod, called `hello`, carrying the label
`app=hello`, which should have one container called `server`, made
from that image. The image's name you can already read in full, from
the containers subject.

## Handing it over

::: tehon
```text
kubectl apply -f hello.yaml
```

`pod/hello created`. The API server has checked the wish and written
it down. Now look, and look again a moment later:

```text
kubectl get pods
```

```text
NAME    READY   STATUS    RESTARTS   AGE
hello   1/1     Running   0          2s
```

If you were quick, the first look said `Pending`: written down, and
not yet on a node. `READY 1/1` says that one of its one containers is
ready. Ask for a little more:

```text
kubectl get pods -o wide
```

Now there are two more facts: the pod's own address, and the node the
scheduler chose for it.
:::

::: copy
Apply the same file a second time:

```text
kubectl apply -f hello.yaml
```

`pod/hello unchanged`. This is the difference between a wish and a
command. You did not say "make a pod", which done twice would make two.
You said "there should be a pod like this", and there is.

Read what the cluster has recorded:

```text
kubectl describe pod hello
```

Near the top is what you wrote, and much that you did not: the node,
the address, the time it started. At the bottom is a list headed
`Events`, with one line: the scheduler saying which node it chose.

Now write a wish of your own. Make a file `second.yaml` with nano,
for a pod called `second` with the label `app=second`, from the same
image, and apply it. Mind the spaces.

Then take the first pod away. The same file serves:

```text
kubectl delete -f hello.yaml
kubectl get pods
```
:::

## When the wish is badly made

The API server reads every manifest strictly before it writes anything
down. Its refusals are worth meeting on purpose, because each kind of
mistake has its own.

::: vary
Make a copy of `hello.yaml` called `third.yaml`, change the pod's
name in it to `third`, and then make one mistake at a time, applying
it after each.

<details>
<summary>Spell <code>image</code> as <code>imige</code>.</summary>

```text
Error from server (BadRequest): ... strict decoding error: unknown field "spec.containers[0].imige"
```

The server knows every name a Pod may have, and this is not one. Read
the path it gives: in `spec`, in the first item of `containers`
(counting from 0), a field `imige`. It has told you the line.

</details>

<details>
<summary>Put the mistake right, and change <code>kind: Pod</code> to <code>kind: Pud</code>.</summary>

```text
error: resource mapping not found ... no matches for kind "Pud" in version "v1"
```

There is no such kind of thing. This one comes from `kubectl` itself,
which asks the server what kinds exist before it sends anything.

</details>

<details>
<summary>Put that right, and call the pod <code>Hello World</code>.</summary>

```text
The Pod "Hello World" is invalid: metadata.name: Invalid value: "Hello World": a lowercase RFC 1123 subdomain must consist of lower case alphanumeric characters, '-' or '.', ...
```

The YAML is sound and the kind exists, and the wish itself breaks a
rule: names are small letters, digits and dashes. The message names the
field, shows the value, and states the rule.

</details>

<details>
<summary>In none of the three cases was anything made. How can you be sure, and why does it matter?</summary>

`kubectl get pods` shows no pod called `third`. A manifest is taken
whole or not at all. A cluster is never left holding half of a wish
because the other half was misspelt.

</details>
:::

To see everything the cluster holds about a thing, in the form you
would write it, ask for it as YAML:

```text
kubectl get pod second -o yaml
```

Your ten lines have become a great many. The rest are choices the
cluster made where you stated none, and under `status`, its report of
what is so. And when you do not know what a field means or what may be
written, `kubectl` carries the reference with it:

```text
kubectl explain pod.spec.containers.image
```

::: master
Keep every wish in a file, and change the cluster by changing the file
and applying it. There are commands that alter things directly, and
they are quick, and what they leave behind is a cluster that no file
describes. Then nobody can say what should be running except by
looking at what is. In the dojo, as in any careful team, the files are
the truth and the cluster is made to agree with them.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- A **manifest** is a wish in a YAML file. YAML is names with values,
  things beneath a name moved in by two spaces, and lists with dashes.
- Every manifest has `apiVersion`, `kind`, `metadata` and `spec`.
- `kubectl apply -f FILE` hands the wish over. Applying it again
  changes nothing: it is a wish and not a command.
- `kubectl delete -f FILE` takes back what the file wished for.
- A badly made wish is refused whole, with the field named.
- `-o wide` shows more, `-o yaml` shows all, and `kubectl explain`
  is the reference.

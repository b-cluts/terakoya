+++
title = "Deployments"
summary = "The wish for several pods alike: writing one, watching it kept when a pod is deleted, and changing how many and which image."
+++

The wish "several pods alike, always" has a kind of its own, and it is
the kind you will write more often than any other: a **Deployment**.

## Reading one

```text
cat web.yaml
```

<tera-term name="kube-deploy"></tera-term>

```text
apiVersion: apps/v1
kind: Deployment
metadata:
  name: web
spec:
  replicas: 3
  selector:
    matchLabels:
      app: web
  template:
    metadata:
      labels:
        app: web
    spec:
      containers:
        - name: server
          image: registry.example.org/school/web:1.0
          ports:
            - containerPort: 8080
```

The four parts at the left edge are the ones you know. The `spec` has
three things in it, and they are the three things the last page's
controller needed.

- **`replicas: 3`** is how many.
- **`selector`** is the label by which it will know its pods.
- **`template`** is the description each pod is made from. Look at it
  closely: from `metadata` down, it is a pod's manifest, as you wrote
  one two pages ago, without a name. The Deployment will make up the
  names.

The label appears twice, and the two must agree. The template puts
`app: web` on every pod made, and the selector counts pods carrying
`app: web`. If they differed, the Deployment would make pods it could
not then find. The API server knows this and will refuse such a
manifest.

## Kept

::: tehon
```text
kubectl apply -f web.yaml
kubectl get deployments
kubectl get pods
```

```text
NAME   READY   UP-TO-DATE   AVAILABLE   AGE
web    3/3     3            3           2s
```

```text
NAME                   READY   STATUS    RESTARTS   AGE
web-79875f5494-2r8t4   1/1     Running   0          2s
web-79875f5494-7gqmn   1/1     Running   0          2s
web-79875f5494-zlk4c   1/1     Running   0          2s
```

One wish, three pods, each with a name made up for it. (Your letters
will differ.) `READY 3/3` on the Deployment says that three are ready
of the three wished for.
:::

::: copy
Now do what the last page promised. Delete one pod, by its name as
your terminal shows it, and list them at once:

```text
kubectl delete pod web-79875f5494-2r8t4
kubectl get pods
```

Three again, and one of them a few seconds old with a name you have
not seen before. Nobody asked for it. The wish was for three.

To have five, change the wish. Open `web.yaml` in nano, make
`replicas` 5, and apply:

```text
kubectl apply -f web.yaml
kubectl get pods
```

`deployment.apps/web configured`, and two more pods.
:::

There is a quicker way to change the number, and it is worth seeing
what becomes of it:

```text
kubectl scale deployment web --replicas 2
kubectl get pods
kubectl apply -f web.yaml
kubectl get pods
```

Two, and then five again. The file still said five, and applying the
file made it so. Whoever next applies the file undoes whatever was
done by hand. That is the reason for the advice two pages back.

## A new image

A new version of the server has been published, as `web:1.1`. To move
to it, change the wish.

::: copy
In `web.yaml`, change the image's tag from `1.0` to `1.1`. Then:

```text
kubectl apply -f web.yaml
kubectl rollout status deployment web
kubectl get pods
```

Every pod is new. Look at the middle part of their names: it has
changed. Now:

```text
kubectl get replicasets
```

```text
NAME             DESIRED   CURRENT   READY   AGE
web-74c66b4575   5         5         5       9s
web-79875f5494   0         0         0       2m
```
:::

There was a layer you had not been shown. A Deployment does not count
pods itself. It keeps a **ReplicaSet**, and the ReplicaSet is the
controller from the last page: so many pods, from this template. The
middle part of a pod's name is its ReplicaSet's.

When the template changes, the Deployment makes a second ReplicaSet
for the new template, and moves the number across a little at a time:
a few more new, a few fewer old, until the old one stands at none. The
whole account is in the Deployment's events:

```text
kubectl describe deployment web
```

Read the `Events` at the bottom from the top down: `Scaled up replica
set ... from 0 to 2`, `Scaled down replica set ... from 5 to 4`, and
so on. This is called a **rolling update**. On a real cluster each new
pod must start and report itself ready before an old one is taken
away, so the work is never left without pods to do it. Here the steps
pass in a moment, because nothing has to start.

::: vary
<details>
<summary>Try what the last page described. Change the label on one of the pods: <code>kubectl label pod NAME app=other --overwrite</code>. Then <code>kubectl get pods --show-labels</code>. How many pods are there, and why?</summary>

Six. Five carry `app=web`, one of them newly made, and the one you
relabelled is still running beside them.

The ReplicaSet counted four with its label and made a fifth. The pod
you relabelled belongs to nothing now. It will stay until you delete
it, and if you do, nothing will replace it.

</details>

<details>
<summary>The old ReplicaSet is still there, wanting no pods. What use is it?</summary>

It holds the old template. If version 1.1 turns out to be faulty, the
Deployment can be told to go back, and going back is the same
movement in the other direction: the old ReplicaSet's number up, the
new one's down.

On this path you go back in the way you went forward: put `1.0` in
the file again, and apply.

</details>

<details>
<summary>What does <code>kubectl delete pod</code> do to a pod made by a Deployment, and what would you type to be rid of all the pods for good?</summary>

It removes that pod, and another is made. To be rid of them all,
remove the wish: `kubectl delete -f web.yaml`. The Deployment goes,
its ReplicaSets go with it, and their pods with them.

</details>
:::

::: oku under-kubectl
What does kubectl really say to the API server, and could you say it yourself?
:::

::: master
Never count on a pod's name, or on its being the same pod tomorrow. A
Deployment's pods are alike and are replaced freely: for a new image,
for a failed node, for no reason you will be told. Write programs, and
plans, that are content with "one of the web pods". The page after
next shows how other programs find one without knowing its name.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- A **Deployment** is the wish for several pods alike: `replicas`,
  a `selector`, and a `template` for the pods.
- The template's labels and the selector must agree.
- Delete one of its pods and another is made. Change `replicas` in
  the file and apply, to have more or fewer.
- What is changed by hand is undone the next time the file is applied.
- A Deployment keeps a **ReplicaSet** for each template. Changing the
  image makes a new one, and pods are moved across a few at a time: a
  **rolling update**.
- `kubectl rollout status` waits for an update to finish. The
  Deployment's events tell how it went.

+++
title = "When two people change the same wish"
summary = "A cluster is worked by many hands at once. How it stops one person's change from silently undoing another's."
+++

So far you have had the cluster to yourself. A real one is shared: by
the people of a team, and by the cluster's own programs, which write to
the record all day. Sooner or later two of them change the same thing at
nearly the same moment. This room plays both parts, to see what the
cluster does about it.

## A number that moves

There is a Deployment called `web` on your cluster, with two replicas.
Everything in the record carries a number that you have had no reason to
notice. Find it:

```text
kubectl get deployment web -o yaml | grep resourceVersion
```

<tera-term name="oku-same-wish"></tera-term>

That is the thing's **resource version**. The API server gives it a new
one every time the thing changes in any way. It is not a count, and its
size means nothing. It answers one question only: is this still the
thing I read?

## Hana and Taro

Hana means to change the image. She does it the careful way: she reads
the whole Deployment into a file, to edit there.

```text
kubectl get deployment web -o yaml > hana.yaml
```

While she is editing, Taro, who knows nothing of this, scales the same
Deployment:

```text
kubectl scale deployment web --replicas=5
kubectl get deployment web -o yaml | grep resourceVersion
```

The number has moved. Now be Hana again. Open `hana.yaml` with nano,
find the line that names the image, and change `0.1.0` to `0.2.0`. While
you are there, notice two other lines in her file: `replicas: 2`, and
near the top the resource version as it was when she read it.

`kubectl replace` puts a whole thing back in place of what is there:

```text
kubectl replace -f hana.yaml
```

```text
Error from server (Conflict): ... the object has been modified; please apply your changes to the latest version and try again
```

Refused. Hana's file says "this is what `web` should now be, and I am
speaking of version such-and-such". The server looks at `web`, finds a
different version, and knows that she has not seen what is there now.

Think what would have happened otherwise. Her file says `replicas: 2`.
She never meant anything about replicas. But the file is the whole
thing, and the two would have gone in with it, and Taro's five would
have vanished without a word to either of them.

If you have visited the room on what `kubectl` is really saying, ask to
see the request:

```text
kubectl replace -f hana.yaml -v=6
```

The verb is **PUT**, "put this in place of what is at the address", and
the answer is `409 Conflict`.

## Without the number

You can see the accident the number prevents. Open `hana.yaml` again,
delete the whole line that begins `resourceVersion:`, and replace once
more.

```text
kubectl replace -f hana.yaml
kubectl get deployment web -o wide
```

`replaced`. With no version in the file, the server has nothing to
compare, and takes it. Read the line for `web`: the new image is there,
and there are two replicas. Taro's change is gone, and nothing told
anyone.

This way of deciding has a name: **last writer wins**. The resource
version exists so that it does not happen by accident.

## The right answer to a refusal

The message said what to do: apply your change to the latest version.
Give Taro his five again, wait a few seconds for the cluster to settle,
and be a careful Hana.

```text
kubectl scale deployment web --replicas=5
kubectl get deployment web -o yaml > hana.yaml
```

Change the image in the fresh file to `0.3.0`, and replace.

```text
kubectl replace -f hana.yaml
kubectl get deployment web -o wide
```

Five replicas, and the new image. Both changes stand, because Hana's
file was made from a thing that already held Taro's.

If you were refused again, nobody played a trick on you. The Deployment
controller writes to `web` as well, to record how its pods are getting
on, and every such note moves the number. Read the thing again and try
again. That is all any program in a cluster does when it is refused, and
they are refused all the time.

## And plain apply?

`kubectl apply -f web.yaml` has been your way of changing things on
every page. The file on your desk says two replicas. Taro's five are
standing. Apply it:

```text
kubectl apply -f web.yaml
kubectl get deployment web -o wide
```

`configured`, and two replicas. No refusal: `apply` sends no version. It
compares your file with what is there and sends the differences, and
where they disagree, the file wins. That is what you want when the file
is the truth, which is what every page has asked of you. It is also why
a team must agree on *whose* file is the truth for each thing.

## Saying who owns what

The API server can keep that agreement for you. With `--server-side` it
does the comparing itself, and it remembers, field by field, who set
what. Each person gives a name with `--field-manager`.

On your desk are two files for a Deployment called `shop`. Read them:

```text
cat shop.yaml count.yaml
```

`shop.yaml` is Hana's: the whole Deployment, and no word about
replicas. `count.yaml` is Taro's, and is nothing but the name and the
number of replicas. It is not a whole manifest, and it need not be.

```text
kubectl apply --server-side --field-manager=hana -f shop.yaml
kubectl apply --server-side --field-manager=taro -f count.yaml
kubectl get deployment shop
```

Three replicas, of Hana's image. Each said only what was theirs to say,
and the server put the two together. Hana can apply her file again as
often as she likes and the three will stay, because her file does not
mention them.

Now let Taro overstep. Make `taro.yaml`, a copy of `shop.yaml`, change
the image in it to `0.9.0`, and apply it as Taro.

```text
cp shop.yaml taro.yaml
kubectl apply --server-side --field-manager=taro -f taro.yaml
```

```text
error: Apply failed with 1 conflict: conflict with "hana": .spec.template.spec.containers[name="server"].image
```

The refusal names the person and the field. Nothing was changed.

::: vary
<details>
<summary>The message offers <code>--force-conflicts</code>. Use it as Taro, and then apply <code>shop.yaml</code> as Hana. What has happened?</summary>

Taro's apply now succeeds, and the image is his. And Hana, applying the
file she has always applied, is the one refused:
`conflict with "taro"`, on the image.

Forcing did not only change the value. It took the field from her. The
flag is there for the day when ownership really should move, and it is
a thing to say to your colleague before you type it.

</details>

<details>
<summary>Where does the server keep the list of who owns what?</summary>

On the thing itself. Ask for it:

```text
kubectl get deployment shop -o yaml --show-managed-fields
```

Under `managedFields` there is an entry for each manager, `hana` and
`taro` among them, listing the fields each one set. There is an entry
for the controller manager too, which owns the status. The cluster's
own programs are people, in this matter, like any others.

</details>
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- Everything in the record has a **resource version**, which changes
  whenever the thing does.
- A change that names a stale version is refused with **Conflict**. Read
  the thing again, make your change to that, and send it again.
- Without the version, the last writer wins and the other's change is
  lost in silence.
- `kubectl apply` sends no version. The file wins, so know whose file
  is the truth.
- `--server-side` with `--field-manager` records who owns each field,
  lets people share one thing, and names the owner when they collide.

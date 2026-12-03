+++
title = "How the controllers agree who is in charge"
summary = "A real cluster runs spare copies of its scheduler and controllers. A lease in the record decides which one acts, and what happens when it stops."
+++

Your practice cluster has one scheduler. A cluster that people depend on
runs two or three, on different machines, so that losing a machine does
not stop pods from being placed. But only one of them may act. Two
schedulers placing the same pods at once would get in each other's way.

So they must agree which one is in charge, and agree again when that one
dies. They do it with nothing more than a small entry in the record. On
this desk you can run a second scheduler yourself and watch the handover.

## The lease

```text
kubectl get leases -A
```

<tera-term name="oku-who-leads"></tera-term>

A **lease** is a kind of thing, like a pod. There are several here. The
two in `kube-node-lease` are the nodes saying that they are alive. The
ones that matter to this room are in `kube-system`: one named
`kube-scheduler` and one named `kube-controller-manager`. Read the
scheduler's:

```text
kubectl get lease kube-scheduler -n kube-system -o yaml
```

Three lines under `spec` are the whole idea.

- **`holderIdentity`** is who is in charge: a long name that the
  scheduler made up for itself when it started.
- **`renewTime`** is when the holder last said "still here".
- **`leaseDurationSeconds`** is how long that word is good for:
  fifteen seconds.

Run the same command again, and look at `renewTime`. It has moved. The
scheduler writes it afresh every couple of seconds, for as long as it
lives. That is all it has to do to stay in charge.

## A second scheduler

There is a short script on your desk that starts the scheduler program a
second time. Read it, then start it with `&` so that your prompt comes
back.

```text
cat second.sh
sh second.sh &
ps -o pid,stat,comm
```

There are now two lines for `kube-scheduler` whose state is `S`. (If
you see lines marked `Z`, pass over them: they are programs that have
finished and not yet been cleared away.) The one with the smaller number
was here first. Note that number. You will want it shortly.

What is the second one doing? It writes what it does into `second.log`:

```text
tail -n 1 second.log
```

```text
"Attempting to acquire leader lease..." lock="kube-system/kube-scheduler"
```

It read the lease, found it held by another and freshly renewed, and so
it does nothing. It will look again every few seconds, for as long as it
runs. Make a pod now and the first scheduler would place it, as always.

## Take the leader away

Freeze the first scheduler, the way the room on pretending froze kwok.
Put its number in place of `NUMBER`:

```text
kill -STOP NUMBER
ps -o pid,stat,comm
```

Its state is `T`. It cannot place pods, and it cannot renew its lease.
At once, make a wish, and look:

```text
kubectl apply -f lone.yaml
kubectl get pods -o wide
```

```text
NAME   READY   STATUS    RESTARTS   AGE   IP       NODE     ...
lone   0/1     Pending   0          4s    <none>   <none>   ...
```

`Pending`, and under `NODE`, nothing. The wish was written down and
nobody has placed it. The second scheduler is awake and able, and it is
still doing nothing, because the lease says another is in charge and the
lease has not yet run out.

Wait half a minute, and look again.

```text
kubectl get pods -o wide
```

`lone` has a node and is `Running`. Now read the lease and the log:

```text
kubectl get lease kube-scheduler -n kube-system -o yaml
tail -n 1 second.log
```

`holderIdentity` is a different name. `leaseTransitions`, which was 0,
is 1. And the log's last line is `Successfully acquired lease`.

Here is what happened. The fifteen seconds ran out with no renewal. The
second scheduler, on one of its looks, found the lease stale, wrote its
own name into it, and began work. The first thing it found was a pod
with no node.

The cluster kept a note of the change too:

```text
kubectl get events -n kube-system
```

Two lines say that a scheduler `became leader`: one from when the
cluster rose, and one from a few seconds ago.

Nobody was asked, and no program told another what to do. There is no
supervisor that watches the schedulers. There is a line in the record,
and a rule that each of them follows by itself: act only while your name
is on the lease, and take it only when it has gone stale.

## When the old leader wakes

The first scheduler does not know any of this. It was frozen in the
middle of being in charge. Wake it:

```text
kill -CONT NUMBER
```

Give it a quarter of a minute, and then read the end of its own log,
which kwok keeps for it, and ask who holds the lease:

```text
tail -n 5 ~/.kwok/clusters/kwok/logs/kube-scheduler.log
kubectl get lease kube-scheduler -n kube-system
```

The lines above are it shutting itself down, and the last line says
why: `Leaderelection lost`. It tried to renew,
found another name where its own had been, and stopped itself. The
lease still belongs to the second. A scheduler that finds it is no
longer the leader does not argue and does not carry on quietly. It
gives up, so that there is never a moment with two.

::: vary
<details>
<summary>Two spare schedulers both find the lease stale at the same instant, and both write their names. Which wins?</summary>

Exactly one, and the API server sees to it with the rule from the room
on two people changing the same wish. Each of them read the lease at
some resource version, and each sends back a changed lease naming that
version. The server takes the first. The lease now has a new version,
so the second is refused with a conflict, reads the lease again, finds
it fresh and held by another, and goes back to waiting.

The election is nothing but that refusal. Nothing more was needed.

</details>

<details>
<summary>For some twenty seconds no pod could be placed. Is that a fault?</summary>

It is the price, and it was chosen. A shorter lease would hand over
sooner, but a leader that was merely slow for a moment, on a busy
machine, would be taken for dead, and leadership would bounce about.

And notice what did not stop in those seconds: every pod already
running went on running. Only new placing waited. That is the same
lesson as the first page's question about the API server stopping.

</details>
:::

::: oku same-wish
What is the resource version, and why is one of two writers refused?
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- A cluster may run several schedulers and controller managers, and
  only one of each acts: the **leader**.
- The leader is whoever's name is on a **lease** in `kube-system`, and
  it must keep renewing it.
- A spare takes the lease when it has gone stale, and starts work. A
  leader that finds it has lost the lease stops itself.
- No supervisor decides. Each program follows the same rule, and the
  record settles ties by refusing the second writer.

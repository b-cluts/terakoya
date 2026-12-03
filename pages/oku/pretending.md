+++
title = "What the practice cluster pretends"
summary = "Put the pretender to sleep and see what the real parts of your cluster do without it. Then do its work by hand."
+++

You were told on the first page that your cluster has a real control
plane and pretended nodes, and you have had to take that on trust. This
room lets you check it, by taking the pretence away and seeing what is
left standing.

## Who is here

Your cluster is not somewhere else. It is a handful of programs running
beside your shell, in your own pod. Ask what is running:

```text
ps -o pid,stat,comm
```

<tera-term name="oku-pretending"></tera-term>

Among the lines are five you can now name.

| program | what it is |
|---|---|
| `etcd` | the record |
| `kube-apiserver` | the API server |
| `kube-scheduler` | the scheduler |
| `kube-controller` | the controller manager, its name cut short |
| `kwok-controller` | kwok, which plays every node |

The first four are the real programs, as run on real clusters. The
fifth is the stand-in. There is no kubelet in the list, and no node:
`node-000000` and `node-000001` are entries in the record and nothing
else.

Look at what kwok has written there. A pod called `hello` is already
set out.

```text
kubectl get pods -o wide
kubectl get nodes -o wide
```

The pod has an address, such as `10.0.0.1`, and its node has one too. Nothing
answers at either. The node's kernel and container runtime are given as
`kwok-v0.8.0`, which is kwok signing its work. And the two commands
that must reach a real container get nowhere:

```text
kubectl logs hello
kubectl exec hello -- ls
```

`no logs found`, and `no exec found`. There is no container to ask.

## Take the pretender away

The middle column of `ps` is each program's state, and `S` means it is
waiting for something to do. A program can be frozen where it stands
with a signal called STOP, and woken later with one called CONT. Freeze
kwok:

```text
pkill -STOP kwok-controller
ps -o pid,stat,comm
```

Its state is now `T`: stopped. It is still there and can do nothing.
Every node in your cluster has, in effect, lost its kubelet. The four
real programs have not been touched.

Now make a wish. There is a manifest for a pod called `orphan` on your
desk.

```text
kubectl apply -f orphan.yaml
kubectl get pods -o wide
```

```text
NAME     READY   STATUS    RESTARTS   AGE   IP         NODE          ...
hello    1/1     Running   0          18s   10.0.0.1   node-000000   ...
orphan   0/1     Pending   0          5s    <none>     node-000001   ...
```

Read `orphan`'s line with care. The API server took the wish: the pod
exists. The scheduler did its work: the pod has a node. And there it
stays, `Pending`, with no address, for as long as you care to wait.

```text
kubectl describe pod orphan
```

One event, from the scheduler: `Successfully assigned`. After that,
nobody has anything to say.

This is the line between the real and the pretended, and you have now
drawn it yourself. Accepting a wish and choosing a node are the control
plane's work, and they went on without kwok. Saying that a pod is
running is the node's work, and with kwok asleep there is nobody to
say it.

A pod on a real cluster that sits `Pending` with a node beside its name
is in this state. The control plane has finished. Look to the node.

## More that waits on a node

Take `hello` away. The `--wait=false` asks `kubectl` not to sit
waiting for it to be gone.

```text
kubectl delete pod hello --wait=false
kubectl get pods
```

`hello` is `Terminating`, and it stays so. Deleting a pod is a wish
too: the API server marks the pod as due to go, and the node's side is
meant to stop the container and report that it has. Until that report,
the record keeps the pod. With no node to report, it is kept for ever.

Now a larger wish:

```text
kubectl create deployment web --image=registry.example.org/school/terakoya:0.1.0 --replicas=3
kubectl get deployments,pods -o wide
```

The controller manager is real and awake, so the Deployment's three
pods were made at once, and the scheduler has spread them over the
nodes. All three are `Pending`. The Deployment says `0/3` ready, which
is the truth.

## Do its work by hand

What does kwok do, when it is awake? Nothing but write into the record.
You can write there as well. This says, of `orphan`, that it is
running:

```text
kubectl patch pod orphan --subresource=status --type=merge -p '{"status":{"phase":"Running"}}'
kubectl get pods
```

`orphan` is `Running`. You have just done by hand what kwok does, and
what a kubelet does when a container has truly started. (A kubelet
writes a good deal more: the address, and that each container is
ready, which is why `orphan` still shows `0/1`.)

There is a caution in this for real clusters. The word `Running` is a
report, written by a program. It is as good as the program that wrote
it. On a real cluster that program is the kubelet, which checks before
it writes.

## Wake it

```text
pkill -CONT kwok-controller
kubectl get pods -o wide
kubectl get deployments
```

Within a moment everything has caught up. `hello` is gone. `orphan` and
the three `web` pods are `Running` and `1/1`, each with an address. The
Deployment has its `3/3`.

Nobody told kwok what it had missed. It read the record, found pods on
its nodes that were not as they should be, and saw to each: the loop
you know, run by a program that was away for a while. The page on the
control plane said that when a part of a cluster returns, it reads the
record and catches up. You have now watched one do it.

::: vary
<details>
<summary>A node that stops answering is noticed in the end. Would you like to see it?</summary>

It takes patience. Freeze kwok again, and look at the nodes every half
minute or so:

```text
pkill -STOP kwok-controller
kubectl get nodes
```

A kubelet tells the control plane that its node is alive every few
seconds, and kwok sends word for each of its nodes likewise. After about three
and a half minutes of silence the controller manager gives up on them,
and the nodes turn from `Ready` to `NotReady`. `kubectl get events` then
shows `NodeNotReady` for each.

That too is a real program doing its real work: it cannot tell a frozen
pretender from a machine whose power has failed. Wake kwok and the nodes
are `Ready` again.

</details>
:::

::: oku who-leads
A real cluster runs spare schedulers. How do they agree which one acts?
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- The practice cluster is five programs beside your shell: etcd, the
  API server, the scheduler, the controller manager, and kwok.
- With kwok asleep, wishes are still accepted, pods are still made and
  given nodes. Nothing becomes `Running`, and nothing finishes
  `Terminating`. Those are the node's reports.
- `Pending` with a node means the control plane has done its part.
- `Running` is a report written into the record. kwok writes it without
  starting anything. A kubelet writes it when it is so.
- A program that has been away reads the record and catches up.

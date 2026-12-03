+++
title = "Inside a running pod"
summary = "What kubectl logs and kubectl exec do, where they reach, and why the practice cluster cannot answer them."
+++

Everything you have done on this path has been reading and writing
the cluster's record. Two commands that you will use every day on a
real cluster do something of another kind. They reach past the
record, into a running container.

- **`kubectl logs POD`** shows what the program in the pod has
  printed.
- **`kubectl exec POD -- COMMAND`** runs a command inside the pod's
  container.

Your practice cluster cannot do either. This page shows why, which is
the best way to understand what they are.

<tera-scene name="reach"></tera-scene>

## What they are for

The pages before this one taught you to ask the **cluster** what is
wrong. That takes you as far as a pod that has been placed and
started. After that the question changes: the cluster has done all it
was asked, and it is the **program** that is misbehaving. The cluster
knows nothing of why. The program may have said.

**`logs`** is how you hear it. A program in a container writes to its
two streams, the ones you learned on the shell path, and the node
keeps what was written. On a real cluster:

```text
kubectl logs web-79875f5494-7gqmn
```

prints it. Add `-f` to go on watching as lines arrive, as with
`tail -f`. Add `--previous` to read what the container before this
one printed, which is what you want when a program keeps stopping:
the reason is in the last lines of the one that died.

**`exec`** is how you look round inside:

```text
kubectl exec web-79875f5494-7gqmn -- ls /srv
```

Everything after the two dashes is the command, run within the
container's walls: it sees the container's files and the container's
processes, and not the node's. People use it to check that a file is
where the program expects, or that one pod can reach another.

## What yours says

Honesty requires that you see it. On any earlier page's terminal, with
a pod running, these are the answers:

```text
kubectl logs ledger
```

```text
Error from server (BadRequest): no logs found for container "server" in pod "default/ledger"
```

```text
kubectl exec ledger -- ls
```

```text
error: Internal error occurred: ... no exec found for container "server" in pod "default/ledger"
```

Both are true. There is no container, so there is nothing it printed
and nowhere to run `ls`. These are not the messages a real cluster
gives, and you need not learn them.

Notice which half of each command did work. `kubectl` reached the API
server. The API server found the pod in the record, and its container
by name: the messages quote both. Everything up to the node was real.

::: vary
<details>
<summary>A pod on a real cluster shows <code>CrashLoopBackOff</code>. <code>kubectl describe pod</code> says only that the container keeps stopping. What do you type next?</summary>

`kubectl logs POD --previous`. The cluster can tell you that the
program stopped, and how many times. Only the program can tell you
why, and it most likely did, in the last thing it printed before it
went.

</details>

<details>
<summary>A pod is <code>Pending</code>. Is there any use in <code>kubectl logs</code>?</summary>

None. A Pending pod has no node, so no container was ever started,
and nothing was printed. This is the cluster's affair still:
`kubectl describe pod`, and read the scheduler's reason.

Knowing which side of that line a fault lies on saves the most time
of all. Not placed, or not started: ask the cluster. Started and
misbehaving: ask the program.

</details>

<details>
<summary>With <code>exec</code> you could go into a container and mend a file by hand. Why is that nearly always the wrong thing to do?</summary>

Because of everything this path has taught. The change is in one
container's top layer. It is lost when that container is replaced, it
is absent from the other pods of the same Deployment, and it is
written in no file. Tomorrow nobody will know it was made.

Look with `exec`. Mend by changing the image or the manifest.

</details>
:::

::: oku pretending
What does your practice cluster do when its pretender is put to sleep?
:::

::: master
Hold the two halves apart. There is what the cluster knows: wishes,
placement, status, events. And there is what only the program knows.
`get`, `describe` and `events` are for the first. `logs` and
`exec` are for the second. A good deal of time is lost by people
reading a program's logs for a pod the scheduler never placed, or
describing over and over a pod whose program is simply printing its
own error.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- `kubectl logs POD` shows what the pod's program printed. `-f`
  follows, `--previous` shows the container before this one.
- `kubectl exec POD -- COMMAND` runs a command inside the container.
- Both go through the API server to the kubelet on the pod's node,
  and need a running container. The practice cluster has none.
- The cluster's side: `get`, `describe`, events. The program's side:
  `logs`, `exec`.
- Look with `exec`. Mend with the manifest.

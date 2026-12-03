+++
title = "How much: CPU and memory"
summary = "The units requests and limits are written in, reading what a node has promised, and filling a cluster until a pod is left waiting."
+++

Requests and limits are numbers, and the numbers have units that are
easy to misread. Then you will fill a small cluster and read what it
says when it is full.

## The units

**CPU** is counted in whole processors, or in thousandths of one. A
thousandth is written with an `m`, for **millicpu**.

| written | means |
|---|---|
| `1` | one whole CPU |
| `500m` | half of one |
| `250m` | a quarter |
| `100m` | a tenth |

A request of `500m` is not a slower processor. It is half of one
processor's time, set aside.

**Memory** is counted in bytes, with a letter for size. Machines
count memory in powers of two, and Kubernetes has units for that,
written with an `i`.

| written | means |
|---|---|
| `128Mi` | 128 × 1024 × 1024 bytes |
| `1Gi` | 1024 Mi |
| `1G` | 1000 × 1000 × 1000 bytes: a little less than `1Gi` |

`Mi` and `Gi` are the ones to write. Beware of one slip above all.
A small `m` after a memory figure is a thousandth, as it is for CPU,
so `128m` of memory is about an eighth of one byte. Kubernetes
accepts it, with one line of warning that is easily missed among the
rest. It is the wrong letter by one key, and nothing runs in an eighth
of a byte.

## In a manifest

```text
cat cook.yaml
```

<tera-term name="kube-units"></tera-term>

The new part is under the container:

```text
          resources:
            requests:
              cpu: 500m
              memory: 256Mi
            limits:
              cpu: "1"
              memory: 512Mi
```

Each pod of this Deployment asks for half a CPU and 256Mi to be set
aside, and may use up to one CPU and 512Mi. (The `"1"` is in quotes
so that it is read as text like the others. Either way is accepted.)

## What a node has promised

::: tehon
The nodes on this page are small ones: 2 CPUs and 4Gi each.

```text
kubectl apply -f cook.yaml
kubectl get pods -o wide
kubectl describe node node-000000
```

In the description, find `Allocatable`: what the node has to
promise. Then, near the end, the account of what it has promised:

```text
Non-terminated Pods:          (2 in total)
  Namespace  Name                   CPU Requests  CPU Limits  Memory Requests  Memory Limits  Age
  ---------  ----                   ------------  ----------  ---------------  -------------  ---
  default    cook-59c45755f4-85z24  500m (25%)    1 (50%)     256Mi (6%)       512Mi (12%)    2s
  default    cook-59c45755f4-qh987  500m (25%)    1 (50%)     256Mi (6%)       512Mi (12%)    2s
Allocated resources:
  Resource           Requests     Limits
  --------           --------     ------
  cpu                1 (50%)      2 (100%)
  memory             512Mi (12%)  1Gi (25%)
```

Two of the three pods were placed on this node (on yours it may be
one). Between them they have been promised one CPU, which is half of
what the node has. That table is the scheduler's sum, written out.
:::

## Full

::: copy
Before you run the next command, work it out. Each pod asks for 500m.
Each node has 2 CPUs. There are two nodes. How many pods can there be?

```text
kubectl scale deployment cook --replicas 10
kubectl get pods
```

Eight are `Running` and two are `Pending`. Four halves fill a node,
and there are two nodes. Ask one of the waiting pods why it waits,
using its name as your terminal shows it:

```text
kubectl describe pod cook-59c45755f4-b6jm5
```

The answer is the last line, under `Events`:

```text
Warning  FailedScheduling  default-scheduler  0/2 nodes are available: 2 Insufficient cpu. ...
```

Of two nodes, none will do, and for both the reason is the same: not
enough CPU left to promise. Memory was never the difficulty. Eight
pods at 256Mi are 2Gi, and the nodes have 8Gi between them.

The wish cannot be met as it stands, so make a wish that can. Bring
it down to eight:

```text
kubectl scale deployment cook --replicas 8
kubectl get pods
```

All `Running`, none waiting. Look at either node once more with
`describe`: CPU requests stand at `2 (100%)`.
:::

::: vary
<details>
<summary>The nodes are full by CPU. Would a pod that asks for no CPU at all, and 1Gi of memory, be placed?</summary>

Yes. It asks for nothing that has run out. Each node has promised 1Gi
of its 4Gi of memory, and no CPU is requested.

"Full" is always full of something. Read which resource the scheduler
names.

</details>

<details>
<summary>In <code>cook.yaml</code>, set the memory request to <code>1Gi</code>, leave the limit at <code>512Mi</code>, and apply. What happens?</summary>

It is refused:

```text
The Deployment "cook" is invalid: ... Invalid value: "1Gi": must be less than or equal to memory limit of 512Mi
```

A promise of more than the ceiling makes no sense, and the API server
will not write it down. Put it back.

</details>

<details>
<summary>The table in <code>describe node</code> showed requests and limits. Did anything on this page show how much CPU the pods are really using?</summary>

No, and on this cluster nothing could: no container is running, so
nothing is being used. Everything you read was promises.

On a real cluster, use is measured by a separate part, and shown by
`kubectl top`. Keep the two apart in your mind even there. The
scheduler placed these pods by the promises alone.

</details>
:::

::: master
Before you scale anything up, do the sum you did here: what each pod
asks for, times how many, against what the nodes have left. It is two
lines of arithmetic. People skip it, find half their new pods
Pending, and call it a problem with the cluster.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- CPU: `1` is a whole processor, `500m` is half. `m` is thousandths.
- Memory: write `Mi` and `Gi`. A small `m` on memory is a mistake
  that is accepted with no more than a warning.
- `resources` under a container holds `requests` and `limits`. A
  request may not be greater than its limit.
- `kubectl describe node` shows what a node has (`Allocatable`) and
  what it has promised (`Allocated resources`).
- A pod that fits nowhere is `Pending`, and its events say which
  resource ran out: `Insufficient cpu`.

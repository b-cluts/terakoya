+++
title = "Who keeps the record"
summary = "The control plane: the API server, the record, the scheduler and the controllers, and which of them the practice cluster truly runs."
+++

The containers subject ended at the door of a cluster. You saw a wish
written into a record, a kubelet on a node reading it, and a container
started because of it. On this subject you go through the door, and
work a cluster with your own hands.

A cluster of this kind is called **Kubernetes**. The name is long, and
people write it **k8s**: a k, eight letters, an s. The tool you type to
is **kubectl**.

Before the terminal, one more picture. The last one showed the record
as a single box. It is kept by a small group of programs, and knowing
which program does what will explain nearly everything the terminal
says to you later.

<tera-scene name="plane"></tera-scene>

## Four programs and a rule

The group is called the **control plane**.

- The **API server** is the door. Every question and every wish goes to
  it, yours and every other program's.
- **etcd** is the record itself: a store of everything that has been
  wished for, and of what is so. Only the API server touches it.
- The **scheduler** finds a node for each pod that has none.
- The **controller manager** runs the loops that keep larger wishes,
  such as "three of these".

On each node, the **kubelet** does what the record says should be done
there, and reports back.

The rule is this: **nobody gives anybody orders**. No program in the
picture tells another what to do. Each one watches the record, through
the API server, for the part that is its own business, and acts when
that part changes. You wrote a wish. The scheduler saw a pod without a
node. The kubelet saw a pod on its node that was not running. Each
acted on what it read, and wrote down what it had done for the next to
read.

## The cluster you will be given

A real cluster needs several machines. You will have one that fits
inside your own pod, and you should know exactly what it is before you
trust it.

Its control plane is real. The API server, etcd, the scheduler and the
controller manager are the same programs, of the same version, that
run real clusters. Whatever they say to you, they would say anywhere.

Its nodes are not real. A program called **kwok** stands in for every
kubelet. When a pod is placed on a node, kwok writes into the record
that the pod is running. It starts no container. There is no server
behind the word Running.

So on these pages, everything about the record is true: what you may
wish for, how the cluster answers, how wishes are kept, where pods are
placed and why. What cannot be shown is a container's own life: what
it prints, and what goes on inside it. One page near the end is about
exactly that, and says what you will find on a real cluster.

The Kubernetes dojo drills on a practice cluster of the same kind, so
this is also the instrument you will be examined on.

::: vary
<details>
<summary>The scheduler chooses a node for a pod. Does it start the pod there?</summary>

No. It writes its choice into the record, and that is the end of its
part. The kubelet on the chosen node reads the record, finds a pod
placed on its node that is not running, and has it started.

When a pod will not start, this tells you where to look. A pod with no
node has not got past the scheduler. A pod with a node, and not
running, is the node's affair.

</details>

<details>
<summary>The API server stops for a minute. What happens to the containers that are already running?</summary>

Nothing. They are processes on their nodes, and they go on running.
What stops is change: no wish can be made or altered, and nothing that
goes wrong in that minute is put right, because no program can read
the record. When the API server returns, every loop reads the record
again and catches up.

</details>

<details>
<summary>On the practice cluster the record will say a pod is Running. What is true, and what is not?</summary>

It is true that the wish was accepted, that the scheduler found a node
with room, and that the cluster now counts that pod as running, in
every sum it does.

It is not true that a program is running. Nothing was started.

</details>
:::

::: master
When something in a cluster is not as you expect, ask which program's
business it is. Was the wish accepted at all? That is the API server.
Has the pod a node? The scheduler. Is it on a node and not running?
The kubelet, and the image. Are there fewer pods than were wished for?
A controller. People who are quick at mending clusters are not quick
typists. They know whom to ask.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- **Kubernetes** (k8s) is worked through **kubectl**, which speaks only
  to the **API server**.
- The record is **etcd**. Only the API server reads and writes it.
- The **scheduler** gives a pod a node. The **kubelet** on that node
  has it run. The **controller manager** keeps the larger wishes.
- No program orders another. Each watches the record and acts on its
  own part.
- The practice cluster has a real control plane and pretended nodes.
  What the record says is true. No container runs.

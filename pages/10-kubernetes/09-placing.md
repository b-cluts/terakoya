+++
title = "Room on a node"
summary = "How the scheduler chooses a node: each pod says what it asks for, each node has so much to promise, and a pod that fits nowhere waits."
+++

On the first containers page, a container was a process with walls,
and one of the things the walls decided was how much memory the
process might have. On a cluster, somebody has to decide which machine
each of those processes goes on, and must not put more on a machine
than it can carry.

That somebody is the scheduler. How it decides is simple, and a little
surprising. There is no terminal on this page. The next one has you
fill a cluster until it is full.

<tera-scene name="place"></tera-scene>

## Requests and limits

Two numbers may be written for each container, for each of CPU and
memory, and they do different work.

A **request** is what the pod asks to have set aside for it. The
scheduler uses requests, and only requests, to place pods: it will put
a pod on a node only if the node's room, less everything already
promised to the pods there, still covers what this one asks for. A
request is a promise made to the pod.

A **limit** is a ceiling: the most the container may use once it is
running. The scheduler takes no interest in it. It is enforced on the
node, by the same walls the containers subject described.

Between the two there is slack, and that is deliberate. A program
that mostly idles and now and then works hard can ask for a little,
be allowed a lot, and share a node with others like it.

## What the scheduler does not know

The scheduler adds up promises. It does not measure. Take that in,
because it explains the two commonest puzzles about a full cluster.

**A cluster can be full while its machines are idle.** If every pod
asked for much more than it uses, the nodes' promises are all given
away, and a new pod waits, though the processors are doing almost
nothing.

**A cluster can be overloaded while it has room.** A pod that states
no request asks for nothing, fits anywhere, and is counted as nothing.
A node can be given any number of them. What happens when they all
start to work is the node's problem, and becomes yours.

So requests ought to be honest: near what the program really needs to
do its work.

::: vary
<details>
<summary>A pod asks for 3 CPUs. Every node has 2. No other pod is running anywhere. What happens?</summary>

It waits for ever. No node could hold it even when empty, and removing
other pods will not help. The scheduler's reason will say that no
node has enough CPU, and nothing more will happen until there is a
larger node, or the request is made smaller.

A waiting pod is not in itself a fault in the cluster. Often it is the
cluster saying, correctly, that what was asked cannot be had.

</details>

<details>
<summary>A node has 4Gi of memory. Pods on it have requests that add up to 3Gi, and limits that add up to 6Gi. Is that allowed? What does it mean?</summary>

It is allowed. Placing is by requests, and 3Gi fits in 4Gi. The limits
come to more than the node has, which is called being overcommitted:
if every pod went to its ceiling at once, there would not be enough.

It is a wager that they will not all do so together, and for most
work it is a sound one. When it is lost, the node must take memory
back from something, and it does that by ending containers.

</details>

<details>
<summary>Why does a pod that fits nowhere wait, and not fail?</summary>

Because the cluster keeps wishes, and things change. A pod elsewhere
may finish. A node may be added. The scheduler tries each waiting pod
again when anything changes, and places it the moment it fits.

</details>
:::

::: master
State a request for everything you run, and make it a number you have
reason to believe. A pod without one is invisible to the scheduler,
and a pod with a careless one either wastes a node or crowds its
neighbours. The scheduler can only be as sensible as the numbers it is
given.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- The scheduler places a pod on a node whose room, less what is
  already promised, covers the pod's **request**.
- It counts what was asked for, never what is being used.
- A pod that fits nowhere waits as `Pending`, with the reason
  recorded, and is tried again when anything changes.
- A **limit** is a ceiling on what a running container may use,
  enforced on the node. The scheduler does not look at it.
- Requests should be honest.

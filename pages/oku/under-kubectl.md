+++
title = "What kubectl is really saying"
summary = "Every kubectl command is a request to an address on the API server. You can see the requests, and make them yourself."
+++

The first page of this subject said that `kubectl` speaks only to the
API server. This room listens in. What passes between them is plainer
than you might expect, and once you have seen it, a manifest's first two
lines will never again look like ceremony.

## Listening in

`kubectl` will say what it is doing if you ask it to be talkative. The
flag is `-v`, with a number for how much.

```text
kubectl get pods -v=6
```

<tera-term name="oku-under-kubectl"></tera-term>

It prints a dozen lines about its own affairs, and then, just before the
answer, one that matters:

```text
"Response" verb="GET" url="https://127.0.0.1:32764/api/v1/namespaces/default/pods?limit=500" status="200 OK"
```

That is the whole conversation. `kubectl` made one request, of the kind
a browser makes when it fetches a page.

- **GET** is the verb: "give me what is at this address".
- **`https://127.0.0.1:32764`** is the API server. `127.0.0.1` means
  "this very machine", which is right, because your practice cluster
  runs beside your shell. The number after the colon may differ on your
  desk.
- **`/api/v1/namespaces/default/pods`** is the address of what was
  asked for: the pods of the namespace `default`.
- **200 OK** is the server's answer: "here it is".

## Asking it yourself

`kubectl` will also send a request to any address you give it and hand
you the answer untouched.

```text
kubectl get --raw /api/v1/namespaces/default/pods
```

```text
{"kind":"PodList","apiVersion":"v1","metadata":{"resourceVersion":"..."},"items":[]}
```

This is what the server truly says. It is written in **JSON**, a form
which holds the same three ideas as YAML with more punctuation: names
and values, things inside braces, and lists inside square brackets. The
answer is a list of pods with nothing in `items`. The neat table that
`kubectl get pods` draws, or its "No resources found", is `kubectl`
being kind to you.

Give the cluster a pod and ask again. JSON on one line is hard on the
eyes, so pass it through `jq .`, a tool that sets it out:

```text
kubectl apply -f hello.yaml
kubectl get --raw /api/v1/namespaces/default/pods | jq .
```

There is the pod, in full, just as `-o yaml` would show it and in the
other notation. One pod has an address of its own, which is the list's
address and its name:

```text
kubectl get --raw /api/v1/namespaces/default/pods/hello | jq .status.phase
```

And when there is nothing at an address, the server says so in the way
any web server does:

```text
kubectl get pod nobody -v=6
```

Find the response line: `status="404 Not Found"`. The message
`Error from server (NotFound)` is `kubectl` putting that into words.

## The address is the manifest

Look again at the address, beside the top of the manifest.

```text
/api/v1/namespaces/default/pods/hello

apiVersion: v1
kind: Pod
metadata:
  name: hello
```

The four parts every manifest begins with are where the thing lives.
`apiVersion` and `kind` choose the shelf, and the namespace and name
find the thing on it. When you hand over a manifest, `kubectl` reads
those lines to learn where to send it.

Not everything is under `/api/v1`. Ask what kinds there are:

```text
kubectl api-resources
```

Each row is a kind, with the name used in addresses on the left and its
`APIVERSION` beside it. Find `deployments`. Its version is `apps/v1`,
which is what a Deployment's manifest says on its first line. The kinds
that came first, pods and services and nodes among them, are under
`/api/v1`. The rest are in named groups under `/apis`:

```text
kubectl get --raw /apis/apps/v1/namespaces/default/deployments
```

An empty `DeploymentList`. And look at the `NAMESPACED` column: a node
belongs to no namespace, so its address has none.

```text
kubectl get --raw /api/v1/nodes | jq '.items[].metadata.name'
```

## Other verbs

Reading is GET. Making something is **POST**: "here is a new thing for
this list". There is a pod written out as JSON on your desk.

```text
cat second.json
kubectl create --raw /api/v1/namespaces/default/pods -f second.json
kubectl get pods
```

The server answers with the pod as it recorded it, and there it is,
`Running`. You made a pod with no help from `kubectl` but the carrying.

::: vary
<details>
<summary>Send the server YAML in the same way: <code>kubectl create --raw /api/v1/namespaces/default/pods -f hello.yaml</code>. What happens?</summary>

```text
Error from server (BadRequest): ... json parse error: invalid character 'a' looking for beginning of value
```

The server was expecting JSON, and the `a` it choked on is the first
letter of `apiVersion`. YAML is for people. Every time you have applied
a manifest, `kubectl` has turned it into JSON on the way.

</details>

<details>
<summary>Make <code>third.yaml</code>, a copy of <code>hello.yaml</code> with the name <code>third</code>, and run <code>kubectl apply -f third.yaml -v=6</code> twice. What requests does each make?</summary>

The first time, among the lines: a GET of `.../pods/third` answered
`404 Not Found`, and then a POST to `.../pods` answered `201 Created`.
`apply` looks before it acts. Finding nothing, it makes the pod.

The second time: the GET is answered `200 OK`, and there is no POST at
all. The pod is there and is as the file says, so `apply` has nothing
to send. That is `unchanged`, seen from underneath.

</details>

<details>
<summary>Run <code>kubectl get pods -l app=hello -v=6</code>. Where does the label go?</summary>

Into the address: `.../pods?labelSelector=app%3Dhello&limit=500`. What
follows the `?` narrows the question, and `%3D` is how an address
spells `=`. The server does the choosing, and sends back only the pods
that match.

</details>
:::

Taking something away is the verb **DELETE**, sent to the thing's own
address:

```text
kubectl delete --raw /api/v1/namespaces/default/pods/second
kubectl get pods
```

## Being told

One more kind of request explains how the whole cluster works. The
scheduler and the controllers do not ask the server over and over
whether anything is new. They ask once, to be told.

There is a small script on your desk that asks the same way. Read it:

```text
cat listen.sh
```

It is a GET for the pods with `watch=1` added, which means "do not
answer and hang up; stay, and send me each change as it happens". The
second line has `jq` keep four facts from each message. It gives up
after fifteen seconds.

Start it listening, with `&` so that your prompt comes back, and at once
take the pod `hello` away and make it again:

```text
sh listen.sh &
kubectl delete -f hello.yaml
kubectl apply -f hello.yaml
```

Lines arrive among your commands. First one marked `ADDED` for each pod
that was already there. Then the end of the old `hello`, closing with a line
marked `DELETED`, and then the life of the new one:

```text
{"type":"ADDED","name":"hello","node":null,"phase":"Pending"}
{"type":"MODIFIED","name":"hello","node":"node-000001","phase":"Pending"}
{"type":"MODIFIED","name":"hello","node":"node-000001","phase":"Running"}
```

Read it against the page on the loop. The wish is written down: a pod
with no node. The scheduler, which was listening exactly as you are,
hears of it and writes in a node. Then the node's side hears of that and
writes `Running`. Each line is one program changing the record and every
other program being told.

::: oku same-wish
What does the server do when two people change the same thing at once?
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- Every `kubectl` command is a request to an address on the API server.
  `-v=6` shows the requests, and `kubectl get --raw ADDRESS` makes one.
- The verbs are GET to read, POST to make, DELETE to take away. The
  answers are numbers with meanings: 200 OK, 201 Created, 404 Not Found.
- A manifest's `apiVersion`, `kind`, namespace and name are its address.
- The server speaks JSON. YAML and tables are `kubectl`'s doing.
- With `watch`, a program is told of each change as it happens. That is
  how every part of a cluster knows when to act.

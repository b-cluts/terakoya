+++
title = "Services at the terminal"
summary = "Writing a Service for a Deployment, reading the list of addresses behind it, and seeing the list follow the pods."
+++

The Deployment `web` from two pages back is running on this page's
cluster, with three pods. You will put a Service in front of them.

<tera-term name="kube-service"></tera-term>

## Writing it

::: tehon
A Service's manifest is short. With nano, make a file
`web-service.yaml`:

```text
apiVersion: v1
kind: Service
metadata:
  name: web
spec:
  selector:
    app: web
  ports:
    - port: 80
      targetPort: 8080
```

A Service called `web`, for pods labelled `app=web`, spoken to on
port 80, passing to port 8080 of the pods. The Deployment's manifest
is on the desk as `web.yaml`: look in it for the two things this
file must agree with, the label and the container's port.

```text
kubectl apply -f web-service.yaml
kubectl get services
```

```text
NAME         TYPE        CLUSTER-IP   EXTERNAL-IP   PORT(S)   AGE
kubernetes   ClusterIP   10.0.0.1     <none>        443/TCP   38s
web          ClusterIP   10.0.0.204   <none>        80/TCP    1s
```

Yours is the second. (The first is the cluster's own: it is how pods
reach the API server.) `CLUSTER-IP` is the address that stays. Yours
may be a different number. `ClusterIP` under `TYPE` says the Service
can be reached from inside the cluster only, which is the ordinary
kind.
:::

## The list behind it

::: copy
The list of addresses is a thing of its own kind, an
**EndpointSlice**, which the cluster makes and keeps for every
Service:

```text
kubectl get endpointslices
```

```text
NAME        ADDRESSTYPE   PORTS   ENDPOINTS                    AGE
web-w8rp8   IPv4          8080    10.0.0.2,10.0.1.2,10.0.0.1   1s
```

Three addresses, on port 8080. Compare them with the pods' own:

```text
kubectl get pods -o wide
```

They are the same three. The whole Service can be read in one place:

```text
kubectl describe service web
```

Find `Selector`, `Port`, `TargetPort` and `Endpoints`. That last
line is the one to look at first whenever a Service is in doubt.

Now change the pods and leave the Service alone:

```text
kubectl scale deployment web --replicas 5
kubectl get endpointslices
```

Five addresses. Nobody told the Service.
:::

(You used `scale` there and not the file. For a lesson it is the
shorter way, and you know now what it costs.)

## Breaking it on purpose

::: vary
In `web-service.yaml`, change the selector to `app: wbe`, and apply
it.

<details>
<summary>What did <code>apply</code> say? What do <code>kubectl get endpointslices</code> and <code>kubectl describe service web</code> show?</summary>

`service/web configured`, with no complaint. The slice shows
`<unset>` where the addresses were, and `describe` shows the new
selector, and after `Endpoints:` nothing at all.

The Service is there and the pods are there. All five are Running.
Nothing is reported as wrong anywhere, and nothing sent to the Service
would arrive. Put the selector right and apply again, and the five
addresses return.

</details>

<details>
<summary>Delete one of the web pods and look at the slice again. What changed?</summary>

One address has gone and another has come. The Deployment replaced
the pod, the replacement has a new address and the same label, and the
list was brought up to date. Anything using the name `web` would not
have known.

</details>

<details>
<summary>On this practice cluster, could you send a request to 10.0.0.204 and get a page back?</summary>

No, and it is worth being exact about why. The Service, its address
and its list are all real records, kept by real controllers, just as
on any cluster. And nothing is listening at any address on the list,
because on this cluster no container runs. There are no web servers
behind the word Running.

On a real cluster, a request to the Service's address from inside the
cluster is passed to one of the pods on the list, and the server
there answers.

</details>
:::

::: master
Make "what is behind it?" the first thing you ask of any Service:
`kubectl describe service NAME`, and read `Endpoints`. An empty line
there settles in two seconds what could otherwise take an hour, and
sends you to compare the selector with the labels on the pods.
:::

## <span lang="ja">心得</span> kokoroe · to carry with you

- A Service's manifest gives a `selector` and `ports`. Both must
  agree with the pods: their label, and the port they listen on.
- `kubectl get services` shows each Service's lasting address.
- The list behind a Service is an **EndpointSlice**:
  `kubectl get endpointslices`.
- `kubectl describe service NAME` shows selector, ports and
  `Endpoints` together. An empty `Endpoints` means the selector
  matches no ready pod.
- The list follows the pods. The Service itself is never edited for
  it.

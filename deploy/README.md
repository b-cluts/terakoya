# Putting the terakoya on a k3s cluster

This is for a small k3s cluster on your own network, such as a pair of
Raspberry Pi 5s. It assumes k3s is installed with what it brings by default
(Traefik, local-path storage, its own network policy) and that `kubectl`
talks to it.

**None of this has been run on a cluster yet.** The images were built and
run on a desk machine, and the manifests were checked against the Kubernetes
schemas. The section at the end lists what is still unproven.

## What gets deployed

| Piece | Image | What it is |
|---|---|---|
| `site` | `terakoya` | The pages, the copybook ledger, the shihan pages |
| `runner` | `terakoya-runner` | Compiles and runs students' Rust programs |

Students reach `site` through Traefik. Only `site` can reach `runner`, and
`runner` can reach nothing. The ledger is kept on a volume. The shihan's key
is a secret you make by hand.

## 1. Build the images

On a desk machine, from the top of the repository:

    tools/fetch-vendor.sh
    tools/build-image.sh

This makes both images for arm64 and writes them to `dist-image/` as files:
`terakoya-0.1.0-arm64.tar` (about 18 MB) and `terakoya-runner-0.1.0-arm64.tar`
(about 1 GB, because it holds the Rust compiler). It works on an x86 machine
with no emulator. `tools/build-image.sh` describes its settings.

## 2. Carry the images to the cluster

With no registry, copy the files to **each Pi** and load them there:

    scp dist-image/*.tar pi-one:
    ssh pi-one sudo k3s ctr images import terakoya-0.1.0-arm64.tar
    ssh pi-one sudo k3s ctr images import terakoya-runner-0.1.0-arm64.tar

A pod can only start on a Pi that holds its image, so do this on every Pi.

If you run a registry instead, build with `PREFIX=your.registry:5000`, push
both images, and change `newName` in `k3s/kustomization.yaml` to match.

## 3. Make the shihan's key

    kubectl apply -f deploy/k3s/namespace.yaml
    head -c 24 /dev/urandom | base64 | tee /dev/stderr \
      | kubectl -n terakoya create secret generic shihan --from-file=shihan-key=/dev/stdin

The key is printed once; write it down. It is the password the browser asks
for at `/shihan/` (any user name will do). The site will not start until
this secret exists.

## 4. Choose the name

Edit `host:` in `k3s/ingress.yaml`. It must be a name the students' machines
turn into the address of one of the Pis. The file says more.

## 5. Apply

    kubectl apply -k deploy/k3s
    kubectl -n terakoya get pods

Both pods should become `Running` and `1/1`. Then open the name you chose.
`kubectl -n terakoya logs deploy/site` shows what the server said as it
started, including whether it has a key and a runner.

## Changing things later

**New pages or a new server.** Build again, load the new files on each Pi,
then `kubectl -n terakoya rollout restart deploy/site deploy/runner`. If you
gave the build a new `VERSION`, change `newTag` in the kustomization and
apply instead.

**Without Rust.** Take `runner.yaml` out of the kustomization's list and the
`TERAKOYA_RUNNER` line out of `site.yaml`. Rust boxes then tell the student
that the brush cannot be reached. Everything else works.

**A new key.** Delete the secret, make it again as in step 3, and restart
the site.

## The ledger

The ledger is the only thing here that cannot be made again. On k3s the
volume is a folder on one Pi's disk, under `/var/lib/rancher/k3s/storage/`.

To keep a copy, use the link on the shihan's roster page, or:

    curl -u shihan:THE-KEY http://YOUR-NAME/shihan/ledger.jsonl -o ledger.jsonl

To put a copy back, stop the site, place the file, and start it again:

    kubectl -n terakoya scale deploy/site --replicas=0
    # on the Pi that holds the volume:
    sudo cp ledger.jsonl /var/lib/rancher/k3s/storage/pvc-*_terakoya_ledger/ledger.jsonl
    sudo chown 65532:65532 /var/lib/rancher/k3s/storage/pvc-*_terakoya_ledger/ledger.jsonl
    kubectl -n terakoya scale deploy/site --replicas=1

## What the runner is trusted with

The runner executes whatever a student types. Around each program there is
a time limit, a memory limit, a file-size limit and a process limit, and
whatever a program starts is killed with it. Around the pod there is no
network, a read-only file system, no privileges, no cluster token, and a cap
on memory and CPU.

On a desk machine, in a container locked down the same way, it was sent a
program that copies itself without end, one that hides a child from the
kill, one that writes without end and one that eats memory. Each was
stopped, and the runner went on serving.

Two things it does not have:

- **Students are not separated from each other.** All programs run as one
  user in one pod. While two run at once, one could read the other's
  folder or stop the other's program, and any program can stop the runner
  (the cluster starts it again).
- **The kernel is shared with the Pi.** A container is not a virtual
  machine. Do not put the runner on a machine that holds anything precious.

The shared runner is for getting the school up and trying it. It is not
the plan.

## Planned: a pod for each student

Ruled on 2026-11-28: each student is to have a separate, secured pod of
their own for Rust. The one shared runner stays only until that is built.
What it needs:

- Something that starts a student's pod when they first run a program,
  sends their programs to it, and removes it after they have been idle. It
  needs leave to create and delete pods in one namespace and nothing more.
- A way to know which student a request comes from that a student cannot
  forge. The copybook id a browser makes up is not that. Ruled on
  2026-11-28: in real deployment students sign in with **GitLab**. The
  server does not need to speak to GitLab itself: a sign-in proxy in front
  of the site does, and names the student in a request header, which the
  server already accepts (`TERAKOYA_USER_HEADER`). The proxy and its wiring
  into the ingress are not written yet.
- A cap on how many pods may exist at once, and what a student sees when
  the Pis are full.
- Network rules so that a student's pod can be reached only by the site and
  can reach nothing, as the shared runner is now.

The runner image and program serve as they are: one per student instead of
one for all.

## Not yet proven

- Nothing has been applied to a real cluster. The network rules, the storage
  and the ingress are written from how k3s is documented to behave.
- The arm64 images have been built but never started on a Pi. The x86
  images made from the same files run, and pass the browser tests. The two
  arm64 programs were also run under an emulator, and the arm64 Rust
  compiler compiled a program there, but did not link or run one.
- "No network for the runner" is the cluster's doing, so it is untested
  until there is a cluster. Test it there: a program that tries to connect
  anywhere should fail.
- How long a Pi 5 takes to compile a student's program is not measured. The
  limit is 30 seconds; on a desk machine it takes a third of a second.
- Loading an image named `localhost/...` with `k3s ctr images import` and
  running it with `imagePullPolicy: IfNotPresent` is the usual way, but it
  has not been tried here.

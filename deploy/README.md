# Putting the terakoya on a k3s cluster

This is for a small k3s cluster on your own network, such as a pair of
Raspberry Pi 5s. It assumes k3s with what it brings by default (Traefik,
local-path storage, its own network policy).

All of it has been run on a one-Pi cluster (a Raspberry Pi 5, Debian 13,
k3s v1.37), with and without the sign-in door, and the browser tests pass
against it. The section at the end lists what is still unproven.

## 0. A cluster, and kubectl

On each Pi, Raspberry Pi OS needs one setting before k3s will start. If
`cat /sys/fs/cgroup/cgroup.controllers` does not list `memory`, add
` cgroup_memory=1 cgroup_enable=memory` to the end of the single line in
`/boot/firmware/cmdline.txt` and reboot. Then, on the first Pi:

    curl -sfL https://get.k3s.io | sh -s - --write-kubeconfig-mode 644

To work from a desk machine that has `kubectl`, copy the cluster's access
file from the Pi and point it at the Pi's address (the certificate is made
out to the address, not to a `.local` name):

    scp USER@THE-PI:/etc/rancher/k3s/k3s.yaml ~/.kube/config
    sed -i 's/127.0.0.1/THE-PI-ADDRESS/' ~/.kube/config
    chmod 600 ~/.kube/config

## What gets deployed

| Piece | Image | What it is |
|---|---|---|
| `site` | `terakoya` | The pages, the copybook ledger, the shihan pages |
| `runner` | `terakoya-runner` | Compiles and runs students' Rust programs |
| (with sign-in) a pod per student | `terakoya-runner`, `terakoya-jj`, `terakoya-cargo`, `terakoya-kube` | The same for one student alone; a terminal with jj; a terminal with cargo; a terminal with kubectl and a practice cluster |

Students reach `site` through Traefik. Only `site` can reach `runner`, and
`runner` can reach nothing. The ledger is kept on a volume. The shihan's key
is a secret you make by hand.

## 1. Build the images

On a desk machine, from the top of the repository:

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

## Building where there is no internet

Everything of ours can be built from a clone of this repository with no
network, given a few things that must already be there. What they are, with
versions and licences, is in [BILL-OF-MATERIALS.md](../BILL-OF-MATERIALS.md).

**What a clone already has:** all the source; the Rust libraries
(`vendor/`); Pyodide (`assets/vendor/pyodide/`); the two browser bundles
(`assets/editor/`). Building the site by itself
(`cargo run --release --manifest-path builder/Cargo.toml`) needs only Rust.

**What the image builds reach for,** and the setting that points each
somewhere else. Give the settings to `tools/build-image.sh` in the
environment:

| Setting | What it must be | Which images need it |
|---|---|---|
| `BUILDER` | An image with Rust and cargo, which already has the Rust target for the cluster's machines (`aarch64-` or `x86_64-unknown-linux-musl`). For the jj image it must be Alpine. | all three |
| `RUNNER_BASE` | An image with `rustc` and a C compiler (`cc`). This is what students' Rust is built and run in, so its Rust should be the version the pages were checked with (1.100). | runner |
| `ALPINE_MIRROR`, `ALPINE_BRANCH` | A mirror of Alpine's packages, and which branch. | jj, cargo, kube |
| `JJ_SOURCE` | Somewhere holding jj's published release archive. It is checked against a pinned checksum wherever it comes from. | jj |
| `RUST_SOURCE` | Somewhere holding Rust's published release archive for musl (`rust-<version>-<arch>-unknown-linux-musl.tar.xz`, about 300 MB for each kind of machine). It is checked against a pinned checksum wherever it comes from. | cargo |
| `KWOK_SOURCE`, `K8S_SOURCE`, `ETCD_SOURCE` | Somewhere holding the published release files of kwok (`v<version>/kwok-linux-<arch>` and `kwokctl-linux-<arch>`), of Kubernetes (`v<version>/bin/linux/<arch>/` with `kube-apiserver`, `kube-controller-manager`, `kube-scheduler` and `kubectl`) and of etcd (`v<version>/etcd-v<version>-linux-<arch>.tar.gz`). Seven files for each kind of machine, about 450 MB together. Each is checked against a pinned checksum wherever it comes from. `Containerfile.kube` gives the versions. | kube |
| `OAUTH2_PROXY_IMAGE`, `KUBECTL_IMAGE`, `DEX_IMAGE` | These three are other projects' images, fetched whole and not built. Each setting is a full image reference to fetch in place of the public one. | `signin` |

For example, with a registry inside at `registry.inside`:

    BUILDER=registry.inside/rust:1.100-alpine \
    RUNNER_BASE=registry.inside/rust:1.100-slim \
    ALPINE_MIRROR=https://mirror.inside/alpine \
    JJ_SOURCE=https://files.inside/jj \
    PREFIX=registry.inside/terakoya ARCH=amd64 tools/build-image.sh

Then name the images you built in `k3s/kustomization.yaml` and
`signin/kustomization.yaml` (`newName`, `newTag`), and in the two pod
templates, `signin/student-pod.json` and `signin/jj-pod.json`, which name
theirs inside the file.

The two other projects' images need not be those exact ones. Anything that
runs oauth2-proxy will do for the door, and anything whose entry point is
`kubectl` will do beside the keeper.

**How far this has been tried.** The site image and the runner image were
built with networking switched off, for the build machine's own kind of
machine, with the base images already present: both built. The jj image was
not tried that way, since it needs a package mirror to stand in for
Alpine's. Building for a different kind of machine than the build machine
needs the builder image to hold that Rust target already; with the public
image it is fetched, which needs the network.

## Signing in

`deploy/k3s` lets anyone on the network in, and a copybook is whoever its
browser says it is. `deploy/signin` puts a door in front: a proxy
(oauth2-proxy) that sends every visitor to a sign-in service and tells the
site who signed in. In the real deployment the sign-in service is GitLab.

    browser -> Traefik -> door -> site
                           \-> the sign-in service (GitLab)

With the door in place, a student's copybook is kept under their sign-in
identity and carries their name without their typing it, and their Rust
runs in a pod of their own ("A pod for each student", below). Nothing but the
door can reach the site, so nobody can claim to be someone else. The shihan
signs in like anyone, and then still needs the key for the shihan pages.

Apply **one** of the three folders: `deploy/k3s` (no door),
`deploy/signin` (the door, with GitLab), or `deploy/signin-stand-in` (the
door, with a stand-in sign-in service, for trying it).

### Trying it on a desk machine

    ARCH=amd64 tools/build-image.sh site
    tools/try-signin.sh
    python3 tools/signin-check.py

The first starts the site, the door and the stand-in on this machine, using
the same settings file the cluster uses. The second drives two browsers
through it.

### On the cluster, with the stand-in

1. `tools/build-image.sh signin` fetches three images for arm64 into
   `dist-image/`: the door's, the stand-in's, and `kubectl`, which stands
   beside the keeper. `tools/build-image.sh jj` builds a fourth: the small
   image with jj for the terminal pages. `tools/build-image.sh cargo`
   builds a fifth: the Rust toolchain behind a terminal, for the last
   pages of the sabi branch. `tools/build-image.sh kube` builds a sixth:
   kubectl and a practice cluster behind a terminal, for the second
   subject of the helm branch. Load them all on each Pi as in
   step 2 above.
2. Put the school's name in `signin-stand-in/settings.env` and
   `signin-stand-in/dex.yaml` (both say where) as well as in
   `k3s/ingress.yaml`. The stand-in needs no name of its own; it answers
   under `/dex` at the school's address.
3. Make the door's secret. The first two values are the stand-in's own,
   written in `dex.yaml`; the third is a random key for sealing cookies.

       kubectl -n terakoya create secret generic door \
         --from-literal=client-id=terakoya \
         --from-literal=client-secret=stand-in-client-secret \
         --from-literal=cookie-secret="$(head -c 32 /dev/urandom | base64 | tr -d '\n' | tr '+/' '-_')"

4. `kubectl apply -k deploy/signin-stand-in`, then open the school. Sign in
   as `hana@example.org` or `taro@example.org`, password `password`.
5. To check it with two browsers:
   `DOOR=http://YOUR-NAME TERAKOYA_SHIHAN_KEY=... python3 tools/signin-check.py`

The stand-in's students and password are in a public file. It is for trying
the door and must not be left guarding anything.

### With GitLab

1. In GitLab, register an application (an administrator can make one for
   the whole instance). Give it the redirect URI
   `https://YOUR-SCHOOL-NAME/oauth2/callback` and the scopes `openid`,
   `profile` and `email`. GitLab shows an application id and a secret.
2. In `signin/settings.env`, set the first three lines: GitLab's address,
   the school's callback address, and whether the school is served over
   https.
3. Make the secret as above, with GitLab's application id as `client-id`
   and its secret as `client-secret`.
4. `kubectl apply -k deploy/signin`.

Not yet known, because no GitLab could be reached from where this was
written:

- **Which name GitLab gives.** The site asks the door for the student's
  user name and falls back to their email address, and failing both shows
  GitLab's number for them. Look at the shihan's roster after the first
  sign-in to see which arrived. If it is not the one you want, the setting
  is `TERAKOYA_NAME_HEADER` in `signin/site-behind-the-door.yaml`. The
  door also has a GitLab-specific mode (`OAUTH2_PROXY_PROVIDER=gitlab`)
  that may serve better; it was not tried.
- **Certificates.** If GitLab's certificate comes from an authority of your
  own, the door must be given that authority's certificate
  (`OAUTH2_PROXY_PROVIDER_CA_FILES`, and a volume holding the file), or it
  will refuse to talk to GitLab.
- **https for the school.** The door's cookie is what makes a browser a
  student. It should only travel over https, so the school's ingress wants
  a certificate before real use.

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

The shared runner is for getting the school up and trying it without a
sign-in door. With the door, each student has a pod of their own.

## A pod for each student

`deploy/signin` (and `deploy/signin-stand-in`) replaces the shared runner
with the **keeper** (`keeper/`). When a signed-in student first runs a Rust
program, the keeper starts a pod for them in the `terakoya-students`
namespace, and sends that student's programs there and nowhere else. A pod
is removed after 15 minutes without a run, and a returning student gets a
fresh one. On a Pi 5 a new pod takes one to two seconds to be ready.

What holds it together:

- **Whose pod it is** comes from the sign-in door, by way of the site. A
  browser cannot name another student; this was tried.
- **A student's pod can reach nothing**, and only the keeper can reach it:
  not another student's pod, not the site, not the cluster, not the
  internet. Tried from inside a pod on the Pi.
- **The keeper may only create, look at and delete pods, in that one
  namespace.** It speaks to the cluster through `kubectl proxy` running
  beside it, which holds the credentials.
- **Two caps.** The keeper stops at 30 pods (`TERAKOYA_KEEPER_MAX_PODS` in
  `signin/keeper.yaml`) and tells the next student every desk is taken. The
  namespace has a quota a little above that (`signin/students.yaml`), which
  holds whatever the keeper does. Each pod may use one core and 1 GiB.
- **What a pod is** is in `signin/student-pod.json`: the runner image, the
  same lock-down as the shared runner, and a 12-hour limit on its life as a
  backstop. The runner image's name is written there as well as in the
  kustomization; change both together.
- **If the keeper restarts**, it finds the pods already there and carries
  on; nobody loses theirs. If a pod dies or is deleted, the student's next
  run gets a new one.

**Four kinds of pod.** Besides the Rust pod, a student on the jj pages or
the shell pages gets a second, small one (`signin/jj-pod.json`, image
`terakoya-jj`): a real terminal with jj 0.47.1, git, bash, the GNU
command-line tools, jq, shellcheck, nano and vim, and no compiler. A
student on the last pages of the sabi or mushitori branch gets a third
(`signin/cargo-pod.json`, image `terakoya-cargo`): the same terminal
with the Rust toolchain in it (rustc, cargo, clippy and rustfmt, from
Rust's own pinned release, the same version as runs the code boxes), with jj beside it for the mushitori page that searches a history, and no network: cargo is told to stay
offline, and a project with no outside crates needs nothing fetched.
A student on the Kubernetes pages gets a fourth
(`signin/kube-pod.json`, image `terakoya-kube`): the same terminal with
kubectl, and a practice cluster that the pages' desks start inside the
pod. The cluster is kwok's: a real Kubernetes control plane (etcd, the
API server, the controller manager and the scheduler) run as ordinary
processes, with kwok standing in for the nodes, so that pods are
recorded as running and nothing is run. It needs no privilege, no
containers within the pod and no network: everything is on 127.0.0.1.
It is the heaviest kind, at about half a gigabyte of memory once its
cluster is up, and its volume is 512 MiB where the others' are 256.
`Containerfile.kube` says what is and is not true at such a cluster.
A school may leave any kind of terminal out by taking its line out of
`signin/keeper.yaml`: the pages of that kind then say that this school
does not set out that desk, and the rest of the school is whole.
All the terminals are locked down as the Rust pod is. Each is started when
the student opens the terminal on a page and removed after 15 minutes
without a keystroke; a
browser window left open does not keep it. All kinds count toward the cap
of 30.

The shihan's roster page says who is at a desk now: how many of the 30 are
taken, and for each one the student, the kind, how long they have had it and
when they last used it. A student's own page says the same of them. (After
the keeper itself restarts, "has had it" counts from the restart.)

`kubectl -n terakoya-students get pods -L terakoya/kind` shows the same from
the cluster's side. The annotation
`terakoya/student-id` on each says whose it is.

Without the door there is no trustworthy name to give a pod to, so
`deploy/k3s` keeps the shared runner.

## Not yet proven

- **A real GitLab.** The door has only met the stand-in. See "With GitLab"
  above for what that leaves open.
- **More than one Pi.** Everything ran on a single node. With two, the
  ledger's volume ties the site to the Pi it first started on, and every Pi
  needs each image loaded.
- **https.** Everything ran over plain http.
- **Load.** One browser at a time was tried. On a Pi 5 a student's program
  compiles and runs in about a fifth of a second; what many students at
  once do to that is not measured.

Proven on the Pi, for the record: the arm64 images; storage, ingress and
the network rules as written; that a student's program can reach neither
the internet, nor the cluster, nor the site, nor look up a name; that a
program copying itself without end is stopped; that with the door in place
another pod in the cluster cannot reach the site at all; a pod for each
student, with the cap, the idle removal and the recoveries described above.

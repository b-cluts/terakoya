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

## Signing in

`deploy/k3s` lets anyone on the network in, and a copybook is whoever its
browser says it is. `deploy/signin` puts a door in front: a proxy
(oauth2-proxy) that sends every visitor to a sign-in service and tells the
site who signed in. In the real deployment the sign-in service is GitLab.

    browser -> Traefik -> door -> site
                           \-> the sign-in service (GitLab)

With the door in place, a student's copybook is kept under their sign-in
identity and carries their name without their typing it. Nothing but the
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
through it. This is the only way the door has been tested so far.

### On the cluster, with the stand-in

1. `tools/build-image.sh signin` fetches the door's and the stand-in's
   images for arm64 into `dist-image/`. Load them on each Pi as in step 2
   above.
2. Choose two names your machines resolve to a Pi: one for the school and
   one for the stand-in. Put them in `signin-stand-in/settings.env` and
   `signin-stand-in/dex.yaml` (both say where), and the school's in
   `k3s/ingress.yaml`.
3. Make the door's secret. The first two values are the stand-in's own,
   written in `dex.yaml`; the third is a random key for sealing cookies.

       kubectl -n terakoya create secret generic door \
         --from-literal=client-id=terakoya \
         --from-literal=client-secret=stand-in-client-secret \
         --from-literal=cookie-secret="$(head -c 32 /dev/urandom | base64 | tr -d '\n' | tr '+/' '-_')"

4. `kubectl apply -k deploy/signin-stand-in`, then open the school. Sign in
   as `hana@example.org` or `taro@example.org`, password `password`.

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
  2026-11-28: in real deployment students sign in with **GitLab**, inside
  the airgap. The door for that is built ("Signing in", above) and tried
  against a stand-in; it gives each request the identity a student's pod
  would be chosen by.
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
- The sign-in door has been run on a desk machine only, against the
  stand-in only. On the cluster it adds a rule that nothing but the door
  may reach the site; if the site's pod then never becomes ready, that rule
  is the first thing to suspect.
- Loading an image named `localhost/...` with `k3s ctr images import` and
  running it with `imagePullPolicy: IfNotPresent` is the usual way, but it
  has not been tried here.

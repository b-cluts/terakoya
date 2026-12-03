# What is still to do

Things ruled on or agreed but not yet built, in no fixed order. Deployment
matters are spelled out further in [deploy/README.md](deploy/README.md).

## The school itself

- **"Varied in the intended way": done for the boxes that ask for a
  particular program** (2026-11-29). Seventeen of them now have a rule, and
  `tools/check-wants.py` proves each one. Left as they were, on purpose:
  boxes that are there to be read, predicted and run, and the soroban and
  letters boxes, where any use is the right answer. Pages already filled
  stay filled. Not done: the jj pages' and the desk pages' tasks already
  check the real state of things, so they needed nothing; and the `copy`
  boxes, where the student copies the model, still count any program that
  runs.
- **A self-check at the end of each subject: done** (2026-11-29), for the
  five subjects on the main path, from the questions "Find your place"
  already holds. Offered on a subject's last page, never required, and
  nothing is recorded, counted or shown to anyone. The jj subject has none,
  having no questions yet: writing some would give it both a place in
  "Find your place" and a self-check.
- **The master.** The orders and the battery are written (`master/`).
  Nothing calls a model, and the battery has not been run against one.
- **Checks the server witnesses.** The ledger records what browsers report.

## Paths: the first path and its branches

Agreed 2026-11-30. The school is no longer one line of subjects. It has a
**first path** (beads, names, strokes, shelves, the desk), which everything
else stands on, and **branches** off it, each leading to one dojo's door.
The dojos drill Kubernetes and the shell, so the school gets a branch for
each, beside the jj branch already written. A rust branch is ruled in as
well, and a python branch will follow its dojo.

Built the same day: the paths are named in `pages/subjects.toml`, and each
subject says which it is on. The front page is now the foot of the path: the
first path, then a card for each branch saying what it teaches, what it
assumes and which dojo it leads to. Each path has a page of its own
(`path-<id>.html`) holding its subjects and pages. The rooms' list has moved
to `oku/index.html`. The copybook is set out path by path, and the header
of every page leads back to its path. No page changed its address or its
id, so the ledger and the sign-offs stand.

The paths' names and characters are ruled (2026-11-30): 初 the first path,
殻 the shell, 変 changes, 舵 the helm (Kubernetes is the Greek for a
helmsman).

Also built that day: **a letter for each branch**. The server writes one
when every page of a branch is filled, whatever has been done on the first
path. The jj branch has its letter, to the master of the jj dojo; its words
are in `pages/subjects.toml`. The first path's count and letter no longer
take in the branches, and the shihan's roster has a column for each branch
that has pages.

Still open:

- **Mushitori (虫), the debugging branch**, ruled and written 2026-12-03.
  A debugging dojo is planned inside and does not exist yet; the user
  will build it once this branch does, so the branch is our own proposal
  of what a student should bring to its door, and its letter is
  addressed to a master not yet appointed. Rulings: it comes after the
  branches and assumes sabi; Rust only, with Python debugging to wait for
  the python branch; no real debugger, which is left to the dojo; jj goes
  into the cargo image for the page that searches a history. Twelve
  pages (`pages/11-mushitori/`): seven of faulty programs in the page's
  boxes, four at the cargo terminal, one with nothing to run. Unread by
  its master. The name wants a glance from someone who reads Japanese:
  *mushitori* is bug-catching with a net, and the everyday word for
  debugging software is the loanword.
  Rooms off it, liked and not written: why a fault vanishes when a print
  is added; what a debugger does when it stops a program; what a core
  dump is.
- **Paths not yet written are shown apart**, under "Still to come", dimmed
  and with nothing to click (ruled 2026-11-30). The shell and helm
  branches are there now, and move up among the branches by themselves
  when their first page is written.
- **The jj letter's words have not been read by their master.** Nor has
  the first path's letter been looked at again: it still says where to
  begin its carrier ("the shell dojo, with the jj dojo after it"), which
  the branches' own letters now say better.
- **A branch's letter does not ask for the first path.** That follows from
  "advice, never a lock", and wants a ruling all the same: a student could
  carry a jj letter having never filled a page of the first path.
- **"Find your place" asks about the first path only.** A branch could have
  questions of its own, which would also give it a self-check.
- **The jj pages are no longer marked "a side path".** Being on a branch
  is what keeps them out of the first path's count and letter.
- **Advice, never a lock.** What a branch assumes is stated and not
  enforced. A student on the jj branch who has not met the desk is told so
  and let in.

### What the dojos drill (listing received 2026-12-02)

`honbu-dojo-skills-inventory.md` is the survey of the four dojos that are
open: jj, rust, shell and k8s. It is kept beside this repository and not
in it (it is named in `.gitignore`). The branches are measured against it. What
it changed:

- **There is a rust dojo**, and no branch led to it. A rust branch is
  ruled in (2026-12-02), and a python branch will follow when there is a
  python dojo.
- **The shell dojo's first task already wants a script in a file**, a
  `sort | uniq` pipe, an exit status and a clean ShellCheck run, and it
  drills forms only the GNU tools have. So the shell branch ends at
  exactly that, and the pod carries the GNU tools.
- **The k8s dojo runs on kwok** (a real API, pretend nodes). It uses
  `kubectl` only, never docker or podman, and cannot teach logs or exec.
- **The jj dojo begins at the very beginning** (`jj git init`), not at
  conflicts. The overlap is welcome: the school teaches, the dojo has
  students prove it.

Order of work, ruled 2026-12-02: the shell branch (written), then the
rust branch (written), then the thin containers half of the helm branch
(written), then the cluster half of the helm (written 2026-12-03).

### The shell branch (written 2026-12-02: sixteen pages, unread)

Bash at a real terminal, picking up where the desk subject (a pretend
terminal) leaves off, and ending where the shell dojo's white belt
begins. It uses the jj branch's machinery: the terminal window, without
the picture of the repository (`"picture": false` in the desk's file),
and the same pod.

| Page | What it teaches |
|---|---|
| 01 A real prompt | the shell is a program; `type`, `--help`, `help`, `less` |
| 02 Words and quotes | word splitting, quotes, the star, names with spaces |
| 03 Two ways out | stdout and stderr, `2>`, `2>&1` and its order, `/dev/null` |
| 04 The tools that work on text | `cut`, `sort`, `uniq -c`, `tr`; count and rank |
| 05 Patterns | `grep -i -n -c -v`; `^ $ . [ ]`; a word on `-E` |
| 06 Finding files | `find -name -type`, `grep -r` |
| 07 Three larger tools | a first look at `sed s///`, `awk` columns, JSON and `jq` |
| 08 The answer is a number | `$?`, 0/1/2 from grep, `-q`, `&&`, `\|\|` |
| 09 Names the shell keeps | variables, `"$name"`, `$( )`, `$PATH`, `export` |
| 10 A script of your own | the shebang, `chmod +x`, `ls -l`, `./` |
| 11 What a script is handed | `$1`, `$#`, `"$@"`, `$0` |
| 12 If | `if`, `[ ]`, `>&2`, `exit`; a script answering 0, 1 or 2 |
| 13 Again | `for` over words and files, `while read -r`; filters before loops |
| 14 Commands of your own making | functions, their arguments and status, `return`, `local` |
| 15 Programs while they run | processes, Ctrl+C, `&`, `jobs`, `ps`, `kill` and `kill -9` |
| 16 A second reader | reading ShellCheck's findings; mending a script; `rank.sh` |

Each page has a desk in `assets/terms/shell-*.json` with a walk.
`tools/check-terms.py --in IMAGE` walks every desk inside the pod's own
image, which is the check to trust for these pages (this workstation has
no gawk or shellcheck, so run plainly it passes the shell desks over).
The branch has its letter, to the master of the shell dojo, in
`pages/subjects.toml`.

**The pod's image now carries the GNU tools** (ruled 2026-12-02):
coreutils, findutils, grep, sed, gawk and diffutils, with jq and
shellcheck. It grew from 89 MB to 111 MB, and from 32 Alpine packages to
50. BusyBox stays underneath for the names nothing else provides, and
`/bin/sh` is still BusyBox's.

Left to the dojo on purpose: parameter expansion (`${x:-}`), nullglob and
NUL-ended names, awk, sed and jq beyond a first look, `set -euo
pipefail`, traps and mktemp, getopts, xargs, and POSIX sh.

Still open:

- **Nobody but the writer has read the sixteen pages.** They are not
  yet on the Pi, and their walks have run in the image on this
  workstation only, not in a pod (`tools/signin-check.py`).
- **Functions and processes are taught** (pages 14 and 15, asked for
  2026-12-02) though the dojo's listing names neither: the owner thinks
  the dojo could and perhaps should gain them.
- **No manual pages** in the image (`man`). The pages teach `--help` and
  `help`. The dojo cites `man bash` by section, so a student will meet
  `man` there first unless the image gains it.
- **No reference page** of every command, such as the jj branch ends
  with. Offered, not asked for.
- **The pod is the jj pod**, and the shihan's roster calls a student at a
  shell page "at a jj desk".
- **"Find your place" and the self-checks** know nothing of this branch.

### The rust branch, sabi 錆 (written 2026-12-02: thirteen pages, unread)

Ruled 2026-12-02: it is named **sabi, 錆** (the word for rust). Most of
its pages use the in-page Rust cells, and it ends with four pages at a
real terminal with `cargo`, since the dojo is all cargo.

The first path takes Rust as far as "One owner" and "Lending". The rust
dojo's white belt is the borrow kata, and from yellow belt on it assumes
far more. The pages (`pages/08-sabi/`):

| Page | What it teaches |
|---|---|
| 01 What the compiler says | the parts of a message; help; first error first |
| 02 Three refusals | E0382, E0502, E0515 and the honest mending of each; no clone |
| 03 Structs | fields, `derive(Debug)`, `impl`, `&self`, `&mut self`, `Kind::new` |
| 04 Enums and match | variants, variants with data, exhaustive `match`, `_` |
| 05 Option | `Some`/`None`, `match`, `if let`, `unwrap_or`, why not `unwrap` |
| 06 Result | `Ok`/`Err`, errors of your own, `?`, `expect` |
| 07 Lists, text and maps | slices, `split_whitespace`, `collect`, `HashMap`, `entry` |
| 08 Traits | a trait, `impl Trait for`, `&impl Trait`, default methods, `Display` |
| 09 Closures and iterators | closures, `map`, `filter`, `sum`, `collect`, laziness |
| 10 A project of your own | `cargo new`, `Cargo.toml`, `cargo run`, `build`, `check` |
| 11 Tests | `#[test]`, `assert_eq!`, `mod tests`, `cargo test`, reading a failure |
| 12 Two more readers | `cargo fmt`, `cargo clippy`, `-- -D warnings`; why `return` goes |
| 13 The first kata | a broken project: three refusals, a failing test, fmt and clippy |

For pages 01 to 09, every cell's output is in `tools/smoke.py`
(`sabi/...`) and every box with a rule has an answer in
`tools/want-answers.toml`. Pages 10 to 13 each have a desk in
`assets/terms/sabi-*.json` with `"pod": "cargo"`, walked in the cargo
image by `tools/check-terms.py --cargo-in IMAGE` and in a real pod by
`tools/signin-check.py`. The branch has its letter, to the master of the
Rust dojo, in `pages/subjects.toml`.

**The cargo pod** (ruled 2026-12-02: a third kind of pod). The image is
`terakoya-cargo` (`Containerfile.cargo`, about 1 GB). Its toolchain is
the Rust project's own release for musl, **pinned at 1.100.0** and
checked against a checksum, the same version as runs the code boxes
(ruled 2026-12-02): rustc, cargo, the standard library, clippy and
rustfmt, placed by the release's own installer. Alpine supplies bash, the
GNU tools, the editors, and the C compiler and linker. The terminal
program is the jj pod's. The keeper sends `/api/cargo/...` to it and
`/api/term/...` to the jj pod; the terminal program answers to either.
The pod has no network and cargo is told to stay offline. When Rust is
moved on, move `RUST_VERSION` here and the runner's image together.

**Idiomatic from the first function** (ruled 2026-12-02). The Rust pages
now teach the last line without a semicolon as what a function hands
back, with `return` for leaving early (`strokes/04-named`, which also
shows the stray-semicolon message), and the short forms `+=` and `*=`
from the page on loops (`strokes/02-again`). Every later Rust page, the
rooms' Rust, the traces, the model answers and the placement questions
follow. Left as they were: `age = age + 1` on the naming page, where the
long form is the lesson, and the long forms in the rooms that hang off
pages before the loops page.

Still open:

- **Nobody but the writer has read the thirteen pages**, nor the changed
  first-path pages (`strokes/02-again`, `strokes/04-named`, and one line
  each on four shelves pages).
- **The Rust and Python functions pages no longer mirror each other** on
  `return`, since the languages differ there.
- **Modules and files** (`mod`, `pub`, more than one file) are met only
  as `mod tests`. The dojo teaches the rest at green belt.
- **A panic in a cargo pod leaves no trace for the shihan.** The roster
  shows "cargo terminal" and nothing of what was run.
- **The self-checks and "Find your place"** know nothing of this branch.

Not taught, and left to the dojo: lifetimes written out, generics with
bounds beyond `impl Trait`, trait objects, `Rc`, `RefCell`, threads,
`unsafe`, macros.

A **python branch** follows when there is a python dojo to lead to.

### The jj branch against the listing

The fifteen pages reach about as far as the dojo's blue belt. Three
things the dojo's early belts use that the pages do not teach, proposed
as three more pages and not yet ruled: starting a repository
(`jj git init`, `jj git clone`; the desks hand one over ready-made); a
merge with two parents (`jj new A B`); and choosing between
`jj rebase -s`, `-r` and `-b`. Left to the dojo: `absorb`, `op restore`,
workspaces, divergence.

### The helm branch: containers and Kubernetes (containers written 2026-12-02)

In two halves. **The containers half is written** (thinned, as ruled
2026-12-02): four pages in `pages/09-containers/` (subject 箱,
"containers"), with no terminal, since the dojo never has a student
build or run a container.

| Page | What it teaches |
|---|---|
| 01 A process with walls | a container is a process the kernel answers differently; not a small machine; rationing |
| 02 An image, in layers | an image, its recipe (`FROM`, `COPY`, `RUN`, `CMD`), sealed layers, a container's own top layer |
| 03 An image's name | registry, path, tag, digest; `latest`; a name with no registry; a network with no way out |
| 04 From a wish to a running container | Docker, Podman and the shared standard; the record, the kubelet, the runtime, a pod; replaced, not mended |

Each page is built round a picture stepped through by the reader, a new
device, `<tera-scene>` (`assets/js/scene.js`, pictures in
`assets/scenes/`): boxes within boxes, changed a step at a time, with
two questions in each that are answered by clicking a box. A picture
walked to its end fills the page. `tools/smoke.py` walks all four. The
device is meant for the cluster half too.

Still open on this half:

- **Nobody but the writer has read the four pages.**
- **No hands at all.** A student reads recipes and names and never builds
  or pulls. If that proves too thin, a desk in the jj pod could at least
  have them read real image names and recipes with the tools they know.
- **The facts are from memory, not looked up**: that a tag given with a
  digest is ignored in favour of the digest, the names `ErrImagePull` and
  `ImagePullBackOff`, that a bare image name means a public registry.
  They are common knowledge of the trade and believed right; nothing
  historical or numerical is asserted.

**The cluster half**, ruled 2026-12-03 and built the same day: a fourth
kind of student pod, `kube`, holding a practice cluster behind the same
terminal program, with pictures woven between the terminal pages for
what a terminal shows poorly. A namespace each on a real cluster was
weighed and rejected: it would hand beginners credentials to shared
machines, for the sake of `logs` and `exec` alone.

- **The cluster is kwok's**, as the dojo's is: etcd, the API server, the
  controller manager and the scheduler run as plain processes in the
  pod, and kwok plays every node. No privilege, no network. Versions
  are pinned together (kwok 0.8.0, Kubernetes 1.36.1, etcd 3.6.10);
  `Containerfile.kube` says how they are chosen.
- **A desk is cleared between pages**, and the cluster's files with it,
  so each page's desk starts its own cluster in its setup
  (`kube/floor raise`, about six seconds on a desk machine). The second
  page alone leaves it down, for the student to raise by hand.
- **Thirteen pages** in `pages/10-kubernetes/`, eight at the terminal
  (desks `assets/terms/kube-*.json`) and five pictures: who keeps the
  record; raising a cluster; a wish in a file; labels and namespaces;
  the control loop; Deployments; how a Service finds pods; Services;
  how the scheduler places; units, requests and limits; describe and
  events; where logs and exec reach; a kata.
- **The pages say only what the practice cluster shows.** Real there:
  apply, get, describe, delete, the API server's refusals, Deployments
  and ReplicaSets, labels, namespaces, Services and EndpointSlices,
  scheduling by requests, events. Not there: logs, exec, port-forward,
  images fetched, probes, traffic. Those are a picture page and plain
  caveats. Every command and quoted answer was taken from the pod's
  image, and `tools/check-terms.py --kube-in IMAGE` walks every desk in
  it.
- **A school without the kube pod is whole.** The keeper answers a kind
  it was given no template for in words the page can tell from a
  missing server, and the page says the school does not set out that
  desk.
- **The helm branch has its letter**, to the Kubernetes dojo.
- Not looked up, and believed right as common knowledge of the trade:
  that events are kept about an hour, the status words of a real
  cluster (`ContainerCreating`, `CrashLoopBackOff`), `logs -f` and
  `--previous`, and that a Service's name resolves within its
  namespace.

## Oku: the inner rooms

Ruled and built 2026-11-29: rooms off the path for the curious, reached
through a door marked with the 奥 seal, each with a way back to where the
reader left (README.md, "Oku"). The core path to the dojo always comes
first; the rooms are for what is well worth knowing besides.

Twenty-four rooms are written (`pages/oku/`), each with something to do. Every
program in their boxes is run by `tools/check-rooms.py`, and the five that
have a terminal have a desk walked by `tools/check-terms.py`:

| room | the question | doors on |
|---|---|---|
| `real-stack` | What is a shelf really made of? | the stack |
| `overflow` | What stops a runaway stack, and what is the other overflow? | the stack, the heap |
| `floating-point` | Why is 0.1 + 0.2 not 0.3? | kinds (Python), in order |
| `bits` | What else can be done with a row of beads? | shorthand |
| `negatives` | How can beads mean a number below zero? | columns, kinds (Rust), the overflow room |
| `jumps` | What is a loop made of? | again |
| `inside-a-program` | What is inside a program's file? | your program |
| `by-hand` | Can you write the machine's instructions yourself? | the stack room |
| `beyond-ascii` | How do 寺子屋 and é fit into bytes? | letters |
| `byte-order` | Why is the 12 kept the wrong way round? | rows |
| `sizes` | How many boxes does a number need? | rows |
| `lists` | Where does a list find room to grow? | the heap |
| `chance` | How does a machine roll a die? | sometimes |
| `fingerprints` | How can you tell two files are the same without comparing them? | files |
| `core-memory` | How is one ring among hundreds flipped, and how is it read? | the bit |
| `option-size` | What does it cost in boxes to say a value may be missing? | sabi: option |
| `panics` | What does a panic do between the trouble and the end? | sabi: option |
| `string-parts` | What is a String made of, and what is a &str? | sabi: collections |
| `many-kinds` | How can one function call a different summary for each kind? | sabi: traits |
| `chain-cost` | Is a chain slower than the loop it replaces? (cargo terminal) | sabi: iterators, cargo |
| `under-kubectl` | What does kubectl really say to the API server? (kube terminal) | kubernetes: deployments |
| `pretending` | What does the practice cluster do with its pretender asleep? (kube terminal) | kubernetes: reach |
| `same-wish` | What does the server do when two people change the same thing? (kube terminal) | the under-kubectl and who-leads rooms |
| `who-leads` | How do spare schedulers agree which one acts? (kube terminal) | the pretending room |

Still open:

- **Most rooms have not been read by their master.** They were written in
  one sitting, like the jj pages; the nine off the branches on 2026-12-03. `python3 tools/signoff.py` lists them.
- **On the Pi** since 2026-11-29, and every Rust box in the rooms has been
  run there, in a student's pod, on arm64.
- **Is a room the right home for all of this?** (Asked 2026-11-29, not
  settled.) Rooms suit a question that takes one sitting. Some of what is
  listed below is a course in itself (how a processor is built, how an
  operating system works) and may belong in a higher school, or a dojo,
  with rooms as the first taste that tells a student they want it.
- **A picture of the branches taken** (an idea, not ruled): somewhere in
  the copybook, the path drawn as a trunk with a branch for each room the
  student has been into and done something in. Wanted: that it reward
  curiosity without becoming a score to click towards. Not designed.
- **Rooms are not written per brush.** One page speaks of both languages.

Rooms that could be written, in no order. Write one only when it can be a
good room: a real question, answered truly, with something to do.

- *Ready to write, needing nothing new.* How Python tidies up (counting
  references). Who hands out heap boxes (Rust can show a freed box being
  used again). How print reaches the screen: asking the operating system
  directly (a deeper room off `by-hand`). How fast is it: timing a loop in
  each brush, teaching comparison and not the numbers (`chain-cost` now
  does this for Rust, in the cargo terminal).
- *Needing the real terminal, so only where there are pods.* What happens
  when you press Enter: finding the program, starting it, its exit code.
  What a file is on the disk. Permissions. How jj stores a change. How a
  merge decides, and why some disagreements cannot be settled by a machine.
- *Needing a new device.* What a bead is made of: a switch, a gate, a
  circuit that adds, with gates the student wires. The best candidate for
  more than a room.
- *Probably for a higher school.* Every program thinks it has all the
  memory (virtual addresses): little a student can do from inside a pod.
- *Off the branches* (listed 2026-12-03; none is proven until its
  commands have been run in the pod it needs).
  - Shell, in the jj terminal: what Ctrl-C actually sends (signals, and a
    script that catches one). Who stops `yes` when `head` has had enough
    (what a pipe is). Why a script begins with `#!`. What `/proc` is: the
    machine describing itself as files.
  - Sabi: all five thought of are written (see the table).
  - Containers, which have no pod of their own: why an image's name is a
    fingerprint (digests, with `sha256sum`). What is inside an image file
    (a tar of tars; needs a small image carried into a terminal image).
    Where your own wall is: the pod's memory limit read from inside it
    (depends on what the pod lets a student read).
  - Kubernetes: all four thought of are written (see the table).
- *Belonging to no page.* The people: Hopper and the first compiler, the
  loom cards, why a bug is called a bug. The same small program in five
  languages. Compiler and interpreter: why there are two brushes at all.

## The jj path

Ruled 2026-11-28, and built the same day: a subject that teaches jujutsu
(jj) with a real terminal beside the words, in a pod of the student's own,
running the real jj (0.47.1), with git, nano and vim. How it is put together
is in README.md and deploy/README.md.

Fifteen pages are written (`pages/06-changes/`): why keep history; the
change you are standing in; one change after another; looking back; going
back; tidying; splitting a change; splitting a file line by line; nothing
is lost; bookmarks and sending; saying which changes; moving a change; when
two changes disagree; someone else's work; when you and a classmate
disagree. Each page's task has been done at the real terminal on the Pi by
the browser test, and against jj on a desk machine by
`tools/check-terms.py`.

A sixteenth page teaches nothing new: it holds every command from the
fifteen in one place, for looking things up, and is no page of the
copybook. The jj pages have no kokoroe sections, by ruling (2026-11-30):
they end on the master's word, and that page does the remembering.

On the last two pages the student has a classmate, played by the desk: a script
on the practice shelf that adds a change of its own when the student's push
arrives. So fetching, a refused push and the fork that follows are all met
for real, in the student's own pod.

Still open:

- **The pages have not been read by their master.** They were written in
  one sitting. The ritual of arguing a ladder page by page has not happened
  for this subject; it should, with a real beginner if one can be found.
- **The subject is off the main path** (`side_path` in `subjects.toml`),
  because its pages cannot be filled where there are no pods. So the letter
  of introduction does not mention it, and "Find your place" asks nothing
  about it. Both want deciding once the school is only ever served with
  pods.
- **Where it stops.** Ruled: it need not stop at the jj dojo's door, since
  the school teaches and the dojo has students prove. Left out on purpose:
  `jj resolve` with a merge tool. Mending the markers by hand is taught, and
  `jj resolve --list` is mentioned; the tools add little for a beginner at
  a terminal, and the two built-in ones are named `:ours` and `:theirs` in
  a way that is easy to get backwards.
- **A fault in jj's chooser.** In the chooser of `jj split`, pressing `?`
  for help makes jj 0.47.1 fall over in a window the size of the page's
  terminal. The page tells students not to press it. Worth trying again
  when jj is next moved to a newer version.
- **The Alpine packages in the image are not pinned** (git, nano, vim,
  bash). jj is.

## Deployment

- **Getting it inside the airgap.** Images built outside may not be allowed
  in (said 2026-11-29; not settled). So the school can now be built inside
  from a clone: the Rust libraries and Pyodide are committed, and every
  base image and download in the image builds is a setting
  (deploy/README.md, "Building where there is no internet").
  BILL-OF-MATERIALS.md lists everything to ask about. Still to find out,
  inside: what stands in for the Rust images, Alpine's packages and jj's
  release; whether other projects' official images (the sign-in proxy,
  kubectl) may come in; what kind of machine the cluster is.

- **GitLab sign-in**, inside the airgap. The door is built and tried against
  a stand-in; it has never met a real GitLab.
- **https**, which the sign-in cookie needs before real use.
- **Showing the shihan the pods: done** (2026-11-29). The roster says who
  is at a desk now. Not done: letting the shihan put a desk away from the
  page.
- **A second Pi**, and a registry on the cluster so images need not be
  carried to each Pi by hand.
- **A name of its own** for the school on the home network.

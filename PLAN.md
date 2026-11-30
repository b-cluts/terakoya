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
each, beside the jj branch already written. More will follow.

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
- **The shell branch has no letter yet**, having one page. Write it when
  the ladder is done.
- **"Find your place" asks about the first path only.** A branch could have
  questions of its own, which would also give it a self-check.
- **The jj pages are no longer marked "a side path".** Being on a branch
  is what keeps them out of the first path's count and letter.
- **Advice, never a lock.** What a branch assumes is stated and not
  enforced. A student on the jj branch who has not met the desk is told so
  and let in.

### The shell branch (begun 2026-11-30: one page)

Bash at a real terminal, picking up where the desk subject (a pretend
terminal) leaves off. It uses the jj branch's machinery: the terminal
window, without the picture of the repository (`"picture": false` in the
desk's file), and the same pod. Like jj, it works only where there are pods.

One page is written, as a sample to try before the rest: `07-shell/01`,
"A real prompt" (the shell is a program; `type`, `--help`, `help`). Its
task is walked by `tools/check-terms.py` here and by `tools/signin-check.py`
at the real terminal on the Pi.

The ladder from there, to be argued page by page: quoting and expansion;
pipes and redirection for real; the tools that work on text (grep, sed, cut,
sort); permissions; variables and exit codes; `if`, `for` and `while`; a
first script; functions and arguments; processes and signals.

Still open:

- **The pod's everyday commands are BusyBox's**, not the GNU ones most
  machines have: `ls`, `grep`, `sed`, `sort` and the rest are smaller and
  take fewer letters. The first page says so and makes a lesson of it. For
  the text tools it matters more (`sed` and `grep` differ in ways a student
  would trip on), so before those pages are written decide whether the
  image gains the GNU tools, which makes it larger and adds to the bill of
  materials. There are no manual pages in the image either (`man`).
- **The pod is the jj pod**, and the shihan's roster calls a student at a
  shell page "at a jj desk".
- Waits on the list of what the shell dojo drills, to settle where it stops.

### The helm branch: containers and Kubernetes (not started)

In two halves. **Containers:** what one is (a process with walls), images
and layers, running one, building one, registries. Taught as a standard
with several tools, not as Docker: podman, containerd (what k3s and most
clusters run), `crictl` and `nerdctl`, buildah and skopeo. **The cluster:**
what it is for, `kubectl get`, `describe` and `logs`, pods, YAML,
deployments, services, config and secrets, and finding out why something is
broken.

To prove before any page is written:

- **A cluster for each student.** Proposed: a namespace of their own on the
  real cluster, a pod holding `kubectl`, and an account that can touch only
  that namespace, under a quota. Not a cluster inside a pod, which needs
  privileges students should not have. The cost: nodes and cluster-wide
  things can be read about and not touched.
- **Containers inside a student's pod.** Rootless podman in a locked-down
  pod is untried on the Pi. If it cannot be done safely, the containers
  half is taught at a pretend desk with drawn devices, and the first real
  container a student runs is a pod.
- **Images inside the airgap.** Students can pull only what is already
  there, so the pages need a small fixed set.

Waits on: the list of what the Kubernetes dojo drills, and which tools it
has students use (docker or podman, which `kubectl`).

## Oku: the inner rooms

Ruled and built 2026-11-29: rooms off the path for the curious, reached
through a door marked with the 奥 seal, each with a way back to where the
reader left (README.md, "Oku"). The core path to the dojo always comes
first; the rooms are for what is well worth knowing besides.

Fifteen rooms are written (`pages/oku/`), each with something to do, and every
program in them is run by `tools/check-rooms.py`:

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

Still open:

- **None of the rooms has been read by its master.** They were written in
  one sitting, like the jj pages. `python3 tools/signoff.py` lists them.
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
  each brush, teaching comparison and not the numbers.
- *Needing the real terminal, so only where there are pods.* What happens
  when you press Enter: finding the program, starting it, its exit code.
  What a file is on the disk. Permissions. How jj stores a change. How a
  merge decides, and why some disagreements cannot be settled by a machine.
- *Needing a new device.* What a bead is made of: a switch, a gate, a
  circuit that adds, with gates the student wires. The best candidate for
  more than a room.
- *Probably for a higher school.* Every program thinks it has all the
  memory (virtual addresses): little a student can do from inside a pod.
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

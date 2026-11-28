# What is still to do

Things ruled on or agreed but not yet built, in no fixed order. Deployment
matters are spelled out further in [deploy/README.md](deploy/README.md).

## The school itself

- **"Varied in the intended way."** A `vary` box now counts as done when the
  student's program runs and is not the model. It does not check that they
  made the change the page asked for. Each page's `vary` task needs a rule
  of its own (what the program must now print, or contain), and the copybook
  must hold the page unfilled until it is met. Agreed 2026-11-28 as the
  real weakness in what a filled page means; to be closed.
- **A self-check at the end of each subject.** Offered, never required: the
  questions "Find your place" already holds for that subject. Nothing is
  recorded, nothing goes to the ledger or the shihan, it is not needed for
  the letter, and a miss points back to a page rather than giving a count.
  Agreed 2026-11-28. There are to be no questions at the end of single
  pages and no quiz that counts.
- **The master.** The orders and the battery are written (`master/`).
  Nothing calls a model, and the battery has not been run against one.
- **Checks the server witnesses.** The ledger records what browsers report.

## A path for learning jj

Ruled 2026-11-28: a subject that teaches jujutsu (jj) in the school's own
way, with a window to practise in beside the words.

- **The real jj stands behind the window**, running in the student's own
  pod, never a pretend one written for the page. The student types real
  commands against a real small repository. The page draws the graph beside
  the terminal from the repository's true state, and a page's goal is
  checked against that state.
- **An image of its own, lean and made for the purpose**: jj and what it
  needs, and no compiler. A student would have this pod as well as, not
  instead of, their Rust one, and the keeper would have to know both kinds.
- **Built so far (2026-11-28), and running on the Pi:** the image
  (`Containerfile.jj`, 89 MB); the program in the pod that holds the shell
  (`terminal/`); the keeper giving each student a jj pod beside their Rust
  one; the terminal window in the page with the graph and the goals beside
  it (`assets/js/term.js`); and one page, "The change you are standing in",
  written to prove the rest and as a sample of the style.
- **Still to do:** the pages. Only the one exists, and it has not been
  argued over. The subject is off the main path for now (`side_path` in
  `subjects.toml`): its pages cannot be filled where there are no pods, so
  the letter of introduction must not wait for them.

A first ladder, each a page of model, copy and vary. To be argued page by
page before any is written:

1. Why keep history at all: snapshots, and no commands yet.
2. The working copy is already a change: `jj st`, `jj log`.
3. Saying what a change is, and starting the next: `jj describe`, `jj new`.
4. Looking back: `jj show`, `jj diff`.
5. Going back, and the graph growing a second line: `jj edit`, and
   `jj new` on an older change.
6. Tidying: `jj squash`, `jj abandon`.
7. Nothing is lost: `jj undo` and the operation log.
8. Bookmarks, and pushing to a practice remote.
9. Conflicts: jj records one and lets you go on; mending it afterwards.

And, since the school may teach past the dojo's door (below), candidates
for more: moving changes with `jj rebase`; `jj split`; a little of the
language for naming changes (revsets); fetching what someone else pushed.

Open:

- **Where the path stops: it need not stop at the dojo's door.** Ruled
  2026-11-28: work as if the jj dojo begins at conflict resolution, and do
  not fear overlap. The school teaches; the dojo has students prove what
  they know. So the school may teach conflicts and more before a student
  ever reaches the dojo.
- **Which jj: 0.47.1** (settled 2026-11-28). It is the latest release, it
  is what the estate is believed to run, and the estate's can be raised to
  match if it turns out older. Pinned, as jj's commands and output still
  change between versions. The project publishes it ready-built for arm64
  and x86 as a single program with no outside libraries, which suits a lean
  image.
- **The image needs git as well, for one page.** Tried with jj 0.47.1 and
  no `git` program in reach: making a repository, describing, bookmarks and
  the log all work, but `jj git fetch` stops with "Could not execute the
  git process". So pages 1 to 7 need jj alone, and page 8 (pushing to a
  practice remote) needs `git` in the image. Which git matters little: jj
  only uses it to move commits between repositories. Git is not one file
  as jj is, so the image would start from a small base that already holds
  it.
- **How the student changes files: with a real editor, in the pod.** Ruled
  2026-11-28: **nano and vim**. nano is what jj itself opens by default and
  shows its own key hints, so it is the one the pages use; vim is there for
  those who want it, and a page teaches how to leave it. Git is in the image in any case: students will have and use it
  inside.
- **That makes the window a real terminal.** An editor needs a live screen,
  not a box that sends one command and shows the answer. So the practice
  window for jj is a terminal in the page joined to a shell in the
  student's pod: a terminal drawn in the browser (xterm.js, bundled and
  committed as the code editor is), a small program in the pod that holds
  the shell, and a live connection passed through the door, the site and
  the keeper, none of which carry one today. It also means `jj describe`
  with no `-m`, `jj split` and the like behave as they really do. The
  page still reads the repository's state on the side, to draw the graph
  and tick the goals.

## Deployment

- **GitLab sign-in**, inside the airgap. The door is built and tried against
  a stand-in; it has never met a real GitLab.
- **https**, which the sign-in cookie needs before real use.
- **Showing the shihan the pods**: who has one now, and how full the
  school is. Today that is `kubectl` only.
- **A second Pi**, and a registry on the cluster so images need not be
  carried to each Pi by hand.
- **A name of its own** for the school on the home network.

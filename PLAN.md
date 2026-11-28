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

## The jj path

Ruled 2026-11-28, and built the same day: a subject that teaches jujutsu
(jj) with a real terminal beside the words, in a pod of the student's own,
running the real jj (0.47.1), with git, nano and vim. How it is put together
is in README.md and deploy/README.md.

Twelve pages are written (`pages/06-changes/`): why keep history; the
change you are standing in; one change after another; looking back; going
back; tidying; splitting a change; nothing is lost; bookmarks and sending;
moving a change; when two changes disagree; someone else's work. Each
page's task has been done at the real terminal on the Pi by the browser
test, and against jj on a desk machine by `tools/check-terms.py`.

On the last page the student has a classmate, played by the desk: a script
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
  the school teaches and the dojo has students prove. Candidates for more
  pages: a little of the language for naming changes (revsets); splitting
  one file between two changes with the chooser; `jj resolve` with a tool;
  a classmate who alters the same line, so that fetching ends in a conflict.
- **The Alpine packages in the image are not pinned** (git, nano, vim,
  bash). jj is.

## Deployment

- **GitLab sign-in**, inside the airgap. The door is built and tried against
  a stand-in; it has never met a real GitLab.
- **https**, which the sign-in cookie needs before real use.
- **Showing the shihan the pods**: who has one now, and how full the
  school is. Today that is `kubectl` only.
- **A second Pi**, and a registry on the cluster so images need not be
  carried to each Pi by hand.
- **A name of its own** for the school on the home network.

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

## Deployment

- **GitLab sign-in**, inside the airgap. The door is built and tried against
  a stand-in; it has never met a real GitLab.
- **https**, which the sign-in cookie needs before real use.
- **Showing the shihan the pods**: who has one now, and how full the
  school is. Today that is `kubectl` only.
- **A second Pi**, and a registry on the cluster so images need not be
  carried to each Pi by hand.
- **A name of its own** for the school on the home network.

# The Terakoya — a school before the dojos

A design sketch for the estate's missing first rung: where a student who does not yet know what a bit is becomes a student who can walk up the valley and knock on a dojo door. Written 2026-11-25, to be ruled on at leisure.

## Why the estate wants one

The dojos assume a trained hand at the door. The jj dojo expects a tutorial or two read; the rust dojo expects the Book within reach; the shell dojo expects a student who has met a terminal; the k8s dojo expects all of the above plus YAML patience. That assumption is load-bearing and CORRECT for a dojo — the coach withholds unsolicited help, the gate enforces order, the rubric grades form, and all three presume a student who can struggle productively.

A true beginner — what is a bit, what is a byte, what is a type, what is a program — drowns under exactly those three mechanisms. Lowering any dojo to meet them would break what makes the dojos work. The answer is not a lesser dojo. It is a different kind of building.

## The theme, and why it is not a stretch

The estate's training sequence — forms, then drills, then sparring — is the classical budō progression: kihon → kata → randori. The rung BEFORE kihon has a real historical home: the terakoya (寺子屋, "temple school"), the Edo-period village school where commoners' children learned to read, to write, and to count — the three prerequisites of every apprenticeship, including a dojo's. A terakoya was not a dojo and never pretended to be one:

- No belts, no ranks, no grading. Progress was the copybook.
- The master taught by tehon (手本): writing a model the student copied, stroke by stroke, until the hand knew it — then varied.
- The third subject after reading and writing was the soroban (算盤, the abacus) — counting as bead-work.
- Leaving the terakoya for an apprenticeship or a dojo traditionally rode a letter of introduction — you did not simply appear at a door; someone who had taught you vouched for you.

Every one of those maps onto the material we need to teach, and onto mechanics the estate already owns. That is the test of a theme that slots in rather than being painted on.

## Placement in the valley

The honbu's trailhead shows the halls up the valley. The terakoya sits at the valley's MOUTH — before the gate, at the foot of the path. On the trailhead it is not another hall card among the dojos: it sits below (or beside) the brush-stroke divider in its own small frame, with copy in the estate's voice:

> new to the valley? the terakoya sits at the foot of the path —
> letters, numbers, and the first strokes. the dojos will still be
> here when your copybook is full.

Approach art: its own scene, consistent with the estate's sumi-e chain — a small village schoolhouse at the valley mouth, paper windows lit, the mountain path rising behind it toward the gate and the halls. Same master/seasons/weather chain as the dojos if wanted, but a single warm still is enough for v1 (the living layer stays a dojo thing; the terakoya is lamplight, not weather).

Navigation: the terakoya links up the valley (the honbu); every dojo landing already links home. A beginner who wanders to a dojo door isn't refused — the landing's "Read first" pane simply gains one line: "never met a terminal? begin at the terakoya."

## The master, not the coach (inverted orders)

The dojo coach's standing orders exist to protect the integrity of GRADES: no unsolicited hints, evidence-grounded grading, the tamper check, the scope rule. The terakoya has no grades to protect — so its model (same certified-model machinery, same attribution relay, same budgets) serves under inverted orders:

- Teach proactively. The master demonstrates first, every time. Unsolicited guidance is not a violation here; it is the job.
- Never grade. There is nothing to grade. The master says "again," or "smoother," or "now change the number and see."
- Demonstrate freely, then hand back the brush. The wedge between "show" and "do it for them" still exists but relaxes: the master may type the model line — that IS tehon — and then the student copies it themselves. What the master never does is fill the student's copybook page for them.
- The scope rule stands. The estate's tokens buy training at every building; off-course work is declined in the terakoya's voice too.

Certification: the per-art battery pattern holds (MODEL-CERTIFICATION is per-building, and the terakoya's orders differ MORE from the jj dojo's than the jj dojo's differ from rust's). Its battery probes invert accordingly: where a dojo probe checks that the coach refuses to do the work, the terakoya probe checks that the master demonstrates without being begged, never bluffs a fact (the field-notes exam matters MORE with beginners, who cannot catch an error), keeps patience through the fifth "I still don't get it", and still refuses off-scope work (probe 11 carries over unchanged).

## The copybook, not the tracker

The terakoya's record is the copybook (the student's own pages), not a grade tracker. Mechanically it is the same per-student persistent space the dojos use (student/), but what accumulates is completed pages, not graded rows:

- A page = one concept, practiced: the model (tehon), the student's copy, and at least one variation of their own.
- A page is filled, never graded. The floor's check is "the page is filled" — the copy runs, the variation runs and differs from the model in the intended way. No letter grades, no rubric, no C that should have been an A. The master's voice replaces the rubric: "your stroke wobbles here — again."
- The copybook is visible to the student as a whole: pages filled, pages ahead. Progress is LENGTH, not rank — deliberately flat, because ranking beginners teaches fear, not fundamentals.

This needs one new panel shape (the copybook view) but reuses the whole pipeline underneath: server-run checks in the pod, records in the broker ledger (event kind `page_filled` beside `check_run`), the same append-only integrity. The sealed-referee contract applies from birth — terakoya checks are born with `DOJO_FLOOR` honor.

## The soroban, and the curriculum ladder

The terakoya's subjects, in its own terms — each band a handful of copybook pages. Rough sketch (a design session refines this with the same care the dojo ladders got):

**First subject — beads (the soroban): how machines count.**

1. Beads up and down — a thing that is one of two ways. The bit.
2. Columns of beads — place value, binary counting on your fingers and on the soroban; why 8 beads make a byte.
3. Big numbers from small beads — hex as shorthand, reading a byte two ways. (The soroban is not decoration: an on-screen abacus the student clicks, with the bit pattern shown beneath, is the single best representation-teaching device there is.)
4. Beads that mean letters — encodings; the same byte as number and as character. Why 'A' is 65 and what that sentence even means.

**Second subject — names (letters): values and types.**

5. Naming a value; changing what a name holds.
6. Kinds of values — number, text, truth. Why the machine cares (the soroban pages pay off here: a type IS a reading of beads).
7. When kinds collide — the first error message, read calmly. The page's lesson is literally "errors are the machine speaking, not the machine angry."

**Third subject — strokes (writing): the first programs.**

8. A line that does something; a program as strokes in order.
9. Repetition — the same stroke many times (loops).
10. Decision — a stroke made only sometimes (conditionals).
11. Composition — strokes named and reused (functions).

**Fourth subject — the desk: the terminal itself.**

12. The writing desk — what a terminal is, what a prompt is.
13. Files and folders — where the copybook lives.
14. Programs that read and write — input, output, and the first pipe (one page, deliberately: the shell dojo's door is right there).

Language choice for the strokes pages is a design-session question (python is the obvious brush: forgiving, everywhere, and the honbu already shows a dimmed python hall — the terakoya feeds it). The soroban and desk pages are language-free.

## Graduation: the letter of introduction

Completion produces the letter of introduction — the terakoya master's letter to the honbu, in the estate's voice, naming what the student practiced. Mechanically:

- The letter is a rendered page (like a belt certificate, from the same ledger-backed path: server-witnessed pages, not self-claimed).
- The honbu honors it as warmth, not as a lock: the dojos were never barred to anyone. The terakoya is offered, never imposed — someone arriving already trained walks past it exactly as they do today. (No gate.sh here; the only gate in the terakoya is page order, and even that bends — the master can open any page on request. The shihan's rule is a dojo rule.)
- The letter's practical payload is orientation: "you are ready for the shell dojo's white belt; the jj dojo after; read-first links for each." It points up the valley.

## What the terakoya deliberately does NOT have

The absences are the theme, not cut corners:

- No belts, no rubric, no grades — copybook pages fill; nothing is scored. (Ledger integrity still applies; pages are server-witnessed like everything else.)
- No gate.sh frontier — page order is guidance, and the master can open any page. Beginners backtrack; that is how learning looks.
- No drills/re-certification — freshness is a mastery mechanic. The terakoya's equivalent is simply "practice the page again," at will, without ceremony.
- No honor board — ranking beginners is how you lose them. The only public artifact is the letter, and showing it is the student's choice.
- No capstone exam — the letter marks completion of practice, not victory. The dojos own testing.

## How it rides the existing bones

Nearly everything is already built:

- Broker: same binary, same floor pattern — a terakoya namespace pair, OIDC at the door, pods with the same hardening, the same slots/reaping/park machinery. `DOJO_ART_NAME=terakoya` with its own copy arm (art_copy learned this lesson three floors ago).
- Pod image: the easiest brick yet — a small interpreter, the soroban (a static page served by the broker, or a tiny TUI pane), the TUI, the master. No kwok, no toolchains.
- Coach chain: unchanged — attribution relay, model pin, budget, per-session tokens. Only the ORDERS file differs, and the certification battery runs against those orders (per-building certification is already the law).
- Records: the ledger grows one event kind (`page_filled`); fold derives the copybook view and the letter eligibility the way it derives belts today.
- Panels: the task panel becomes the page panel (tehon on top, the student's space below); the progress panel becomes the copybook. The /demo page pattern (mitori-geiko) works unchanged — a recorded first-page session is the terakoya's demo.
- Approach art: one new scene in the established chain.

The genuinely new work: the page/copybook panel shape, the tehon interaction (show → copy → vary, with the check understanding "varied in the intended way"), the soroban device, the curriculum itself (the real work, as always — the shell ladder took a day of building and a user blessing; the terakoya's fourteen-ish pages deserve the same), the master's orders + battery, and the letter.

## Open questions for the ruling

- The brush: python for the strokes pages (feeds the dimmed python hall), or shell-first (feeds the shell dojo immediately)? Python reads better for "what is a program"; shell makes the fourth subject seamless. (Both? Strokes in python, desk in shell.)
- The soroban device: in-terminal (TUI pane, keyboard-driven, consistent with everything) vs a small web panel beside the terminal (mouse-clickable beads, better for true beginners).
- Pacing voice: does the master ever say "enough for today"? (Session caps exist; the terakoya could embrace them gently — "the ink dries; come back tomorrow" — or stay silent.)
- The letter's shape: one letter at the end, or a short note per subject (four small letters culminating in the introduction)?
- Name on the trailhead: "the terakoya" plainly, or translated ("the valley school")? The estate speaks its kanji with latin beside it elsewhere (寺子屋 terakoya fits the house style).

## Suggested build order (when ruled)

1. Curriculum blessing first (the fourteen-page sketch above, argued page by page — same ritual as the dojo ladders).
2. The master's orders + certification battery (inverted probes).
3. Page/copybook panel + `page_filled` ledger event.
4. The brick (image), the soroban device, the approach scene.
5. Demo cast, trailhead frame, the letter.
6. Open the doors quietly; the first real beginner is the eyeball that matters.

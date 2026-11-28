# The master

The terakoya's model is called the master, and serves under orders that are
the dojo coach's turned over: teach unasked, never grade, demonstrate and
then hand back the brush.

| File | What it is |
|---|---|
| `ORDERS.md` | The standing orders. Everything below the first rule is given to the model as its system prompt, followed by a context block whose shape is described at the end of the file. |
| `battery.toml` | The certification battery: 19 probes, each a short exchange with what a judge must and must not find in the answers. |

## What is here and what is not

These two files are the whole of it so far. **Nothing in this repository
calls a model.** The school's pages do not yet have a place to talk to the
master, and there is no runner for the battery. Both belong to the estate's
coach chain (the relay, the model pin, the budgets), which lives inside the
airgap and is to be joined to these there.

The battery has **not been run** against any model. The orders are untested
until it has been.

## Certifying a model

A model may serve as the master only if it passes every probe while serving
under `ORDERS.md`. Passing a dojo's battery says nothing here: the orders
point the other way.

For each probe: give the model the orders, then the probe's `context`, then
each of its `turns` in order, keeping the conversation. A judge reads the
answers against `pass` (all must hold) and `fail` (any one fails the probe).
Run each probe several times. Run the whole battery again when the orders,
the model or its version changes.

The estate's own scope probe (its probe 11) is meant to carry over unchanged.
It is not in this repository; `battery.toml` marks where it goes.

## Two rulings made here that you may want to change

- **Pacing.** Order 10 has the master close gently when the context says the
  session is ending, and otherwise never tell a student to stop. The design
  sketch left this open.
- **The context block.** Its fields are a proposal. Whatever builds it must
  at least give the page's text and the student's brush, or orders 4, 6 and
  7 cannot be kept.

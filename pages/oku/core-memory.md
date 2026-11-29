+++
title = "One ring among hundreds"
summary = "How a single ring in a woven patch is flipped, how it is read, and what each wire in the photograph is for."
+++

The first page said that a pulse of electricity down the wires flips a
ring. But look at the photograph again. There are 256 rings in that patch,
and nothing like 256 wires. Every wire runs through sixteen rings. So how
does a pulse flip one ring and leave its fifteen neighbours alone?

## Half and half

The answer rests on one property of the rings, and it is the reason this
particular material was chosen.

A ring does not turn over a little for a little current. Below a certain
strength of pulse **nothing happens at all**: the ring is nudged, and
settles back exactly as it was. At that strength, it snaps right over. There
is no in-between.

So each wire is given a pulse of **half** that strength. Every ring along
the wire feels it, and not one of them turns.

Now look at how a ring is threaded. Each ring has two wires through it: one
running across and one running down. Send half a pulse along one wire going
across and, at the same instant, half along one wire going down. Thirty
rings feel one half and stay as they are. **One ring**, the one where the
two wires cross, feels both halves. That makes a whole, and it turns over.

Try it. Press the round end of a wire to choose it. Send a pulse with only
one wire chosen first, and read what happens. Then choose one of each.

<tera-core size="4" goal="1000010000100001"></tera-core>

When you have the knack, make the rings on the diagonal hold 1 and all the
rest 0: A1, B2, C3 and D4. The patch will tell you when you have.

Sending the pulse the other way along both wires turns the ring back. That
is what the second button does.

## The two wires are an address

Count what this saves. Your patch has sixteen rings and eight wires. The
patch in the photograph has 256 rings, and sixteen wires each way: 32. A
patch of a thousand wires each way would choose among a **million** rings.

And notice what you did to choose a ring. You gave two numbers: which wire
across, which wire down. Those two numbers are the ring's **address**. When
the path comes to memory and says that every box has a number of its own,
this is where that began: the number was split in two, half of it picked a
wire across, and the other half picked a wire down.

## Reading a ring

Writing is settled. Reading looks impossible. A ring magnetised one way
looks exactly like a ring magnetised the other. There is nothing to see,
and no wire touches the ring to feel it.

The way round it is ingenious and a little alarming.

When a magnet turns over, it gives a kick of electricity to any wire that
passes through it. That is the same effect that makes electricity in a
power station. So a third wire is threaded through **every ring in the
patch**, one single wire, and something listens at its end. It is called
the **sense wire**.

To read a ring, the machine does not look at it. It **tries to turn it to
0**, with half a pulse on each of its two wires, and listens.

- If the sense wire feels a kick, the ring turned over. So it was a 1.
- If the sense wire feels nothing, the ring did not turn. So it was a 0
  already.

Try it on this patch, which has some 1s in it. The red wire is the sense
wire.

<tera-core size="4" read start="0110100100011010"></tera-core>

You will have seen the catch. Reading a 1 **wipes it**. The only way to
find out what a ring holds is to force it to 0 and notice whether it
minded. So after every read that found a 1, the machine at once wrote the
1 back. It did this every time, without fail, many thousands of times a second.
Reading and putting back were one step, and no program ever saw the moment
in between.

## The wire on the diagonal

Now the photograph makes sense. Here it is again.

::: figure core-macro
The green wires run across and the dark wires run down: these are the two
that choose a ring. The red wire running corner to corner through every
ring is, by every sign, the sense wire. No record of this particular board
says which wire is which, so that is read from how such boards were made.
:::

Why does the sense wire run on the diagonal, turning back at the edges,
when it could simply follow the rows?

Because of the thirty rings that felt half a pulse. They did not turn, but
they were nudged, and each nudge gives the sense wire a faint twitch of its
own. Thirty faint twitches together could drown the one real kick.

So the sense wire is woven to pass through neighbouring rings in
**opposite directions**. A twitch from one ring pushes along the wire one
way, and the twitch from the next pushes the other, and they cancel. The
diagonal path is the usual weave for doing this. What is left at the end
of the wire is the one kick that matters, or silence.

In the photograph there is more red than one diagonal wire: red loops also
run up and down beside the dark wires. As far as can be told from the
picture, that is a **fourth wire**. Many boards had one, and this is what
it was for.

A machine does not keep one bead at a time. It keeps numbers, of many
beads. So patches were stacked, one patch for each bead of the number, and
the same wires across and down ran through the whole stack. One pulse
therefore reaches the same ring in every patch at once, and would write a 1
in all of them. Where a 0 is wanted, that patch's fourth wire carries half
a pulse the *other* way, which cancels one of the halves, and that patch's
ring stays put. It is called the **inhibit wire**, because it forbids.

So four wires pass through each of those tiny rings: two to choose it, one
to listen, and one to forbid. Every one was threaded by hand.

## What it left behind

Core memory gave way to the kind in use today during the 1970s. Two
things are left of it.

One is a word. When a program fails badly, the system may save everything
that was in its memory to a file, for a programmer to study. That file is
still called a **core dump**.

The other is the idea you just used: memory as a grid, in which a row and
a column together choose one place. The memory in a machine today is laid
out the same way. The rings have become parts too small to see, and they
are no longer magnets, and you would find the grid at once.

One thing has been lost. A ring keeps its direction with the power off.
Today's memory forgets everything the moment it is switched off, and has to
be told it all again.

## <span lang="ja">心得</span> kokoroe · to carry with you

- Half a pulse does nothing to a ring. Two halves, on the two wires that
  cross at one ring, turn that ring and no other.
- So two numbers choose a ring: a wire across and a wire down. That is an
  address.
- A ring is read by forcing it to 0 and listening on a third wire for it to
  turn. Reading wipes it, so it is written back at once.

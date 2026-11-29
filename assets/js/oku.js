// Oku (奥): the inner rooms, and the way back from them.
//
// A page on the path may hold a door, `<aside class="oku-door">`, leading to
// a room in oku/. A room's page ends with its ways back: one link for every
// place that holds a door to it, each carrying `data-from`, the id of that
// place. This script sees to it that the reader goes back through the door
// they came in by.
//
// It does so with one thing added to a door's address: `?from=`, the trail
// of places walked through to get here, oldest first, with commas between.
//
//   shelves/stack.rust            came in from the stack page
//   shelves/stack.rust,oku/a      and then went on from room a to a deeper one
//
// In a room, the way back whose `data-from` is the end of the trail is kept
// and the others are put away. If it leads to another room, that room is
// handed the rest of the trail, so its own way back still works.
//
// The trail only ever picks among links the builder wrote. With no trail, or
// one that names nowhere known, every way back is left as built: the reader
// arrived by some other road, and may leave by whichever door suits them.
// Nothing is stored, and nothing is sent anywhere.

const here = document.querySelector("article[data-page], article[data-room]");
const room = here?.dataset.room;
const trail = (new URLSearchParams(location.search).get("from") || "").split(",").filter(Boolean);

if (here) {
  const onward = [...(room ? trail : []), room || here.dataset.page].join(",");
  for (const door of document.querySelectorAll(".oku-door a")) {
    const url = new URL(door.href);
    url.searchParams.set("from", onward);
    door.href = url.href;
  }
}

// A door's words come into being as the reader reaches it. They are in the
// page all along, and are shown at once to a reader who has asked for less
// motion, to one coming back through the door, and wherever this cannot run.
const still = matchMedia("(prefers-reduced-motion: reduce)").matches;
if (!still && "IntersectionObserver" in window) {
  const seen = new IntersectionObserver(
    (entries) => {
      for (const entry of entries) {
        if (!entry.isIntersecting) continue;
        entry.target.classList.remove("oku-unseen");
        seen.unobserve(entry.target);
      }
    },
    // Not at the very edge of the window: a little way in, where it is read.
    { rootMargin: "-18% 0px -18% 0px", threshold: 1 },
  );
  for (const door of document.querySelectorAll(".oku-door:not(:target)")) {
    door.classList.add("oku-unseen");
    seen.observe(door);
  }
}

if (room && trail.length) {
  const ways = [...document.querySelectorAll(".oku-ways a[data-from]")];
  const mine = ways.find((way) => way.dataset.from === trail.at(-1));
  if (mine) {
    for (const way of ways) if (way !== mine) way.remove();
    // Shown whichever brush is held: it is where this reader came from.
    mine.removeAttribute("data-lang");
    const rest = trail.slice(0, -1);
    if (mine.hasAttribute("data-room") && rest.length) {
      const url = new URL(mine.href);
      url.searchParams.set("from", rest.join(","));
      mine.href = url.href;
    }
  }
}

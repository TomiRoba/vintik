# Adding an object

An object is one Rust file that describes its parts. Hints, the workshop with random faults, the shelf picture and the tests follow from it.

1. Create `core/src/levels/toaster.rs`:

   ```rust
   use crate::kit::*;

   pub fn level() -> Level {
       let mut parts = vec![
           // The shell never comes off.
           body(vec![frame(2.6, 1.6, 1.2, 0.3, 0.1, TEAL, O)]),
           part("coil", "Heating coil", [0.0, 0.0, 0.0], F, vec![plate(2.0, 1.0, 0.08, 0.1, CORAL, O)])
               .by(&["cover"])          // comes off after the cover
               .can(&[Worn, Joint]),    // faults the workshop may give it
           part("cover", "Front cover", [0.0, 0.0, 0.62], F, vec![plate(2.5, 1.5, 0.08, 0.25, CREAM, O)])
               .by(&["cover1", "cover2", "cover3", "cover4"])
               .can(&[Cracked]),
       ];
       parts.extend(screws("cover", 0.09, &corners(1.05, 0.55, 0.7), F));
       Level {
           id: "toaster", name: "Toaster",
           place: (Surface::Linen, 3),  // the table, and the light from `THEMES`
           view: (-30.0, 15.0), size: 1.7, parts,
           faults: vec![("coil", Worn), ("cover", Cracked)],
           alive: vec![("coil", Bob([0.0, 0.0, 0.05])), (WHOLE, Swing([0.0, 0.0, 0.02]))],
           voice: Voice::Click,
       }
   }
   ```

   x points right, y up and z to the player. `F`, `BK`, `UP` and `RT` are the directions a part comes off in. All shapes and colours are in `core/src/kit.rs`.

   A real object needs about thirty parts: the tests ask for at least five minutes of work by the estimate in `repair::effort`. Boards, motors, fuses, coils and screws that hide under a cover (`inner`) are ready in `kit.rs`.

   | Fault | Tool | What the player does |
   | --- | --- | --- |
   | `Worn` | | replaces the part |
   | `Loose` | | plugs the cable back in |
   | `Cracked` | golden glue | traces the crack |
   | `Dry` | oil can | holds the finger on three spots |
   | `Joint` | soldering iron | holds the finger on four spots |
   | `Slack` | pencil | winds the tape back up |
   | `Hole` | patch roller | rolls a patch flat; needs a flat place on the part |
   | `Slipped` | tweezers | pulls the end of a spring to its hook |
   | `Unwound` | copper wire | circles around a part that is a rod, or holds the finger on it |
   | `Detuned` | | circles around a knob when all the rest is done; a part called `needle` moves along |
   | `Dirty` | napkin | wipes; use it rarely |

2. Add it to the list in `core/src/levels/mod.rs`. The order is the order on the shelf.
3. Translate the new names in `core/lang/ru.txt`.
4. Look at it, also from behind and half open:

   ```
   cargo run -p repair-desktop -- --shot a.png --level toaster
   cargo run -p repair-desktop -- --shot b.png --level toaster --turn 180,0 --steps 5
   ```

5. Run `cargo test -p repair-core`. The tests solve the object with every possible fault, and repair it with simulated fingers on phones and a tablet. They name any part that can not be reached.

A story chapter is an entry in `core/src/story.rs` that names an object and holds the conversation before and after it.

## New kinds of faults

The rules are in `core/src/repair.rs` and know nothing about graphics. `next()` returns the next useful action: hints, the tutorial and the tests all use it, so a new fault starts there.

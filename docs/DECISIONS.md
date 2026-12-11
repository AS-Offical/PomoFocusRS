# Decisions

Each entry: date, decision, evidence, consequences. Newest last. Anything marked **open** is not decided yet.

## D1 (2026-12-11): Slint is excluded on licence grounds

**Decision (owner):** the project stays pure-permissive. Slint is not used.

**Evidence.** Slint 1.19.1 is offered under three licences: GPL-3.0-only, the Slint Royalty-free licence 2.0 and a paid
commercial licence (`GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0`). From Slint's own
`LICENSE.md` and `FAQ.md`: your own source files may stay MIT, but the *distributed product* is either GPLv3 as a whole or
under the Royalty-free licence, which is free for desktop apps **only if the app discloses its use of Slint** (the
`AboutSlint` widget or the Slint badge). A fork of an MIT project would have to pick its own Slint licence.
That is not "MIT all the way down", so it was rejected even though the prototype showed the best design fidelity.

**What the prototype showed (kept as evidence in `prototypes/slint-timer/` and `docs/prototypes/slint-*.png`):** ring,
pill tabs, press-edge button, letter-spacing, animated colours and an offset radial gradient were all achievable;
the software renderer showed faint vertical banding in the gradient; cold release build 4.5 min on 1 CPU; 16 MB binary.
The prototype is not part of the workspace and will be deleted before `v0.1.0`.

## D2 (**open**): toolkit, iced vs egui/eframe

Candidates are both permissive (iced MIT; egui/eframe MIT OR Apache-2.0, to be confirmed from each crate's manifest).
Comparison criteria as in the brief; results are filled in below once both prototypes are measured.

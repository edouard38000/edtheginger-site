# Motion answers the visitor, with values measured on Open UI

> Status: the moving grain is back, and the recordings are no longer matched one by one: see [ADR 0006](0006-paper.md), 24 Dec 2026.

What moves on this site is what the visitor just changed: a tick, a fold, a filter, a total, a press. It starts at once, is nearly there after 50 ms and each move is over in 300 ms (`--motion-tap`, `--motion-move`); where one follows another (the strike after its line, tools one after the other) the last ends within 550 ms. What was touched stays where it is; only what follows from it moves. The sections that fade in on scroll went from 0.8 s to 0.5 s and rise half as far.

Edouard asked on 22 Dec 2026 to use Open UI (https://github.com/21ar/open-ui), a library of screen recordings of apps, for every animation of the site. The timings come from its recordings, measured frame by frame:

| Here | Open UI recording |
|---|---|
| A paid app is ticked: the box gives, the tick pops in | `shots/1704`, Quartr |
| A category opens, a line joins the bill | `shots/1686`, Joi; `shots/0323`, Amie |
| The fill slides to the category or Format picked | `shots/1601`, Dropset |
| The total rolls to its new sum | `shots/0857`, Miles |
| The bill prints its lines | `shots/1872`, Dtd Sounds |
| The bar with the total comes and goes | `shots/0542`, Blinkit |
| The orange line strikes a paid app | `shots/1024`, Todo CLI |

Open UI states no licence, so nothing of it is in this repository: no code, recording or picture. The moves are written here, on the Web Animations API and CSS.

The values live once, in `sass/_motion.scss`. The moves a script asks for are `window.motion` in `static/js/motion.js`. With "reduce motion" it does not exist, and each page's script then makes the same change with no move.

The effects dropped earlier (curtain, custom cursor, marquee, grain, page wipe, magnetic buttons, tilting cards, scroll progress) stay out: none of them answers anything the visitor did.

# Cinema dark: dark only, one accent, square corners, no stickers but CLICK HERE

> Status: replaced by [ADR 0006](0006-paper.md) on 24 Dec 2026.

Every page of the site uses one dark look, "cinema dark": a near-black canvas (`#161514`), hairline rules (`#33302d`), warm grey body text, white display type in Montserrat Black capitals, and the orange `#c63b00` as the single accent. There is no light mode and no theme switch. The yellow `#ffb926` stays only where a Verdict or the Tally needs a second signal; small orange text on the canvas uses the accent's lighter tint `#ff6a2b`, because the pure orange reaches WCAG AA there only at display sizes. Corners are square everywhere (radius 0), buttons are 50px high, square and in tracked capitals, and the crayon stickers leave the home page and the Playbook pages: the only one kept is the CLICK HERE arrow under buttons, which shows what is clickable. The PDF playbooks keep their own design.

The cream page with stickers read like many other creator sites, and earlier restyles each covered part of the site and drifted apart. One set of tokens (`sass/_tokens.scss`, the only place raw values live) and one look on every page keep the site recognisable and make a later change of look one file. The contrast of the token pairs is checked in `tests/skeleton.rs`.

Edouard chose this on 7 Dec 2026 from a side-by-side prototype (variant B of `prototype/redesign-directions`; the cream editorial variant A was rejected). Spec: issue 58.

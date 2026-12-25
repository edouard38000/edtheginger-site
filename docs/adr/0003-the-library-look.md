# The Alternatives library has its own look: the bill

> Status: replaced by [ADR 0006](0006-paper.md) on 24 Dec 2026.

The pages of the Alternatives library (the list, a tool, a paid app, a category) leave cinema dark (ADR 0002) for a look of their own. It comes from what the library is about, the bill for your subscriptions:

- Edouard's relit portrait is the one bright thing on the list.
- A cream receipt adds up what the visitor pays, and each tool's page prints one.
- An orange line strikes the name of every paid app.
- The rest is quiet: one warm neutral ramp, sentence case in Outfit, one panel per category with the prices lined up, no gradient, glow or glass.

On a phone the list comes first and nothing lies over it: no Dock, the categories fold to one row each, and a bar with the total shows only once something is ticked and until the bill is in view. Edouard asked for this on 22 Dec 2026, after the bill, the Dock and the browser's own bar all lay over the apps.

The rest of the site keeps cinema dark.

Edouard disliked the library's first look, the ruled rows of cinema dark, and asked on 22 Dec 2026 for something closer to a dark and orange agency page they had pinned. A first answer copied that mood too literally (orange glows, glass cards, pills, 58 equal cards). They then asked for the page to go through unslop (https://github.com/heydamir/unslop, by Damir Sokolovsky, CC BY 4.0), a method for removing the look of generated interfaces. The dark page, the orange light and the portrait come from the pin's mood; no text, picture or asset of it is used.

The look is one class, `.library`, on the body. It gives the tokens of `sass/_tokens.scss` other values, so the header, the footer and the Dock follow with few rules of their own. `tests/skeleton.rs` checks that only the library has it, and its contrast.

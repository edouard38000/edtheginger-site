# The Alternatives library has its own look, "glow"

The pages of the Alternatives library (the list, a tool, a paid app, a category) leave cinema dark (ADR 0002) for a look of their own: a near-black page lit from behind in orange, large light capitals in Outfit set tight, glass and cream cards with round corners, pills, and round arrows. The list opens on Edouard's relit portrait. The rest of the site keeps cinema dark.

Edouard disliked the library's first look, the ruled rows of cinema dark, and asked on 22 Dec 2026 for something closer to a dark and orange agency page they had pinned. The pin is a reference for the mood only: no text, picture or asset of it is used.

The look is one class, `.glow`, on the body. It gives the tokens of `sass/_tokens.scss` other values, so the header, the footer and the Dock follow without rules of their own, and adding the class to another page is how the look would spread. `tests/skeleton.rs` checks that only the library has it, and its contrast.

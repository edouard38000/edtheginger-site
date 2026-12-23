# PROTOTYPE, throwaway: which look for Ed's Daily on the site?

Four directions for the home page's Ed's Daily part and the pages signup, confirmed and Edition, with the Edition of 23 December 2026. Pictures: `direction-a.webp` to `direction-d.webp`. D is A after an outside review: the form in the first screen, a rooster for the news, one left edge.

To see them live: build the site of `daily-install-page` into `sitebuild/`, put this folder's scripts, style and `img/` in `sitebuild/d/`, the Edition in `prev/ed/edition.txt`, run `python3 dirs.py`, then serve `sitebuild/`.

`crt.js` is the screen: one WebGL2 pass over a 2D canvas, drawn only when the picture changes.

The objects are public-domain (CC0) photos of the Cleveland Museum of Art: rooster [1927.23](https://clevelandart.org/art/1927.23) (mirrored), shell trumpet [1966.127](https://clevelandart.org/art/1966.127), chest [1982.117](https://clevelandart.org/art/1982.117), coin [1999.227.a](https://clevelandart.org/art/1999.227.a), book [1942.152](https://clevelandart.org/art/1942.152).

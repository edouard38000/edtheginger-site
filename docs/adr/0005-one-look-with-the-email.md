# The site and Ed's Daily share one look, and its signature is the CRT screen

> Status: for the site, replaced by [ADR 0006](0006-paper.md) on 24 Dec 2026; it still holds for the email.

Edouard asked on 23 Dec 2026 for the newsletter and the site to look like one product in their colours. The site keeps cinema dark (ADR 0002) and gains one signature, the CRT screen of Edouard's videos. The email takes the same rules in light and dark: eds-daily's ADR 0004 holds them for the Edition.

**The CRT screen**: no border, slightly incurved, dark glass, the picture in brand orange, its edges fading into the page. It never switches on or off. It is for Ed's Daily and nothing else on the site. It is drawn once and again only when the visitor changes the picture, in at most 300 ms (ADR 0004), and at once with "reduce motion".

**Colours, by role.** Contrast is at least 4.5:1, or 3:1 for large text.

| Role | On the site | Contrast |
| --- | --- | --- |
| Canvas, raised surface | `#161514`, `#242220` | |
| Titles, text, quiet text on the canvas | `#FFFFFF`, `#C9C4BD`, `#969089` | 18.2, 10.5, 5.8 |
| Lead colour: buttons, bands, the chosen channel, large numbers | `#C63B00` | 5.2 with white on it, 3.5 on the canvas (large only) |
| Small orange text | `#FF6A2B` | 6.4 on the canvas |
| Second signal, only for a Verdict or the Tally | `#FFB926` | 10.6 |

**Type.** Montserrat Black capitals for the name and the section titles, Montserrat Bold for headlines and buttons, the system font for the rest. In the email the first is drawn in the banners, because Gmail loads no web font.

**Space and shape.** The ladder of `sass/_tokens.scss`, square corners, no shadow. The signup's field and button are 60px high, the one exception to ADR 0002's 50px: they are the page's main action. Everything on a page starts on the same left edge.

**One item reads the same in the email and on the site**: number, title (the link to the article, or to GitHub for a repo), one description, one quiet line of facts, and for a repo its prompt to copy.

The Alternatives library keeps its own look (ADR 0003).

## The page: channels on the glass

Edouard picked this direction on 23 Dec 2026 ("go with the rooster one") out of four built pages. The screen shows one object per channel (a rooster for News, a chest for Repos, a coin for Deals, a book for Papers); four numbered keys change it, like the channels of a television, with the first story of the newest Edition under them. An Edition opens on the rooster, and the page after signing up shows Edouard's face.

Not chosen: Edouard's face as the only picture, a stack of three screens, and a page made of type with one small screen.

**Without WebGL** the same photo shows in grey, fading into the page, and the keys change it. **Without JavaScript** the keys go and every channel's story is listed.

**Pictures.** Four objects of the Cleveland Museum of Art, all CC0: [rooster 1927.23](https://clevelandart.org/art/1927.23) (mirrored), [chest 1982.117](https://clevelandart.org/art/1982.117), [coin 1999.227.a](https://clevelandart.org/art/1999.227.a), [book 1942.152](https://clevelandart.org/art/1942.152). The portrait is Edouard's own.

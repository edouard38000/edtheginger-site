# Paper: one look for the whole site, and the signup first

Every page takes the look of Edouard's covers and of their old Paperclip AI designs: real beige paper, one real object photocopied in black grain, one part of it in orange, titles in Square Sans Serif 7. No page plays a Clip any more, so the Wheel of ADR 0001 is gone; its rule holds: never an embedded player. It replaces cinema dark (ADR 0002), the library's own look (ADR 0003) and, on the site, the CRT screen (ADR 0005). The email keeps its own look: ADR 0005 still holds for eds-daily.

Edouard asked for it on 23 Dec 2026 from a mockup, and on 24 Dec 2026 set the order of what the site is for: sign up to Ed's Daily, see what the free apps save, email about a partnership. [`docs/design/2026-12-24-journey.md`](../design/2026-12-24-journey.md) measures where a phone visitor got stuck before.

## What follows from it

- **The signup is the main action.** Its field is on the first phone screen of the home page and at the end of every page. A filled orange button is only ever the page's main action; the others are ink.
- **Colours**: paper `#DECDB1`, ink `#120E0C`, orange `#C63B00`, cream `#FFF4E0`, and nothing else. The orange is 3.4:1 on paper, so it is for large titles and shapes; small orange text is `#8F2A00`. `sass/_tokens.scss` is the only place they live and `tests/skeleton.rs` checks the pairs.
- **Type**: the pixel font for titles of 28 px or more, two lines as wide as each other. In a column too narrow for that, such as the playbook cards of a phone, the two lines are Arial. Everything read is Arial, 16 px or more. The font has no `€` and no accents and its "1" is a bare stroke, so sums and counts are Arial too.
- **Drawings** are the ink and orange plates of a photo, in `static/prints/`, printed by `static/js/paper.js`. They arrive like a sheet under a scanner and their grain moves. Edouard asked for both, so the grain is back although ADR 0004 dropped it. The menu has a button that stops the grain, and "reduce motion" shows every drawing finished and still.
- **Without JavaScript** or WebGL 2, the text, the forms and the links are all there; only the drawings are missing.
- The rest of ADR 0004 holds: what moves answers the visitor, and is short.

## Counting

Visits, signups, confirmed signups, clicks to free apps, and copies or taps of the email address are counted by source, with [GoatCounter](https://www.goatcounter.com/) and `static/js/count.js`: no cookie, nothing stored in the browser, no third-party script. The counter's address is `goatcounter` in `config.toml`; while it is empty nothing is sent. The privacy page says what is counted, and is changed before the counter is turned on.

## Photos

Every object is a public domain or CC0 photo, or Edouard's own. Edouard wants no credits on the pages, so they are here.

| Drawing | Photo |
| --- | --- |
| ed, glasses, mouth | Edouard's own |
| apple | [Honeycrisp-Apple](https://commons.wikimedia.org/wiki/File:Honeycrisp-Apple.jpg), Evan-Amos, CC0 |
| bell | [Jewel exhibition, Hermitage Amsterdam](https://commons.wikimedia.org/wiki/File:Jewel_exhibition,_Hermitage_Amsterdam_pic02.JPG), Alf van Beem, public domain |
| boat | [Model of Leudo](https://commons.wikimedia.org/wiki/File:Model_of_Leudo.jpg), Tangopaso, public domain |
| briefcase | [Doctor's medical case](https://commons.wikimedia.org/wiki/File:Doctor%E2%80%99s_medical_case_02.jpg), CC0 |
| bull | [Bull](https://www.metmuseum.org/art/collection/search/241025), The Met, public domain |
| coupe | [Champagne Glass](https://commons.wikimedia.org/wiki/File:Champagne_Glass_MET_DP237892.jpg), The Met, CC0 |
| croissant | [Croissant, GAIL's](https://commons.wikimedia.org/wiki/File:Croissant_-_GAIL%27s_2024-08-18.jpg), Andy Li, CC0 |
| dandelion | [Dandelion seed head](https://commons.wikimedia.org/wiki/File:Dandelion_seed_head_before_count.jpg), Jdparker, public domain |
| fork | [Dinner fork](https://www.metmuseum.org/art/collection/search/207732), The Met, public domain |
| heads | [12 female mannequin heads](https://commons.wikimedia.org/wiki/File:-Arrangement_of_12_Female_Mannequin_Heads,_Each_with_Distinct_Physiognomy_and_Period_Hair_Style-_MET_DP106354.jpg), Peter Weller, The Met, CC0 |
| joystick | [Atari 2600 joystick](https://commons.wikimedia.org/wiki/File:Atari-2600-Joystick.jpg), Evan-Amos, public domain |
| loupe | [Magnifying Glass](https://commons.wikimedia.org/wiki/File:Magnifying_Glass_MET_255262.jpg), Tiffany Studios, The Met, CC0 |
| mask | [Terracotta comedy mask](https://commons.wikimedia.org/wiki/File:Terracotta_comedy_mask_agora_museum_athens.jpg), Jebulon, CC0 |
| mic | [Ronette GS210 microphone](https://commons.wikimedia.org/wiki/File:Ronette_GS210_microphone,_March_1953,_by_Max_Dupain_-_Flickr_-_State_Library_of_NSW.jpg), Max Dupain, State Library of NSW, no known restrictions |
| padlock | [Three padlocks](https://commons.wikimedia.org/wiki/File:Three_padlocks.jpg), Mx. Granger, CC0 |
| parrot | [Parrot](https://commons.wikimedia.org/wiki/File:Parrot_MET_LC-64_101_14-004-1.jpg), Meissen, The Met, CC0 |
| phone | [British-made rotary telephone](https://commons.wikimedia.org/wiki/File:British-made_Antique_Rotary_Telephone.jpg), CC0 |
| rooster | [Rooster 1927.23](https://clevelandart.org/art/1927.23), Cleveland Museum of Art, CC0 (mirrored) |
| ruler | [School Rulers](https://commons.wikimedia.org/wiki/File:School_Rulers.jpg), CC0 |
| scissors | [Scissors from a sewing box](https://clevelandart.org/art/1967.157.j), Cleveland Museum of Art, CC0 |
| shuttle | [STS-120 launch](https://commons.wikimedia.org/wiki/File:STS120LaunchHiRes-edit1.jpg), NASA, public domain |
| skull | [Crane, suture métopique](https://commons.wikimedia.org/wiki/File:Crane_suture_metopique_01_04_2012_2_B.jpg), Vassil, CC0 |
| snail | [Helix pomatia](https://commons.wikimedia.org/wiki/File:Helix_pomatia,_Burgundy_snail,_Roman_snail,_edible_snail_or_escargot_5.jpg), Hsp90, CC0 |
| socrates | [Portrait of Socrates, Colosseum](https://commons.wikimedia.org/wiki/File:Portrait_of_Socrates,_Colosseum.jpg), public domain |
| trophy | [Trophy Cup](https://clevelandart.org/art/1968.30.a), Cleveland Museum of Art, CC0 |
| warder | [Chess piece, a warder](https://commons.wikimedia.org/wiki/File:Chess_Piece_in_the_Form_of_a_Warder_%28Rook%29_or_Pawn_MET_DP314993.jpg), The Met, CC0 |
| logo-claude, logo-chatgpt | The marks of Anthropic and OpenAI, drawn over Edouard's portrait to say which tools the videos are about |

The title font is [Square Sans Serif 7](https://www.styleseven.com/) by Style-7, freeware. [Its readme](https://st.1001fonts.net/license/square-sans-serif-7/readme.txt) allows commercial use against a back link, a credit or a donation, and says nothing about web pages. `static/paper/square-7.woff2` holds the ASCII letters, digits and punctuation only.

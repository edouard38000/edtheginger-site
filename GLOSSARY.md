# Glossary

The words this site and its tickets use. One meaning each.

- **Video**: one short video Edouard posted, shown on the site as a cover or a Clip with links out to TikTok and Instagram. Never an embedded TikTok or Instagram player (see `docs/adr/0001-clips-not-embedded-players.md`).
- **Clip**: a silent five-second loop cut from the start of a Video (its hook), hosted on the site. A Clip is a preview: tapping it opens the Video on TikTok or Instagram.
- **Format**: the series a Video belongs to (Real or BS, GitHub tools, Storytelling, Talking head, Random builds, Make it better, Vlogs, Funny videos, Lifestyle carousel, Educational carousel, With Gena, Other).
- **Verdict**: the outcome of a Real or BS Video: `real` or `bs`. Only Real or BS Videos have one.
- **Tally**: the two counts `REAL: n  BS: n`, always computed from the Verdicts, never typed by hand.
- **REAL list**: the Real or BS Videos whose Verdict is `real`, numbered from 1 in posting order and shown newest first, each with its Playbook.
- **Playbook**: the step-by-step guide for one Video. A Playbook is a page on the site (`/playbooks/<name>/`), written in Markdown in its Entry. An older Playbook can be only a PDF (a **legacy PDF**): it stays at its existing address on the playbook site, this site links to it and never moves it. A Playbook page may keep its legacy PDF in its Entry, but the site no longer links to it.
- **Playbook rail**: the form the Playbook shelf (the home page section that shows the newest Playbooks) takes: one row of 4:5 cover posters with big numbers, newest first, that scrolls sideways and snaps card by card. "Playbook shelf" stays the name of the section.
- **Reading bar**: the 4px bar fixed to the top of a Playbook page that fills in orange as the reader scrolls down it. Only Playbook pages have one. It is decoration: it stays empty without JavaScript and for a reader who asked for reduced motion.
- **Entry**: one content file describing one Video, one Playbook or one Tool (for a Playbook page, the file also holds the page itself). Adding an Entry is the only step needed to put something on the site.
- **Alternatives library**: the free, open-source tools to use instead of a paid subscription, at `/alternatives/`. The header calls it "Free tools".
- **Tool**: one free, open-source program in the Alternatives library, with the paid apps it can replace. Edouard's own are marked; a fork credits its upstream and is never called his.
- **Paid app**: a subscription a Tool can replace. Its price is held once, in `data/paid-apps.toml`, with the pricing page it was read on and the day.
- **Savings calculator**: the part of the Alternatives library where a visitor ticks what they pay for and gets the cost of a year and the Tools to try. A paid app with no confirmed price is not in it.
- **Dock**: the fixed row of links to Instagram, TikTok and the contact email.
- **Hero**: the top of the home page: a short muted video of Edouard's face cutting fast behind his name and tagline, the first thing a visitor sees.
- **Wheel**: the home page section below the Playbook shelf: the Clips of the eight newest Videos that have an Instagram link, on cards fanned round a turning wheel, each opening its Video on Instagram.
- **Ed's Daily**: Edouard's daily newsletter, sent through a pipeline he owns (the eds-daily repo). `/daily/` and the home page have its signup.
- **Edition**: one day's issue of Ed's Daily, at `/daily/<date>/`. Not an Entry: eds-daily writes it.
- **Every Edition**: the list of Editions on `/daily/`, newest first. eds-daily calls it the Archive.
- **Channel**: one part of an Edition: News, Repos, Deals or Papers. On the home page and `/daily/` its key puts its picture on the CRT screen and its first story under it.
- **CRT screen**: the picture in glowing orange lines that marks Ed's Daily and nothing else (ADR 0005).
- **Install page**: `/daily/install/#owner/repo`, where a "Copy prompt" button of the Ed's Daily email leads: the prompt that makes an AI coding agent install that repo, ready to copy.
- **My Story**: the last section of the home page, Edouard's story in his own words, opened by the Poster.
- **Poster**: Edouard's portrait with the title, small captions and his tool tiles. It opens the My Story section.

# Glossary

The words this site and its tickets use. One meaning each.

- **Video**: one short video Edouard posted, shown on the site as a Drawing or a cover with links out to TikTok and Instagram. Never an embedded TikTok or Instagram player (see `docs/adr/0001-clips-not-embedded-players.md`).
- **Clip**: a silent five-second loop cut from the start of a Video (its hook), kept with its Entry. No page plays it since the paper look; its still stands in for a missing cover.
- **Format**: the series a Video belongs to (Real or BS, GitHub tools, Storytelling, Talking head, Random builds, Make it better, Vlogs, Funny videos, Lifestyle carousel, Educational carousel, With Gena, Other).
- **Verdict**: the outcome of a Real or BS Video: `real` or `bs`. Only Real or BS Videos have one.
- **Tally**: the two counts `REAL: n  BS: n`, always computed from the Verdicts, never typed by hand.
- **REAL list**: the Real or BS Videos whose Verdict is `real`, numbered from 1 in posting order and shown newest first, each with its Playbook.
- **Playbook**: the step-by-step guide for one Video. A Playbook is a page on the site (`/playbooks/<name>/`), written in Markdown in its Entry. An older Playbook can be only a PDF (a **legacy PDF**): it stays at its existing address on the playbook site, this site links to it and never moves it. A Playbook page may keep its legacy PDF in its Entry, but the site no longer links to it.
- **Reading bar**: the 4px bar fixed to the top of a Playbook page that fills in orange as the reader scrolls down it. Only Playbook pages have one. It is decoration: it stays empty without JavaScript and for a reader who asked for reduced motion.
- **Entry**: one content file describing one Video, one Playbook or one Tool (for a Playbook page, the file also holds the page itself). Adding an Entry is the only step needed to put something on the site.
- **Alternatives library**: the free, open-source tools to use instead of a paid subscription, at `/alternatives/`. The menu calls it "Free tools".
- **Tool**: one free, open-source program in the Alternatives library, with the paid apps it can replace. A fork credits its upstream and is never called Edouard's own.
- **Gold list**: the Tools Edouard made or forked, shown apart on the Alternatives library's page.
- **Paid app**: a subscription a Tool can replace. Its price is held once, in `data/paid-apps.toml`, with the pricing page it was read on and the day.
- **Savings calculator**: the part of the Alternatives library where a visitor ticks what they pay for and gets the **bill**: the cost of a year. Dollars and euros are added up apart, never converted. A paid app with no confirmed price is not in it.
- **Dock**: the links to Instagram, TikTok and the contact email (`[extra.dock]` in `config.toml`), shown in the footer of every page.
- **Panel**: the strip with the links between the pages: at the foot of a computer's window, at the top of a phone's, where "Menu" opens the full list.
- **Hero**: the top of the home page: Edouard's portrait, what Ed's Daily is, and its signup form.
- **Drawing**: a real photographed object printed on the page in black grain, with one part in orange. The code calls it a print (`static/prints/`, ADR 0006).
- **Ed's Daily**: Edouard's daily newsletter, sent through a pipeline of their own (the eds-daily repo). Its signup is on the home page, on `/daily/` and at the end of every page.
- **Source**: where a visitor came from, in one word (`instagram`, `tiktok`, `direct`). Visits, signups, confirmed signups, free-app clicks and email copies are counted by it, without a cookie.
- **Partnerships section**: the part of the home page for brands (`/#partnerships`): what Edouard offers, their numbers once they approve them, and their email as a link and a copy button.
- **Edition**: one day's issue of Ed's Daily, at `/daily/<date>/`. Not an Entry: eds-daily writes it.
- **Every Edition**: the list of Editions on `/daily/`, newest first. eds-daily calls it the Archive.
- **Channel**: one of the four things in an Edition: News, Repos, Deals or Papers.
- **CRT screen**: the picture in glowing orange lines at the top of Ed's Daily's emails (ADR 0005). The site no longer shows it.
- **Install page**: `/daily/install/#owner/repo`, where a "Copy prompt" button of the Ed's Daily email leads: the prompt that makes an AI coding agent install that repo, ready to copy.
- **My Story**: Edouard's story in their own words, a page of its own at `/story/`.

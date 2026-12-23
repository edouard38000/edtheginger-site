# Where the site and Ed's Daily stood on 23 December 2026

Measured before any change to the look, on the live site and on that day's Edition. A later change is compared with these numbers. The look that follows is [ADR 0005](../adr/0005-one-look-with-the-email.md).

## The home page

Chrome, no throttling, first visit. Pictures: [desktop](2026-12-23-home-1440.webp), [phone](2026-12-23-home-390.webp).

| | 390 px | 1440 px |
| --- | --- | --- |
| Largest Contentful Paint | 1.5 s | 1.1 s |
| Layout shift (CLS) | 0.001 | 0 |
| Requests | 34 | 36 |
| Weight | 1,249 KB | 1,349 KB |
| Sideways scroll | none | none |

axe finds no accessibility violation at 390 px on the home page, `/playbooks/` and `/real-or-bs/`.

## The email

The Edition of 23 December, in the look before this one:

- 53.3 KB of HTML. Gmail cuts a message at about 102 KB.
- 3 axe violations when opened as a page: no landmark, no `h1`, text outside any region.
- Its worst items: 5 of 6 News and 2 of 6 repos had no description, one repo was described only in Chinese, and 8 descriptions stopped mid-sentence.

## Where a new reader gets stuck

1. The home page names the newsletter but offers no way to get it: "The signup opens here soon."
2. `/daily/` answers 404, and the footer of every email links there.
3. There is no Archive, so nobody can read an Edition before giving their address.
4. The email and the site don't look related: one is cream with terracotta clouds, the other near-black.
5. Most News are a bare headline and a score. A reader has to open the link to know what happened.

The first four are for the site and the email's look. The fifth is for the Writer ([eds-daily](https://github.com/edouard38000/eds-daily) issue 18).

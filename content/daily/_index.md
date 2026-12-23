+++
title = "Ed's Daily"
template = "daily.html"
page_template = "daily-page.html"

[extra]
# What it is and who it is for: the email's own line.
about = "AI news, repos, deals and papers for people who build with AI."

# The channels, in the email's order. `line` shows while there is no Edition to take a story from.
# The pictures are in static/daily/crt/; `scale` is their size on the glass.
[[extra.channels]]
id = "news"
one = "story"
many = "stories"
name = "News"
heading = "The news"
line = "The AI stories of the day. Every title opens the source."
picture = "rooster"
scale = "0.95"

[[extra.channels]]
id = "repos"
one = "repo"
many = "repos"
name = "Repos"
heading = "Trending repos"
line = "What developers are starring today, with a prompt that installs each repo."
picture = "chest"
scale = "0.92"

[[extra.channels]]
id = "deals"
one = "deal"
many = "deals"
name = "Deals"
heading = "Deals"
line = "Which AI companies got money, and how much."
picture = "coin"
scale = "0.88"

[[extra.channels]]
id = "papers"
one = "paper"
many = "papers"
name = "Papers"
heading = "Papers"
line = "The AI papers people upvote on Hugging Face."
picture = "book"
scale = "0.94"
+++

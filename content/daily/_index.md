+++
title = "Ed's Daily"
template = "daily.html"
page_template = "daily-page.html"

[extra]
# What it is and who it is for: the email's own line.
about = "AI news, repos, deals and papers for people who build with AI."

# The channels, in the email's order. `heading` is the title over a channel in an Edition; `object` is
# its drawing (static/prints/).
[[extra.channels]]
id = "news"
name = "News"
heading = "The news"
line = "The AI stories of the day. Every title opens the source."
object = "phone"
object_alt = "An old telephone, photocopied, with orange sound waves"

[[extra.channels]]
id = "repos"
name = "Repos"
heading = "Trending repos"
line = "What developers are starring today, with a prompt that installs each repo."
object = "fork"
object_alt = "A fork, photocopied, with three orange dots that make it the git fork icon"

[[extra.channels]]
id = "deals"
name = "Deals"
heading = "Deals"
line = "Which AI companies got money, and how much."
object = "briefcase"
object_alt = "A briefcase, photocopied, with orange folders coming out"

[[extra.channels]]
id = "papers"
name = "Papers"
heading = "Papers"
line = "The AI papers people upvote on Hugging Face."
object = "socrates"
object_alt = "A bust of Socrates, photocopied, with an orange question mark"
+++

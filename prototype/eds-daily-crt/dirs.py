# PROTOTYPE generator: three directions for the home page and the Ed's Daily pages, with the Edition of 23 Dec 2026.
import re,html,os
S='sitebuild/d'; e=html.escape
t=open('prev/ed/edition.txt').read()
def items(a,b):
    out=[]
    for blk in re.split(r'\n\n(?=\d+\. )',t[t.index(a)+len(a):t.index(b)].strip()):
        L=[l.strip() for l in blk.split('\n') if l.strip()]; d=dict(title=re.sub(r'^\d+\. ','',L[0]),text='',meta='',url='',said='',talk='')
        for l in L[1:]:
            if l.startswith('Discussion:'): d['talk']=l[12:]
            elif l.startswith('Mentioned on'): d['said'],d['saidurl']=re.match(r'Mentioned on (.*?): (\S+)',l).groups()
            elif l.startswith('Prompt:'): d['prompt']=l[8:]
            elif re.match(r'https?://\S+$',l): d['url']=l
            elif '·' in l or re.search(r'(points|upvotes)$',l) or l.startswith('★'): d['meta']=l
            else: d['text']=l
        out.append(d)
    return out
DATA=[('news','News',items('\nNEWS\n','\nTRENDING REPOS'),'shell'),('repos','Repos',items('\nTRENDING REPOS\n','\nDEALS'),'box'),('deals','Deals',items('\nDEALS\n','\nPAPERS'),'coin'),('papers','Papers',items('\nPAPERS\n','\nUpvotes from'),'book')]
LONG=dict(news='The news',repos='Trending repos',deals='Deals',papers='Papers')
def meta(d): return e(d['meta'].replace(' · ',', ').replace('★ ','★ '))
inst=open('sitebuild/daily/install/index.html').read(); home=open('sitebuild/index.html').read()
def page(body,title,cls,home_like=False):
    h=inst
    h=re.sub(r'<title>.*?</title>',f'<title>{title}</title>',h)
    h=re.sub(r'<script src="[^"]*(install|playbook)\.js[^"]*" defer></script>','',h)
    h=h.replace('</head>','<link rel="stylesheet" href="proto.css"><script src="crt.js" defer></script><script src="proto.js" defer></script></head>')
    h=h.replace('<body class="page-playbook">',f'<body class="page-daily {cls}">')
    a=h.index('<main id="main">')+16; b=h.index('</main>'); return h[:a]+body+h[b:]
def form(id,cls='',button="Get Ed's Daily",note='Free, every day. Leave in one click.'):
    return f'''<form class="ask {cls}" action="#" onsubmit="location.href=location.pathname.replace(/[a-z]+\\.html$/,'confirmed.html');return false">
<label for="{id}">Your email</label><div class="ask__row"><input id="{id}" type="email" name="email" autocomplete="email" placeholder="you@example.com" required><button class="button" type="submit">{button}</button></div><p class="ask__note">{note}</p></form>'''
WHAT="AI news, repos, deals and papers for people who build with AI."
def tabs(cls=''):
    return f'<div class="chan {cls}" role="group" aria-label="Channels">'+''.join(f'<button type="button" class="chan__key" data-channel="{k}" aria-pressed="{"true" if i==0 else "false"}"><span class="chan__no" aria-hidden="true">{i+1}</span><span class="chan__name">{n}</span><span class="chan__count">{len(L)} today</span></button>' for i,(k,n,L,_) in enumerate(DATA))+'</div>'
def leads():
    return ''.join(f'<div class="lead" data-lead="{k}"{"" if i==0 else " hidden"}><p class="lead__what">{LONG[k]}, first today</p><p class="lead__title"><a href="{e(L[0]["url"])}">{e(L[0]["title"])}</a></p><p class="lead__meta">{meta(L[0])}</p></div>' for i,(k,n,L,_) in enumerate(DATA))
def screen(img,at,cls='',extra='',fade=''):
    return f'<canvas class="crt {cls}" data-crt="{img}" data-at="{at}" {f"data-fade={fade}" if fade else ""} {extra} aria-hidden="true"></canvas>'
def promptbox(d):
    return f'<div class="get"><p class="get__text">{e(d["prompt"])}</p><button type="button" class="get__copy" data-copy-text="{e(d["prompt"])}">Copy prompt</button></div>'
def said(d): return f' <span class="said">Mentioned on <a href="{d["saidurl"]}">{e(d["said"])}</a></span>' if d['said'] else ''
def talk(d): return f' <span class="talk">Discussed on <a href="{e(d["talk"])}">Hacker News</a></span>' if d['talk'] else ''
def item(k,i,d,h='h3'):
    return f'<li class="it it--{k}"><span class="it__no" aria-hidden="true">{i+1}</span><div class="it__body"><{h} class="it__title"><a href="{e(d["url"])}">{e(d["title"])}</a></{h}>'+(f'<p class="it__text">{e(d["text"])}</p>' if d['text'] else '')+f'<p class="it__meta">{meta(d)}{said(d)}{talk(d)}</p>'+(promptbox(d) if k=="repos" else '')+'</div></li>'
def archive(h='h2',head='Every Edition'):
    rows=[("23","Wednesday 23 December",DATA[0][2][0]['title'],'edition.html')]
    return f'<section class="old"><{h} class="sect">{head}</{h}><ol class="old__list">'+''.join(f'<li><a href="{u}"><span class="old__day">{d}</span><span class="old__when">{w}</span><span class="old__title">{e(x)}</span></a></li>' for d,w,x,u in rows)+'</ol><p class="old__note">The Archive starts with the first Edition you publish. The older ones line up here, newest first.</p></section>'
NEXT='<a class="button" href="edition.html">Read today\'s Edition</a>'
OUT={}
# ------------------------------------------------------------------ A: the Set
def seta(h,head,id,big=False):
    return f'''<section class="set {'set--page' if big else ''}" data-set aria-labelledby="{id}-h">
<div class="set__glass">{screen('shell','.74,.48,.8,.5,.36,.8','crt--fill',f'data-channels',fade='0,40,0,40')}
<div class="set__over"><{h} class="set__title" id="{id}-h">{head}</{h}><div class="set__leads" aria-live="polite">{leads()}</div></div></div>{tabs()}
<div class="set__ask"><p class="set__what">{WHAT}</p>{form(id)}</div></section>'''
band=lambda new: re.sub(r'<section class="daily".*?</section>',lambda m:new,home,flags=re.S)
def homep(new,cls,hero=None):
    h=band(new); h=h.replace('</head>','<link rel="stylesheet" href="/d/proto.css"><script src="/d/crt.js" defer></script><script src="/d/proto.js" defer></script></head>')
    h=re.sub(r'<body class="([^"]*)"',lambda m:f'<body class="{m[1]} {cls}"',h); h=h.replace('/d/','../') 
    if hero: h=hero(h)
    return h
OUT['a','home']=homep(seta('h2',"Ed’s Daily",'home-a'),'dir-a')
OUT['a','daily']=page(seta('h1',"Ed’s Daily",'daily-a',True)+archive(),"Ed's Daily",'dir-a')
def yes(img='portrait',at='.73,.6,.98,.5,.36,.6',cls=''):
    return f'''<section class="yes {cls}">{screen(img,at,'crt--fill',fade='0,40,0,60')}<div class="yes__over"><h1 class="yes__title">You’re<br>in.</h1><p class="yes__line">The next Edition lands in your inbox tomorrow. If it isn’t there, look in Spam or Promotions and move it to your inbox once: the following ones will find their way.</p><p>{NEXT}</p></div></section>'''
OUT['a','confirmed']=page(yes(),"You're in",'dir-a')
def edition_a():
    s=''.join(f'<section class="part" id="{k}" data-part="{k}"><h2 class="sect">{LONG[k]}</h2><ol class="list">{"".join(item(k,i,d) for i,d in enumerate(L))}</ol></section>' for k,n,L,_ in DATA)
    return f'''<article class="ed ed--a" data-set data-follow><header class="ed__glass">{screen('shell','.76,.5,.86,.76,.5,.8','crt--fill','data-channels',fade='0,24,0,36')}<div class="ed__over"><h1 class="ed__title">Ed’s Daily</h1><p class="ed__date">Wednesday 23 December 2026</p></div></header>{tabs('chan--stick')}{s}<footer class="ed__end"><p class="set__what">Get the next one by email.</p>{form("ed-a")}</footer></article>'''
OUT['a','edition']=page(edition_a(),"Ed's Daily, 23 December 2026",'dir-a')
# ------------------------------------------------------------------ B: the Glass
def tiles(h='h3'):
    at=dict(news='.76,.5,.88,.72,.5,.8',repos='.76,.5,.84,.72,.5,.76',deals='.78,.5,.8,.74,.5,.72',papers='.76,.5,.84,.72,.5,.78')
    return '<div class="tiles">'+''.join(f'<article class="tile">{screen(img,at[k],"crt--fill",fade="14,14,14,14")}<div class="tile__over"><{h} class="tile__name">{LONG[k]}</{h}><p class="tile__title"><a href="edition.html#{k}">{e(L[0]["title"])}</a></p><p class="tile__more">and {len(L)-1} more</p></div></article>' for k,n,L,img in DATA)+'</div>'
def bhero(h):
    h=h.replace('<div class="hero__stage">','<canvas class="crt hero__crt" data-video aria-hidden="true"></canvas><div class="hero__stage">',1)
    h=re.sub(r'<p class="hero__action">.*?</p>',lambda m:f'<div class="hero__ask"><p class="hero__what"><strong>Ed’s Daily.</strong> {WHAT}</p>{form("hero-b")}</div>',h,count=1,flags=re.S); return h
OUT['b','home']=homep(f'<section class="today" aria-labelledby="today-b"><div class="wrap"><h2 class="sect" id="today-b">In today’s Ed’s Daily</h2>{tiles()}</div></section>','dir-b',bhero)
OUT['b','daily']=page(f'<section class="glass">{screen("portrait",".73,.6,.98,.5,.36,.62","crt--fill",fade="0,0,0,60")}<div class="glass__over"><h1 class="glass__title">Ed’s Daily</h1><p class="glass__what">{WHAT}</p>{form("daily-b")}</div></section><section class="today"><div class="wrap"><h2 class="sect">Today</h2>{tiles()}</div></section>'+archive(),"Ed's Daily",'dir-b')
OUT['b','confirmed']=page(yes(cls='yes--b')+f'<section class="today"><div class="wrap"><h2 class="sect">While you wait</h2>{tiles()}</div></section>',"You're in",'dir-b')
at2=dict(news='.78,.5,.95,.78,.5,.95',repos='.78,.5,.86,.78,.5,.86',deals='.8,.5,.84,.8,.5,.84',papers='.78,.5,.86,.78,.5,.86')
OUT['b','edition']=page(f'<article class="ed ed--b"><header class="ed__glass">{screen("portrait",".76,.64,1.1,.74,.62,1.0","crt--fill",fade="0,0,0,40")}<div class="ed__over"><h1 class="ed__title">Ed’s Daily</h1><p class="ed__date">Wednesday 23 December 2026</p></div></header>'+''.join(f'<section class="part" id="{k}"><div class="part__glass">{screen(img,at2[k],"crt--fill",fade="14,14,14,14")}<h2 class="part__name">{LONG[k]}</h2></div><ol class="cards cards--{k}">{"".join(item(k,i,d) for i,d in enumerate(L))}</ol></section>' for k,n,L,img in DATA)+f'<footer class="ed__end"><p class="set__what">Get the next one by email.</p>{form("ed-b")}</footer></article>',"Ed's Daily, 23 December 2026",'dir-b')
# ------------------------------------------------------------------ C: the Listing
def listing(full,h):
    n=0; out=''
    for k,name,L,_ in DATA:
        rows=''
        for d in (L if full else L[:2]):
            n+=1; rows+=f'<li class="row" data-row="{k}"><span class="row__no" aria-hidden="true">{n:02d}</span><p class="row__title"><a href="{e(d["url"])}">{e(d["title"].split("/")[-1] if k=="repos" else d["title"])}</a></p><p class="row__meta">{meta(d)}</p></li>'
        out+=f'<section class="prog" data-part="{k}"><{h} class="prog__name">{LONG[k]}</{h}><ol class="prog__rows">{rows}</ol></section>'
    return out
small=lambda: f'<div class="pip">{screen("shell",".5,.5,.66,.5,.5,.78","","data-channels",fade="10,10,10,10")}</div>'
OUT['c','home']=homep(f'<section class="guide" data-set data-follow data-hover aria-labelledby="guide-c"><div class="guide__in"><header class="guide__head"><h2 class="guide__title" id="guide-c">Ed’s Daily</h2><p class="guide__date">Wednesday 23 December</p></header><div class="guide__body">{small()}<div class="guide__list">{listing(False,"h3")}</div></div><div class="guide__ask"><p class="set__what">{WHAT}</p>{form("home-c")}</div></div></section>','dir-c')
OUT['c','daily']=page(f'<section class="guide guide--page" data-set data-follow data-hover><div class="guide__in"><header class="guide__head"><h1 class="guide__title">Ed’s Daily</h1></header><div class="guide__ask guide__ask--top"><p class="set__what">{WHAT}</p>{form("daily-c")}</div><p class="guide__date guide__date--mid">Today, Wednesday 23 December</p><div class="guide__body">{small()}<div class="guide__list">{listing(True,"h2")}</div></div></div></section>'+archive(),"Ed's Daily",'dir-c')
OUT['c','confirmed']=page(f'<section class="guide guide--page" data-set data-follow data-hover><div class="guide__in"><header class="guide__head"><h1 class="guide__title">You’re in.</h1></header><p class="guide__in-line">The next Edition lands in your inbox tomorrow. If it isn’t there, look in Spam or Promotions and move it to your inbox once.</p><p>{NEXT}</p></div></section>',"You're in",'dir-c')
OUT['c','edition']=page(f'<article class="ed ed--c guide--page" data-set data-follow><div class="guide__in"><header class="guide__head"><h1 class="guide__title">Ed’s Daily</h1><p class="guide__date">Wednesday 23 December 2026</p></header><div class="guide__body">{small()}<div class="guide__list">'+''.join(f'<section class="part" id="{k}" data-part="{k}"><h2 class="prog__name">{LONG[k]}</h2><ol class="list">{"".join(item(k,i,d) for i,d in enumerate(L))}</ol></section>' for k,n,L,_ in DATA)+f'</div></div><footer class="ed__end"><p class="set__what">Get the next one by email.</p>{form("ed-c")}</footer></div></article>',"Ed's Daily, 23 December 2026",'dir-c')
# ------------------------------------------------------------------ D: A after the jury: form in the first screen, a rooster for the news, one left edge
def setd(h,head,id,big=False):
    return f'''<section class="set set--d {'set--page' if big else ''}" data-set aria-labelledby="{id}-h">
<div class="set__glass">{screen('rooster','.77,.5,.88,.75,.33,.47','crt--fill','data-channels',fade='0,40,0,40')}
<div class="set__over"><{h} class="set__title" id="{id}-h">{head}</{h}><div class="set__join"><p class="set__what">{WHAT}</p>{form(id)}</div></div></div>{tabs()}
<div class="set__today" aria-live="polite">{leads()}</div></section>'''
OUT['d','home']=homep(setd('h2',"Ed’s<br>Daily",'home-d'),'dir-d')
OUT['d','daily']=page(setd('h1',"Ed’s<br>Daily",'daily-d',True)+archive(),"Ed's Daily",'dir-d')
OUT['d','confirmed']=page(yes(),"You're in",'dir-d')
OUT['d','edition']=page(edition_a().replace('data-crt="shell" data-at=".76,.5,.86,.76,.5,.8"','data-crt="rooster" data-at=".77,.5,.86,.74,.42,.74"').replace('ed ed--a','ed ed--a ed--d').replace('ed-a','ed-d'),"Ed's Daily, 23 December 2026",'dir-d')
for (d,p),h in OUT.items():
    os.makedirs(f'{S}/{d}',exist_ok=True)
    if p!='home': h=h.replace('"proto.css"','"../proto.css"').replace('"crt.js"','"../crt.js"').replace('"proto.js"','"../proto.js"')
    open(f'{S}/{d}/{p}.html','w').write(h)
print(len(OUT),[ (k,len(L)) for k,_,L,_ in DATA])

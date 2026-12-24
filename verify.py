import wasmtime as w, wasmtime.component as c
e=w.Engine()
s=w.Store(e)
m=c.Component.from_file(e,'starcord/plugin.wasm')
l=c.Linker(e); l.define_unknown_imports_as_traps(m)
i=l.instantiate(s,m)
def call(name,*args):
 f=i.get_func(s,name)
 value=f(s,*args)
 f.post_return(s)
 return value
man=call('manifest')
assert (man.id,man.name,man.authors)==('starcord','Starcord',['_starweaver_'])
print(man.id,man.version,man.authors)
def rec(**kw):
 r=c.Record()
 vars(r).update(kw)
 return r
V=c.Variant
def send(x):
 tree=rec(nodes=[V("map",[(1,2)]),V("string","content"),V("string",x)])
 o=call("on-event",V("rest-request",rec(method="POST",route="/channels/123/messages",body=tree)))
 return o.payload.nodes[2].payload if o.payload else None
print(send("!ok bold hello"))
groups=[
("Case and spacing","upper lower title sentence swap snake constant kebab dot pascal camel compact trim tight vertical reverse","Blue Sky"),
("Lines","sort desc unique flip longest shortest cleanlines csv pipe join paragraphs bullet number todo done quote indent plus minus steps","red\nblue\nred"),
("Markdown","bold italic underline strike spoiler inline h1 h2 h3 small block emphasis caption plain","one *two*"),
("Inspection and cleanup","count bytes hex binary unicode url ascii digits smart straight","Café 42 -> …"),
("Link formatting","unembed","https://example.org"),
("Templates","bug idea release meeting event review decision handoff ask progress issue plan retro compare guide faq","A|B|C"),
("Code fences","code rust python js ts java cpp cs go ruby bash sql html css json yaml toml ini diff xml kotlin swift lua php r scala dockerfile powershell markdown dart elixir haskell perl c","x = 42"),
("Added in 0.2.0","natural","item10\nitem2\nitem1"),
("Added in 0.2.0: tables","table","Name|Qty\na\\|b|3"),
("Added in 0.2.0: wrapping","wrap80","one two three four five six seven eight nine ten eleven twelve thirteen fourteen fifteen"),
("Added in 0.4.0: counting","graphemes readtime freq","👍🏽\ncafé\n👍🏽"),
("Added in 0.4.0: tabs","tabs","a\tb"),
("Added in 0.4.0: accents","nfc","cafe\u0301"),
("Added in 0.4.0: checklists","checklist","☑ ship\n☐ test"),
("Added in 0.4.0: link previews","embed","<https://example.org>"),
("Added in 0.4.0: times","timestamp","1700000000")]
a=[]; n=0
for group,commands,sample in groups:
 a+=['','## '+group,'','~~~~text']
 for cmd in commands.split():
  n+=1
  x="!ok "+cmd+" "+sample
  y=send(x)
  assert y,cmd
  a.append(f'{n:03}  {x.replace(chr(10),"↵")}  →  {y.replace(chr(10),"↵")}')
 a+=['~~~~']
assert send("normal")==None and send("!ok bold @everyone")==None and send("!ok unknown example")==None
print(n)
open('Commands.generated.md','w',encoding='utf8',newline='\n').write('# Starcord • '+str(n)+' commands\n\nEach example shows the actual Wasmtime output before Discord renders Markdown. Replace ↵ with a line break. Use a single space after the command. Code labels are presets for the same formatter. Highlighting depends on the client. CSV joins lines without escaping. Count uses Unicode scalar values.\n'+'\n'.join(a))
assert call("wants",V("rest-request",rec(method="POST",route="/channels/123/messages")))
assert not call("wants",V("rest-request",rec(method="PATCH",route="/channels/123/messages/345")))

assert n==122
assert open('Commands.md',encoding='utf8').read()==open('Commands.generated.md',encoding='utf8').read(),'Commands.md is out of date'

# Starcord • 122 commands

Each example shows the actual Wasmtime output before Discord renders Markdown. Replace ↵ with a line break. Use a single space after the command. Code labels are presets for the same formatter. Highlighting depends on the client. CSV joins lines without escaping. Count uses Unicode scalar values.

## Case and spacing

~~~~text
001  !ok upper Blue Sky  →  BLUE SKY
002  !ok lower Blue Sky  →  blue sky
003  !ok title Blue Sky  →  Blue Sky
004  !ok sentence Blue Sky  →  Blue Sky
005  !ok swap Blue Sky  →  bLUE sKY
006  !ok snake Blue Sky  →  blue_sky
007  !ok constant Blue Sky  →  BLUE_SKY
008  !ok kebab Blue Sky  →  blue-sky
009  !ok dot Blue Sky  →  blue.sky
010  !ok pascal Blue Sky  →  BlueSky
011  !ok camel Blue Sky  →  blueSky
012  !ok compact Blue Sky  →  Blue Sky
013  !ok trim Blue Sky  →  Blue Sky
014  !ok tight Blue Sky  →  BlueSky
015  !ok vertical Blue Sky  →  Blue↵Sky
016  !ok reverse Blue Sky  →  Sky Blue
~~~~

## Lines

~~~~text
017  !ok sort red↵blue↵red  →  blue↵red↵red
018  !ok desc red↵blue↵red  →  red↵red↵blue
019  !ok unique red↵blue↵red  →  red↵blue
020  !ok flip red↵blue↵red  →  red↵blue↵red
021  !ok longest red↵blue↵red  →  blue↵red↵red
022  !ok shortest red↵blue↵red  →  red↵red↵blue
023  !ok cleanlines red↵blue↵red  →  red↵blue↵red
024  !ok csv red↵blue↵red  →  red, blue, red
025  !ok pipe red↵blue↵red  →  red | blue | red
026  !ok join red↵blue↵red  →  red blue red
027  !ok paragraphs red↵blue↵red  →  red↵↵blue↵↵red
028  !ok bullet red↵blue↵red  →  - red↵- blue↵- red
029  !ok number red↵blue↵red  →  1. red↵2. blue↵3. red
030  !ok todo red↵blue↵red  →  ☐ red↵☐ blue↵☐ red
031  !ok done red↵blue↵red  →  ☑ red↵☑ blue↵☑ red
032  !ok quote red↵blue↵red  →  > red↵> blue↵> red
033  !ok indent red↵blue↵red  →      red↵    blue↵    red
034  !ok plus red↵blue↵red  →  ＋ red↵＋ blue↵＋ red
035  !ok minus red↵blue↵red  →  − red↵− blue↵− red
036  !ok steps red↵blue↵red  →  **Step 1** • red↵**Step 2** • blue↵**Step 3** • red
~~~~

## Markdown

~~~~text
037  !ok bold one *two*  →  **one *two***
038  !ok italic one *two*  →  *one *two**
039  !ok underline one *two*  →  __one *two*__
040  !ok strike one *two*  →  ~~one *two*~~
041  !ok spoiler one *two*  →  ||one *two*||
042  !ok inline one *two*  →  `one *two*`
043  !ok h1 one *two*  →  # one *two*
044  !ok h2 one *two*  →  ## one *two*
045  !ok h3 one *two*  →  ### one *two*
046  !ok small one *two*  →  -# one *two*
047  !ok block one *two*  →  >>> one *two*
048  !ok emphasis one *two*  →  ***one *two****
049  !ok caption one *two*  →  “one *two*”
050  !ok plain one *two*  →  one \*two\*
~~~~

## Inspection and cleanup

~~~~text
051  !ok count Café 42 -> …  →  4 words • 12 characters • 1 lines
052  !ok bytes Café 42 -> …  →  15 UTF-8 bytes
053  !ok hex Café 42 -> …  →  43 61 66 C3 A9 20 34 32 20 2D 3E 20 E2 80 A6
054  !ok binary Café 42 -> …  →  01000011 01100001 01100110 11000011 10101001 00100000 00110100 00110010 00100000 00101101 00111110 00100000 11100010 10000000 10100110
055  !ok unicode Café 42 -> …  →  U+0043 U+0061 U+0066 U+00E9 U+0020 U+0034 U+0032 U+0020 U+002D U+003E U+0020 U+2026
056  !ok url Café 42 -> …  →  Caf%C3%A9%2042%20-%3E%20%E2%80%A6
057  !ok ascii Café 42 -> …  →  Caf 42 -> 
058  !ok digits Café 42 -> …  →  42
059  !ok smart Café 42 -> …  →  Café 42 → …
060  !ok straight Café 42 -> …  →  Café 42 -> ...
~~~~

## Link formatting

~~~~text
061  !ok unembed https://example.org  →  <https://example.org>
~~~~

## Templates

~~~~text
062  !ok bug A|B|C  →  **Observed** • A↵**Expected** • B↵**Steps** • C
063  !ok idea A|B|C  →  **Proposal** • A↵**Benefit** • B↵**Cost** • C
064  !ok release A|B|C  →  **Version** • A↵**Added** • B↵**Fixed** • C
065  !ok meeting A|B|C  →  **Agenda** • A↵**Owner** • B↵**Time** • C
066  !ok event A|B|C  →  **Event** • A↵**When** • B↵**Where** • C
067  !ok review A|B|C  →  **Review** • A↵**Feedback needed** • B↵**Due** • C
068  !ok decision A|B|C  →  **Decision** • A↵**Reason** • B↵**Next step** • C
069  !ok handoff A|B|C  →  **Completed** • A↵**Pending** • B↵**Owner** • C
070  !ok ask A|B|C  →  **Question** • A↵**Context** • B↵**Tried** • C
071  !ok progress A|B|C  →  **Yesterday** • A↵**Today** • B↵**Blockers** • C
072  !ok issue A|B|C  →  **Issue** • A↵**Impact** • B↵**Workaround** • C
073  !ok plan A|B|C  →  **Goal** • A↵**Milestone** • B↵**Deadline** • C
074  !ok retro A|B|C  →  **Keep** • A↵**Stop** • B↵**Start** • C
075  !ok compare A|B|C  →  **Option A** • A↵**Option B** • B↵**Tradeoff** • C
076  !ok guide A|B|C  →  **Prerequisites** • A↵**Instructions** • B↵**Verify** • C
077  !ok faq A|B|C  →  **Question** • A↵**Answer** • B↵**Reference** • C
~~~~

## Code fences

~~~~text
078  !ok code x = 42  →  ```↵x = 42↵```
079  !ok rust x = 42  →  ```rust↵x = 42↵```
080  !ok python x = 42  →  ```python↵x = 42↵```
081  !ok js x = 42  →  ```js↵x = 42↵```
082  !ok ts x = 42  →  ```ts↵x = 42↵```
083  !ok java x = 42  →  ```java↵x = 42↵```
084  !ok cpp x = 42  →  ```cpp↵x = 42↵```
085  !ok cs x = 42  →  ```cs↵x = 42↵```
086  !ok go x = 42  →  ```go↵x = 42↵```
087  !ok ruby x = 42  →  ```ruby↵x = 42↵```
088  !ok bash x = 42  →  ```bash↵x = 42↵```
089  !ok sql x = 42  →  ```sql↵x = 42↵```
090  !ok html x = 42  →  ```html↵x = 42↵```
091  !ok css x = 42  →  ```css↵x = 42↵```
092  !ok json x = 42  →  ```json↵x = 42↵```
093  !ok yaml x = 42  →  ```yaml↵x = 42↵```
094  !ok toml x = 42  →  ```toml↵x = 42↵```
095  !ok ini x = 42  →  ```ini↵x = 42↵```
096  !ok diff x = 42  →  ```diff↵x = 42↵```
097  !ok xml x = 42  →  ```xml↵x = 42↵```
098  !ok kotlin x = 42  →  ```kotlin↵x = 42↵```
099  !ok swift x = 42  →  ```swift↵x = 42↵```
100  !ok lua x = 42  →  ```lua↵x = 42↵```
101  !ok php x = 42  →  ```php↵x = 42↵```
102  !ok r x = 42  →  ```r↵x = 42↵```
103  !ok scala x = 42  →  ```scala↵x = 42↵```
104  !ok dockerfile x = 42  →  ```dockerfile↵x = 42↵```
105  !ok powershell x = 42  →  ```powershell↵x = 42↵```
106  !ok markdown x = 42  →  ```markdown↵x = 42↵```
107  !ok dart x = 42  →  ```dart↵x = 42↵```
108  !ok elixir x = 42  →  ```elixir↵x = 42↵```
109  !ok haskell x = 42  →  ```haskell↵x = 42↵```
110  !ok perl x = 42  →  ```perl↵x = 42↵```
111  !ok c x = 42  →  ```c↵x = 42↵```
~~~~

## Added in 0.2.0

~~~~text
112  !ok natural item10↵item2↵item1  →  item1↵item2↵item10
~~~~

## Added in 0.2.0: tables

~~~~text
113  !ok table Name|Qty↵a\|b|3  →  ```↵| Name | Qty |↵| --- | --- |↵| a\|b | 3 |↵```
~~~~

## Added in 0.2.0: wrapping

~~~~text
114  !ok wrap80 one two three four five six seven eight nine ten eleven twelve thirteen fourteen fifteen  →  one two three four five six seven eight nine ten eleven twelve thirteen fourteen↵fifteen
~~~~

## Added in 0.4.0: counting

~~~~text
115  !ok graphemes 👍🏽↵café↵👍🏽  →  8 graphemes
116  !ok readtime 👍🏽↵café↵👍🏽  →  3 words • 1 min read
117  !ok freq 👍🏽↵café↵👍🏽  →  👍🏽 • 2↵café • 1
~~~~

## Added in 0.4.0: tabs

~~~~text
118  !ok tabs a	b  →  a   b
~~~~

## Added in 0.4.0: accents

~~~~text
119  !ok nfc café  →  café
~~~~

## Added in 0.4.0: checklists

~~~~text
120  !ok checklist ☑ ship↵☐ test  →  ☐ test↵☑ ship
~~~~

## Added in 0.4.0: link previews

~~~~text
121  !ok embed <https://example.org>  →  https://example.org
~~~~

## Added in 0.4.0: times

~~~~text
122  !ok timestamp 1700000000  →  <t:1700000000:F>
~~~~
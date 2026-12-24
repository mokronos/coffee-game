# Translating the game

Everything the game says is in `crates/text/locales/<language>/*.ftl`, in the [Fluent](https://projectfluent.org) format. English is the source. A message that is missing in a language is shown in English, so a translation can grow bit by bit.

## A new language

1. Copy `crates/text/locales/en` to a folder with the code of the language (`fr`, `pl`, `pt` ...) and translate what stands behind the `=`. `language.ftl` says what the language calls itself.
2. `cargo test -p coffee-text` finds broken files, unknown ids and wrong arguments. `cargo test -p coffee-text -- --ignored --nocapture` lists what is left to do.
3. `COFFEE_LANGUAGE=fr ./demo.sh <empty folder> screens trees paper` visits every menu and reports text that does not fit. Look at the pictures as well.

Nothing else is needed: the language shows up in the settings by itself, and is chosen for everybody whose system speaks it. The font (`assets/fonts/Jersey10.ttf`) has the letters of the languages with a Latin alphabet. Any other alphabet needs a font of its own, see `PixelFont` in `src/ui.rs`.

## The format

```
# Comments are for translators.
material-wood = Wood
    .about = For furniture at the carpenter's bench.
bag = You have { $count ->
        [one] one bean
       *[other] { $count } beans
    } left.
```

- Comments start at the very left. An indented `#` would be a part of the text.
- Ids, attributes (`.about`) and arguments (`{ $count }`) keep their names. Arguments can be moved around in the sentence, and one that is not needed can be left out.
- Any message can choose words by an argument, also where English does not: `{ $count -> [one] ... *[other] ... }`.
- It can also choose by a name, for words that change with it: `{ $shape -> [Becher] Porzellanbecher *[other] { $shape } aus Porzellan }`. The name is the translated one, and a test makes sure that it exists.
- `{ thing-log.verb }` repeats another message. Write something of your own there if it sounds better.
- In lists (`.lines`, `.order`, `.small-talk`, `purrs` ...) every line is one thing that may be said. There may be more or fewer of them. `.reactions` always has three lines: polite, pleased, delighted.
- A line of a longer text cannot begin with `.`, `*`, `[` or `}`. Write `{"..."}` for it. `{" "}` keeps a space at the beginning or the end.
- An empty line in the middle of a text stays an empty line on the page.
- Names of things are written as in a heading. The game writes them small inside a sentence unless `language.nouns` is `capital`, as in German.

## How it should sound

- Warm, dry and short. People in the valley say odd things as if they were normal. A joke that does not work in your language is replaced by one that does.
- Talk to the player as a friend (du, tú, tu). Nobody knows whether the player is a woman or a man: find words that fit both.
- Every neighbour has a voice. Tobi (he) is tired and kind. Juno (she) is always in a hurry and shouts. Ilse (she) is an old botanist, precise and dry. Wren (she) paints and wonders. Marlo (he) says three words where others need ten. Pia (she) is everybody's grandmother and feeds people. Basil (he) sells everything at the market and jokes. Alma (she) kept the cafe before you and left nine years ago.
- Names of people stay. Names of coffees stay as they are known in your country.
- Hints, recipes and orders have to stay true: amounts, keys (`E`, `Esc`), places, the coffee and the roast.
- Space is short. Prompts (`verb-...`) float above things and want one to three words. Lines with keys (`...-keys`, `keys-...`) already fill the screen in English, so be brief there. Everything else may be about a third longer than English.

## Words that mean one thing

| English | what it is | Deutsch | Español | Italiano |
| --- | --- | --- | --- | --- |
| Valley, Cloud, Ember | the three kinds of coffee | Tal, Wolke, Glut | Valle, Nube, Brasa | Valle, Nuvola, Brace |
| light, medium, dark roast | | helle, mittlere, dunkle Röstung | tueste claro, medio, oscuro | tostatura chiara, media, scura |
| cherry, green beans, washed beans | steps of the coffee | Kirsche, grüne Bohnen, gewaschene Bohnen | cereza, granos verdes, granos lavados | ciliegia, chicchi verdi, chicchi lavati |
| bud, blossom, lantern | nodes of the skill trees | Knospe, Blüte, Laterne | brote, flor, farol | gemma, fiore, lanterna |
| great tree | the largest skill tree | der große Baum | el gran árbol | il grande albero |
| charm | how lovely the cafe is | Charme | encanto | fascino |
| terrace, coffee bench | parts of the cafe | Terrasse, Kaffeetheke | terraza, barra | terrazza, banco del caffè |
| notice board, errand | | Anschlagbrett, Gefallen | tablón, favor | bacheca, favore |
| glowcap | a glowing mushroom | Glimmling | setalumbre | lumifungo |
| ironbark, moonwood, skystone | rare materials | Eisenrinde, Mondholz, Himmelsstein | corteza de hierro, madera lunar, piedra celeste | legnoferro, legno di luna, pietra celeste |
| backpack, pocket, chest | where things are | Rucksack, Tasche, Truhe | mochila, bolsillo, cofre | zaino, tasca, baule |
| glint | the moment to strike | das Aufblitzen | el destello | il luccichio |
| the last stop | where the coach ended | die Endstation | la última parada | l'ultima fermata |

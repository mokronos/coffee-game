# Notes on the board. They ask for exactly what the id says.
errand-tobi-berries = Berry buns tomorrow. I have the buns. I'm missing a word.
errand-tobi-wood = The oven is hungry. Firewood, please. Any shape. It won't look at it long.
errand-tobi-cup = My customers keep asking for mugs to go with the rolls. A sunny one, maybe?
errand-juno-stones = Parked on a slope. Need stones for the wheels. It's fairly urgent!
errand-juno-beans = Long tour on Friday! Medium Ember beans to chew on. Yes, chew.
errand-juno-cup = I broke the cup I borrowed. Something natural, so nobody notices?
errand-ilse-glowcaps = Four glowcaps for the microscope, dear. Do not lick them. I shouldn't have to write this.
errand-ilse-flowers = I am pressing wildflowers. I ran out of flowers before I ran out of books.
errand-ilse-beans = Light Cloud beans, a small bag. For science. The science is breakfast.
errand-wren-clay = I need white clay for a ground. The painting kind of ground, not the other one.
errand-wren-berries = Berries, the dark ones. That purple doesn't come in tubes.
errand-wren-cup = I'd like a cup the colour of the river at noon.
errand-marlo-wood = Boat's got a hole. Wood.
errand-marlo-clay = Clay. For the other hole.
errand-marlo-beans = Dark beans. Ember. Winter's coming at some point.
errand-pia-flowers = Flowers for the window. The neighbour has flowers. I will have more flowers.
errand-pia-beans = Good dark Valley beans, amore. My sister is visiting and she has opinions.
errand-pia-cup = A rose cup for my granddaughter. She will drop it. Make it with love anyway.
errand-wren-charcoal = Charcoal. For drawing, not for grilling. Well. Mostly for drawing.
errand-ilse-compost = My roses would like some compost. They have been dropping hints. And petals.
errand-tobi-bricks = A brick fell out of my oven. Then its friends followed. Four would do.

# `order` has different ways of asking for the same coffee, `other-order` asks for the other one they like: the coffee and the roast must stay as they are.
# `reactions` are three lines: polite, pleased, delighted. `talk-...` is small talk, by growing friendship. `gift` comes with a present.
villager-tobi = Tobi
    .role = baker who has been up since three
    .order =
        Morning! Or is it evening? A latte, medium roast. Please.
        Big latte, medium roast. My dough is resting. I am not.
    .other-order = Today I feel like a hat. A cappuccino, medium roast. Tall hat.
    .reactions =
        It's warm and it's coffee. That's two good things.
        Oh, that's nice. I can feel my eyebrows again.
        Marry this with a cinnamon roll and I'll cry. In a good way.
    .talk-new =
        I've named my sourdough Gertrud. She's older than my shoes.
        If you smell burning, that's me. If you don't, also me.
        I used to sleep eight hours. I read about it once.
    .talk-known =
        I tried coffee in the bread. Tried bread in the coffee. The first one wins.
        The cat on your terrace took a croissant. We've agreed on a payment plan.
        You close when it's dark, right? That's when I put my apron on.
    .talk-close =
        You're the first person I talk to each day. Good choice on my part.
        My gran ran the bakery before me. She'd have liked your place.
        I'm thinking of taking a Sunday off. Say it slowly with me. Sunday.
    .gift = This was in the bakery's cellar. It has only seen flour. Take it, it should see people.
villager-juno = Juno
    .role = courier, always almost late
    .order =
        Espresso, medium, quick quick quick!
        One espresso! Medium! I'm parked in a hedge!
    .other-order = The short one! Ristretto! Medium! You remember, it's faster!
    .reactions =
        Down it goes. Next stop!
        Ha! That's got some kick. Gotta run!
        Whoa. I could deliver the MOUNTAIN right now.
    .talk-new =
        Can't chat! Okay, a little chat!
        Three parcels, one bridge, no brakes.
        I know every shortcut here. Two of them are rivers.
    .talk-known =
        Someone ordered forty rubber ducks. No name on it. I have theories.
        I timed it. Your terrace is exactly nine minutes from everywhere.
        You can dash too, huh? Race you to the bridge one day.
    .talk-close =
        This is the only stop where I sit down. Don't tell the others.
        I keep your first receipt in my cap. For luck.
        One day I'll deliver something to the sea and just stay a week.
    .gift = Undeliverable! Three years in the van! It plays by itself in the curves. It's yours!
villager-ilse = Ilse
    .role = retired botanist
    .order =
        An espresso, lightly roasted. One wants to taste the plant.
        Light roast, please. Espresso. I brought my own spoon.
    .other-order = Would you make me a buna, dear? Light roast. I have two hours for the talking.
    .reactions =
        Hm. The plant tried its best.
        Bright. A little jasmine. Yes, very decent.
        There it is! Bergamot, and the hillside after rain. Remarkable.
    .talk-new =
        Wild coffee still grows above the stairs. It likes fog and being left alone. So do I.
        Pick only the red ones, dear. Green is impatience.
        I catalogued every moss in this valley. Twice, because I enjoyed it.
    .talk-known =
        Turn your drying beans. Fermentation is a guest who won't leave.
        There's a birch by the pond I consider a colleague.
        I once crossed two varieties by accident and got tenure for it.
    .talk-close =
        I'm leaving my field notes to someone. I've been watching who waters properly.
        You remind me of my students. The good ones, who came late but came muddy.
        Sit a moment. The butterflies come at this hour.
    .gift = A cutting from my oldest plant. Don't talk to it before nine.
villager-wren = Wren
    .role = painter looking for the right light
    .order =
        A latte, light roast. And... surprise me on top?
        Light roast latte, please. I only drink things worth looking at.
    .other-order = A cortado, light roast. I'm in a half-and-half mood.
    .reactions =
        It's a very honest brown.
        Oh, there's a shape in there. I'll let it drift a while.
        I can't drink this. I'm going to draw it first.
    .talk-new =
        The river changed colour at noon. Did you see? Nobody ever sees.
        I'm painting the fog. It's mostly waiting.
        Your roof is exactly the green I mixed wrong last year.
    .talk-known =
        I sold a painting! To Marlo. It's of Marlo. Marlo doesn't know.
        Pour from higher at first, then come down low. It's the same with ink.
        I've stopped signing things. The good ones don't need it.
    .talk-close =
        I painted your terrace at dusk. You're in it, very small, carrying something.
        When I moved here I'd stopped painting. Then somebody gave me a heart in a cup.
        If you ever want a mural, I'm cheap. I work for tulips.
    .gift = I wove this when I couldn't paint. It's better than the paintings. Don't tell the paintings.
villager-marlo = Marlo
    .role = ferry keeper without a ferry
    .order =
        Espresso. Dark. Like the river in November.
        Dark one. Small cup. No flowers on it.
    .other-order = Sand coffee. Dark. Mind the foam.
    .reactions =
        Wet. Hot. Fine.
        Hm. That'll hold a rope.
        {"."}..Don't tell anyone I smiled.
    .talk-new =
        Used to run the ferry. Then they built the bridge. Nice bridge.
        Fish aren't biting. Suits me. I don't like fish.
        Weather's coming. It always is.
    .talk-known =
        The mill wheel squeaks on the fourth paddle. I like it. Leave it.
        Wren keeps staring at me. Think I've got something on my face.
        My boat's called Second Opinion.
    .talk-close =
        Kept the ferry bell. If you ever need it, it's yours.
        Quiet here. The good kind. You did that.
        Bought a painting. Fella in it looks like he knows a thing or two.
    .gift = Lamp from the ferry. Don't need two. Didn't need one.
villager-pia = Pia
    .role = grandmother of half the valley
    .order =
        A latte, dark roast, amore. Strong enough to argue with.
        Dark roast. With milk. And stand up straight, you're the boss here.
    .other-order = Cafe de olla, amore. Dark roast, like Rosario's husband made it. Better than him, please.
    .reactions =
        I've had worse. At my own wedding.
        Now we're talking. Who taught you? I want to thank them.
        Mamma mia. Put this one on the wall!
    .talk-new =
        You're too thin. Everyone's too thin. Eat something.
        In my day we roasted in a pan and burned the curtains.
        Seven grandchildren and not one can make coffee. You see my hope in you.
    .talk-known =
        Juno drives like my late husband danced. All elbows.
        I play cards on Thursdays. I cheat. Everyone knows. It's a tradition.
        Dark roast isn't burnt. Burnt is burnt. You understand the difference now.
    .talk-close =
        I put you in my prayers, between the knees and the weather.
        Take my recipe tin when I'm done with it. Not yet! I'm not done.
        Come on Sunday. No excuse. There will be lasagna.
    .gift = A shelf, with books. The recipes in them are wrong. I have corrected them with a pencil.

# People passing through. $coffee is an `order-roasted` or just the name of a coffee.
visitor-chatty =
    .order = Hi, hello, lovely place! I'd have the { $coffee }, if it's no trouble.
    .reactions =
        Thank you, that warmed me up.
        Lovely! Just what I needed.
        I'm telling everyone about this place!
    .talk = I only came to look at the waterfall, and now look at me, having a day!
visitor-hurried =
    .order = { $coffee }. My coach leaves soon!
    .reactions =
        Fine, fine, thanks, bye!
        Worth missing the coach for!
        Worth missing the coach for!
    .talk = Is that clock right? Please say no.
visitor-generous =
    .order = The { $coffee }, please. And take your time.
    .reactions =
        Thank you, that warmed me up.
        Lovely! Just what I needed.
        I'm telling everyone about this place!
    .talk = It's good that places like this exist.
visitor-picky =
    .order = { $coffee }. I'll know if it isn't.
    .reactions =
        I've made a small note of this.
        Acceptable. I mean that warmly.
        I have no notes. That never happens.
    .talk = That third table wobbles. I like it anyway.
visitor-dreamy =
    .order = Something pretty... { $coffee }, maybe?
    .reactions =
        It tastes like a Tuesday.
        It looks like the sky this morning.
        It looks like the sky this morning.
    .talk = Do you think the cat knows it's a cat?
order-roasted = { $drink }, { $roast } roast

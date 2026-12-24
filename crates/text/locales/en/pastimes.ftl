# What stands around. `deed` names what one has done with it, `tease` begins a hint that ends with a place, `verb` is what the key does,
# `lines` has one line for each thing that may be said then.
thing-stump =
    .deed = Sit on a stump
    .tease = A place to sit:
    .verb = Sit
thing-log =
    .deed = Sit on a log
    .tease = { thing-stump.tease }
    .verb = { thing-stump.verb }
thing-giant-log =
    .deed = Climb a giant log
    .tease = Something to climb:
    .verb = Climb up
thing-boulder =
    .deed = Climb a boulder
    .tease = { thing-giant-log.tease }
    .verb = { thing-giant-log.verb }
thing-slab =
    .deed = Sit on a ruin
    .tease = { thing-stump.tease }
    .verb = { thing-stump.verb }
thing-hay =
    .deed = Sit in the hay
    .tease = { thing-stump.tease }
    .verb = { thing-stump.verb }
thing-crate =
    .deed = Open a crate
    .tease = Something might be inside:
    .verb = { thing-stump.verb }
thing-sack =
    .deed = Reach into a sack
    .tease = { thing-crate.tease }
    .verb = Poke
thing-cart =
    .deed = Climb onto a cart
    .tease = { thing-giant-log.tease }
    .verb = { thing-giant-log.verb }
thing-minecart =
    .deed = Climb into a mine cart
    .tease = Something on wheels:
    .verb = Climb in
thing-boat =
    .deed = Sit in a boat
    .tease = { thing-stump.tease }
    .verb = { thing-stump.verb }
thing-picnic =
    .deed = Sit down for a picnic
    .tease = { thing-stump.tease }
    .verb = { thing-stump.verb }
thing-tent =
    .deed = Doze in a tent
    .tease = A good place for a nap:
    .verb = Doze
thing-hammock =
    .deed = Doze in a hammock
    .tease = { thing-tent.tease }
    .verb = { thing-tent.verb }
thing-swing =
    .deed = Swing below an oak
    .tease = Something hangs from a branch:
    .verb = Swing
thing-tree =
    .deed = Lean on a tree
    .tease = { thing-stump.tease }
    .verb = Lean
thing-fruit-tree =
    .deed = Shake a fruit tree
    .tease = Trees that let go of things:
    .verb = Shake
    .lines =
        An apple! Gone in four bites.
        Two apples. One for later. No, two for now.
thing-blossom =
    .deed = Shake a tree in bloom
    .tease = { thing-fruit-tree.tease }
    .verb = { thing-fruit-tree.verb }
    .lines = It snows in pink, and a few stay whole.
thing-hollow-oak =
    .deed = Look into the hollow oak
    .tease = Somebody lives in there:
    .verb = Look inside
    .lines =
        Two yellow eyes look back. Something is pushed towards you.
        "Hoo." That was a yes.
thing-woodpile =
    .deed = Take a log from a woodpile
    .tease = { thing-barrel.tease }
    .verb = Take a log
    .lines =
        Dry. It will burn well.
        A mouse runs out and is offended.
thing-sign =
    .deed = Read a signpost
    .tease = It stands by the path:
    .verb = Read
thing-mailbox =
    .deed = Open a mailbox
    .tease = { thing-crate.tease }
    .verb = Open
    .lines =
        A guest sends coins for the next cup.
        "Best coffee since Alma." And something for the jar.
thing-birdhouse =
    .deed = Peek into a birdhouse
    .tease = { thing-hollow-oak.tease }
    .verb = Peek
    .lines =
        Nobody home, but they collect.
        A nest full of shiny things. One will not be missed.
thing-beehives =
    .deed = Taste the honey
    .tease = Something hums or rings:
    .verb = Taste the honey
    .lines = Hmmmmmm. Enough honey for the whole counter.
thing-scarecrow =
    .deed = Search the scarecrow's pockets
    .tease = Somebody never answers:
    .verb = Search its pockets
    .lines =
        A seed in the left pocket. The crows never looked there.
        It nods. Take it, says the wind.
thing-lantern =
    .deed = Switch a lantern
    .tease = { thing-sign.tease }
    .verb = Light
thing-shrine =
    .deed = Ring the shrine
    .tease = { thing-beehives.tease }
    .verb = Ring
    .lines = A clear small sound. It takes a long time to fade, and so does the calm.
thing-cairn =
    .deed = Look between the stones of a cairn
    .tease = Somebody has been counting stones:
    .verb = Look between the stones
    .lines =
        Somebody left this for whoever comes next.
        Between two stones, wrapped in a leaf.
thing-well =
    .deed = Drink from the well
    .tease = Clear water:
    .verb = Drink
    .lines =
        Ice cold! Your arms wake up.
        It tastes of stones. In a strong way.
thing-fountain =
    .deed = Make a wish
    .tease = { thing-well.tease }
    .verb = Toss a coin
    .lines = Plop. You have a good feeling about this.
thing-easel =
    .deed = Paint on somebody's picture
    .tease = Somebody left this out:
    .verb = Paint
    .lines = You add a small cloud. Everybody in the picture smiles now.
thing-fairy-ring =
    .deed = Dance in a fairy ring
    .tease = Something small and round:
    .verb = Dance
    .lines = The mushrooms glow a bit brighter. So do your fingers.
thing-laundry =
    .deed = Borrow a dry shirt
    .tease = For somebody who is wet through:
    .verb = Borrow a dry shirt
    .lines = Sun and soap, and dry! You leave yours on the line.
thing-mushrooms =
    .deed = Pick a glowing cap
    .tease = { thing-fairy-ring.tease }
    .verb = Pick a cap
    .lines = Puff! It comes off by itself.
thing-coop =
    .deed = Knock at the hens' door
    .tease = { thing-barrel.tease }
    .verb = { thing-barrel.verb }
    .lines = "Bok?" They have been busy. The plants will love it.
thing-axe-stump =
    .deed = Pull the old axe out
    .tease = Somebody gave up here. It takes stronger arms:
    .verb = Pull
thing-barrel =
    .tease = Worth a look:
    .verb = Look inside
thing-campfire =
    .verb = Warm up

# What one finds under water.
dive-yours = That was yours!
dive-nothing = Only your own feet.
dive-trout = A trout looks at you, very surprised.
dive-wishes = Somebody's wishes!
dive-find = Something was down there!

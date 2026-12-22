import { Context, Effect, Layer, Schema } from "effect"

const SheetFile = Schema.Struct({
  frames: Schema.Array(Schema.Struct({
    frame: Schema.Struct({ w: Schema.Number, h: Schema.Number }),
    duration: Schema.Number,
  })),
  meta: Schema.Struct({
    frameTags: Schema.Array(Schema.Struct({ name: Schema.String, from: Schema.Number, to: Schema.Number })),
  }),
})

export interface Sheet {
  readonly name: string
  readonly url: string
  readonly file: typeof SheetFile.Type
}

export class InvalidSheet extends Schema.TaggedError<InvalidSheet>()("InvalidSheet", {
  name: Schema.String,
  cause: Schema.Defect(),
}) {}

const files = import.meta.glob<unknown>("../assets/*.json", { eager: true, import: "default" })
const images = import.meta.glob<string>("../assets/*.png", { eager: true, import: "default", query: "?url" })

/** Every sprite sheet in assets/, checked once at startup. */
export class Sheets extends Context.Service<Sheets, ReadonlyArray<Sheet>>()("coffee-game/Sheets") {
  static readonly layer = Layer.effect(
    Sheets,
    Effect.forEach(Object.entries(files), Effect.fnUntraced(function*([path, json]) {
      const name = path.replace(/^.*\/|\.json$/g, "")
      const file = yield* Schema.decodeUnknownEffect(SheetFile)(json).pipe(
        Effect.mapError((cause) => new InvalidSheet({ name, cause })),
      )
      const url = images[path.replace(/json$/, "png")]
      if (url === undefined) return yield* new InvalidSheet({ name, cause: "missing PNG" })
      return { name, url, file }
    })),
  )
}

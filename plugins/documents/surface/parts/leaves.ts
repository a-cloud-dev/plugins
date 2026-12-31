export type Leaf = { key: string; source: number; page: number; turns: number }
export type Files = readonly (readonly Leaf[])[]

const MOST_BACK = 50

const isFull = (file: readonly Leaf[]): boolean => file.length > 0

export class Leaves {
  files: Files = []
  chosen: ReadonlySet<string> = new Set()
  #past: Files[] = []
  #sources: number[] = []
  #all = 0

  get flat(): readonly Leaf[] {
    return this.files.flat()
  }

  get canUndo(): boolean {
    return this.#past.length > 0
  }

  get dropped(): number {
    return this.#all - this.flat.length
  }

  get isChanged(): boolean {
    const [file, ...others] = this.files
    const [first] = this.#sources
    if (this.#all === 0 || !file) return false
    const isAsBefore = file.every(({ source, page, turns }, at) => source === first && page === at && turns === 0)
    return others.length > 0 || this.dropped > 0 || !isAsBefore
  }

  add(source: number, pages: number): void {
    if (this.#sources.includes(source)) return
    this.#sources.push(source)
    this.#all += pages
    const more = Array.from({ length: pages }, (_, page) => ({ key: `${source}-${page}`, source, page, turns: 0 }))
    const added = (files: Files): Files => [...files.slice(0, -1), [...(files.at(-1) ?? []), ...more]].filter(isFull)
    this.files = added(this.files)
    this.#past = this.#past.map(added)
  }

  #change(files: Files): void {
    this.#past = [...this.#past, this.files].slice(-MOST_BACK)
    this.files = files.filter(isFull)
    const left = new Set(this.flat.map(({ key }) => key))
    this.chosen = new Set([...this.chosen].filter((key) => left.has(key)))
  }

  undo(): void {
    this.files = this.#past.pop() ?? this.files
    this.chosen = new Set()
  }

  choose(keys: Iterable<string>): void {
    this.chosen = new Set(keys)
  }

  toggle(key: string): void {
    this.choose(this.chosen.has(key) ? [...this.chosen].filter((one) => one !== key) : [...this.chosen, key])
  }

  turn(keys: ReadonlySet<string>, way: 1 | -1): void {
    this.#change(this.files.map((file) => file.map((leaf) => (keys.has(leaf.key) ? { ...leaf, turns: (leaf.turns + way + 4) % 4 } : leaf))))
  }

  remove(keys: ReadonlySet<string>): void {
    this.#change(this.files.map((file) => file.filter(({ key }) => !keys.has(key))))
  }

  move(keys: ReadonlySet<string>, way: 1 | -1): void {
    const row = this.files.flatMap<Leaf | null>((file, at) => (at === 0 ? file : [null, ...file]))
    const isHeld = (at: number) => keys.has(row[at]?.key ?? '')
    const places = row.map((_, at) => (way === 1 ? row.length - 1 - at : at))
    let isMoved = false
    for (const at of places) {
      const next = at + way
      if (!isHeld(at) || isHeld(next) || next < 0 || next >= row.length) continue
      ;[row[at], row[next]] = [row[next] ?? null, row[at] ?? null]
      isMoved = true
    }
    if (isMoved) this.#change(split(row))
  }

  put(keys: ReadonlySet<string>, target: string, isAfter: boolean): void {
    if (keys.has(target)) return
    const held = this.flat.filter(({ key }) => keys.has(key))
    const placed = (leaf: Leaf): Leaf[] => (leaf.key !== target ? [leaf] : isAfter ? [leaf, ...held] : [...held, leaf])
    this.#change(this.files.map((file) => file.filter(({ key }) => !keys.has(key)).flatMap(placed)))
  }

  cut(key: string): void {
    const cut = (file: readonly Leaf[]): Files => {
      const at = file.findIndex((leaf) => leaf.key === key)
      return at > 0 ? [file.slice(0, at), file.slice(at)] : [file]
    }
    const next = this.files.flatMap(cut)
    if (next.length !== this.files.length) this.#change(next)
  }

  join(at: number): void {
    const [before, file] = [this.files[at - 1], this.files[at]]
    if (before && file) this.#change([...this.files.slice(0, at - 1), [...before, ...file], ...this.files.slice(at + 1)])
  }

  each(): void {
    this.#change(this.flat.map((leaf) => [leaf]))
  }

  cutOut(keys: ReadonlySet<string>): void {
    this.#change(this.files.flatMap((file) => split(file.map((leaf) => (keys.has(leaf.key) ? null : leaf)))))
  }
}

function split(row: readonly (Leaf | null)[]): Files {
  const files: Leaf[][] = [[]]
  for (const leaf of row) {
    if (leaf) files.at(-1)?.push(leaf)
    else files.push([])
  }
  return files
}

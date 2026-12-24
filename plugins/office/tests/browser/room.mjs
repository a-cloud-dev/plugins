export function room(contentOf) {
  const files = new Map()
  const fileOf = async (file) => {
    if (!files.has(file)) files.set(file, { version: 1, bytes: await contentOf(file), ops: [], seats: new Map() })
    return files.get(file)
  }
  const told = (seats, message) => seats.forEach(({ line }) => line.write(`data: ${JSON.stringify(message)}\n\n`))
  const roll = ({ seats }) => told(seats, { t: 'presence', members: [...seats].map(([member, { name, state }]) => ({ member, person: name, name, state })) })

  async function listen(held, { searchParams }, response) {
    const me = searchParams.get('me')
    const name = searchParams.get('name')
    response.writeHead(200, { 'content-type': 'text/event-stream', 'access-control-allow-origin': '*' })
    held.seats.set(me, { line: response, name, state: null })
    told(new Map([[me, held.seats.get(me)]]), { t: 'joined', version: held.ops.length, write: name !== 'Leserin', ops: held.ops })
    roll(held)
    response.on('close', () => (held.seats.delete(me), roll(held)))
  }

  const acts = {
    send: (held, { after, batch, ops }, me) => {
      const known = held.ops.findLast((op) => op.batch === batch)
      if (known) return { outcome: 'stored', version: known.seq, batch }
      if (after !== held.ops.length) return { outcome: 'behind', version: held.ops.length, batch }
      const added = ops.map((data, at) => ({ seq: held.ops.length + at + 1, by: me, batch, data }))
      held.ops.push(...added)
      told(held.seats, { t: 'ops', ops: added })
      return { outcome: 'stored', version: held.ops.length, batch }
    },
    presence: (held, state, me) => {
      const seat = held.seats.get(me)
      if (seat) seat.state = JSON.stringify(state)
      roll(held)
    },
    signal: (held, data, me) => told(new Map([...held.seats].filter(([member]) => member !== me)), { t: 'signal', from: me, data }),
    save: (held, { version, bytes }) => {
      if (version && Number(version) !== held.version) return { outcome: 'conflict', version: null }
      held.version += 1
      held.bytes = Buffer.from(bytes)
      return { outcome: 'saved', version: String(held.version) }
    },
    now: (held) => String(held.version),
  }

  return async (request, response, address) => {
    const [, , act, file] = address.pathname.split('/')
    const held = await fileOf(file)
    if (act === 'listen') return listen(held, address, response)
    if (act === 'content') return response.end(held.bytes)
    const parts = []
    for await (const part of request) parts.push(part)
    const answer = acts[act]?.(held, JSON.parse(Buffer.concat(parts).toString()), address.searchParams.get('me'))
    response.setHeader('content-type', 'application/json')
    response.end(JSON.stringify(answer ?? null))
  }
}

const wordsOf = (text) => text.normalize('NFC').split(/\s+/).map((word) => word.replace(/^[^\p{L}\p{N}€£§]+|[^\p{L}\p{N}€£%]+$/gu, '')).filter(Boolean)

export function share(truth, read) {
  const left = new Map()
  for (const word of wordsOf(read)) left.set(word, (left.get(word) ?? 0) + 1)
  const wanted = wordsOf(truth)
  const missed = wanted.filter((word) => {
    const count = left.get(word) ?? 0
    if (count > 0) left.set(word, count - 1)
    return count === 0
  })
  return { words: wanted.length, right: wanted.length - missed.length, missed }
}

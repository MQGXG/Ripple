export interface SensitiveMatch {
  word: string
  label: string
  from: number
  to: number
}

export interface SensitiveMatcher {
  readonly size: number
  find(text: string): SensitiveMatch[]
}

interface MatcherNode {
  next: Map<string, number>
  fail: number
  outputs: number[]
}

interface MatcherPattern {
  word: string
  key: string
  label: string
}

const MAX_MATCHES = 5000

/**
 * Aho-Corasick 多模式匹配，用于一次性扫描全文命中所有敏感词。
 * 词表通常只有几十到几百条，构建一次后可以反复扫描。
 */
export function createSensitiveMatcher(
  entries: ReadonlyArray<{ word: string; label: string }>,
): SensitiveMatcher {
  const nodes: MatcherNode[] = [{ next: new Map(), fail: 0, outputs: [] }]
  const patterns: MatcherPattern[] = []

  for (const entry of entries) {
    const word = entry.word.trim()
    if (word.length < 2) continue

    const key = word.toLowerCase()
    patterns.push({ word, key, label: entry.label })

    let state = 0
    for (let index = 0; index < key.length; index += 1) {
      const char = key[index]
      let next = nodes[state].next.get(char)

      if (next === undefined) {
        next = nodes.length
        nodes.push({ next: new Map(), fail: 0, outputs: [] })
        nodes[state].next.set(char, next)
      }

      state = next
    }

    nodes[state].outputs.push(patterns.length - 1)
  }

  const queue: number[] = []

  for (const child of nodes[0].next.values()) {
    nodes[child].fail = 0
    queue.push(child)
  }

  for (let head = 0; head < queue.length; head += 1) {
    const state = queue[head]

    for (const [char, child] of nodes[state].next) {
      let fail = nodes[state].fail

      while (fail !== 0 && !nodes[fail].next.has(char)) {
        fail = nodes[fail].fail
      }

      const target = nodes[fail].next.get(char)
      nodes[child].fail = target !== undefined && target !== child ? target : 0
      nodes[child].outputs.push(...nodes[nodes[child].fail].outputs)
      queue.push(child)
    }
  }

  function find(text: string): SensitiveMatch[] {
    const source = text.toLowerCase()
    const matches: SensitiveMatch[] = []
    const seen = new Set<string>()
    let state = 0

    for (let index = 0; index < source.length; index += 1) {
      const char = source[index]

      while (state !== 0 && !nodes[state].next.has(char)) {
        state = nodes[state].fail
      }

      state = nodes[state].next.get(char) ?? 0

      for (const patternIndex of nodes[state].outputs) {
        const pattern = patterns[patternIndex]
        const to = index + 1
        const from = to - pattern.key.length

        if (from < 0) continue

        const signature = `${from}:${to}`

        if (seen.has(signature)) continue

        seen.add(signature)
        matches.push({ word: pattern.word, label: pattern.label, from, to })

        if (matches.length >= MAX_MATCHES) return matches
      }
    }

    if (matches.length === 0) return matches

    // 同一段文字可能同时命中长词和短词（如「网络赌博」与「赌博」），只保留最长命中。
    matches.sort((left, right) => left.from - right.from || right.to - left.to)

    const result: SensitiveMatch[] = []
    let lastEnd = -1

    for (const match of matches) {
      if (match.from < lastEnd) continue

      result.push(match)
      lastEnd = match.to
    }

    return result
  }

  return { size: patterns.length, find }
}

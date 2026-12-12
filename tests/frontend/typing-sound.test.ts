import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'

class FakeParam {
  value = 0
  setValueAtTime = vi.fn()
  exponentialRampToValueAtTime = vi.fn()
}

class FakeNode {
  connect = vi.fn()
  disconnect = vi.fn()
}

class FakeOscillator extends FakeNode {
  type = 'sine'
  frequency = new FakeParam()
  start = vi.fn()
  stop = vi.fn()
}

class FakeGain extends FakeNode {
  gain = new FakeParam()
}

class FakeFilter extends FakeNode {
  type = 'bandpass'
  Q = { value: 0 }
  frequency = new FakeParam()
}

class FakeBufferSource extends FakeNode {
  buffer: unknown = null
  loop = false
  playbackRate = { value: 1 }
  start = vi.fn()
  stop = vi.fn()
}

class FakeAudioContext {
  static last: FakeAudioContext | null = null
  currentTime = 0
  state = 'running'
  sampleRate = 48_000
  destination = new FakeNode()
  oscillators: FakeOscillator[] = []
  buffers: FakeBufferSource[] = []

  constructor() {
    FakeAudioContext.last = this
  }

  createGain() {
    return new FakeGain()
  }

  createOscillator() {
    const oscillator = new FakeOscillator()
    this.oscillators.push(oscillator)
    return oscillator
  }

  createBiquadFilter() {
    return new FakeFilter()
  }

  createBufferSource() {
    const source = new FakeBufferSource()
    this.buffers.push(source)
    return source
  }

  createBuffer(_channels: number, length: number) {
    return {
      sampleRate: this.sampleRate,
      getChannelData: () => new Float32Array(length),
    }
  }

  resume() {
    return Promise.resolve()
  }

  decodeAudioData() {
    return Promise.resolve({} as AudioBuffer)
  }
}

let fake: FakeAudioContext

function installFakeAudio() {
  FakeAudioContext.last = null
  Object.defineProperty(window, 'AudioContext', {
    configurable: true,
    value: FakeAudioContext,
  })
}

beforeEach(() => {
  vi.resetModules()
  installFakeAudio()
})

afterEach(() => {
  Reflect.deleteProperty(window, 'AudioContext')
})

describe('typingSound', () => {
  it('plays built-in synth sounds', async () => {
    const { playTypingSound } = await import(
      '@/features/writer/services/feedback/typingSound'
    )

    playTypingSound('piano', { volume: 0.6, playbackRate: 1 })
    playTypingSound('typewriter', { volume: 0.6, playbackRate: 1.2 })

    fake = FakeAudioContext.last!
    expect(fake.oscillators.length).toBeGreaterThan(0)
    expect(fake.oscillators[0].start).toHaveBeenCalled()
    expect(fake.buffers.length).toBeGreaterThan(0)
  })

  it('does not create a context when volume is zero', async () => {
    const { playTypingSound } = await import(
      '@/features/writer/services/feedback/typingSound'
    )

    playTypingSound('piano', { volume: 0, playbackRate: 1 })

    expect(FakeAudioContext.last).toBeNull()
  })
})

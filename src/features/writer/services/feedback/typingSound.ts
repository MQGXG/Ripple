import {
  isBuiltinSoundPreset,
  type BuiltinSoundPreset,
} from '@/features/writer/services/feedback/presets'

export interface TypingSoundOptions {
  volume: number
  playbackRate: number
}

const MIN_RATE = 0.5
const MAX_RATE = 2
const MASTER_GAIN = 0.9
const NOISE_SECONDS = 0.35

let context: AudioContext | null = null
let noiseBuffer: AudioBuffer | null = null
const sampleCache = new Map<string, Promise<AudioBuffer | null>>()

function clamp(value: number, min: number, max: number): number {
  return Math.min(max, Math.max(min, value))
}

function getContext(): AudioContext | null {
  if (typeof window === 'undefined') return null

  const Constructor =
    window.AudioContext ??
    (window as unknown as { webkitAudioContext?: typeof AudioContext }).webkitAudioContext

  if (!Constructor) return null

  if (!context) {
    try {
      context = new Constructor()
    } catch {
      return null
    }
  }

  if (context.state === 'suspended') {
    void context.resume().catch(() => undefined)
  }

  return context
}

function createOutput(ctx: AudioContext, volume: number): GainNode {
  const output = ctx.createGain()
  output.gain.value = clamp(volume, 0, 1) * MASTER_GAIN
  output.connect(ctx.destination)
  return output
}

function playTone(
  ctx: AudioContext,
  output: AudioNode,
  options: {
    frequency: number
    endFrequency?: number
    duration: number
    gain: number
    start?: number
    type?: OscillatorType
  },
): void {
  const start = ctx.currentTime + (options.start ?? 0) + 0.001
  const duration = Math.max(0.015, options.duration)
  const oscillator = ctx.createOscillator()
  const envelope = ctx.createGain()

  oscillator.type = options.type ?? 'sine'
  oscillator.frequency.setValueAtTime(Math.max(30, options.frequency), start)

  if (options.endFrequency) {
    oscillator.frequency.exponentialRampToValueAtTime(
      Math.max(30, options.endFrequency),
      start + duration,
    )
  }

  envelope.gain.setValueAtTime(0.0001, start)
  envelope.gain.exponentialRampToValueAtTime(
    Math.max(0.0002, options.gain),
    start + Math.min(0.012, duration / 3),
  )
  envelope.gain.exponentialRampToValueAtTime(0.0001, start + duration)

  oscillator.connect(envelope)
  envelope.connect(output)
  oscillator.start(start)
  oscillator.stop(start + duration + 0.02)
}

function getNoiseBuffer(ctx: AudioContext): AudioBuffer {
  if (noiseBuffer && noiseBuffer.sampleRate === ctx.sampleRate) return noiseBuffer

  const length = Math.floor(ctx.sampleRate * NOISE_SECONDS)
  const buffer = ctx.createBuffer(1, length, ctx.sampleRate)
  const channel = buffer.getChannelData(0)

  for (let index = 0; index < length; index += 1) {
    channel[index] = Math.random() * 2 - 1
  }

  noiseBuffer = buffer
  return buffer
}

function playNoise(
  ctx: AudioContext,
  output: AudioNode,
  options: {
    duration: number
    gain: number
    frequency: number
    endFrequency?: number
    filter?: BiquadFilterType
    start?: number
  },
): void {
  const start = ctx.currentTime + (options.start ?? 0) + 0.001
  const duration = Math.max(0.015, options.duration)
  const source = ctx.createBufferSource()
  const filter = ctx.createBiquadFilter()
  const envelope = ctx.createGain()

  source.buffer = getNoiseBuffer(ctx)
  source.loop = true
  filter.type = options.filter ?? 'bandpass'
  filter.Q.value = 0.8
  filter.frequency.setValueAtTime(Math.max(60, options.frequency), start)

  if (options.endFrequency) {
    filter.frequency.exponentialRampToValueAtTime(
      Math.max(60, options.endFrequency),
      start + duration,
    )
  }

  envelope.gain.setValueAtTime(0.0001, start)
  envelope.gain.exponentialRampToValueAtTime(
    Math.max(0.0002, options.gain),
    start + Math.min(0.008, duration / 3),
  )
  envelope.gain.exponentialRampToValueAtTime(0.0001, start + duration)

  source.connect(filter)
  filter.connect(envelope)
  envelope.connect(output)
  source.start(start)
  source.stop(start + duration + 0.02)
}

function playBuiltin(
  ctx: AudioContext,
  output: AudioNode,
  preset: BuiltinSoundPreset,
  rate: number,
): void {
  const speed = clamp(rate, MIN_RATE, MAX_RATE)

  switch (preset) {
    case 'piano': {
      const base = 440 * speed
      playTone(ctx, output, {
        frequency: base,
        duration: 0.24 / speed,
        gain: 0.42,
        type: 'sine',
      })
      playTone(ctx, output, {
        frequency: base * 2.002,
        duration: 0.16 / speed,
        gain: 0.16,
        start: 0.004,
        type: 'sine',
      })
      playTone(ctx, output, {
        frequency: base * 3.004,
        duration: 0.1 / speed,
        gain: 0.07,
        start: 0.008,
        type: 'triangle',
      })
      break
    }
    case 'spring': {
      const drops = [
        { frequency: 1500, endFrequency: 900, start: 0, gain: 0.1 },
        { frequency: 1800, endFrequency: 1100, start: 0.045, gain: 0.075 },
        { frequency: 1320, endFrequency: 820, start: 0.09, gain: 0.06 },
      ]

      for (const drop of drops) {
        playTone(ctx, output, {
          frequency: drop.frequency * speed,
          endFrequency: drop.endFrequency * speed,
          duration: 0.1 / speed,
          gain: drop.gain,
          start: drop.start / speed,
          type: 'sine',
        })
      }
      break
    }
    case 'waterdrop': {
      playTone(ctx, output, {
        frequency: 1180 * speed,
        endFrequency: 360 * speed,
        duration: 0.14 / speed,
        gain: 0.18,
        type: 'sine',
      })
      break
    }
    case 'sword': {
      playNoise(ctx, output, {
        frequency: 2800 * speed,
        endFrequency: 700 * speed,
        duration: 0.16 / speed,
        gain: 0.14,
        filter: 'bandpass',
      })
      playTone(ctx, output, {
        frequency: 720 * speed,
        endFrequency: 300 * speed,
        duration: 0.09 / speed,
        gain: 0.05,
        type: 'triangle',
      })
      break
    }
    case 'woodfish': {
      playTone(ctx, output, {
        frequency: 330 * speed,
        endFrequency: 190 * speed,
        duration: 0.07 / speed,
        gain: 0.2,
        type: 'triangle',
      })
      playNoise(ctx, output, {
        frequency: 1400 * speed,
        duration: 0.03 / speed,
        gain: 0.06,
        filter: 'highpass',
      })
      break
    }
    case 'typewriter': {
      playNoise(ctx, output, {
        frequency: 2200 * speed,
        endFrequency: 900 * speed,
        duration: 0.04 / speed,
        gain: 0.13,
        filter: 'highpass',
      })
      playTone(ctx, output, {
        frequency: 1450 * speed,
        endFrequency: 760 * speed,
        duration: 0.026 / speed,
        gain: 0.04,
        type: 'square',
      })
      break
    }
  }
}

async function loadSample(ctx: AudioContext, url: string): Promise<AudioBuffer | null> {
  let pending = sampleCache.get(url)

  if (!pending) {
    pending = fetch(url)
      .then((response) => {
        if (!response.ok) throw new Error(`音频读取失败：${response.status}`)
        return response.arrayBuffer()
      })
      .then((buffer) => ctx.decodeAudioData(buffer))
      .catch(() => null)

    sampleCache.set(url, pending)
  }

  return pending
}

function playSample(
  ctx: AudioContext,
  output: AudioNode,
  buffer: AudioBuffer,
  rate: number,
): void {
  const source = ctx.createBufferSource()
  source.buffer = buffer
  source.playbackRate.value = clamp(rate, MIN_RATE, MAX_RATE)
  source.connect(output)
  source.start()
}

export function preloadTypingSound(url: string | null): void {
  if (!url) return
  const ctx = getContext()
  if (!ctx) return
  void loadSample(ctx, url)
}

/** 删除自定义音效后释放已解码的 PCM，避免缓存继续持有已删除文件。 */
export function forgetTypingSound(url: string | null): void {
  if (!url) return
  sampleCache.delete(url)
}

export function playTypingSound(
  preset: string,
  options: TypingSoundOptions,
  customUrl?: string | null,
): void {
  if (options.volume <= 0) return

  const ctx = getContext()
  if (!ctx) return

  const output = createOutput(ctx, options.volume)

  if (preset.startsWith('custom:')) {
    if (!customUrl) {
      playBuiltin(ctx, output, 'piano', options.playbackRate)
      return
    }

    void loadSample(ctx, customUrl).then((buffer) => {
      if (buffer) {
        playSample(ctx, output, buffer, options.playbackRate)
      } else {
        playBuiltin(ctx, output, 'piano', options.playbackRate)
      }
    })
    return
  }

  const builtin = isBuiltinSoundPreset(preset) ? preset : 'piano'
  playBuiltin(ctx, output, builtin, options.playbackRate)
}

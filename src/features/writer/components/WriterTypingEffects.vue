<script setup lang="ts">
import { ref } from 'vue'

import type { WriterEffectPreset } from '@/features/writer/services/feedback/presets'

type ParticleShape = Exclude<WriterEffectPreset, 'none'> | 'caret-glow'

interface TypingParticle {
  id: number
  x: number
  y: number
  shape: ParticleShape
  text: string
  dx: number
  dy: number
  sway: number
  rotation: number
  duration: number
  delay: number
  size: number
  tone: number
}

const MAX_PARTICLES = 72
const particles = ref<TypingParticle[]>([])
let nextId = 0

function randomBetween(min: number, max: number): number {
  return min + Math.random() * (max - min)
}

function particleStyle(particle: TypingParticle): Record<string, string> {
  return {
    '--dx': `${particle.dx}px`,
    '--dy': `${particle.dy}px`,
    '--sway': `${particle.sway}px`,
    '--rot': `${particle.rotation}deg`,
    '--duration': `${particle.duration}s`,
    '--delay': `${particle.delay}s`,
    '--size': `${particle.size}px`,
  }
}

function buildParticles(
  x: number,
  y: number,
  preset: Exclude<WriterEffectPreset, 'none'>,
  text: string,
): TypingParticle[] {
  const create = (partial: Partial<TypingParticle> = {}): TypingParticle => ({
    id: nextId++,
    x,
    y,
    shape: preset,
    text: '',
    dx: 0,
    dy: 0,
    sway: 0,
    rotation: 0,
    duration: 0.7,
    delay: 0,
    size: 1,
    tone: 0,
    ...partial,
  })

  // 每次落笔都有一圈轻微涟漪，先让「输入发生」可见，再叠加各预设的意象。
  const glow = create({
    shape: 'caret-glow',
    duration: randomBetween(0.42, 0.52),
    size: randomBetween(32, 42),
  })

  let shapes: TypingParticle[] = []

  switch (preset) {
    case 'confetti':
      shapes = Array.from({ length: 16 }, () =>
        create({
          dx: randomBetween(-96, 96),
          dy: randomBetween(48, 150),
          rotation: randomBetween(-240, 240),
          duration: randomBetween(0.72, 1.05),
          delay: randomBetween(0, 0.09),
          tone: Math.floor(Math.random() * 4),
        }),
      )
      break
    case 'ink':
      shapes = Array.from({ length: 3 }, (_, index) =>
        create({
          duration: 0.72 + index * 0.13,
          delay: index * 0.09,
          size: 22 + index * 9,
          tone: 0,
        }),
      )
      break
    case 'galaxy':
      shapes = Array.from({ length: 12 }, () =>
        create({
          dx: randomBetween(-70, 70),
          dy: randomBetween(-100, -30),
          duration: randomBetween(0.7, 1.15),
          delay: randomBetween(0, 0.12),
          size: randomBetween(5, 8),
          tone: Math.floor(Math.random() * 4),
        }),
      )
      break
    case 'bubbles':
      shapes = Array.from({ length: 9 }, () =>
        create({
          dx: randomBetween(-42, 42),
          dy: randomBetween(-116, -54),
          sway: randomBetween(-14, 14),
          duration: randomBetween(1, 1.5),
          delay: randomBetween(0, 0.16),
          size: randomBetween(12, 22),
          tone: Math.floor(Math.random() * 4),
        }),
      )
      break
    case 'echo':
      shapes = text ? [create({ text, dy: -36, duration: 0.95 })] : []
      break
  }

  return [glow, ...shapes]
}

function spawn(
  x: number,
  y: number,
  preset: WriterEffectPreset,
  text = '',
): void {
  if (preset === 'none') return

  particles.value.push(...buildParticles(x, y, preset, text))

  if (particles.value.length > MAX_PARTICLES) {
    particles.value.splice(0, particles.value.length - MAX_PARTICLES)
  }
}

function remove(id: number): void {
  particles.value = particles.value.filter((particle) => particle.id !== id)
}

defineExpose({ spawn })
</script>

<template>
  <div class="writer-typing-layer" aria-hidden="true">
    <span
      v-for="particle in particles"
      :key="particle.id"
      class="writer-typing-anchor"
      :style="{ left: `${particle.x}px`, top: `${particle.y}px` }"
    >
      <span
        class="writer-typing-particle"
        :class="`writer-typing-${particle.shape}`"
        :data-tone="particle.tone"
        :style="particleStyle(particle)"
        @animationend="remove(particle.id)"
      >
        <template v-if="particle.shape === 'echo'">{{ particle.text }}</template>
      </span>
    </span>
  </div>
</template>

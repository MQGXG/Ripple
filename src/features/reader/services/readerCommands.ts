import { onMounted, onUnmounted } from 'vue'

export interface ReaderCommand {
  id: string
  label: string
  keys: string[]
  allowInEditable?: boolean
  when?: () => boolean
  run: () => void
}

export function isMacPlatform(): boolean {
  return /mac|iphone|ipad|ipod/i.test(navigator.platform || '')
}

function tokens(accelerator: string): string[] {
  return accelerator
    .split('+')
    .map((token) => token.trim().toLowerCase())
    .filter(Boolean)
}

function keyToken(accelerator: string): string | null {
  return (
    tokens(accelerator).find(
      (token) =>
        !['mod', 'ctrl', 'control', 'meta', 'cmd', 'command', 'alt', 'shift'].includes(token),
    ) ?? null
  )
}

export function formatShortcut(accelerator: string, isMac = isMacPlatform()): string {
  const parts = tokens(accelerator)
  const display = parts.map((token) => {
    if (token === 'mod') return isMac ? '⌘' : 'Ctrl'
    if (token === 'ctrl' || token === 'control') return 'Ctrl'
    if (token === 'meta' || token === 'cmd' || token === 'command') return isMac ? '⌘' : 'Win'
    if (token === 'alt') return isMac ? '⌥' : 'Alt'
    if (token === 'shift') return isMac ? '⇧' : 'Shift'
    return acceleratorKeyLabel(token)
  })
  return display.join(isMac ? '' : '+')
}

function acceleratorKeyLabel(token: string): string {
  if (token === 'pageup') return 'PageUp'
  if (token === 'pagedown') return 'PageDown'
  if (token === 'arrowleft') return '←'
  if (token === 'arrowright') return '→'
  if (token === 'arrowup') return '↑'
  if (token === 'arrowdown') return '↓'
  if (token === 'escape') return 'Esc'
  return token.length === 1 ? token.toUpperCase() : token[0]?.toUpperCase() + token.slice(1)
}

export function matchesShortcut(
  event: KeyboardEvent,
  accelerator: string,
  isMac = isMacPlatform(),
): boolean {
  const parts = tokens(accelerator)
  const wantsMod = parts.includes('mod')
  const wantsCtrl = parts.includes('ctrl') || parts.includes('control')
  const wantsMeta = parts.includes('meta') || parts.includes('cmd') || parts.includes('command')
  const wantsAlt = parts.includes('alt')
  const wantsShift = parts.includes('shift')
  const key = keyToken(accelerator)

  if (!key) return false
  if (wantsMod) {
    if (isMac ? !event.metaKey : !event.ctrlKey) return false
  } else {
    if (wantsCtrl !== event.ctrlKey) return false
    if (wantsMeta !== event.metaKey) return false
  }
  if (wantsAlt !== event.altKey) return false
  if (wantsShift !== event.shiftKey) return false

  return event.key.toLowerCase() === key || event.code.toLowerCase() === key
}

export function isEditableTarget(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false
  const tag = target.tagName
  return (
    ['INPUT', 'TEXTAREA', 'SELECT'].includes(tag) ||
    target.isContentEditable ||
    Boolean(target.closest('[contenteditable="true"]'))
  )
}

export function useReaderCommandHandler(getCommands: () => ReaderCommand[]): void {
  function onKeydown(event: KeyboardEvent) {
    if (event.defaultPrevented || event.isComposing) return

    const editable = isEditableTarget(event.target)
    const isMac = isMacPlatform()

    for (const command of getCommands()) {
      if (editable && !command.allowInEditable) continue
      if (command.when && !command.when()) continue
      if (!command.keys.some((key) => matchesShortcut(event, key, isMac))) continue

      event.preventDefault()
      event.stopPropagation()
      command.run()
      return
    }
  }

  onMounted(() => window.addEventListener('keydown', onKeydown))
  onUnmounted(() => window.removeEventListener('keydown', onKeydown))
}

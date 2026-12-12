export interface Skin {
  id: string
  name: string
  description: string
  image?: string
}

export const CUSTOM_SKIN_ID = 'custom'

const images = import.meta.glob('../assets/skins/*.{png,jpg,jpeg,webp,svg}', {
  eager: true,
  query: '?url',
  import: 'default',
}) as Record<string, string>

function imageFor(name: string): string | undefined {
  return Object.entries(images).find(([path]) => path.includes(`/${name}.`))?.[1]
}

export const skins: Skin[] = [
  {
    id: 'default',
    name: '宣纸',
    description: '默认暖白纸面，最克制。',
  },
  {
    id: 'ink-wash',
    name: '水墨云烟',
    description: '远山与静水，留白为主。',
    image: imageFor('ink-wash'),
  },
  {
    id: 'bamboo',
    name: '竹影清风',
    description: '疏竹淡影，偏青灰。',
    image: imageFor('bamboo'),
  },
  {
    id: 'mountains',
    name: '千里江山',
    description: '青绿山水，层次更丰富。',
    image: imageFor('mountains'),
  },
]

export function findSkin(id: string): Skin {
  return skins.find((skin) => skin.id === id) ?? skins[0]
}

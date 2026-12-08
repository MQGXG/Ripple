import { describe, expect, it } from 'vitest'

import { diffText } from '@/features/writer/services/textDiff'

describe('diffText', () => {
  it('相同文本只有 equal', () => {
    const result = diffText('第一章\n正文', '第一章\n正文')

    expect(result.parts).toEqual([{ type: 'equal', text: '第一章\n正文' }])
    expect(result.simplified).toBe(false)
  })

  it('历史版本新增段落标记 insert', () => {
    const result = diffText('第一段', '第一段\n新增段')

    expect(result.parts).toEqual([
      { type: 'equal', text: '第一段' },
      { type: 'insert', text: '\n新增段' },
    ])
  })

  it('当前正文多出的段落标记 delete', () => {
    const result = diffText('第一段\n旧段', '第一段')

    expect(result.parts).toEqual([
      { type: 'equal', text: '第一段' },
      { type: 'delete', text: '\n旧段' },
    ])
  })

  it('段落内中文修改做字符级 diff', () => {
    const result = diffText('他走进房间。', '他慢慢走进房间。')

    expect(result.parts).toEqual([
      { type: 'equal', text: '他' },
      { type: 'insert', text: '慢慢' },
      { type: 'equal', text: '走进房间。' },
    ])
  })

  it('超长文本降级为简单对比', () => {
    const current = '甲'.repeat(20)
    const version = '乙'.repeat(20)
    const result = diffText(current, version, 10)

    expect(result.simplified).toBe(true)
    expect(result.parts).toEqual([
      { type: 'delete', text: current },
      { type: 'insert', text: version },
    ])
  })
})

import { describe, expect, it } from 'vitest'
import { AnswerChannel, type News } from '../src/state/answerChannel'

describe('answers shown in several places', () => {
  it('reach every place that still shows them', () => {
    const channel = new AnswerChannel()
    const page: News[] = []
    const list: News[] = []
    const leave = channel.listen((news) => page.push(news))
    channel.listen((news) => list.push(news))

    channel.answer(channel.begin(), { data: 'first' })
    leave()
    channel.answer(channel.begin(), { problem: 'No connection' })
    expect(page).toEqual([{ data: 'first' }])
    expect(list).toEqual([{ data: 'first' }, { problem: 'No connection' }])
  })

  it('are never replaced by older ones', () => {
    const channel = new AnswerChannel()
    const shown: News[] = []
    channel.listen((news) => shown.push(news))

    const beforeChange = channel.begin()
    const afterChange = channel.begin()
    channel.answer(beforeChange, { data: 'old' })
    channel.answer(afterChange, { data: 'new' })
    expect(shown).toEqual([{ data: 'new' }])
  })
})

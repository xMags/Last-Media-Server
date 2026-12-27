import { expect, it } from 'vitest'
import { shortSongName } from '../src/lmp/shortSongName.js'

const ARTIST = 'Remote Band, A Guest'

it.each([
  ['Far Song', 'Far Song'],
  ['FAR SONG – A Quiet Anthem | Far Film Returns', 'FAR SONG'],
  ['Far Song || दूर का गाना ,Remote Band, new song', 'Far Song'],
  ['Far Song (From "Far Film (Hindi)") [Lyrical] #trending', 'Far Song'],
  ['Far Song ft. A Guest - Official Music Video', 'Far Song'],
  ['Far Song - Remastered 2015', 'Far Song'],
  ['Far Film - Title Track', 'Far Film'],
  ['Remote Band - Far Song', 'Far Song'],
  ['Far Song - A Guest', 'Far Song'],
  // The song may be on either side here.
  ['Far Film - Far Song', 'Far Film - Far Song'],
  ["(I Can't) Go Far", "(I Can't) Go Far"],
  ['Far-Off Song #9', 'Far-Off Song #9'],
  ['| |', '| |'],
  ['#far', '#far'],
])('names %s in a heading as %s', (title, name) => {
  expect(shortSongName(title, ARTIST)).toBe(name)
})

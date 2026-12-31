import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import test from 'node:test'
import { fileURLToPath } from 'node:url'

const { version } = JSON.parse(readFileSync(new URL('../metadata.json', import.meta.url), 'utf8'))
const packagePath = process.env.WNACG_TEST_PACKAGE ??
  fileURLToPath(new URL(`../../../dist/sources/wnacg/wnacg-${version}.koma`, import.meta.url))
const module = new WebAssembly.Module(execFileSync('unzip', ['-p', packagePath, 'source.wasm']))
const base = 'https://www.pagewn.shop'
const loginHint = '内容不存在或需要登录，请在原网页登录后重试。'
const repliesFeature = 'source_comment_replies_v1'
const networkFeatures = [
  'source_private_session_v1', 'source_private_session_process_v1',
  'source_private_session_replace_v1', 'source_request_limits_v1',
]

// Parse the supplied HTML with the standard library. The mock implements only
// the tag, ID, class and descendant selectors used by the comment operation.
const parse = String.raw`
import json, sys
from html.parser import HTMLParser

class Tree(HTMLParser):
    def __init__(self):
        super().__init__()
        self.nodes = [['', {}, -1, []]]
        self.stack = [0]

    def handle_starttag(self, tag, attrs):
        self.handle_startendtag(tag, attrs)
        if tag not in 'area base br col embed hr img input link meta param source track wbr'.split():
            self.stack.append(len(self.nodes) - 1)

    def handle_startendtag(self, tag, attrs):
        parent = self.stack[-1]
        self.nodes[parent][3].append(len(self.nodes))
        self.nodes.append([tag, dict(attrs), parent, []])

    def handle_endtag(self, tag):
        for i in range(len(self.stack) - 1, 0, -1):
            if self.nodes[self.stack[i]][0] == tag:
                del self.stack[i:]
                break

    def handle_data(self, data):
        self.nodes[self.stack[-1]][3].append(data)

tree = Tree()
tree.feed(sys.stdin.read())
print(json.dumps(tree.nodes))
`

function replay(html, { aid = '411849', page = 1, parentCommentId, hostFeatures = [], legacy = false } = {}) {
  let wasm
  let nodes
  let nextHandle = 0
  let requests = 0
  const handles = new Map()
  const memory = () => Buffer.from(wasm.memory.buffer)
  const read = (ptr, length) => memory().toString('utf8', ptr, ptr + length)
  const write = (out, capacity, value) => {
    const bytes = Buffer.from(value)
    assert.ok(bytes.length < capacity)
    bytes.copy(memory(), out)
    return bytes.length
  }
  const open = (index) => {
    handles.set(++nextHandle, index)
    return nextHandle
  }
  const lookup = (handle) => {
    assert.ok(handles.has(handle), 'HTML handle must be live')
    return handles.get(handle)
  }
  const descendant = (index, root) => {
    for (let parent = nodes[index][2]; parent >= 0; parent = nodes[parent][2]) {
      if (parent === root) return true
    }
    return false
  }
  const matches = (index, selector) => {
    const [, tag, id, classes] = /^([\w-]*)(?:#([\w-]+))?((?:\.[\w-]+)*)$/.exec(selector)
    const [name, attrs] = nodes[index]
    return (!tag || tag === name) && (!id || id === attrs.id) &&
      classes.split('.').slice(1).every(cls => (attrs.class ?? '').split(/\s+/).includes(cls))
  }
  const select = (handle, ptr, length) => {
    const root = lookup(handle)
    const [last, ...ancestors] = read(ptr, length).split(/\s+/).reverse()
    return nodes.flatMap(([, , parent], index) => {
      if (!descendant(index, root) || !matches(index, last)) return []
      for (const selector of ancestors) {
        while (parent !== root && !matches(parent, selector)) parent = nodes[parent][2]
        if (parent === root) return []
        parent = nodes[parent][2]
      }
      return [index]
    })
  }
  const nodeText = (index) => nodes[index][3]
    .map(child => typeof child === 'number' ? nodeText(child) : child).join('')
  const firstUrl = `${base}/comment-index-aid-${aid}.html`
  const host = {
    check_cancel: () => 0,
    http_request(ptr, length, out, capacity) {
      const request = JSON.parse(read(ptr, length))
      if (request.type === 'private_session') {
        const reply = {
          process_scope: { processTag: 'comments-test' },
          begin: { state: 'owner', lease: 'comments-test' },
          commit: { versionTag: 'comments-test' },
        }[request.op]
        assert.ok(reply, `Unexpected private session operation: ${request.op}`)
        return write(out, capacity, JSON.stringify({ ok: true, ...reply }))
      }
      assert.equal(request.method, 'GET')
      if (request.url === 'https://wnacglink.com/') {
        const bodyText = `<script>window.__INITIAL_CONFIG__={"sites":[{"url":"${base}"}]};</script>`
        return write(out, capacity, JSON.stringify({ ok: true, status: 200, bodyText }))
      }
      requests++
      assert.equal(request.url, page === 1 ? firstUrl :
        `${base}/?ctl=comment&act=frag&aid=${aid}&sort=hot&page=${page}`)
      assert.equal(request.headers.Referer, page === 1 ? `${base}/photos-index-aid-${aid}.html` : firstUrl)
      return write(out, capacity, JSON.stringify({ ok: true, status: 200, bodyText: html }))
    },
    html_parse(ptr, length) {
      nodes = JSON.parse(execFileSync('python3', ['-c', parse], { input: read(ptr, length), encoding: 'utf8' }))
      return open(0)
    },
    html_select(handle, ptr, length) {
      const [first] = select(handle, ptr, length)
      return first === undefined ? -1 : open(first)
    },
    html_select_all(handle, ptr, length, out, capacity) {
      const matches = select(handle, ptr, length)
      assert.ok(matches.length * 4 < capacity)
      matches.forEach((index, offset) => memory().writeInt32LE(open(index), out + offset * 4))
      return matches.length
    },
    html_attr(handle, ptr, length, out, capacity) {
      const attr = nodes[lookup(handle)][1][read(ptr, length)]
      return attr === undefined ? -1 : write(out, capacity, attr)
    },
    html_text: (handle, out, capacity) => write(out, capacity, nodeText(lookup(handle))),
    html_close: (handle) => { assert.ok(handles.delete(handle)); return 0 },
  }
  for (const { name } of WebAssembly.Module.imports(module)) {
    host[name] ??= () => { throw new Error(`Unexpected host call: ${name}`) }
  }
  wasm = new WebAssembly.Instance(module, { koma_host: host }).exports
  const args = { scope: 'manga', mangaId: `wnacg:${aid}` }
  if (parentCommentId !== undefined) args.parentCommentId = parentCommentId
  else if (page > 1) args.cursor = String(page)
  const input = Buffer.from(JSON.stringify({
    args,
    hostFeatures: legacy ? [] : ['source_comments_v1', ...networkFeatures, ...hostFeatures],
    settings: { preferred_mirror: `u:${base}` },
  }))
  const ptr = wasm.memory.grow(1) * 65536
  input.copy(memory(), ptr)
  const result = wasm.koma_source_get_comments(ptr, input.length)
  const response = JSON.parse(read(result + 16, memory().readUInt32LE(result + 8)))
  assert.equal(requests, legacy ? 0 : 1, JSON.stringify(response.error))
  assert.equal(handles.size, 0, 'including on early returns')
  return response
}

// Minimized provider markup with synthetic author names and content.
const notice = (message) =>
  `<title>系統提示 - 紳士漫畫</title><div id="center_box"><div class="title title_c">${message} </div></div>`
const closed = notice('該作品評論區已關閉')
const empty = '<div class="plEmpty">還沒有評論，來搶沙發吧～</div>'
const list = (html) => `<title>評論 - 紳士漫畫</title><div id="plList">${html}</div>`
const row = (id, replies = '') =>
  `<div class="plItem" data-id="${id}"><span class="plName">甲</span><div class="plText">留言</div>${replies}</div>`

function assertEmpty(result) {
  assert.equal(result.ok, true, JSON.stringify(result.error))
  assert.deepEqual(result.data, { items: [] })
}

function assertParseError(result) {
  assert.equal(result.ok, false)
  assert.equal(result.error.code, 'parse_error')
  assert.equal(result.error.message, loginHint)
}

test('comment rows, next cursor and negotiated replies', () => {
  const replies = '<div class="plReplies"><div class="plReHot"><div class="plRe" data-id="51">' +
    '<span class="plName">乙</span><div class="plText">回覆</div></div></div></div>'
  const first = list(row(1, replies) + Array.from({ length: 9 }, (_, index) => row(index + 2)).join(''))
  const result = replay(first)
  assert.equal(result.ok, true)
  assert.equal(result.data.items.length, 10)
  assert.deepEqual(result.data.items[0], { id: '1', author: '甲', content: '留言' })
  assert.equal(result.data.nextCursor, '2')
  const hostFeatures = [repliesFeature]
  const second = replay(row(11, replies), { page: 2, hostFeatures })
  assert.equal(second.ok, true)
  const [parent] = second.data.items
  assert.equal(parent.replyCount, 1)
  const expanded = replay(row(11, replies), { page: 2, hostFeatures, parentCommentId: parent.id })
  assert.equal(expanded.ok, true)
  assert.deepEqual(expanded.data, { items: [{ id: '51', author: '乙', content: '回覆' }] })
  assertParseError(replay(closed, { hostFeatures, parentCommentId: 'thread:411849:1:1' }))
})

test('closed and empty root lists stop pagination, while other full pages still fail', () => {
  assert.equal(replay(closed, { legacy: true }).error.code, 'host_feature_required')
  for (const page of [1, 2]) {
    assertEmpty(replay(list(empty), { page }))
    assertEmpty(replay(closed, { page }))
    assertParseError(replay(notice('您要訪問的漫畫不存在！'), { page }))
    assertParseError(replay('<title>用戶登錄</title><form></form>', { page }))
    assertParseError(replay('<title>評論 - 紳士漫畫</title><div>該作品評論區已關閉</div>', { page }))
    assertParseError(replay('<title>系統提示 - 紳士漫畫</title><aside>該作品評論區已關閉</aside>', { page }))
  }
  assertEmpty(replay(empty, { page: 2 }))
})

const siteFixtures = process.env.WNACG_COMMENT_REPLAY_DIR
if (siteFixtures) {
  const sample = name => readFileSync(join(siteFixtures, `pagewn.shop-${name}.html`), 'utf8')
  test('replay captured anonymous provider responses', () => {
    for (const hostFeatures of [[], [repliesFeature]]) {
      const result = replay(sample('411849'), { hostFeatures })
      assert.equal(result.ok, true)
      assert.deepEqual(result.data.items.map(item => item.id),
        hostFeatures.length ? ['thread:411849:1:54782'] : ['54782'])
      assert.equal(result.data.nextCursor, undefined)
      if (hostFeatures.length) {
        assert.equal(result.data.items[0].replyCount, 1)
        const options = { hostFeatures, parentCommentId: result.data.items[0].id }
        assert.equal(replay(sample('411849'), options).data.items[0].id, '55288')
      }
      const first = replay(sample('408483'), { aid: '408483', hostFeatures })
      assert.equal(first.ok, true)
      assert.equal(first.data.items.length, 10)
      assert.equal(first.data.nextCursor, '2')
      const next = replay(sample('408483-p2'), { aid: '408483', page: 2, hostFeatures })
      assert.equal(next.ok, true)
      assert.equal(next.data.items.length, 4)
      assert.equal(next.data.nextCursor, undefined)
      for (const aid of ['407003', '38040', '421850']) {
        assertEmpty(replay(sample(aid), { aid, hostFeatures }))
        assertEmpty(replay(sample(`${aid}-p2`), { aid, page: 2, hostFeatures }))
      }
      assertParseError(replay(sample('99999999'), { aid: '99999999', hostFeatures }))
      assertParseError(replay(sample('login'), { hostFeatures }))
    }
  })
}

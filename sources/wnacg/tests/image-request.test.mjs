import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { readFileSync } from 'node:fs'
import test from 'node:test'
import { fileURLToPath } from 'node:url'

const { version } = JSON.parse(readFileSync(new URL('../metadata.json', import.meta.url), 'utf8'))
const packagePath = process.env.WNACG_TEST_PACKAGE ??
  fileURLToPath(new URL(`../../../dist/sources/wnacg/wnacg-${version}.koma`, import.meta.url))
const module = new WebAssembly.Module(execFileSync('unzip', ['-p', packagePath, 'source.wasm'], {
  maxBuffer: 2 * 1024 * 1024,
}))
const host = Object.fromEntries(WebAssembly.Module.imports(module).map(({ name }) => [
  name,
  () => { throw new Error(`Unexpected host call in standalone image request: ${name}`) },
]))
host.log = () => {}
host.check_cancel = () => 0
const wasm = new WebAssembly.Instance(module, { koma_host: host }).exports
const requestPtr = wasm.memory.grow(1) * 65536

function requestImage(args) {
  const request = Buffer.from(JSON.stringify({ args, hostFeatures: [] }))
  request.copy(Buffer.from(wasm.memory.buffer), requestPtr)
  const resultPtr = wasm.koma_source_get_image_request(requestPtr, request.length)
  const bytes = Buffer.from(wasm.memory.buffer)
  return JSON.parse(bytes.toString('utf8', resultPtr + 16, resultPtr + 16 + bytes.readUInt32LE(resultPtr + 8)))
}

function assertImageRequest(args) {
  const reply = requestImage(args)
  assert.equal(reply.ok, true, JSON.stringify(reply.error))
  assert.equal(reply.data.url, args.url)
  assert.match(reply.data.headers['User-Agent'], /Chrome\/\d+\./)
  assert.equal(reply.data.headers.Referer, 'https://www.pagewn.shop/')
}

test('chapter ownership accepts numeric padding and preserves opaque CDN layouts', () => {
  for (const [cid, partition] of [
    ['38040', '0380/40'],
    ['00038040', '0380/40'],
    ['163447', '1634/47'],
    ['0', '0000/00'],
    ['99999999999999999999', '0999999999999999999/99'],
  ]) {
    const reply = requestImage({ pageId: `wnacg-page:411849:${cid}:0`, url: `https://img1.wnimg.ru/data/${partition}/001.jpg` })
    // Accepted URLs reach private-session negotiation. This host has no such capability.
    assert.equal(reply.error?.code, 'unsupported')
  }
  assert.equal(requestImage({
    pageId: 'wnacg-page:411849:38040:0', url: 'https://img1.wnimg.ru/opaque/001.jpg',
  }).error?.code, 'unsupported')
})

test('numeric padding never grants access to a different chapter partition', () => {
  for (const [cid, partition] of [
    ['38041', '0380/40'],
    ['163447', '0380/40'],
    ['1', '0000/00'],
    ['0', '0000/10'],
    ['99999999999999999998', '0999999999999999999/99'],
  ]) {
    const reply = requestImage({ pageId: `wnacg-page:411849:${cid}:0`, url: `https://img1.wnimg.ru/data/${partition}/001.jpg` })
    assert.equal(reply.error?.code, 'invalid_request')
  }
})

test('saved and standalone covers resolve on both thumbnail paths with the existing identity checks', () => {
  const cover = {
    pageId: 'wnacg:411849',
    mangaId: 'wnacg:411849',
    mangaUrl: 'https://www.wnacg.buzz/photos-index-aid-411849.html',
    url: 'https://t1.wnimg2.cfd/data/thumb/0380/40/01_002.jpg',
  }
  assertImageRequest(cover)
  assertImageRequest({ pageId: cover.pageId, url: 'https://t4.wnimg2.cfd/data/t/1634/47/16587697627286.jpg' })
  for (const override of [
    { url: 'https://other.example/data/thumb/0380/40/01_002.jpg' },
    { url: 'https://t1.wnimg2.cfd/data/0380/40/01_002.jpg' },
    { url: 'https://t1.wnimg2.cfd/data/thumb/0380/4/01_002.jpg' },
    { url: 'https://t1.wnimg2.cfd/data/thumb/0380/40/01.002.jpg' },
    { url: 'https://t1.wnimg2.cfd/data/thumb/0380/40/01_002.svg' },
    { mangaId: 'wnacg:411850' },
    { mangaUrl: 'https://www.wnacg.buzz/photos-index-aid-411850.html' },
    { mangaUrl: 'https://other.example/photos-index-aid-411849.html' },
    { chapterId: 'wnacg-read:411849:38040' },
  ]) {
    assert.equal(requestImage({ ...cover, ...override }).error?.code, 'invalid_request')
  }
})

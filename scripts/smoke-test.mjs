// Prueba de humo del prototipo por CDP. Requiere la app abierta (JUPITER_CDP_PORT, por defecto 9222)
// y Node 22+. Uso: node scripts\smoke-test.mjs
const PORT = process.env.JUPITER_CDP_PORT || '9222'
const BASE = `http://127.0.0.1:${PORT}`
const sleep = (ms) => new Promise((r) => setTimeout(r, ms))
const listTargets = async () => (await (await fetch(`${BASE}/json/list`)).json())

async function connect(match, tries = 60) {
  for (let i = 0; i < tries; i++) {
    const t = (await listTargets()).find((x) => x.type === 'page' && x.url.includes(match))
    if (t) {
      const ws = new WebSocket(t.webSocketDebuggerUrl)
      let id = 0
      const pending = new Map()
      ws.onmessage = (ev) => {
        const msg = JSON.parse(ev.data)
        if (msg.id && pending.has(msg.id)) {
          pending.get(msg.id)(msg)
          pending.delete(msg.id)
        }
      }
      await new Promise((r) => (ws.onopen = r))
      const send = (method, params = {}) =>
        new Promise((res) => {
          const i = ++id
          pending.set(i, res)
          ws.send(JSON.stringify({ id: i, method, params }))
        })
      const evaluate = async (expression) => {
        const r = await send('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true })
        if (r.result?.exceptionDetails) throw new Error(r.result.exceptionDetails.exception?.description || 'error JS')
        return r.result?.result?.value
      }
      return { evaluate, send, close: () => ws.close() }
    }
    await sleep(250)
  }
  throw new Error(`target no encontrado: ${match}`)
}

let fails = 0
const check = (name, cond, extra = '') => {
  console.log(`${cond ? 'PASS' : 'FAIL'}  ${name}${extra ? '  -> ' + extra : ''}`)
  if (!cond) fails++
}

const ui = await connect('index.html')
const cmd = async (c, args = {}) => {
  const payload = JSON.stringify({ cmd: c, ...args })
  const raw = await ui.evaluate(
    `new Promise((res) => window.cefQuery({ request: ${JSON.stringify(payload)}, persistent: false, onSuccess: res, onFailure: (code, msg) => res(JSON.stringify({ __err: code + ':' + msg })) }))`
  )
  return JSON.parse(raw)
}
const inputUrl = (text) =>
  ui.evaluate(`(() => {
    const input = document.querySelector('.address input');
    const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').set;
    setter.call(input, ${JSON.stringify(text)});
    input.dispatchEvent(new Event('input', { bubbles: true }));
    input.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true }));
  })()`)

let s = await cmd('state')
check('hay una pestaña activa', s.tabs.length >= 1 && s.activeId != null, JSON.stringify(s.tabs.map((t) => t.url)))
for (let i = 0; i < 40 && s.shields.engine !== 'lists'; i++) {
  await sleep(500)
  s = await cmd('state')
}
check('escudos con listas descargadas', s.shields.engine === 'lists', JSON.stringify(s.shields))

await inputUrl('example.org')
await sleep(2500)
s = await cmd('state')
check('navegar desde la barra de direcciones', s.tabs.find((t) => t.id === s.activeId)?.url.startsWith('https://example.org'))

const content = await connect('example.org')
const before = (await cmd('state')).shields.totalBlocked
await content.evaluate(`(() => {
  ['https://google-analytics.com/collect?v=1', 'https://doubleclick.net/pixel.gif?x=1', 'https://googletagservices.com/tag/js/gpt.js']
    .forEach((u) => { const i = document.createElement('img'); i.src = u; document.body.appendChild(i); });
})()`)
await sleep(2500)
const after = (await cmd('state')).shields.totalBlocked
check('escudos bloquean anuncios/rastreadores', after - before >= 2, `bloqueadas: ${after - before}`)

const tabsBefore = (await cmd('state')).tabs.length
await ui.evaluate(`document.querySelector('.new-tab').click()`)
await sleep(1500)
s = await cmd('state')
check('nueva pestaña', s.tabs.length === tabsBefore + 1)
await ui.evaluate(`document.querySelector('.tab.active .close').click()`)
await sleep(1200)
s = await cmd('state')
check('cerrar pestaña', s.tabs.length === tabsBefore)

await ui.evaluate(`document.querySelector('.shields-btn').click()`)
await sleep(900)
let vp = await ui.evaluate(`JSON.stringify([innerWidth, innerHeight])`)
check('panel de escudos se expande', vp === '[1266,356]' && (await ui.evaluate(`!!document.querySelector('.shields-panel')`)), vp)
await ui.evaluate(`document.querySelector('.switch').click()`)
await sleep(600)
check('interruptor de escudos', (await cmd('state')).shields.enabled === false)
await ui.evaluate(`document.querySelector('.switch').click()`)
await sleep(600)
await ui.evaluate(`document.querySelector('.shields-btn').click()`)
await sleep(900)
vp = await ui.evaluate(`JSON.stringify([innerWidth, innerHeight])`)
check('panel de escudos se cierra', vp === '[1266,92]', vp)

console.log(fails === 0 ? '\nTODO OK' : `\n${fails} FALLOS`)
ui.close()
setTimeout(() => process.exit(fails === 0 ? 0 : 1), 150)

import { request } from 'node:http'
import { readFileSync, lstatSync } from 'node:fs'
import { join } from 'node:path'
import { createHash } from 'node:crypto'

export const version = '2026-07-28'
const allowed = new Set(['look', 'read_script', 'write_script', 'edit_script', 'history',
  'say', 'notes', 'write_notes', 'write_lesson', 'spar', 'attention'])
const writes = new Set(['say', 'write_script', 'edit_script', 'write_notes', 'write_lesson', 'attention', 'spar'])
const schema = (name, description, properties = {}) => ({
  name, description, inputSchema: { type: 'object', properties,
    required: Object.keys(properties), additionalProperties: false },
})

export function connect(home, host) {
  const dir = lstatSync(home)
  if (!dir.isDirectory() || dir.mode & 0o077 || dir.uid !== process.getuid()) {
    throw Error('Use a private Bellward directory (0700)')
  }
  const read = () => JSON.parse(readFileSync(join(home, 'control.json'), 'utf8'))
  const config = read()
  const { branch, character, session, port, controller } = config
  const named = s => typeof s === 'string' && s.trim()
  if ((branch !== null && !named(branch)) || !named(character) || !named(session) ||
      controller !== host || !Number.isInteger(port) || port < 1 || port > 65535) {
    throw Error('Check Bellward binding')
  }
  const tokenFile = join(home, 'token')
  const stat = lstatSync(tokenFile)
  if (!stat.isFile() || stat.mode & 0o077) throw Error('Use a private token file')
  const token = readFileSync(tokenFile, 'utf8').trim()
  if (!/^\S+$/.test(token)) throw Error('Invalid token')
  const binding = JSON.stringify([branch, character, port, createHash('sha256').update(token).digest('hex')])
  const scope = createHash('sha256').update(JSON.stringify([branch, character])).digest('hex')
  const lifetime = new AbortController()
  function enabled(wake = false) {
    if (lifetime.signal.aborted) return false
    const now = read()
    return ['controller', 'branch', 'character', 'session', 'port'].every(k => config[k] === now[k]) &&
      now.paused === false && now.budgetPaused === false && now.legacyWatch === false &&
      (!wake || now.wake === true) && readFileSync(tokenFile, 'utf8').trim() === token
  }
  let sequence = 0
  async function rpc(method, params = {}, signal) {
    if (!enabled()) throw Error('Bellward inactive')
    const id = ++sequence
    const headers = {
      Authorization: `Bearer ${token}`, 'Content-Type': 'application/json',
      Accept: 'application/json, text/event-stream', 'Mcp-Method': method,
      'MCP-Protocol-Version': version,
    }
    if (params.name || params.uri) headers['Mcp-Name'] = params.name ?? params.uri
    const body = JSON.stringify({ jsonrpc: '2.0', id, method, params: { ...params, _meta: {
      'io.modelcontextprotocol/protocolVersion': version,
      'io.modelcontextprotocol/clientInfo': { name: 'bellward-local', version: '1' },
      'io.modelcontextprotocol/clientCapabilities': {},
    } } })
    const response = await new Promise((resolve, reject) => {
      const timeout = AbortSignal.timeout(params.name === 'spar' ? 900000 : params.name === 'wait' ? 35000 : 15000)
      const req = request({ host: '127.0.0.1', port, path: '/mcp', method: 'POST', headers,
        agent: false, signal: AbortSignal.any([timeout, lifetime.signal, signal].filter(Boolean)) }, resolve)
      req.on('error', reject)
      req.end(body)
    })
    if (response.statusCode !== 200) {
      response.destroy()
      throw Error(`Bellward HTTP ${response.statusCode}`)
    }
    const chunks = []
    let size = 0
    for await (const chunk of response) {
      if ((size += chunk.length) > 2 ** 21) throw Error('Bellward reply too large')
      chunks.push(chunk)
    }
    const text = Buffer.concat(chunks).toString()
    const replies = response.headers['content-type']?.startsWith('text/event-stream')
      ? text.split(/\r?\n/).filter(s => /^data:\s*\{/.test(s)).map(s => JSON.parse(s.slice(5)))
      : [JSON.parse(text)]
    const reply = replies.find(r => r.id === id && r.jsonrpc === '2.0')
    if (!reply?.result || reply.error) throw Error('Bellward RPC failed')
    return reply.result
  }

  let tools
  async function discover(signal) {
    const info = await rpc('server/discover', {}, signal)
    if (!info.supportedVersions?.includes(version) || !info.capabilities?.tools) {
      throw Error('Incompatible Bellward gate')
    }
    const { tools: all } = await rpc('tools/list', {}, signal)
    const list = all.filter(t => allowed.has(t.name)).map(({ name, description, inputSchema }) =>
      ({ name, description, inputSchema }))
    if (info.capabilities.resources) list.push(schema('read_resource',
      'Read one bellward:// or skill:// URI from the gate.', { uri: { type: 'string' } }))
    if (info.capabilities.extensions?.['io.modelcontextprotocol/skills']) {
      list.push(schema('list_skills', 'List Bellward handbook topics and personal lessons.'))
    }
    await checkScope(signal)
    tools = list
    return list
  }

  async function call(name, args = {}, signal) {
    if (!tools?.some(t => t.name === name)) throw Error('Unknown Bellward tool')
    if (name === 'list_skills') return rpc('skills/list', {}, signal)
    if (name === 'read_resource') {
      if (typeof args.uri !== 'string' || !/^(bellward|skill):\/\/[!-~]+$/.test(args.uri)) {
        throw Error('Invalid game URI')
      }
      return rpc('resources/read', { uri: args.uri }, signal)
    }
    if (writes.has(name)) await checkScope(signal)
    const result = await tool(name, args, signal)
    if (name === 'history' && result.ok && result.scope !== scope) throw Error('Wrong Bellward history')
    return result
  }
  async function checkScope(signal) {
    const check = await tool('history', { limit: 1 }, signal)
    if (!check.ok || check.scope !== scope) throw Error('Wrong Bellward character or branch')
  }
  async function tool(name, args, signal) {
    const result = await rpc('tools/call', { name, arguments: args }, signal)
    if (result.isError || typeof result.structuredContent?.ok !== 'boolean') throw Error('Gate tool failed')
    return result.structuredContent
  }
  return { home, binding, scope, session, enabled, discover, call, close: () => lifetime.abort(),
    wait: (resume, signal) => tool('wait', { seconds: 25, resume, max_age_ms: 3600000 }, signal) }
}

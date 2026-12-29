import { readFileSync } from 'node:fs'
import { createInterface } from 'node:readline'
import { connect } from './client.mjs'
import { advice, claim } from './delivery.mjs'

const versions = ['2025-11-25', '2025-06-18', '2025-03-26', '2024-11-05']

async function serve() {
  const { home, host } = JSON.parse(readFileSync(new URL('binding.json', import.meta.url)))
  const client = connect(home, host)
  const release = claim(client)
  process.once('exit', release)
  for (const signal of ['SIGTERM', 'SIGINT']) process.once(signal, () => process.exit())
  let initialized = false
  for await (const line of createInterface({ input: process.stdin })) {
    const reply = { jsonrpc: '2.0', id: null }
    try {
      const { id, method, params } = JSON.parse(line)
      if (id == null) continue
      reply.id = id
      if (method === 'initialize') {
        reply.result = {
          protocolVersion: versions.includes(params.protocolVersion) ? params.protocolVersion : versions[0],
          serverInfo: { name: 'bellward', version: '1.0.0' },
          capabilities: { tools: {} }, instructions: advice,
        }
        initialized = true
      } else if (method === 'ping') {
        reply.result = {}
      } else if (initialized && method === 'tools/list') {
        reply.result = { tools: await client.discover() }
      } else if (initialized && method === 'tools/call') {
        const data = await client.call(params.name, params.arguments)
        reply.result = { content: [{ type: 'text', text: JSON.stringify(data) }] }
      } else {
        reply.error = { code: -32601, message: 'Unsupported method' }
      }
    } catch {
      reply.error = { code: -32603, message: 'Bellward unavailable. Check state before repeating any action.' }
    }
    console.log(JSON.stringify(reply))
  }
}

serve().catch(() => {
  console.error('Check Bellward binding and controller.lock.')
  process.exitCode = 1
})

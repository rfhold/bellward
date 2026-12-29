import { connect } from './client.mjs'
import { claim, watch, advice } from './delivery.mjs'

export default function bellward(pi) {
  let shutdown
  pi.on('session_start', async (_, ctx) => {
    const client = connect(process.env.BELLWARD_HOME, 'pi')
    const bound = () => client.session === ctx.sessionManager.getSessionId()
    if (!bound()) return
    const release = claim(client)
    try {
      const tools = await client.discover()
      for (const { name, description, inputSchema } of tools) {
        pi.registerTool({
          name: `bellward_${name}`, label: name, description, parameters: inputSchema,
          async execute(_id, args, signal) {
            if (!shutdown || !bound()) throw Error('Wrong mind')
            const details = await client.call(name, args, signal)
            return { content: [{ type: 'text', text: JSON.stringify(details) }], details }
          },
        })
      }
      pi.setActiveTools(tools.map(t => `bellward_${t.name}`))
      const stop = watch(client, (content, delivery) => {
        if (!bound()) throw Error('Wrong mind')
        return pi.sendMessage({ customType: 'bellward', content, display: true },
          { triggerTurn: true, deliverAs: delivery === 'steer' ? 'steer' : 'followUp' })
      })
      shutdown = async () => { await stop(); release() }
    } catch (error) {
      release()
      throw error
    }
  })
  pi.on('before_agent_start', event => {
    if (shutdown) return { systemPrompt: `${event.systemPrompt}\n${advice}` }
  })
  pi.on('session_shutdown', async () => {
    await shutdown?.()
    shutdown = undefined
  })
}

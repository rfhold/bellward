import { connect } from './client.mjs'
import { claim, watch, advice } from './delivery.mjs'

export default {
  id: 'bellward',
  async setup(ctx) {
    const client = connect(ctx.options.home, 'opencode')
    const sessionID = client.session
    const release = claim(client)
    try {
      const tools = await client.discover()
      await ctx.tool.transform(editor => {
        for (const { name, description, inputSchema } of tools) {
          editor.add({
            name: `bellward_${name}`, description, input: inputSchema, options: { codemode: false },
            async execute(args, context) {
              if (context.sessionID !== sessionID || context.agent !== 'mind') throw Error('Wrong mind')
              return { content: JSON.stringify(await client.call(name, args, context.signal)) }
            },
          })
        }
      })
      await ctx.session.hook('context', event => {
        if (event.sessionID === sessionID && event.agent === 'mind') {
          event.system.push({ type: 'text', text: advice })
          for (const name of Object.keys(event.tools)) {
            if (!tools.some(t => `bellward_${t.name}` === name)) delete event.tools[name]
          }
        }
      })
      const stop = watch(client, async (text, delivery) => {
        const target = await ctx.session.get({ sessionID })
        if (target.agent !== 'mind' || target.location?.directory !== ctx.location.directory || !client.enabled(true)) {
          throw Error('Wrong mind or paused')
        }
        await ctx.session.prompt({ sessionID, text, delivery })
      })
      return async () => { await stop(); release() }
    } catch (error) {
      release()
      throw error
    }
  },
}

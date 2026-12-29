import { readFileSync } from 'node:fs'
import { connect } from './client.mjs'
import { advice } from './delivery.mjs'

try {
  const { home, host } = JSON.parse(readFileSync(new URL('binding.json', import.meta.url)))
  const { session_id, hook_event_name: hookEventName } = JSON.parse(readFileSync(0))
  const client = connect(home, host)
  if (session_id === client.session && client.enabled() &&
      ['SessionStart', 'UserPromptSubmit'].includes(hookEventName)) {
    const signal = AbortSignal.timeout(3500)
    await client.discover(signal)
    const history = await client.call('history', { limit: 4 }, signal)
    const additionalContext = `${advice}\nRecent history (may overlap prior turns): ${JSON.stringify(history)}`
    console.log(JSON.stringify({ hookSpecificOutput: { hookEventName, additionalContext } }))
  }
} catch {
  console.error('Bellward context unavailable.')
}

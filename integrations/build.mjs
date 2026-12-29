import { copyFileSync, mkdirSync, writeFileSync } from 'node:fs'
import { resolve, join } from 'node:path'

const [, , output, state] = process.argv
if (!output || !state) throw Error('Usage: node integrations/build.mjs OUTPUT PRIVATE_STATE_DIRECTORY')
const root = resolve(output)
const home = resolve(state)
if (home === root || home.startsWith(root + '/')) throw Error('Keep state outside the packages')
mkdirSync(root, { mode: 0o700 })

function json(path, data) {
  writeFileSync(path, JSON.stringify(data, null, 2) + '\n')
}
const version = '1.0.0'
for (const host of ['opencode', 'pi', 'claude', 'codex']) {
  const dir = join(root, host)
  mkdirSync(dir)
  const native = ['opencode', 'pi'].includes(host)
  for (const file of ['client.mjs', 'delivery.mjs', ...(native ? [`${host}.mjs`] : ['bridge.mjs', 'hook.mjs'])]) {
    copyFileSync(new URL(file, import.meta.url), join(dir, file === 'pi.mjs' ? 'pi.js' : file))
  }
  if (host === 'opencode') {
    json(join(dir, 'package.json'), {
      name: 'opencode-bellward', private: true, version, type: 'module', exports: { '.': './opencode.mjs' },
    })
    const permissions = [
      { action: '*', resource: '*', effect: 'deny' },
      { action: 'bellward_*', resource: '*', effect: 'allow' },
    ]
    json(join(root, 'opencode.example.json'), {
      $schema: 'https://opencode.ai/config.json', plugins: [{ package: dir, options: { home } }],
      default_agent: 'mind', agents: { mind: { mode: 'primary', permissions } }, permissions,
    })
    continue
  }
  mkdirSync(join(dir, 'skills', 'bellward'), { recursive: true })
  copyFileSync(new URL('SKILL.md', import.meta.url), join(dir, 'skills', 'bellward', 'SKILL.md'))
  if (host === 'pi') {
    json(join(dir, 'package.json'), {
      name: 'pi-bellward', private: true, version, type: 'module', keywords: ['pi-package'],
      pi: { extensions: ['./pi.js'], skills: ['./skills'] },
    })
    continue
  }
  const codex = host === 'codex'
  const plugin = join(dir, `.${host}-plugin`)
  mkdirSync(plugin)
  mkdirSync(join(dir, 'hooks'))
  json(join(dir, 'binding.json'), { home, host })
  json(join(plugin, 'plugin.json'), {
    name: 'bellward', version, description: 'Character tools and recent history for one local Bellward mind.',
    ...(codex && { skills: './skills/', hooks: './hooks/hooks.json', mcpServers: './.mcp.json' }),
  })
  const variable = codex ? '${PLUGIN_ROOT}' : '${CLAUDE_PLUGIN_ROOT}'
  const command = `node "${variable}/hook.mjs"`
  const handler = [{ hooks: [{ type: 'command', command, timeout: 5 }] }]
  json(join(dir, 'hooks', 'hooks.json'), { hooks: { SessionStart: handler, UserPromptSubmit: handler } })
  const bridge = codex ? join(dir, 'bridge.mjs') : `${variable}/bridge.mjs`
  json(join(dir, '.mcp.json'), { mcpServers: { bellward: { command: 'node', args: [bridge] } } })
}
const catalog = join(root, '.agents', 'plugins')
mkdirSync(catalog, { recursive: true })
json(join(catalog, 'marketplace.json'), {
  name: 'bellward-local', interface: { displayName: 'Bellward Local' },
  plugins: [{ name: 'bellward', source: { source: 'local', path: './codex' },
    policy: { installation: 'AVAILABLE', authentication: 'ON_INSTALL' }, category: 'Productivity' }],
})
